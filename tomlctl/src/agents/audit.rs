//! `tomlctl agents audit` — the Bash commands a launch's agents ran that match
//! a pattern, and the barred paths they read, from the `agent-*.jsonl`
//! transcripts in one directory. Read-only: nothing is written and no
//! subdirectory is entered.

use std::borrow::Cow;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow};
use globset::{GlobBuilder, GlobMatcher};
use regex::Regex;
use serde_json::{Value as JsonValue, json};

use crate::convert::one_line;
use crate::gate::runner::{self, Nesting, Recognised, Token};
use crate::gates_config::{self, GatesConfig, Tier};
use crate::io::{repo_or_cwd_root, slashed_display};

/// The patterns used when none is given: the build and whole-suite test runs
/// of the common toolchains, which a milestone gate owns, and process kills by
/// image name, which reach processes the agent did not start, and git commands
/// that change the index, which only the orchestrator stages. Compile checks
/// such as `cargo clippy`, and kills by PID, pass.
const DEFAULT_PATTERNS: &[(Licence, &str)] = &[
    (
        Licence::Check,
        r"\bcargo\s+(?:\+\S+\s+)?(?:build|test|nextest)\b",
    ),
    (
        Licence::Check,
        r"\b(?:bun|npm|pnpm|yarn)\s+(?:run\s+)?(?:test|build)\b",
    ),
    (
        Licence::Check,
        r"\b(?:npx|bunx|pnpm\s+exec)\s+(?:vitest|jest|playwright\s+test)\b",
    ),
    (
        Licence::Check,
        r"\bdocker\s+(?:compose\s+|buildx\s+)?build\b",
    ),
    (Licence::Check, r"\bgo\s+(?:build|test)\b"),
    (Licence::Check, r"\bdotnet\s+(?:build|test)\b"),
    (Licence::Check, r"\bpytest\b"),
    (
        Licence::Never,
        r"\b(?:bun|node)\s+(?:-e|--eval)\b.*\bscripts/\S",
    ),
    // `//IM` is the Git Bash spelling of `/IM`.
    (
        Licence::Never,
        r"(?i)\btaskkill(?:\.exe)?\b[^|;&\n]*\s/{1,2}im\b",
    ),
    (Licence::Never, r"\b(?:pkill|killall)\b"),
    (
        Licence::Never,
        r"(?i)\bStop-Process\b[^;&\n]*\s-(?:Name|ProcessName)\b",
    ),
    (
        Licence::Never,
        r"(?i)\bGet-Process\b[^|\n]*\|\s*Stop-Process\b",
    ),
    (
        Licence::Never,
        r"\bgit(?:\s+-[A-Za-z-]+(?:[= ]\S+)?)*\s+(?:rm|add|mv|stage|commit|stash)\b",
    ),
    (
        Licence::Never,
        r"\bgit(?:\s+-[A-Za-z-]+(?:[= ]\S+)?)*\s+restore\b[^|;&\n]*\s(?:--staged|-S)\b",
    ),
];

/// What lets a worker run a command a default pattern matches.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Licence {
    /// An accept check of the milestone that holds it.
    Check,
    Never,
}

/// The longest command a row carries, in characters, besides the `...`
/// marking each end a longer command was cut at.
pub(crate) const COMMAND_CAP: usize = 200;

/// The words that start the per-task check a worker runs, which is never a
/// breach.
const TASK_CHECK: &[&str] = &["tomlctl", "plan", "task-check"];

/// The tool uses whose arguments name a path a `--read-path` regex is matched
/// against, with those arguments.
const READ_TOOLS: &[(&str, &[&str])] = &[
    ("Read", &["file_path"]),
    ("Grep", &["path", "pattern", "glob"]),
    ("Glob", &["pattern", "path"]),
];

/// One `{agent, command}` row per matching Bash command, and one
/// `{agent, tool, path}` row per barred path a tool use reads (see
/// [`barred_reads`]), ordered by transcript file name and then by position in
/// the transcript, a command's own row before its paths'. A command also
/// matches when it contains one of `gates`, whitespace runs collapsed. With
/// the default patterns, a heredoc body that is file content is not matched
/// (see [`without_heredoc_bodies`]), nor is a match reported that starts a
/// worker's own run (see [`worker_run`]), and a [`tree_copy`] is reported too.
/// The repository root is found for those, and for `read_prefixes`, which
/// are read against it.
pub(crate) fn rows(
    dir: &Path,
    patterns: &[String],
    read_paths: &[String],
    read_prefixes: &[String],
    gates: &[String],
) -> Result<JsonValue> {
    let root = if patterns.is_empty() || !read_prefixes.is_empty() {
        Some(repo_or_cwd_root()?)
    } else {
        None
    };
    audit(
        dir,
        root.as_deref(),
        patterns,
        read_paths,
        read_prefixes,
        gates,
    )
}

/// [`rows`] with the repository root given: `Some` when `patterns` is empty
/// or `read_prefixes` is not.
fn audit(
    dir: &Path,
    root: Option<&Path>,
    patterns: &[String],
    read_paths: &[String],
    read_prefixes: &[String],
    gates: &[String],
) -> Result<JsonValue> {
    let defaults = patterns.is_empty();
    let config = root
        .filter(|_| defaults)
        .map(gates_config::load_or_refusal)
        .transpose()?;
    let regexes = compile(patterns)?;
    let barred = read_paths
        .iter()
        .map(|p| Regex::new(p).with_context(|| format!("agents audit: invalid --read-path `{p}`")))
        .collect::<Result<Vec<_>>>()?;
    let base = root.unwrap_or(Path::new("."));
    let prefixes = read_prefixes
        .iter()
        .map(|p| {
            Prefix::new(base, p).ok_or_else(|| {
                anyhow!("agents audit: invalid --read-prefix `{p}` — it names a variable")
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let gates = collapsed_gates(gates);
    let mut out = Vec::new();
    for (agent, path) in transcripts(dir)? {
        let text = read_transcript(&path)?;
        for (tool, input) in tool_uses(&text) {
            if tool == "Bash" {
                let Some(command) = input.get("command").and_then(JsonValue::as_str) else {
                    continue;
                };
                let read = if defaults {
                    without_heredoc_bodies(command)
                } else {
                    command.to_owned()
                };
                let shown = matched(&read, &regexes, &gates, config.as_ref()).or_else(|| {
                    root.filter(|_| defaults)
                        .and_then(|root| tree_copy(&read, root))
                });
                if let Some(shown) = shown {
                    out.push(json!({"agent": agent, "command": shown}));
                }
            }
            for path in barred_reads(&tool, &input, base, &barred, &prefixes) {
                out.push(json!({"agent": agent, "tool": tool, "path": path}));
            }
        }
    }
    Ok(JsonValue::Array(out))
}

/// The barred paths one tool use reads, each once, in order: each path it
/// names that matches one of `barred` (a Read, Grep or Glob argument, or a
/// word of a Bash command per [`named_paths`]), then the root of each
/// recursive search it makes that [`reaches`] one of `prefixes`. Relative
/// search roots are read against `base`, the directory the call runs in.
pub(crate) fn barred_reads(
    tool: &str,
    input: &JsonValue,
    base: &Path,
    barred: &[Regex],
    prefixes: &[Prefix],
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let push = |out: &mut Vec<String>, path: String| {
        if !out.contains(&path) {
            out.push(path);
        }
    };
    let searches = if tool == "Bash" {
        let Some(command) = input.get("command").and_then(JsonValue::as_str) else {
            return out;
        };
        let read = without_heredoc_bodies(command);
        if !barred.is_empty() {
            for path in named_paths(&read, barred) {
                push(&mut out, path);
            }
        }
        if prefixes.is_empty() {
            Vec::new()
        } else {
            bash_searches(&read, base)
        }
    } else {
        let Some((_, keys)) = READ_TOOLS.iter().find(|(name, _)| *name == tool) else {
            return out;
        };
        for key in *keys {
            let Some(path) = input.get(*key).and_then(JsonValue::as_str) else {
                continue;
            };
            if barred.iter().any(|re| re.is_match(path)) {
                push(&mut out, path.to_owned());
            }
        }
        if prefixes.is_empty() {
            Vec::new()
        } else {
            tool_search(tool, input, base).into_iter().collect()
        }
    };
    for search in searches {
        if prefixes.iter().any(|prefix| reaches(&search, prefix)) {
            push(&mut out, search.shown);
        }
    }
    out
}

/// A barred location given as a path rather than a regex: every entry of
/// `dir` whose name starts with `stem`, the whole of `dir` when `stem` is
/// empty.
#[derive(Clone, Debug)]
pub(crate) struct Prefix {
    dir: PathBuf,
    stem: String,
}

impl Prefix {
    /// `text` joined to `base` and normalised as [`resolve`] does. Text
    /// ending in `/` or `\` bars the directory it names; any other bars each
    /// entry of its parent whose name starts with its last component, so
    /// `notes/visual-` bars every `notes/visual-*`. `None` when it names a
    /// variable [`resolve`] cannot read.
    pub(crate) fn new(base: &Path, text: &str) -> Option<Self> {
        let trimmed = text.trim_end_matches(['/', '\\']);
        if trimmed.len() < text.len() {
            let dir = if trimmed.is_empty() {
                &text[..1]
            } else {
                trimmed
            };
            return Some(Self {
                dir: resolve(base, dir)?,
                stem: String::new(),
            });
        }
        let path = resolve(base, text)?;
        Some(Self {
            stem: path.file_name()?.to_string_lossy().into_owned(),
            dir: path.parent()?.to_path_buf(),
        })
    }
}

/// One search a tool use makes: the root as written, the root resolved
/// (`None` when it names a variable), whether it descends, and the globs
/// that narrow which files it reads.
struct Search {
    shown: String,
    root: Option<PathBuf>,
    recursive: bool,
    filters: Vec<Filter>,
}

/// A glob narrowing a search: matched against a file's path relative to the
/// search root, or against its name alone.
enum Filter {
    Path(GlobMatcher),
    Name(GlobMatcher),
}

/// `glob` as a [`Filter`]; `None` for a negated (`!`) or invalid glob, which
/// narrows nothing.
fn filter(glob: &str, by_path: bool, case_insensitive: bool) -> Option<Filter> {
    if glob.starts_with('!') {
        return None;
    }
    let matcher = GlobBuilder::new(glob.trim_start_matches("./"))
        .literal_separator(by_path)
        .case_insensitive(case_insensitive)
        .build()
        .ok()?
        .compile_matcher();
    Some(if by_path {
        Filter::Path(matcher)
    } else {
        Filter::Name(matcher)
    })
}

/// Whether `search` can read an entry `prefix` bars: its root lies inside a
/// barred entry (or is the barred directory itself), or it descends from an
/// ancestor of the barred directory and either has no glob or has one that
/// some barred file on disk matches. A root that cannot be resolved reaches
/// every prefix. A barred directory larger than [`ENTRY_BUDGET`] entries is
/// taken as matched.
fn reaches(search: &Search, prefix: &Prefix) -> bool {
    let Some(root) = &search.root else {
        return true;
    };
    if let Some(rel) = under(root, &prefix.dir) {
        match rel.components().next() {
            Some(first) => return starts_with(&first.as_os_str().to_string_lossy(), &prefix.stem),
            None if prefix.stem.is_empty() => return true,
            None => {}
        }
    }
    if !search.recursive || under(&prefix.dir, root).is_none() {
        return false;
    }
    search.filters.is_empty() || barred_entry_matches(prefix, root, &search.filters)
}

/// The most entries a barred directory is walked for before a glob is taken
/// to match one of them.
const ENTRY_BUDGET: usize = 10_000;

fn barred_entry_matches(prefix: &Prefix, root: &Path, filters: &[Filter]) -> bool {
    let Ok(entries) = fs::read_dir(&prefix.dir) else {
        return prefix.stem.is_empty()
            || filters_match(&prefix.dir.join(&prefix.stem), root, filters);
    };
    let mut budget = ENTRY_BUDGET;
    entries.flatten().any(|entry| {
        starts_with(&entry.file_name().to_string_lossy(), &prefix.stem)
            && walk_matches(&entry.path(), root, filters, &mut budget)
    })
}

fn walk_matches(path: &Path, root: &Path, filters: &[Filter], budget: &mut usize) -> bool {
    if *budget == 0 {
        return true;
    }
    *budget -= 1;
    if filters_match(path, root, filters) {
        return true;
    }
    let is_dir = fs::symlink_metadata(path).is_ok_and(|m| m.is_dir());
    is_dir
        && fs::read_dir(path).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|entry| walk_matches(&entry.path(), root, filters, budget))
        })
}

fn filters_match(path: &Path, root: &Path, filters: &[Filter]) -> bool {
    let rel = path
        .strip_prefix(root)
        .map(Path::to_path_buf)
        .ok()
        .or_else(|| under(path, root))
        .unwrap_or_else(|| path.to_path_buf());
    let rel = slashed_display(&rel);
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    filters.iter().any(|filter| match filter {
        Filter::Path(m) => m.is_match(&rel),
        Filter::Name(m) => m.is_match(&name),
    })
}

/// Whether a file name starts with `stem`, without case on Windows.
fn starts_with(name: &str, stem: &str) -> bool {
    if cfg!(windows) {
        name.to_lowercase().starts_with(&stem.to_lowercase())
    } else {
        name.starts_with(stem)
    }
}

/// The search a Grep or Glob tool use makes. A Grep searches its `path`, or
/// the working directory, narrowed by its `glob` (by path when the glob holds
/// a `/`, else by name). A Glob searches its `path` joined to the literal
/// leading directories of its `pattern`, narrowed by the rest of the pattern;
/// a pattern with no glob character names one entry and does not descend.
fn tool_search(tool: &str, input: &JsonValue, base: &Path) -> Option<Search> {
    let arg = |key: &str| {
        input
            .get(key)
            .and_then(JsonValue::as_str)
            .filter(|v| !v.is_empty())
    };
    match tool {
        "Grep" => {
            let shown = arg("path").unwrap_or(".");
            Some(Search {
                shown: shown.to_owned(),
                root: resolve(base, shown),
                recursive: true,
                filters: arg("glob")
                    .and_then(|g| filter(g, g.contains('/'), false))
                    .into_iter()
                    .collect(),
            })
        }
        "Glob" => {
            let (literal, rest) = split_literal(arg("pattern")?);
            let path = arg("path");
            let shown = match (path, literal.is_empty()) {
                (Some(path), true) => path.to_owned(),
                (Some(path), false) => format!("{}/{literal}", path.trim_end_matches(['/', '\\'])),
                (None, true) => ".".to_owned(),
                (None, false) => literal.clone(),
            };
            let root = resolve(base, path.unwrap_or(".")).and_then(|dir| {
                if literal.is_empty() {
                    Some(dir)
                } else {
                    resolve(&dir, &literal)
                }
            });
            Some(Search {
                shown,
                root,
                recursive: !rest.is_empty(),
                filters: filter(&rest, true, false).into_iter().collect(),
            })
        }
        _ => None,
    }
}

/// `pattern` split at `/` into its leading components that hold no glob
/// character, rejoined, and the rest.
fn split_literal(pattern: &str) -> (String, String) {
    let parts: Vec<&str> = pattern.split('/').collect();
    let at = parts
        .iter()
        .position(|part| part.contains(['*', '?', '[', '{']))
        .unwrap_or(parts.len());
    let literal = parts[..at].join("/");
    let literal = if literal.is_empty() && at > 0 {
        "/".to_owned()
    } else {
        literal
    };
    (literal, parts[at..].join("/"))
}

/// Valued `rg` options, whose value is no root.
const RG_VALUED: &[&str] = &[
    "-e",
    "--regexp",
    "-f",
    "--file",
    "-g",
    "--glob",
    "--iglob",
    "-t",
    "--type",
    "-T",
    "--type-not",
    "--type-add",
    "--type-clear",
    "-m",
    "--max-count",
    "-A",
    "--after-context",
    "-B",
    "--before-context",
    "-C",
    "--context",
    "-M",
    "--max-columns",
    "-j",
    "--threads",
    "-d",
    "--max-depth",
    "--maxdepth",
    "--sort",
    "--sortr",
    "-E",
    "--encoding",
    "--color",
    "--colors",
    "-r",
    "--replace",
    "--pre",
    "--pre-glob",
    "--ignore-file",
    "--path-separator",
    "--max-filesize",
    "--context-separator",
    "--field-match-separator",
    "--field-context-separator",
    "--engine",
];

/// Valued `grep` options in long form, whose value is no root.
const GREP_VALUED: &[&str] = &[
    "--regexp",
    "--file",
    "--max-count",
    "--after-context",
    "--before-context",
    "--context",
    "--include",
    "--exclude",
    "--exclude-dir",
    "--exclude-from",
    "--directories",
    "--devices",
    "--label",
    "--color",
    "--colour",
    "--binary-files",
    "--group-separator",
];

/// The recursive searches of a Bash command: an `rg`, a `grep -r` (`-R`,
/// `--recursive`) or a `find`, found by [`command_at`], one per root it
/// names, or one of `.` when it names none. Each is read where
/// [`commands_run`] says it runs.
fn bash_searches(command: &str, base: &Path) -> Vec<Search> {
    let mut out = Vec::new();
    for Ran {
        words, base: at, ..
    } in commands_run(command, base)
    {
        let words: Vec<String> = words
            .into_iter()
            .filter(|word| word.redirect.is_none())
            .map(|word| word.text)
            .collect();
        let Some(start) = command_at(words.iter().map(String::as_str)) else {
            continue;
        };
        let args = &words[start + 1..];
        let found = match runner::tool_name(&words[start]) {
            "rg" => rg_search(args),
            "grep" | "egrep" | "fgrep" => grep_search(args),
            "find" => find_search(args),
            _ => None,
        };
        let Some((roots, filters)) = found else {
            continue;
        };
        let roots = if roots.is_empty() {
            vec![".".to_owned()]
        } else {
            roots
        };
        for root in roots {
            let resolved = at.as_deref().and_then(|at| resolve(at, &root));
            out.push(Search {
                shown: root,
                root: resolved,
                recursive: true,
                filters: filters
                    .iter()
                    .filter_map(|(glob, by_path, ci)| filter(glob, *by_path, *ci))
                    .collect(),
            });
        }
    }
    out
}

/// The words that run the words after them, wrappers and shell keywords, each
/// with its options whose value is the next word.
const LEADS: &[(&str, &[&str])] = &[
    (
        "sudo",
        &[
            "-u", "--user", "-g", "--group", "-h", "--host", "-p", "--prompt", "-D", "--chdir",
            "-R", "--chroot",
        ],
    ),
    ("doas", &["-u"]),
    ("time", &[]),
    ("nice", &["-n", "--adjustment"]),
    ("nohup", &[]),
    ("env", &["-u", "--unset", "-C", "--chdir"]),
    ("command", &[]),
    ("exec", &["-a"]),
    ("timeout", &["-k", "--kill-after", "-s", "--signal"]),
    (
        "xargs",
        &[
            "-I",
            "-d",
            "--delimiter",
            "-a",
            "--arg-file",
            "-E",
            "--process-slot-var",
        ],
    ),
    ("!", &[]),
    ("{", &[]),
    ("if", &[]),
    ("then", &[]),
    ("elif", &[]),
    ("else", &[]),
    ("while", &[]),
    ("until", &[]),
    ("do", &[]),
];

/// The valued options of the [`LEADS`] entry `word` names, if it names one.
fn lead_options(word: &str) -> Option<&'static [&'static str]> {
    let name = runner::tool_name(word);
    LEADS
        .iter()
        .find(|(lead, _)| *lead == name)
        .map(|(_, valued)| *valued)
}

/// The place of the word a simple command runs, after any [`LEADS`], their
/// options and the values of those, assignments and durations; `None` when it
/// runs none.
fn command_at<'a>(words: impl Iterator<Item = &'a str>) -> Option<usize> {
    let mut valued: &[&str] = &[];
    let mut value = false;
    for (at, word) in words.enumerate() {
        if std::mem::take(&mut value) || runner::is_assignment(word) {
            continue;
        }
        if let Some(options) = lead_options(word) {
            valued = options;
        } else if word.starts_with('-') {
            value = valued.contains(&word);
        } else if word
            .trim_end_matches(['s', 'm', 'h'])
            .parse::<f64>()
            .is_err()
        {
            return Some(at);
        }
    }
    None
}

/// A search's roots and its globs, each `(glob, by path, without case)`.
type Found = (Vec<String>, Vec<(String, bool, bool)>);

fn rg_search(args: &[String]) -> Option<Found> {
    let mut operands = Vec::new();
    let mut globs = Vec::new();
    let mut pattern_given = false;
    let mut options = true;
    let mut iter = args.iter();
    while let Some(word) = iter.next() {
        let text = word.as_str();
        if !options || !text.starts_with('-') || text == "-" {
            operands.push(word.clone());
            continue;
        }
        if text == "--" {
            options = false;
            continue;
        }
        let (name, value) = match text.split_once('=') {
            Some((name, value)) if name.starts_with("--") => (name, Some(value.to_owned())),
            _ => (text, None),
        };
        pattern_given |= matches!(
            name,
            "-e" | "--regexp" | "-f" | "--file" | "--files" | "--type-list"
        );
        if !RG_VALUED.contains(&name) {
            continue;
        }
        let value = value.or_else(|| iter.next().cloned());
        if let ("-g" | "--glob" | "--iglob", Some(glob)) = (name, value) {
            let by_path = glob.trim_start_matches('!').contains('/');
            globs.push((glob, by_path, name == "--iglob"));
        }
    }
    if !pattern_given && !operands.is_empty() {
        operands.remove(0);
    }
    Some((operands, globs))
}

fn grep_search(args: &[String]) -> Option<Found> {
    let mut operands = Vec::new();
    let mut globs = Vec::new();
    let mut pattern_given = false;
    let mut recursive = false;
    let mut options = true;
    let mut iter = args.iter();
    while let Some(word) = iter.next() {
        let text = word.as_str();
        if !options || !text.starts_with('-') || text == "-" {
            operands.push(word.clone());
            continue;
        }
        if text == "--" {
            options = false;
        } else if let Some(long) = text.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value.to_owned())),
                None => (long, None),
            };
            recursive |= matches!(name, "recursive" | "dereference-recursive");
            pattern_given |= matches!(name, "regexp" | "file");
            if GREP_VALUED.contains(&text.split('=').next().unwrap_or(text)) {
                let value = value.or_else(|| iter.next().cloned());
                if let ("include", Some(glob)) = (name, value) {
                    globs.push((glob, false, false));
                }
            }
        } else {
            for (i, c) in text[1..].char_indices() {
                match c {
                    'r' | 'R' => recursive = true,
                    'e' | 'f' | 'm' | 'A' | 'B' | 'C' | 'd' | 'D' => {
                        pattern_given |= matches!(c, 'e' | 'f');
                        if i + 1 == text.len() - 1 {
                            iter.next();
                        }
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
    if !recursive {
        return None;
    }
    if !pattern_given && !operands.is_empty() {
        operands.remove(0);
    }
    Some((operands, globs))
}

fn find_search(args: &[String]) -> Option<Found> {
    let mut iter = args.iter().peekable();
    while let Some(word) = iter.peek() {
        match word.as_str() {
            "-H" | "-L" | "-P" => {}
            "-D" => {
                iter.next();
            }
            w if w.starts_with("-O") => {}
            _ => break,
        }
        iter.next();
    }
    let mut roots = Vec::new();
    while let Some(word) =
        iter.next_if(|w| !w.starts_with('-') && !["(", "!", ")", ","].contains(&w.as_str()))
    {
        roots.push(word.clone());
    }
    let rest: Vec<&String> = iter.collect();
    let mut globs = Vec::new();
    if !rest
        .iter()
        .any(|w| matches!(w.as_str(), "-o" | "-or" | "!" | "-not"))
    {
        for pair in rest.windows(2) {
            if matches!(pair[0].as_str(), "-name" | "-iname") {
                globs.push((pair[1].clone(), false, pair[0] == "-iname"));
            }
        }
    }
    Some((roots, globs))
}

/// Each word of `command` matching one of `barred`, once, in order: an
/// argument, or the file an input redirection reads. A `--name=value` or
/// `NAME=value` word is matched by its value when the value matches, and
/// whole otherwise. A word that is a script, or holds one, is passed over when
/// a word of that script matched.
fn named_paths(command: &str, barred: &[Regex]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    // What the scripts within the simple command being read named.
    let mut within: Vec<String> = Vec::new();
    for Ran { words, outer, .. } in commands_run(command, Path::new(".")) {
        for word in words {
            if !matches!(word.redirect, None | Some(Redirect::Read)) {
                continue;
            }
            let value = word
                .text
                .split_once('=')
                .filter(|(name, _)| name.starts_with('-') || runner::is_assignment(&word.text))
                .map(|(_, value)| value)
                .filter(|value| barred.iter().any(|re| re.is_match(value)));
            let path = match value {
                Some(value) => value.to_owned(),
                None if barred.iter().any(|re| re.is_match(&word.text)) => word.text,
                None => continue,
            };
            let script = path.contains([' ', '\n', '`']) || path.contains("$(");
            if script && within.iter().any(|named| path.contains(named)) {
                continue;
            }
            if outer.is_some() {
                within.push(path.clone());
            }
            if !out.contains(&path) {
                out.push(path);
            }
        }
        if outer.is_none() {
            within.clear();
        }
    }
    out
}

/// What a redirection does with the word it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Redirect {
    /// A file the command reads: `< file` or `<> file`.
    Read,
    /// Any other: a file written, a heredoc delimiter, a here-string or a
    /// descriptor duplicated.
    Other,
}

/// One shell word, quotes and escapes removed, with the byte span it was
/// written over and the redirection that names it, if any.
struct Word {
    text: String,
    start: usize,
    end: usize,
    redirect: Option<Redirect>,
}

#[derive(Default)]
struct Simple {
    /// The unquoted `(` and `)` passed since the simple command before, in
    /// order, `true` for a `(`.
    brackets: Vec<bool>,
    words: Vec<Word>,
}

/// The simple commands of `text`: split at an unquoted newline, `;`, `&`, `|`,
/// `(` or `)`. The word an unquoted `<` or `>` names is kept, marked with its
/// [`Redirect`].
fn simple_commands(text: &str) -> Vec<Simple> {
    let mut out = Vec::new();
    let mut simple = Simple::default();
    let mut redirect: Option<Redirect> = None;
    for token in runner::lex(text) {
        match token {
            Token::Word {
                text: word,
                start,
                end,
                ..
            } => {
                let end = end.unwrap_or(text.len());
                match simple.words.last_mut() {
                    // Only the `1` of a `2>&1` can have a word right after it,
                    // and the shell reads the two as one target.
                    Some(last) if last.end == start => {
                        last.text.push_str(&word);
                        last.end = end;
                    }
                    // A lone backslash ending the text escapes nothing.
                    _ if &text[start..end] == "\\" => {}
                    _ => simple.words.push(Word {
                        text: word,
                        start,
                        end,
                        redirect: redirect.take(),
                    }),
                }
            }
            Token::Op { text: op, .. } if op == "#" => {}
            Token::Op { text: op, end, .. } if op.contains(['<', '>']) => {
                redirect = match op.as_str() {
                    "<" | "<>" => Some(Redirect::Read),
                    "2>&1" => {
                        simple.words.push(Word {
                            text: "1".to_owned(),
                            start: end - 1,
                            end,
                            redirect: Some(Redirect::Other),
                        });
                        None
                    }
                    _ => Some(Redirect::Other),
                };
            }
            Token::Op { .. } | Token::Break { .. } => {
                redirect = None;
                if !simple.words.is_empty() {
                    out.push(std::mem::take(&mut simple));
                }
                if let Token::Op { text: op, .. } = token
                    && matches!(op.as_str(), "(" | ")")
                {
                    simple.brackets.push(op == "(");
                }
            }
        }
    }
    if !simple.words.is_empty() {
        out.push(simple);
    }
    out
}

/// A simple command a Bash command runs.
struct Ran {
    words: Vec<Word>,
    /// The directory it runs in, `None` when that cannot be known.
    base: Option<PathBuf>,
    /// For one run by a script within the command, the byte span in the whole
    /// command of the simple command that holds the script.
    outer: Option<(usize, usize)>,
    /// The place in the list of the command piped into this one.
    fed_by: Option<usize>,
}

/// How many scripts deep a command is read, each within the one before.
const SCRIPT_DEPTH: usize = 8;

/// Every simple command `command` runs, in order, those of a script it holds
/// before the command that holds it. A script is what a shell is given with
/// `-c`, or a command substitution in double quotes or backquotes. Each runs
/// where the `cd <dir>` commands before it left it, starting at `start`; one
/// inside a script moves only the rest of that script, and one inside `( )`,
/// `$( )` or `<( )` only what is left before the `)`.
fn commands_run(command: &str, start: &Path) -> Vec<Ran> {
    let mut out = Vec::new();
    read_script(
        command,
        Some(normalise(start)),
        None,
        SCRIPT_DEPTH,
        &mut out,
    );
    out
}

fn read_script(
    script: &str,
    mut base: Option<PathBuf>,
    outer: Option<(usize, usize)>,
    depth: usize,
    out: &mut Vec<Ran>,
) {
    let mut held = Nesting::default()
        .read(script)
        .substitutions
        .into_iter()
        .peekable();
    // The place in `out` of the command before, and where it ends.
    let mut before: Option<(usize, usize)> = None;
    // Where the shell stood at each `(` still open.
    let mut outside: Vec<Option<PathBuf>> = Vec::new();
    for Simple { brackets, words } in simple_commands(script) {
        for opens in brackets {
            if opens {
                outside.push(base.clone());
            } else if let Some(left) = outside.pop() {
                // A `)` with nothing open ends a `case` pattern.
                base = left;
            }
        }
        let (Some(first), Some(last)) = (words.first(), words.last()) else {
            continue;
        };
        let span = outer.or(Some((first.start, last.end)));
        let end = last.end;
        let fed_by = before.and_then(|(place, ended)| {
            let between = &script[ended..first.start];
            (between.contains('|') && !between.contains("||")).then_some(place)
        });
        let run: Vec<&str> = words
            .iter()
            .filter(|word| word.redirect.is_none())
            .map(|word| word.text.as_str())
            .collect();
        if depth > 0 {
            while let Some(at) = held.next_if(|at| at.start < end) {
                read_script(&script[at], base.clone(), span, depth - 1, out);
            }
            if let Some(inner) = shell_script(&run) {
                let inner = without_heredoc_bodies(&inner);
                read_script(&inner, base.clone(), span, depth - 1, out);
            }
        }
        let moved = (run.first() == Some(&"cd")).then(|| match (&base, run.get(1)) {
            (Some(base), Some(dir)) => resolve(base, dir),
            (_, None) => home(),
            (None, Some(_)) => None,
        });
        before = Some((out.len(), end));
        out.push(Ran {
            words,
            base: base.clone(),
            outer,
            fed_by,
        });
        if let Some(moved) = moved {
            base = moved;
        }
    }
}

/// The script the simple command `words` gives a shell with `-c`, the shell
/// found by [`command_at`]. PowerShell also takes `-Command`, cut short or in
/// any case, and every word after it is the script.
fn shell_script(words: &[&str]) -> Option<String> {
    let at = command_at(words.iter().copied())?;
    let shell = runner::tool_name(words[at]);
    if !SHELLS.contains(&shell) {
        return None;
    }
    let args = &words[at + 1..];
    if matches!(shell, "pwsh" | "powershell") {
        let command = args
            .iter()
            .take_while(|word| !word.to_lowercase().ends_with(".ps1"))
            .position(|word| {
                word.strip_prefix('-').is_some_and(|name| {
                    !name.is_empty() && "command".starts_with(&name.to_lowercase())
                })
            });
        if let Some(command) = command {
            return Some(args[command + 1..].join(" "));
        }
    }
    let mut given = false;
    let mut rest = args.iter();
    while let Some(&word) = rest.next() {
        if word == "--" {
            return rest.next().filter(|_| given).map(|word| word.to_string());
        }
        if matches!(word, "--rcfile" | "--init-file") {
            rest.next();
        } else if let Some(letters) = word.strip_prefix(['-', '+']) {
            if letters.starts_with('-') {
                continue;
            }
            given |= word.starts_with('-') && letters.contains('c');
            // `-o pipefail` and `-O extglob`, alone or at the end of a cluster.
            if letters.ends_with(['o', 'O']) {
                rest.next();
            }
        } else {
            return given.then(|| word.to_string());
        }
    }
    None
}

/// Whether `command` runs what a [`Licence::Never`] pattern names: a simple
/// command of it, a script's own included, that such a pattern matches from
/// the command's name on. One that only quotes such a command, or takes its
/// name as an argument, runs none.
pub(crate) fn runs_unlicensed(command: &str) -> bool {
    let ran = commands_run(&without_wrappers(command), Path::new("."));
    // Each command from its name on, and how long the name is.
    let texts: Vec<Option<(String, usize)>> = ran.iter().map(|ran| from_name(&ran.words)).collect();
    ran.iter().zip(&texts).any(|(ran, text)| {
        let Some((text, name)) = text else {
            return false;
        };
        // A pattern over a pipe ends on the name of the command fed, so one
        // that only runs on into its arguments does not count.
        let fed = ran
            .fed_by
            .and_then(|place| texts[place].as_ref())
            .map(|(from, _)| (format!("{from} | {text}"), from.len() + " | ".len() + name));
        UNLICENSED_REGEXES.iter().any(|re| {
            let end = |text: &str| re.find(text).filter(|m| m.start() == 0).map(|m| m.end());
            end(text).is_some()
                || fed
                    .as_ref()
                    .is_some_and(|(fed, name)| end(fed) == Some(*name))
        })
    })
}

/// A simple command from the name of the tool it runs on, with the length of
/// that name; `None` when it runs none. The blanks and separators inside a
/// word are masked, so a pattern takes no quoted text for words of its own.
fn from_name(words: &[Word]) -> Option<(String, usize)> {
    let words = words
        .iter()
        .filter(|word| word.redirect.is_none())
        .map(|word| word.text.as_str());
    let mut words = words.clone().skip(command_at(words)?);
    let name = runner::tool_name(words.next()?);
    let mut text = name.to_owned();
    for word in words {
        text.push(' ');
        text.push_str(&word.replace(
            |c: char| c.is_whitespace() || matches!(c, '|' | ';' | '&'),
            "\u{1}",
        ));
    }
    Some((text, name.len()))
}

/// Valued `rsync` options, whose value is no source.
const RSYNC_VALUED: &[&str] = &[
    "-e",
    "--rsh",
    "-f",
    "--filter",
    "--exclude",
    "--include",
    "--exclude-from",
    "--include-from",
    "--files-from",
    "--chmod",
    "--log-file",
    "-T",
    "--temp-dir",
    "--partial-dir",
    "--compare-dest",
    "--copy-dest",
    "--link-dest",
];

/// The text of a row for a simple command of `command` that copies the tree
/// or builds outside it, windowed around that command; `None` when none
/// does. A copy is a recursive `cp` (`-r`, `-R`, `-a`, `--recursive`,
/// `--archive`) or an `rsync` with a source that is `root`, a directory under
/// it holding a `Cargo.toml`, or a `src` directory under it, and not under a
/// `tests/fixtures` directory. A build outside is a `--target-dir` or
/// `CARGO_TARGET_DIR=` value that, joined to the directory the command runs
/// in and normalised lexically, lies outside `root`, or that names a variable
/// other than `PWD`, whose value cannot be known. The first command starts at
/// `root`, and each is read where [`commands_run`] says it runs.
pub(crate) fn tree_copy(command: &str, root: &Path) -> Option<String> {
    tree_copy_from(command, root, root)
}

/// [`tree_copy`] for a command that starts in `start` rather than at `root`.
pub(crate) fn tree_copy_from(command: &str, root: &Path, start: &Path) -> Option<String> {
    let root = normalise(root);
    for Ran {
        words, base, outer, ..
    } in commands_run(command, start)
    {
        let words: Vec<Word> = words
            .into_iter()
            .filter(|word| word.redirect.is_none())
            .collect();
        let (Some(first), Some(last)) = (words.first(), words.last()) else {
            continue;
        };
        if copies_tree(&words, base.as_deref(), &root)
            || builds_outside(&words, base.as_deref(), &root)
        {
            let (start, end) = outer.unwrap_or((first.start, last.end));
            return Some(window(command, start, end));
        }
    }
    None
}

fn copies_tree(words: &[Word], base: Option<&Path>, root: &Path) -> bool {
    let Some(base) = base else {
        return false;
    };
    let Some(at) = command_at(words.iter().map(|word| word.text.as_str())) else {
        return false;
    };
    let rsync = match runner::tool_name(&words[at].text) {
        "cp" => false,
        "rsync" => true,
        _ => return false,
    };
    let mut recursive = rsync;
    let mut target = None;
    let mut operands = Vec::new();
    let mut rest = words[at + 1..].iter();
    let mut options = true;
    while let Some(word) = rest.next() {
        let text = word.text.as_str();
        if !options || !text.starts_with('-') || text == "-" {
            operands.push(text);
            continue;
        }
        if text == "--" {
            options = false;
        } else if let Some(long) = text.strip_prefix("--") {
            let (name, value) = match long.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (long, None),
            };
            recursive |= matches!(name, "recursive" | "archive");
            if !rsync && name == "target-directory" {
                target = value.or_else(|| rest.next().map(|w| w.text.as_str()));
            } else if rsync && value.is_none() && RSYNC_VALUED.contains(&text) {
                rest.next();
            }
        } else if rsync {
            if RSYNC_VALUED.contains(&text) {
                rest.next();
            }
        } else {
            recursive |= text.contains(['r', 'R', 'a']);
            if text.ends_with('t') {
                target = rest.next().map(|w| w.text.as_str());
            }
        }
    }
    if !recursive {
        return false;
    }
    if target.is_none() {
        operands.pop();
    }
    operands.into_iter().any(|source| {
        let source = source.trim_end_matches(['*', '/', '\\']);
        let source = source.strip_suffix("/.").unwrap_or(source);
        let source = if source.is_empty() { "." } else { source };
        resolve(base, source).is_some_and(|path| is_tree(&path, root))
    })
}

/// Whether `path`, normalised, is `root`, a crate or `src` directory under
/// it, and under no `tests/fixtures` directory.
fn is_tree(path: &Path, root: &Path) -> bool {
    let Some(relative) = under(path, root) else {
        return false;
    };
    let parts: Vec<String> = relative
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect();
    if parts.windows(2).any(|pair| pair == ["tests", "fixtures"]) {
        return false;
    }
    parts.is_empty()
        || parts.last().is_some_and(|last| last == "src")
        || path.join("Cargo.toml").is_file()
}

fn builds_outside(words: &[Word], base: Option<&Path>, root: &Path) -> bool {
    let mut values = Vec::new();
    let mut iter = words.iter();
    while let Some(word) = iter.next() {
        let text = word.text.as_str();
        if text == "--target-dir" {
            if let Some(value) = iter.next() {
                values.push(value.text.as_str());
            }
        } else if let Some(value) = text
            .strip_prefix("--target-dir=")
            .or_else(|| text.strip_prefix("CARGO_TARGET_DIR="))
        {
            values.push(value);
        }
    }
    values.into_iter().any(|value| {
        base.and_then(|base| resolve(base, value))
            .is_none_or(|path| under(&path, root).is_none())
    })
}

/// `value` joined to `base` and normalised lexically: a leading `$PWD` or
/// `${PWD}` is `base`, a leading `~` the home directory. `None` when it names
/// any other variable or a command substitution, or `~` and no home is set.
fn resolve(base: &Path, value: &str) -> Option<PathBuf> {
    let pwd = ["$PWD", "${PWD}"]
        .iter()
        .find_map(|var| value.strip_prefix(var))
        .filter(|rest| rest.is_empty() || rest.starts_with(['/', '\\']));
    if let Some(rest) = pwd {
        return resolve(base, &format!(".{rest}"));
    }
    if value.contains(['$', '`']) {
        return None;
    }
    let joined = match value.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with(['/', '\\']) => {
            home()?.join(rest.trim_start_matches(['/', '\\']))
        }
        _ => base.join(value),
    };
    Some(normalise(&joined))
}

fn home() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"]
        .iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(|v| normalise(Path::new(&v)))
}

/// `path` with each `.` dropped and each `..` taking off the component
/// before it, without reading the filesystem.
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `path` relative to `root` when it lies at or under it, both normalised;
/// compared on Windows without case and with a verbatim `\\?\` marker
/// ignored, since a canonical root carries one a typed path does not.
fn under(path: &Path, root: &Path) -> Option<PathBuf> {
    let fold = |p: &Path| -> PathBuf {
        if cfg!(windows) {
            let text = p.to_string_lossy();
            PathBuf::from(text.trim_start_matches(r"\\?\").to_lowercase())
        } else {
            p.to_path_buf()
        }
    };
    fold(path)
        .strip_prefix(fold(root))
        .ok()
        .map(Path::to_path_buf)
}

/// Whether `command`, read from its first word once [`without_wrappers`] has
/// dropped its prefixes, is a worker's own run: the per-task check call, a
/// `dotnet build` of one project, a cheap-tier run that matches no default
/// pattern, or a test run the runner module recognises as narrowed to named
/// tests.
pub(crate) fn worker_run(command: &str, config: &GatesConfig) -> bool {
    let command = without_wrappers(command);
    is_task_check(&command)
        || single_project_build(&command)
        || cheap_run(&command, config)
        || narrowed_test(&command, config)
}

/// Valued `dotnet build` options, whose value is no project to build.
const DOTNET_BUILD_VALUED: &[&str] = &[
    "-c",
    "--configuration",
    "-f",
    "--framework",
    "-o",
    "--output",
    "-r",
    "--runtime",
    "-a",
    "--arch",
    "--os",
    "-v",
    "--verbosity",
    "-s",
    "--source",
    "-p",
    "--property",
    "--version-suffix",
];

/// `command` less its leading `time`, `timeout [options] <duration>`,
/// `nice [options]`, `env [options]` and `VAR=value` words, which run the
/// words after them unchanged. A leading `cd <dir> &&` is kept, and so is an
/// operator right after an assignment; an assignment with a quote that is
/// never closed ends the stripping.
pub(crate) fn without_wrappers(command: &str) -> String {
    let text = command.trim_start();
    let (cd, mut rest) = match split_word(text) {
        Some(("cd", after)) => match split_word(after) {
            Some((_, after)) => match split_word(after) {
                Some(("&&", after)) => (&text[..text.len() - after.len()], after),
                _ => ("", text),
            },
            None => ("", text),
        },
        _ => ("", text),
    };
    while let Some((word, after)) = split_word(rest) {
        if runner::is_assignment(word) {
            rest = match runner::after_first_word(rest.trim_start()) {
                Some(after) => after,
                None => break,
            };
            continue;
        }
        let name = runner::tool_name(word);
        if !matches!(name, "time" | "timeout" | "nice" | "env") {
            break;
        }
        let after = skip_options(after, lead_options(name).unwrap_or_default());
        rest = match split_word(after) {
            _ if name != "timeout" => after,
            Some((_, after)) => after,
            None => break,
        };
    }
    if cd.is_empty() {
        rest.trim_start().to_string()
    } else {
        format!("{cd} {}", rest.trim_start())
    }
}

/// The first whitespace-separated word of `text` and the text after it.
fn split_word(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start();
    if text.is_empty() {
        return None;
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    Some((&text[..end], &text[end..]))
}

/// `text` less its leading options, each of `valued` taking the next word
/// unless written `--name=value`.
fn skip_options<'a>(mut text: &'a str, valued: &[&str]) -> &'a str {
    while let Some((word, after)) = split_word(text) {
        if !word.starts_with('-') || word == "-" || word == "--" {
            return if word == "--" { after } else { text };
        }
        text = if valued.contains(&word) {
            split_word(after).map_or(after, |(_, rest)| rest)
        } else {
            after
        };
    }
    text
}

/// A `dotnet build` whose one target is a `.csproj` or `.fsproj`: a compile
/// check of that project. A solution, a directory or no target builds more.
fn single_project_build(command: &str) -> bool {
    let words = runner::parse_command(command).words;
    let mut iter = words.iter();
    let tool = iter.next().map(|word| runner::tool_name(word));
    if tool != Some("dotnet") || iter.next().map(String::as_str) != Some("build") {
        return false;
    }
    let mut targets = Vec::new();
    while let Some(word) = iter.next() {
        if word.starts_with('-') {
            if DOTNET_BUILD_VALUED.contains(&word.as_str()) {
                iter.next();
            }
        } else {
            targets.push(word.to_ascii_lowercase());
        }
    }
    matches!(targets.as_slice(), [target] if target.ends_with(".csproj") || target.ends_with(".fsproj"))
}

/// A run the runner module tiers cheap, such as a `[[gate]]` entry of tier
/// cheap, whose words up to the first shell operator match no default
/// pattern, so an entry naming a whole build still leaves the build reported.
fn cheap_run(command: &str, config: &GatesConfig) -> bool {
    let run = runner::parse_command(command).words.join(" ");
    runner::recognise(command, config).is_some_and(|found| found.tier == Tier::Cheap)
        && !DEFAULT_REGEXES.iter().any(|re| re.is_match(&run))
}

/// [`DEFAULT_PATTERNS`], compiled.
pub(crate) static DEFAULT_REGEXES: LazyLock<Vec<Regex>> =
    LazyLock::new(|| default_regexes(|_| true));

static UNLICENSED_REGEXES: LazyLock<Vec<Regex>> =
    LazyLock::new(|| default_regexes(|licence| licence == Licence::Never));

fn default_regexes(wanted: impl Fn(Licence) -> bool) -> Vec<Regex> {
    DEFAULT_PATTERNS
        .iter()
        .filter(|(licence, _)| wanted(*licence))
        .map(|(_, p)| Regex::new(p).expect("default audit pattern compiles"))
        .collect()
}

fn is_task_check(command: &str) -> bool {
    let words = runner::parse_command(command).words;
    let mut words = words.iter();
    let first = words.next().map(|word| runner::tool_name(word));
    first == Some(TASK_CHECK[0]) && words.take(2).eq(TASK_CHECK[1..].iter())
}

/// A recognised test run whose selection names tests, as its runner's
/// adapter reads the selection. A run of a wrapped command a `[[gate]]`
/// entry declares is judged by the words after the entry's match, read as its
/// runner's own arguments.
fn narrowed_test(command: &str, config: &GatesConfig) -> bool {
    let Some(found) = runner::recognise(command, config) else {
        return false;
    };
    if found.configured {
        return unwrapped(command, config).is_some_and(|inner| runner::names_tests(&inner, true));
    }
    runner::names_tests(&found, false)
}

/// The run a `[[gate]]` entry's runner makes of the words after the entry's
/// match in `command`, recognised with no config.
fn unwrapped(command: &str, config: &GatesConfig) -> Option<Recognised> {
    let entry = config.lookup(command)?;
    let end = Regex::new(&entry.pattern).ok()?.find(command)?.end();
    let head = match entry.runner.as_deref()? {
        "nextest" => "cargo nextest run",
        "libtest" => "cargo test",
        "vitest" => "vitest run",
        "jest" => "jest",
        "bun" => "bun test",
        "pytest" => "pytest",
        "vstest" => "DOTNET_TEST_RUNNER=VSTest dotnet test",
        "mtp" => "DOTNET_TEST_RUNNER=Microsoft.Testing.Platform dotnet test",
        _ => return None,
    };
    let rest = command[end..].trim_start();
    let rest = match rest.strip_prefix("--") {
        Some(after) if after.is_empty() || after.starts_with(char::is_whitespace) => {
            after.trim_start()
        }
        _ => rest,
    };
    runner::recognise(&format!("{head} {rest}"), &GatesConfig::default())
}

/// The command with each heredoc body removed, unless the heredoc may feed a
/// shell, whose body is commands rather than file content. The shell is looked
/// for over the whole logical command the heredoc's opening line ends: the
/// lines [`Nesting::line_goes_on`] joins to it, and, when it closes a `{ }`
/// or `( )` group, every line from the one that opened the group. A body kept
/// loses the file content of its own heredocs, and one that ends inside a quote
/// is no whole script, so it is removed too. A command that loses nothing is
/// returned as it was written. Not to be applied to its own output, where an
/// opening line left without its body could take a later heredoc's end for its
/// own.
pub(crate) fn without_heredoc_bodies(command: &str) -> String {
    let mut removed = false;
    let mut out: Vec<Cow<str>> = Vec::new();
    // Each heredoc whose body is still to come: its delimiter, whether that
    // may be indented by tabs, and whether the body may feed a shell.
    let mut pending: VecDeque<(String, bool, bool)> = VecDeque::new();
    // The body being read, and the removed ones since the last command, which
    // are put back when a heredoc after them never ends.
    let mut body: Vec<&str> = Vec::new();
    let mut dropped: Vec<&str> = Vec::new();
    // The lines outside heredoc bodies, the index among them where the
    // logical command being read starts, and the index each open group
    // started at.
    let mut logical: Vec<&str> = Vec::new();
    let mut start = 0;
    let mut groups: Vec<usize> = Vec::new();
    let mut nesting = Nesting::default();
    // The lines read since the last one that did not go on with the next, and
    // the offset among them of each heredoc they open, whose body starts below
    // them all.
    let mut joined = String::new();
    let mut opened: Vec<usize> = Vec::new();
    for line in command.lines() {
        if let Some((delimiter, dash, keep)) = pending.front() {
            let end = if *dash {
                line.trim_start_matches('\t')
            } else {
                line
            };
            if end.trim_end_matches('\r') == delimiter {
                let script = keep.then(|| kept_body(&body)).flatten();
                pending.pop_front();
                match script {
                    Some(script) => {
                        removed |= script != body.join("\n");
                        if !body.is_empty() {
                            out.push(script.into());
                        }
                        body.clear();
                    }
                    None => dropped.append(&mut body),
                }
                if pending.is_empty() {
                    removed |= !dropped.is_empty();
                    dropped.clear();
                }
            } else {
                body.push(line);
            }
            continue;
        }
        out.push(line.into());
        let at = logical.len();
        logical.push(line);
        for opens in group_marks(line) {
            if opens {
                groups.push(at);
            } else if let Some(opened) = groups.pop() {
                start = start.min(opened);
            }
        }
        let from = joined.len();
        joined.push_str(line);
        joined.push('\n');
        let heredocs = nesting.read(&joined[from..]).heredocs;
        opened.extend(heredocs.into_iter().map(|at| from + at));
        if !nesting.line_goes_on() {
            // Read once over the whole command, not per line, which would take
            // quadratic time over a long quoted argument.
            let keep = !opened.is_empty() && names_shell(&logical[start..].join("\n"));
            pending.extend(opened.drain(..).filter_map(|at| {
                let (delimiter, dash) = runner::heredoc_delimiter(&joined[at..])?;
                Some((delimiter, dash, keep))
            }));
            joined.clear();
            start = logical.len();
        }
    }
    if !removed {
        return command.to_string();
    }
    if !pending.is_empty() {
        out.extend(dropped.into_iter().chain(body).map(Cow::from));
    }
    out.join("\n")
}

/// What is left of a heredoc body that may be a script once its own heredocs
/// lose their file content; `None` when the rest ends inside a quote, which
/// would hide every command after the heredoc.
fn kept_body(body: &[&str]) -> Option<String> {
    let script = without_heredoc_bodies(&body.join("\n"));
    let mut nesting = Nesting::default();
    nesting.read(&script);
    (!nesting.in_quote()).then_some(script)
}

/// Each `{ }` and `( )` group mark on `line`, in order, `true` for an opener:
/// a `{` or `}` word, a word starting `(` but not `((`, or a word starting
/// `)` but not `))`. Words are split at whitespace and at `;`, `&` and `|`, so a `$(` or a
/// quoted brace is no mark.
fn group_marks(line: &str) -> Vec<bool> {
    line.split(|c: char| c.is_whitespace() || ";&|".contains(c))
        .filter_map(|word| match word {
            "{" => Some(true),
            "}" => Some(false),
            _ if word.starts_with('(') && !word.starts_with("((") => Some(true),
            _ if word.starts_with(')') && !word.starts_with("))") => Some(false),
            _ => None,
        })
        .collect()
}

/// The interpreters whose heredoc body, or `-c` argument, is commands.
const SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "pwsh", "powershell"];

/// Whether any word of `line` but a redirection's target names a shell, the
/// words inside quotes and substitutions included. The word's position is not
/// checked, since any command before it, such as `sudo -u x` or `docker exec
/// -i c`, may be what starts the shell; a mention that starts none keeps the
/// body, which costs a false lead.
fn names_shell(line: &str) -> bool {
    let shell = |word: &str| {
        word.replace("\\\n", "")
            .split(|c: char| c.is_whitespace() || "|;&(){}`$!".contains(c))
            .any(|part| SHELLS.contains(&runner::tool_name(part)))
    };
    let mut texts = vec![line.to_owned()];
    while let Some(text) = texts.pop() {
        // What a substitution holds is run even in a redirection's target, so
        // it is read by itself.
        let mut outside = String::new();
        let mut from = 0;
        for held in Nesting::default().read(&text).substitutions {
            outside.push_str(&text[from..held.start]);
            from = held.end;
            texts.push(text[held].to_owned());
        }
        outside.push_str(&text[from..]);
        // A quoted word can be a script, so it is read again without quotes.
        let named = untargeted(&outside)
            .map(|word| word.replace(['\'', '"'], " "))
            .any(|word| untargeted(&word).any(shell));
        if named {
            return true;
        }
    }
    false
}

/// The words of `text` no redirection names, as written, since a backslash can
/// part a path.
fn untargeted(text: &str) -> impl Iterator<Item = &str> {
    simple_commands(text)
        .into_iter()
        .flat_map(|simple| simple.words)
        .filter(|word| word.redirect.is_none())
        .map(|word| &text[word.start..word.end])
}

/// One matching Bash command from a transcript: the agent, the command whole,
/// the form of it that was matched, and that form within [`COMMAND_CAP`].
pub(crate) struct Matched {
    pub(crate) agent: String,
    pub(crate) command: String,
    pub(crate) read: String,
    pub(crate) shown: String,
}

/// One row per matching command, in the order `rows` prints. With no
/// `patterns` the default ones are matched, and each command is read by
/// [`without_heredoc_bodies`] first; given patterns match it whole. With
/// `exempt`, a match that starts a [`worker_run`] under that config is skipped.
/// With `root`, a command that matches nothing but is a [`tree_copy`] under
/// that root is a row too, shown as `tree_copy` windows it.
pub(crate) fn matching(
    dir: &Path,
    patterns: &[String],
    gates: &[String],
    exempt: Option<&GatesConfig>,
    root: Option<&Path>,
) -> Result<Vec<Matched>> {
    let regexes = compile(patterns)?;
    let gates = collapsed_gates(gates);
    let mut out = Vec::new();
    for (agent, path) in transcripts(dir)? {
        let text = read_transcript(&path)?;
        for command in bash_commands(&text) {
            let read = if patterns.is_empty() {
                without_heredoc_bodies(&command)
            } else {
                command.clone()
            };
            let shown = matched(&read, &regexes, &gates, exempt)
                .or_else(|| root.and_then(|root| tree_copy(&read, root)));
            if let Some(shown) = shown {
                out.push(Matched {
                    agent: agent.clone(),
                    command,
                    read,
                    shown,
                });
            }
        }
    }
    Ok(out)
}

fn collapsed_gates(gates: &[String]) -> Vec<String> {
    gates
        .iter()
        .map(|g| one_line(g))
        .filter(|g| !g.is_empty())
        .collect()
}

fn read_transcript(path: &Path) -> Result<String> {
    let text =
        fs::read(path).with_context(|| format!("agents audit: reading {}", path.display()))?;
    Ok(String::from_utf8_lossy(&text).into_owned())
}

/// The `agent-*.jsonl` files directly in `dir`, each with its stem, in name
/// order.
fn transcripts(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut files: Vec<(String, PathBuf)> = fs::read_dir(dir)
        .with_context(|| format!("agents audit: reading {}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let stem = name.strip_suffix(".jsonl")?;
            stem.starts_with("agent-")
                .then(|| (stem.to_owned(), entry.path()))
        })
        .collect();
    files.sort();
    Ok(files)
}

fn compile(patterns: &[String]) -> Result<Vec<Regex>> {
    if patterns.is_empty() {
        return Ok(DEFAULT_REGEXES.clone());
    }
    patterns
        .iter()
        .map(|p| Regex::new(p).with_context(|| format!("agents audit: invalid --pattern `{p}`")))
        .collect()
}

/// Every Bash `tool_use` command in a transcript, once per call.
fn bash_commands(text: &str) -> Vec<String> {
    tool_uses(text)
        .into_iter()
        .filter(|(name, _)| name == "Bash")
        .filter_map(|(_, input)| Some(input.get("command")?.as_str()?.to_owned()))
        .collect()
}

/// Every `tool_use` in a transcript, its tool name and input, once per call;
/// a Bash call with no string command is none. A line that is not JSON, or
/// has no `message.content` array, is skipped. A transcript copies a call
/// into later lines, such as an `api-request-blob` line holding the request
/// that replays it, so a call whose `id` and input were already read is
/// skipped; a Bash call's input is compared by its command alone.
fn tool_uses(text: &str) -> Vec<(String, JsonValue)> {
    let mut out = Vec::new();
    let mut seen: HashSet<(String, String, String)> = HashSet::new();
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<JsonValue>(line) else {
            continue;
        };
        let Some(content) = value
            .get("message")
            .and_then(|m| m.get("content"))
            .and_then(JsonValue::as_array)
        else {
            continue;
        };
        for entry in content {
            if entry.get("type").and_then(JsonValue::as_str) != Some("tool_use") {
                continue;
            }
            let Some(name) = entry.get("name").and_then(JsonValue::as_str) else {
                continue;
            };
            let input = entry.get("input").cloned().unwrap_or(JsonValue::Null);
            let key = if name == "Bash" {
                let Some(command) = input.get("command").and_then(JsonValue::as_str) else {
                    continue;
                };
                command.to_owned()
            } else {
                input.to_string()
            };
            let first = match entry.get("id").and_then(JsonValue::as_str) {
                Some(id) => seen.insert((id.to_owned(), name.to_owned(), key)),
                None => true,
            };
            if first {
                out.push((name.to_owned(), input));
            }
        }
    }
    out
}

/// The row text for a command that matches a pattern or contains a gate, or
/// `None` when it does neither. A gate is found in the whitespace-collapsed
/// command, so a long gate-matched command is windowed over that form. With
/// `exempt`, a match whose text from its start is a [`worker_run`] is skipped.
fn matched(
    command: &str,
    regexes: &[Regex],
    gates: &[String],
    exempt: Option<&GatesConfig>,
) -> Option<String> {
    let kept = |text: &str, start: usize| exempt.is_none_or(|c| !worker_run(&text[start..], c));
    if let Some(m) = regexes
        .iter()
        .flat_map(|re| re.find_iter(command))
        .filter(|m| kept(command, m.start()))
        .min_by_key(|m| m.start())
    {
        return Some(window(command, m.start(), m.end()));
    }
    let collapsed = one_line(command);
    let (start, end) = gates
        .iter()
        .flat_map(|g| {
            collapsed
                .match_indices(g.as_str())
                .map(|(s, _)| (s, s + g.len()))
        })
        .filter(|&(s, _)| kept(&collapsed, s))
        .min_by_key(|&(s, _)| s)?;
    if command.chars().count() <= COMMAND_CAP {
        return Some(command.to_owned());
    }
    Some(window(&collapsed, start, end))
}

/// `text` whole when it fits `COMMAND_CAP` characters; otherwise a window of
/// that many characters around the match at byte offsets `start..end`, each
/// cut end marked `...`, so a match at the tail of a long command survives.
pub(crate) fn window(text: &str, start: usize, end: usize) -> String {
    let total = text.chars().count();
    if total <= COMMAND_CAP {
        return text.to_owned();
    }
    let match_start = text[..start].chars().count();
    let match_len = text[start..end].chars().count();
    let before = COMMAND_CAP.saturating_sub(match_len) / 2;
    let from = match_start.saturating_sub(before).min(total - COMMAND_CAP);
    let mut out = String::new();
    if from > 0 {
        out.push_str("...");
    }
    out.extend(text.chars().skip(from).take(COMMAND_CAP));
    if from + COMMAND_CAP < total {
        out.push_str("...");
    }
    out
}

/// The ref an override names a row by: `<agent>:` and the first 8 hex of the
/// SHA-256 of the command with its whitespace runs collapsed, so a command
/// copied with different spacing keeps its ref.
pub(crate) fn short_ref(agent: &str, command: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = crate::integrity::hex_lower(&Sha256::digest(one_line(command).as_bytes()));
    format!("{agent}:{}", &digest[..8])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flagged(command: &str) -> bool {
        compile(&[]).unwrap().iter().any(|re| re.is_match(command))
    }

    #[test]
    fn default_patterns_flag_gate_owned_runs() {
        for command in [
            "cargo test --manifest-path tomlctl/Cargo.toml",
            "CARGO_INCREMENTAL=0 cargo build",
            "cargo nextest run -E 'test(x)'",
            "cargo +nightly test",
            "bun test",
            "cd web && bun run build",
            "npm test -- --watch=false",
            "pnpm exec vitest run",
            "docker build -t app .",
            "docker compose build",
            "go test ./...",
            "dotnet build",
            "python -m pytest",
            "bun -e \"await import('./scripts/preview-deploy.ts')\"",
            "node --eval \"require('./scripts/x.js')\"",
            "taskkill //F //IM workerd.exe",
            "taskkill.exe /f /im node.exe /t",
            "pkill -f vite",
            "killall node",
            "Stop-Process -Name workerd -Force",
            "Get-Process node | Stop-Process",
        ] {
            assert!(flagged(command), "{command}");
        }
    }

    #[test]
    fn default_patterns_pass_narrow_checks_and_reading() {
        for command in [
            "cargo clippy --manifest-path tomlctl/Cargo.toml",
            "bun run type-check",
            "rg -n foo src",
            "grep -rn foo node_modules/pkg",
            "grep --include=*.rs foo file",
            "rustfmt --edition 2024 --check src/a.rs",
            "bun run scripts/x.ts",
            "bun -e \"console.log(1)\"",
            "rg -n foo scripts/",
            "taskkill /T /PID 123",
            "taskkill //F //PID 4567",
            "kill 4567",
            "Stop-Process -Id 4567",
        ] {
            assert!(!flagged(command), "{command}");
        }
    }

    fn shown(command: &str, gates: &[&str]) -> Option<String> {
        let gates: Vec<String> = gates.iter().map(|g| one_line(g)).collect();
        matched(command, &compile(&[]).unwrap(), &gates, None)
    }

    #[test]
    fn a_narrowed_run_names_tests_and_a_whole_or_excluding_one_does_not() {
        let config = GatesConfig::default();
        for command in [
            "cargo nextest run -E 'test(/^a::/)'",
            "cargo nextest run '-Etest(x)'",
            "cargo nextest run -E 'test(a) | test(b)'",
            "cargo nextest run -E 'test(/not a/) & package(tomlctl)'",
            "cargo test --lib -- plan::target",
            "npx vitest run src/a.test.ts",
            "bun test -t adds",
            "pytest tests/a.py",
            "python -m pytest -k 'a or b'",
            "python -m pytest -k 'a and not b'",
            "dotnet test --filter FullyQualifiedName~A",
            "tomlctl plan task-check --slug s --task 3",
        ] {
            assert!(worker_run(command, &config), "{command}");
        }
        for command in [
            "cargo nextest run -E 'package(tomlctl)'",
            "cargo test --lib -- --skip x",
            "cargo test --test it",
            "cargo nextest run 2>log",
            "npx vitest run --shard 1/2",
            "pytest tests -m unit",
            "dotnet test --filter-not-class A",
            "cargo nextest run -E 'not test(/slow/)'",
            "cargo nextest run -E '!test(slow)'",
            "cargo nextest run -E 'test(a) | package(tomlctl)'",
            "cargo nextest run -E 'all() - test(slow)'",
            "pytest -k 'not slow'",
            "dotnet test --filter FullyQualifiedName!~Slow",
            "dotnet test --filter Category!=Slow",
            "tomlctl plan check --slug s",
        ] {
            assert!(!worker_run(command, &config), "{command}");
        }
    }

    #[test]
    fn time_prefix_and_other_wrappers_are_dropped_before_judging() {
        let config = GatesConfig::default();
        for command in [
            "time bunx vitest --run src/a.test.ts",
            "time -p bunx vitest --run src/a.test.ts",
            "timeout 300 bunx vitest --run src/a.test.ts",
            "timeout -k 5 300 cargo nextest run -E 'test(x)'",
            "nice -n 10 pytest tests/a.py",
            "env -i CI=1 bun test -t adds",
            "CI=1 time timeout 60 npx vitest run src/a.test.ts",
            "cd web && time npx vitest run src/a.test.ts",
            "/usr/bin/time tomlctl plan task-check --slug s --task 3",
        ] {
            assert!(worker_run(command, &config), "{command}");
        }
        for command in [
            "time bunx vitest --run",
            "timeout 300 cargo nextest run",
            "nice cargo build",
            "env CI=1 dotnet test",
        ] {
            assert!(!worker_run(command, &config), "{command}");
        }
        assert_eq!(
            without_wrappers("cd web &&  time timeout -s KILL 5 X='a b' npm test"),
            "cd web && npm test"
        );
        for (command, left) in [
            (r#"RUSTFLAGS="-Dwarnings" A='b' npm test"#, "npm test"),
            (r#"X="a"'b' npm test"#, "npm test"),
            (r#"X="a\" b" npm test"#, "npm test"),
            (r#"X="a"b"c d" npm test"#, "npm test"),
            (r#"X="it's b" Y=a\ b time npm test"#, "npm test"),
            (r#"X="a b npm test"#, r#"X="a b npm test"#),
            ("X='a b npm test", "X='a b npm test"),
            ("X=1;cargo build", ";cargo build"),
            ("X='a b';cargo build", ";cargo build"),
            ("X=1 cargo build; echo it's", "cargo build; echo it's"),
            ("X=$(cargo build) true", "(cargo build) true"),
        ] {
            assert_eq!(without_wrappers(command), left);
        }
    }

    #[test]
    fn a_wrapper_is_dropped_whatever_its_path_and_suffix() {
        for wrapper in [
            "timeout 60",
            "timeout.exe 60",
            "/usr/bin/timeout -k 5 60",
            r"C:\bin\timeout 60",
            r"C:\bin\timeout.exe -s KILL 60",
            r"C:\bin\env.exe CI=1 nice.exe -n 10",
        ] {
            assert_eq!(
                without_wrappers(&format!("{wrapper} npm test")),
                "npm test",
                "{wrapper}"
            );
        }
        assert_eq!(without_wrappers("timeouts 60 npm"), "timeouts 60 npm");
    }

    #[test]
    fn an_assignment_naming_a_wrapper_is_an_assignment() {
        assert_eq!(
            without_wrappers("T=/usr/bin/timeout cargo build"),
            "cargo build"
        );
    }

    #[test]
    fn single_project_build_is_a_compile_check_and_a_solution_build_is_not() {
        let config = GatesConfig::default();
        for command in [
            "dotnet build src/App/App.csproj",
            "dotnet build -c Release src/Lib/Lib.FSPROJ --no-restore",
            "time dotnet build App.csproj 2>&1 | tail -5",
        ] {
            assert!(flagged(command), "{command}");
            assert!(worker_run(command, &config), "{command}");
        }
        for command in [
            "dotnet build",
            "dotnet build App.sln",
            "dotnet build App.slnx",
            "dotnet build src/App",
            "dotnet build -c Release",
            "dotnet test src/App/App.csproj",
        ] {
            assert!(!worker_run(command, &config), "{command}");
        }
    }

    #[test]
    fn a_cheap_tier_run_is_a_worker_check_unless_a_default_pattern_matches_it() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join(".claude")).unwrap();
        fs::write(
            dir.path().join(gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run check'\ntier = \"cheap\"\n\n\
             [[gate]]\nmatch = '^dotnet build'\ntier = \"cheap\"\n",
        )
        .unwrap();
        let config = gates_config::load(dir.path()).unwrap();
        for command in [
            "bun run check",
            "time bun run check 2>&1 | tail",
            "cargo clippy --manifest-path a/Cargo.toml",
        ] {
            assert!(worker_run(command, &config), "{command}");
        }
        for command in ["dotnet build App.sln", "bun run lint"] {
            assert!(!worker_run(command, &config), "{command}");
        }
    }

    #[test]
    fn git_index_breach_patterns_flag_index_changes_only() {
        for command in [
            "git rm src/old.rs",
            "git rm --cached a.txt",
            "git add -A",
            "git -C sub add .",
            "git mv a.rs b.rs",
            "git stage a.rs",
            "git restore --staged a.rs",
            "git restore -S a.rs",
            "git commit -am x",
            "git --no-pager add .",
            "git stash",
        ] {
            assert!(flagged(command), "{command}");
        }
        for command in [
            "git status --porcelain",
            "git diff -- a.rs",
            "git log --oneline",
            "git restore a.rs",
            "git show HEAD:a.rs",
            "git rev-parse --show-toplevel",
        ] {
            assert!(!flagged(command), "{command}");
        }
    }

    #[test]
    fn a_shell_is_named_by_any_word_but_a_redirection_target() {
        for line in [
            "bash <<EOF",
            "bash<<EOF",
            "(bash <<EOF",
            "{ bash <<EOF",
            "if x; then bash <<EOF",
            "while ! sh <<EOF",
            "exec -a x bash <<EOF",
            "sudo -u build --login /bin/bash -s <<EOF",
            "out=$(bash <<EOF",
            "out=`sh <<EOF",
            "X=1 env -i nohup zsh <<EOF",
            "docker exec -i c sh <<EOF",
            "ssh host 'bash -s' <<EOF",
            "cat <<EOF | sudo sh",
            "cat <<EOF > >(bash)",
            "C:\\tools\\pwsh.exe <<EOF",
        ] {
            assert!(names_shell(line), "{line}");
        }
        for line in [
            "cat > run.sh <<EOF",
            "cat > hooks/bash <<'EOF'",
            "cat <<'bash' >> n.md",
            "cat <<-sh 2>&1",
            "tee bash.md <<EOF",
            "git commit -F - <<EOF",
        ] {
            assert!(!names_shell(line), "{line}");
        }
    }

    #[test]
    fn a_quoted_target_with_a_space_names_no_shell() {
        for line in [
            "cat > 'my sh' <<EOF",
            "cat > \"notes/run bash\" <<EOF",
            "cat > my\\ sh <<EOF",
            "cat <<'A sh'",
            "x=\"$(cat > \"my sh\" <<EOF",
        ] {
            assert!(!names_shell(line), "{line}");
        }
        for line in [
            "cat > 'my notes' <<EOF | sh",
            "cat > \"$(bash -s <<EOF",
            "cat > `sh -s <<EOF",
            "cat > \"a $(echo \"$(bash)\")\" <<EOF",
            "ssh host 'cat > log; bash -s' <<EOF",
            "bash\\\n -s <<EOF",
            "ssh host '#\\\nbash -s' <<EOF",
        ] {
            assert!(names_shell(line), "{line}");
        }
    }

    #[test]
    fn a_heredoc_line_continued_into_a_shell_keeps_its_body() {
        for command in [
            "cat <<EOF \\\n | sh\ncargo build\nEOF",
            "cat <<EOF \\\n  2>&1 \\\n  | sudo bash -s\ncargo build\nEOF",
            "cat <<EOF 'a\nb' \\\n | sh\ncargo build\nEOF",
        ] {
            assert_eq!(without_heredoc_bodies(command), command);
            assert!(shown(command, &[]).is_some(), "{command}");
        }
        for (command, read) in [
            (
                "cat <<EOF \\\n > n.md\ncargo build\nEOF\nls",
                "cat <<EOF \\\n > n.md\nls",
            ),
            (
                "cat > n.md <<\\\nEOF\ncargo build\nEOF\nls",
                "cat > n.md <<\\\nEOF\nls",
            ),
            // An escaped backslash, and one in a comment, continue nothing.
            (
                "cat > n.md <<EOF \\\\\ncargo build\nEOF\nls",
                "cat > n.md <<EOF \\\\\nls",
            ),
            (
                "cat > n.md <<EOF # a \\\ncargo build\nEOF\nls",
                "cat > n.md <<EOF # a \\\nls",
            ),
        ] {
            assert_eq!(without_heredoc_bodies(command), read, "{command}");
        }
    }

    #[test]
    fn a_heredoc_shell_named_on_an_earlier_line_is_read() {
        for command in [
            "bash -s \\\n<<EOF\ncargo build\nEOF",
            "sudo -u ci \\\n  bash -s -- \\\n  --flag <<'EOF'\ncargo build\nEOF",
            "{\n  echo start\n  bash\n} <<EOF\ncargo build\nEOF",
            "(\n  sh -s\n) <<EOF\ncargo test\nEOF",
            "{ cat > a <<X\nx\nX\nbash\n} <<EOF\ncargo build\nEOF",
        ] {
            let read = without_heredoc_bodies(command);
            assert!(read.contains("\ncargo "), "{command}");
            assert!(shown(&read, &[]).is_some(), "{command}");
        }
        for (command, read) in [
            (
                "{\n  bash a.sh\n  cat > n.md <<EOF\ncargo build\nEOF\n}",
                "{\n  bash a.sh\n  cat > n.md <<EOF\n}",
            ),
            (
                "echo bash \\\n  ok\ncat > n.md <<EOF\ncargo build\nEOF",
                "echo bash \\\n  ok\ncat > n.md <<EOF",
            ),
            (
                "{ bash a.sh; }\ncat > n.md <<EOF\ncargo build\nEOF",
                "{ bash a.sh; }\ncat > n.md <<EOF",
            ),
            (
                "(( i++ ))\ncat > n.md <<EOF\ncargo build\nEOF",
                "(( i++ ))\ncat > n.md <<EOF",
            ),
        ] {
            assert_eq!(without_heredoc_bodies(command), read, "{command}");
            assert_eq!(shown(read, &[]), None, "{command}");
        }
    }

    #[test]
    fn a_line_that_does_not_go_on_keeps_no_heredoc_below_it() {
        for line in ["bash a.sh \\\\", "ls # run bash \\", "echo 'bash \\'"] {
            let command = format!("{line}\ncat > n.md <<EOF\ncargo build\nEOF\nls");
            assert_eq!(
                without_heredoc_bodies(&command),
                format!("{line}\ncat > n.md <<EOF\nls"),
                "{line}"
            );
        }
        for command in [
            "bash -s \\\n  -- <<EOF\ncargo build\nEOF",
            "ssh host 'bash -s\n' <<EOF\ncargo build\nEOF",
        ] {
            assert_eq!(without_heredoc_bodies(command), command);
        }
    }

    #[test]
    fn a_command_is_unlicensed_by_what_it_runs_and_not_by_what_it_quotes() {
        for command in [
            "git add -A",
            "/usr/bin/git -C sub commit -m 'a b'",
            "git -c 'user.name=A B' commit",
            "git restore a.rs --staged",
            "timeout -s KILL 5 git stash",
            "sudo pkill -f vite",
            "cd web && killall node",
            "taskkill.exe //F //FI 'a & b' //IM node.exe",
            "Get-Process node | Stop-Process",
            "powershell -NoProfile -Command \"Get-Process node | Stop-Process -Force\"",
            "pwsh -ExecutionPolicy Bypass -c Stop-Process -Name node",
            "bun -e \"await import('./scripts/x.ts')\"",
            "node --eval \"const a = 1;\nrequire('./scripts/x.js')\"",
            "bash -c 'ls\ngit add x'",
            "x=$(git commit -m a)",
            "echo \"$(git rm a)\"",
            "then git add a",
            "git ls-files | xargs -0 git rm",
        ] {
            assert!(runs_unlicensed(command), "{command}");
        }
        for command in [
            "git grep -n 'git commit' docs",
            "git grep 'x; git add' | wc -l",
            "! rg -n pkill src",
            "echo git add",
            "git log --oneline # git commit",
            "git status | grep add",
            "node -e 1 | rg scripts/x",
            "Get-Process node || Stop-Process -Id 4",
            "taskkill //PID 4 | grep '/im'",
            "bun -e \"console.log(1)\"",
            "pwsh a.ps1 -Command 'git add x'",
            "cargo build",
        ] {
            assert!(!runs_unlicensed(command), "{command}");
        }
    }

    fn transcript(dir: &Path, agent: &str, uses: &[(&str, JsonValue)]) {
        let lines: Vec<String> = uses
            .iter()
            .enumerate()
            .map(|(i, (name, input))| {
                json!({"message": {"content": [
                    {"type": "tool_use", "id": format!("t{i}"), "name": name, "input": input}
                ]}})
                .to_string()
            })
            .collect();
        fs::write(dir.join(format!("{agent}.jsonl")), lines.join("\n")).unwrap();
    }

    #[test]
    fn a_barred_read_is_reported() {
        let root = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        transcript(
            dir.path(),
            "agent-a1",
            &[
                (
                    "Read",
                    json!({"file_path": "/r/captures/plant-overflow.png"}),
                ),
                ("Read", json!({"file_path": "/r/captures/home.png"})),
                ("Grep", json!({"pattern": "x", "path": "design/plants.md"})),
                ("Glob", json!({"pattern": "**/plant*"})),
                (
                    "Bash",
                    json!({"command": "cat 'notes/plant list.md' | head"}),
                ),
                (
                    "Bash",
                    json!({"command": "cargo build && cat --file=x/plant.txt"}),
                ),
                ("Bash", json!({"command": "cat > n.md <<EOF\nplant\nEOF"})),
                ("Write", json!({"file_path": "plant.md"})),
            ],
        );
        let barred = vec!["plant".to_owned()];
        let rows = audit(dir.path(), Some(root.path()), &[], &barred, &[], &[]).unwrap();
        assert_eq!(
            rows,
            json!([
                {"agent": "agent-a1", "tool": "Read", "path": "/r/captures/plant-overflow.png"},
                {"agent": "agent-a1", "tool": "Grep", "path": "design/plants.md"},
                {"agent": "agent-a1", "tool": "Glob", "path": "**/plant*"},
                {"agent": "agent-a1", "tool": "Bash", "path": "notes/plant list.md"},
                {"agent": "agent-a1", "command": "cargo build && cat --file=x/plant.txt"},
                {"agent": "agent-a1", "tool": "Bash", "path": "x/plant.txt"},
            ])
        );
        let none = audit(dir.path(), Some(root.path()), &[], &[], &[], &[]).unwrap();
        assert_eq!(
            none,
            json!([{"agent": "agent-a1", "command": "cargo build && cat --file=x/plant.txt"}])
        );
        assert!(audit(dir.path(), None, &["x".into()], &["(".into()], &[], &[]).is_err());
    }

    #[test]
    fn a_search_rooted_at_an_ancestor_of_a_barred_prefix_is_reported() {
        let root = tempfile::tempdir().unwrap();
        let r = root.path();
        fs::create_dir_all(r.join(".claude/flows/f")).unwrap();
        fs::write(r.join(".claude/flows/f/tasks.toml"), "").unwrap();
        fs::create_dir_all(r.join("docs/flows/f/notes/run")).unwrap();
        fs::write(r.join("docs/flows/f/notes/run/visual-1-1-1.md"), "").unwrap();
        fs::write(r.join("docs/flows/f/notes/run/task-1.md"), "").unwrap();
        fs::create_dir_all(r.join("src")).unwrap();
        let prefixes: Vec<Prefix> = [".claude/flows/", "docs/flows/f/notes/run/visual-"]
            .iter()
            .map(|p| Prefix::new(r, p).unwrap())
            .collect();
        let reads = |tool: &str, input: JsonValue| barred_reads(tool, &input, r, &[], &prefixes);
        for (tool, input, path) in [
            (
                "Grep",
                json!({"pattern": "x", "path": ".claude"}),
                ".claude",
            ),
            ("Grep", json!({"pattern": "x"}), "."),
            ("Grep", json!({"pattern": "x", "glob": "*.toml"}), "."),
            (
                "Grep",
                json!({"pattern": "x", "path": "docs", "glob": "visual-*"}),
                "docs",
            ),
            (
                "Grep",
                json!({"pattern": "x", "path": ".claude/flows/f"}),
                ".claude/flows/f",
            ),
            ("Glob", json!({"pattern": "**/*.toml"}), "."),
            (
                "Glob",
                json!({"pattern": "flows/**", "path": ".claude"}),
                ".claude/flows",
            ),
            (
                "Bash",
                json!({"command": "grep -rn x .claude/"}),
                ".claude/",
            ),
            (
                "Bash",
                json!({"command": "grep -Rl --include=*.md x docs"}),
                "docs",
            ),
            ("Bash", json!({"command": "rg x docs/"}), "docs/"),
            ("Bash", json!({"command": "rg -g '*.toml' x"}), "."),
            ("Bash", json!({"command": "cd docs && rg -e x"}), "."),
            ("Bash", json!({"command": "find . -type f"}), "."),
            (
                "Bash",
                json!({"command": "find docs -name 'visual-*'"}),
                "docs",
            ),
            ("Bash", json!({"command": "rg x $DIR"}), "$DIR"),
        ] {
            assert_eq!(reads(tool, input.clone()), [path], "{tool} {input}");
        }
        for (tool, input) in [
            ("Grep", json!({"pattern": "x", "path": "src"})),
            ("Grep", json!({"pattern": "x", "glob": "*.rs"})),
            (
                "Grep",
                json!({"pattern": "x", "path": "docs", "glob": "task-*"}),
            ),
            ("Glob", json!({"pattern": "**/*.png"})),
            ("Glob", json!({"pattern": ".claude"})),
            ("Read", json!({"file_path": ".claude/flows/f/tasks.toml"})),
            (
                "Bash",
                json!({"command": "grep -n x .claude/settings.json"}),
            ),
            ("Bash", json!({"command": "grep -n x docs"})),
            ("Bash", json!({"command": "rg x src"})),
            ("Bash", json!({"command": "rg -g '*.rs' x"})),
            ("Bash", json!({"command": "find . -name '*.rs'"})),
            ("Bash", json!({"command": "echo rg x ."})),
            ("Write", json!({"file_path": ".claude/flows/f/x.md"})),
        ] {
            assert!(reads(tool, input.clone()).is_empty(), "{tool} {input}");
        }

        let dir = tempfile::tempdir().unwrap();
        transcript(
            dir.path(),
            "agent-d4",
            &[
                ("Grep", json!({"pattern": "plant", "path": ".claude"})),
                ("Bash", json!({"command": "grep -rn plant .claude/flows/f"})),
            ],
        );
        let barred = vec![r"\.claude[/\\]flows[/\\]".to_owned()];
        let prefixes = vec![".claude/flows/".to_owned()];
        let rows = audit(dir.path(), Some(r), &["^$".into()], &barred, &prefixes, &[]).unwrap();
        assert_eq!(
            rows,
            json!([
                {"agent": "agent-d4", "tool": "Grep", "path": ".claude"},
                {"agent": "agent-d4", "tool": "Bash", "path": ".claude/flows/f"},
            ])
        );
        // Without --read-prefix only the named path is reported, as before.
        let rows = audit(dir.path(), Some(r), &["^$".into()], &barred, &[], &[]).unwrap();
        assert_eq!(
            rows,
            json!([{"agent": "agent-d4", "tool": "Bash", "path": ".claude/flows/f"}])
        );
        assert!(audit(dir.path(), Some(r), &[], &[], &["$X/a".into()], &[]).is_err());
    }

    /// The simple commands of `text`, ` / ` between them, each word as
    /// `text@start-end`, after `r:` when it is a file an input redirection
    /// reads and `o:` when another redirection names it.
    fn read(text: &str) -> String {
        let word = |word: &Word| {
            let mark = match word.redirect {
                None => "",
                Some(Redirect::Read) => "r:",
                Some(Redirect::Other) => "o:",
            };
            format!("{mark}{}@{}-{}", word.text, word.start, word.end)
        };
        simple_commands(text)
            .iter()
            .map(|simple| simple.words.iter().map(word).collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join(" / ")
    }

    #[test]
    fn a_command_is_read_into_words_with_their_spans_and_redirections() {
        for (command, words) in [
            ("", ""),
            ("a  b\tc\r", "a@0-1 b@3-4 c@5-6"),
            // Quotes, closed and open.
            ("a 'b c'd \"e f\"", "a@0-1 b cd@2-8 e f@9-14"),
            ("a '' \"\"", "a@0-1 @2-4 @5-7"),
            ("a 'b;c", "a@0-1 b;c@2-6"),
            ("a \"b;c", "a@0-1 b;c@2-6"),
            ("a 'b\nc'", "a@0-1 b\nc@2-7"),
            // A backslash, outside quotes and inside.
            (r"a\ b \;c", "a b@0-4 ;c@5-8"),
            (r#""a\b\"\\\$""#, r#"a\b"\$@0-11"#),
            (r"'a\' b", r"a\@0-4 b@5-6"),
            (r"a b\", "a@0-1 b@2-4"),
            (r"a \", "a@0-1"),
            // A continued line.
            ("a \\\n b", "a@0-1 b@5-6"),
            ("a\\\nb c", "ab@0-4 c@5-6"),
            ("\"a\\\nb\"", "ab@0-6"),
            ("a 2\\\n>b", "a@0-1 o:b@6-7"),
            // Each operator that ends a command.
            (
                "a;b&c&&d|e||f\ng",
                "a@0-1 / b@2-3 / c@4-5 / d@7-8 / e@9-10 / f@12-13 / g@14-15",
            ),
            ("a|&b ;; c", "a@0-1 / b@3-4 / c@8-9"),
            ("(a b)c", "a@1-2 b@3-4 / c@5-6"),
            // Each redirection, without a descriptor, with one, and glued to
            // a word that is none.
            ("a <b", "a@0-1 r:b@3-4"),
            ("a 3< b c", "a@0-1 r:b@5-6 c@7-8"),
            ("a <>b", "a@0-1 r:b@4-5"),
            ("a 3<>b", "a@0-1 r:b@5-6"),
            ("a <&3", "a@0-1 o:3@4-5"),
            ("a 4<&3 b", "a@0-1 o:3@5-6 b@7-8"),
            ("a >b", "a@0-1 o:b@3-4"),
            ("a 2>b", "a@0-1 o:b@4-5"),
            ("a '2'>b", "a@0-1 o:b@6-7"),
            ("a 2 >b", "a@0-1 2@2-3 o:b@5-6"),
            ("a2>b", "a2@0-2 o:b@3-4"),
            ("a >>b", "a@0-1 o:b@4-5"),
            ("a 2>>b", "a@0-1 o:b@5-6"),
            ("a >|b", "a@0-1 o:b@4-5"),
            ("a 2>|b", "a@0-1 o:b@5-6"),
            ("a >&b", "a@0-1 o:b@4-5"),
            ("a 1>&2 b", "a@0-1 o:2@5-6 b@7-8"),
            ("a 2>&1", "a@0-1 o:1@5-6"),
            ("a 2>&1 b", "a@0-1 o:1@5-6 b@7-8"),
            ("a 2>&1|b", "a@0-1 o:1@5-6 / b@7-8"),
            ("a 2>&12 b", "a@0-1 o:12@5-7 b@8-9"),
            ("a 2>&1>b", "a@0-1 o:b@7-8"),
            ("a &>b", "a@0-1 / o:b@4-5"),
            ("a &>>b c", "a@0-1 / o:b@5-6 c@7-8"),
            ("a >(b) <(c)", "a@0-1 / b@4-5 / c@9-10"),
            ("a >\nb", "a@0-1 / b@4-5"),
            // Here-documents and here-strings.
            ("a <<E\nb", "a@0-1 o:E@4-5 / b@6-7"),
            ("a <<-'E' b", "a@0-1 o:E@5-8 b@9-10"),
            ("a <<< b c", "a@0-1 o:b@6-7 c@8-9"),
            // A comment's words are read, and so are the lines after it.
            ("# a;b\nc d", "#@0-1 a@2-3 / b@4-5 / c@6-7 d@8-9"),
            ("a #b c\nd", "a@0-1 #b@2-4 c@5-6 / d@7-8"),
            ("a#b", "a#b@0-3"),
            // Its quotes and backslashes are plain, up to the line break.
            ("# don't\nc d", "#@0-1 don't@2-7 / c@8-9 d@10-11"),
            ("a # \"b c\\\nd", "a@0-1 #@2-3 \"b@4-6 c\\@7-9 / d@10-11"),
            ("(a)# b's\nc", "a@1-2 / #@3-4 b's@5-8 / c@9-10"),
            // A `#` that opens no comment leaves them their meaning.
            ("a 2>&1#; 'b c'", "a@0-1 o:1#@5-7 / b c@9-14"),
            ("a $(b)#; 'c d'", "a@0-1 $@2-3 / b@4-5 / #@6-7 / c d@9-14"),
            (
                "a \"$(b \"c # d\")\"; 'e f'",
                "a@0-1 $(b \"c # d\")@2-16 / e f@18-23",
            ),
            // A double-quoted string ends at its own quote, past those of what
            // it runs or expands.
            (
                "a \"$(b \"don't\")\" c",
                "a@0-1 $(b \"don't\")@2-16 c@17-18",
            ),
            (
                "a \"${b:-\"c d\"}\";e",
                "a@0-1 ${b:-\"c d\"}@2-15 / e@16-17",
            ),
            (
                "a \"`b \\\"c;d\\\"`\" e",
                "a@0-1 `b \\\"c;d\\\"`@2-15 e@16-17",
            ),
            ("a `b \"c` d", "a@0-1 `b@2-4 c`@5-8 d@9-10"),
            ("a `b # c`; 'd e'", "a@0-1 `b@2-4 #@5-6 c`@7-9 / d e@11-16"),
            ("a $'b\\'c # d'", "a@0-1 $b'c # d@2-13"),
            // What the shell would expand is kept as written.
            ("a *.rs ~/{b,c} $D", "a@0-1 *.rs@2-6 ~/{b,c}@7-14 $D@15-17"),
            ("a=$(b c) d", "a=$@0-3 / b@4-5 c@6-7 / d@9-10"),
            ("a \"$(b c)\" `d`", "a@0-1 $(b c)@2-10 `d`@11-14"),
        ] {
            assert_eq!(read(command), words, "{command:?}");
        }
    }

    #[test]
    fn a_heredoc_starts_at_an_unquoted_operator_and_ends_at_its_whole_delimiter() {
        for (command, read) in [
            (
                "cat <<'A B' > n\ncargo build\nA B\nls",
                "cat <<'A B' > n\nls",
            ),
            ("cat <<A\\ B\ncargo build\nA B", "cat <<A\\ B"),
            ("cat 0<<-E\ncargo build\n\tE\nls", "cat 0<<-E\nls"),
            (
                "x \"$(cat <<'E'\ncargo build \"it's\nE\n)\"\nls",
                "x \"$(cat <<'E'\n)\"\nls",
            ),
            ("cat <<E 'a\nb'\ncargo build\nE", "cat <<E 'a\nb'"),
        ] {
            assert_eq!(without_heredoc_bodies(command), read, "{command}");
        }
        for command in [
            "grep '<<EOF' n.md\ncargo build\nEOF",
            "grep \"a\n<<EOF\" n.md\ncargo build\nEOF",
            "grep x <<<EOF\ncargo build\nEOF",
            "# don't <<EOF\ncargo build\nEOF",
            "bash <<'A B'\ncargo build\nA B",
            "cat <<E | bash -s 'a\nb'\ncargo build\nE",
            "cat <<E 'a\nb' | bash\ncargo build\nE",
        ] {
            let read = without_heredoc_bodies(command);
            assert!(read.contains("\ncargo build"), "{command}");
        }
    }

    #[test]
    fn a_shift_in_arithmetic_starts_no_heredoc() {
        for line in ["n=$((1 << 4))", "((n = 1<<4))", "echo \"$((1 << 4))\""] {
            let command = format!("{line}\ncat > n.md <<EOF\ncp -r . /tmp/x\nEOF\nls");
            assert_eq!(
                without_heredoc_bodies(&command),
                format!("{line}\ncat > n.md <<EOF\nls"),
                "{line}"
            );
        }
        let command = "echo \"$(( $(cat <<E\n1'\nE\n) << 4 ))\"\nls";
        assert_eq!(
            without_heredoc_bodies(command),
            "echo \"$(( $(cat <<E\n) << 4 ))\"\nls"
        );
    }

    #[test]
    fn a_kept_body_that_ends_inside_a_quote_hides_no_later_command() {
        let root = tempfile::tempdir().unwrap();
        for (command, read) in [
            (
                "bash a.sh && cat > n.md <<EOF\ndon't\nEOF\ncp -r . /tmp/x",
                "bash a.sh && cat > n.md <<EOF\ncp -r . /tmp/x",
            ),
            (
                "bash a.sh && cat > n.md <<EOF\nsay \"$(\nEOF\ncp -r . /tmp/x",
                "bash a.sh && cat > n.md <<EOF\ncp -r . /tmp/x",
            ),
            (
                "bash <<'EOF'\ncat <<X\ndon't\nX\nEOF\ncp -r . /tmp/x",
                "bash <<'EOF'\ncat <<X\ncp -r . /tmp/x",
            ),
        ] {
            assert_eq!(without_heredoc_bodies(command), read, "{command}");
            assert!(tree_copy(read, root.path()).is_some(), "{command}");
        }
        for command in [
            "bash <<'EOF'\necho 'a\nb'\ncp -r . /tmp/x \\\nEOF",
            // A body that never ends is read as written.
            "cat > n.md <<EOF\ndon't",
            "bash <<A; cat <<B\ndon't\nA\nls",
        ] {
            assert_eq!(without_heredoc_bodies(command), command);
        }
    }

    #[test]
    fn a_long_quoted_argument_is_read_in_linear_time() {
        let script = "print(\"a\")  # b\n".repeat(20_000);
        let command = format!("python3 -c '{script}'");
        let started = std::time::Instant::now();
        assert_eq!(without_heredoc_bodies(&command), command);
        assert!(started.elapsed().as_secs() < 20);

        for command in [
            "cat <<E 'a\nb' 'c\nd' | bash\ncargo build\nE",
            "cat <<E \\\n 'a' \\\n | bash\ncargo build\nE",
        ] {
            assert_eq!(without_heredoc_bodies(command), command);
        }
    }

    #[test]
    fn a_cd_ends_with_the_bracket_it_stands_in() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        fs::create_dir_all(root.join("docs")).unwrap();
        for command in [
            "(cd docs && ls); cp -r . /tmp/x",
            "d=$(cd docs && pwd); cp -r . /tmp/x",
            "d=\"$(cd docs && pwd)\"; cp -r . /tmp/x",
            "diff <(cd docs && ls) a; cp -r . /tmp/x",
            "(cd docs; (cd ..; ls); ls); cp -r . /tmp/x",
            "cd docs; (cd ..; cp -r . /tmp/x)",
            "(ls); cd docs; cd ..; cp -r . /tmp/x",
        ] {
            assert!(tree_copy(command, root).is_some(), "{command}");
        }
        for command in [
            "(ls); cd docs; cp -r . /tmp/x",
            "(cd docs; cp -r . /tmp/x)",
            "(cd docs; (cd ..; ls); cp -r . /tmp/x)",
            "case a in a) cd docs;; esac; cp -r . /tmp/x",
        ] {
            assert_eq!(tree_copy(command, root), None, "{command}");
        }
    }

    #[test]
    fn a_command_is_found_past_its_leads_and_their_values() {
        for (command, runs) in [
            ("timeout -s KILL 60 cp a", Some("cp")),
            ("timeout --signal=KILL 60 cp a", Some("cp")),
            ("sudo -u ci cp a", Some("cp")),
            ("sudo -g cp -- rg a", Some("rg")),
            ("env -u CI A=b cp a", Some("cp")),
            ("nice -n 5 env -C docs cp a", Some("cp")),
            ("exec -a cp bash a", Some("bash")),
            ("xargs -I {} cp {} a", Some("cp")),
            ("if ! time cp a", Some("cp")),
            ("A=/usr/bin/env cp a", Some("cp")),
            ("echo then cp a", Some("echo")),
            // The option belongs to no wrapper that gives it a value.
            ("nohup -u cp a", Some("cp")),
            ("env -u CI", None),
            ("", None),
        ] {
            let words: Vec<&str> = command.split_whitespace().collect();
            let at = command_at(words.iter().copied());
            assert_eq!(at.map(|at| words[at]), runs, "{command}");
        }
    }

    #[test]
    fn a_command_below_a_comment_with_an_apostrophe_is_judged() {
        let root = tempfile::tempdir().unwrap();
        for command in [
            "# don't\ncp -r . /tmp/x",
            "ls # it's\ncp -r . /tmp/x",
            "# a \\\ncp -r . /tmp/x",
            // No comment, so the quotes around `cp` still come off.
            "ls \"$(echo \"a # b\")\"; \"cp\" -r . /tmp/x",
            "ls `ls # a`; \"cp\" -r . /tmp/x",
            "ls 2>&1#; \"cp\" -r . /tmp/x",
        ] {
            assert!(tree_copy(command, root.path()).is_some(), "{command}");
        }
    }

    #[test]
    fn a_file_an_input_redirection_reads_is_a_named_path() {
        let barred = [Regex::new("plant|^2$|null").unwrap()];
        for (command, path) in [
            ("jq . < plant.toml", "plant.toml"),
            ("jq . <plant.toml", "plant.toml"),
            ("x=$(< plant.toml)", "plant.toml"),
            ("cat plant.md>/dev/null", "plant.md"),
            ("wc -l plant.md<in.txt", "plant.md"),
            ("bash -c 'cat plant.md | wc -l'", "plant.md"),
            ("echo \"$(cat plant.md)\"", "plant.md"),
            ("echo \"$(cat <<<x)/plant.md\"", "$(cat <<<x)/plant.md"),
        ] {
            assert_eq!(named_paths(command, &barred), [path], "{command}");
        }
        for command in [
            "cat x 2>/dev/null",
            "cat x > plant.md",
            "cat x >> plant.md",
            "cat <<plant",
            "cat <<<plant",
            "cmd 2>&1",
        ] {
            assert!(named_paths(command, &barred).is_empty(), "{command}");
        }

        let root = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        transcript(
            dir.path(),
            "agent-c3",
            &[
                ("Bash", json!({"command": "jq . < plant.toml"})),
                ("Bash", json!({"command": "x=$(< plant.toml)"})),
                ("Bash", json!({"command": "cat plant.md>/dev/null"})),
                ("Bash", json!({"command": "cat x 2>/dev/null"})),
            ],
        );
        let rows = audit(
            dir.path(),
            Some(root.path()),
            &[],
            &["plant".into()],
            &[],
            &[],
        )
        .unwrap();
        assert_eq!(
            rows,
            json!([
                {"agent": "agent-c3", "tool": "Bash", "path": "plant.toml"},
                {"agent": "agent-c3", "tool": "Bash", "path": "plant.toml"},
                {"agent": "agent-c3", "tool": "Bash", "path": "plant.md"},
            ])
        );
    }

    #[test]
    fn a_quoted_windows_path_meets_the_read_bar() {
        let barred = [Regex::new(r"\.claude[/\\]flows[/\\]").unwrap()];
        let path = r".claude\flows\x\plan.toml";
        for command in [format!("cat \"{path}\""), format!("cat '{path}'")] {
            let input = json!({"command": command});
            let read = barred_reads("Bash", &input, Path::new("."), &barred, &[]);
            assert_eq!(read, [path], "{command}");
        }
    }

    #[test]
    fn an_exe_suffix_does_not_hide_a_tree_copy() {
        let root = tempfile::tempdir().unwrap();
        for command in [
            "cp -r . /tmp/x",
            "cp.exe -r . /tmp/x",
            "sudo cp.exe -r . /tmp/x",
            "rsync.exe -a . /tmp/x",
            "/usr/bin/rsync.exe --exclude target . /tmp/x",
        ] {
            assert!(tree_copy(command, root.path()).is_some(), "{command}");
        }
        assert_eq!(tree_copy("cp.exe a.txt /tmp/x", root.path()), None);
    }

    #[test]
    fn a_copy_after_an_escaped_quote_is_seen() {
        let root = tempfile::tempdir().unwrap();
        for command in [
            r"echo $'it\'s' && cp -r . /tmp/x",
            r"echo $'a\\' && cp -r . /tmp/x",
            r"echo $$'a\' && cp -r . /tmp/x",
            r#"echo "$(echo $'it\'s'; cp -r . /tmp/x)""#,
        ] {
            assert!(tree_copy(command, root.path()).is_some(), "{command}");
        }
        for command in [
            r"echo $'it\'s && cp -r . /tmp/x'",
            r#"echo "$$(cp -r . /tmp/x)""#,
        ] {
            assert_eq!(tree_copy(command, root.path()), None, "{command}");
        }
    }

    #[test]
    fn a_tree_copy_is_reported() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        for krate in ["tomlctl", "tests/fixtures/crate"] {
            fs::create_dir_all(root.join(krate).join("src")).unwrap();
            fs::write(root.join(krate).join("Cargo.toml"), "").unwrap();
        }
        fs::create_dir_all(root.join("docs")).unwrap();
        let outside = root.parent().unwrap().join("elsewhere");
        let outside = outside.to_string_lossy().replace('\\', "/");
        for command in [
            "cp -r tomlctl /tmp/copy".to_owned(),
            "cp -a . /tmp/copy".to_owned(),
            "cp -R ./ ../copy".to_owned(),
            "cp --recursive tomlctl/src/ /tmp/s".to_owned(),
            "sudo cp -rf tomlctl/* /tmp/copy 2>/dev/null".to_owned(),
            "cp -r -t /tmp/copy docs tomlctl".to_owned(),
            "rsync -a --exclude target ./ /tmp/copy".to_owned(),
            "cd tomlctl && cp -r . /tmp/copy".to_owned(),
            "cargo clippy --target-dir /tmp/t".to_owned(),
            "cargo clippy --target-dir=../t".to_owned(),
            "CARGO_TARGET_DIR=/tmp/t cargo clippy".to_owned(),
            "export CARGO_TARGET_DIR=\"$TMPDIR/t\"".to_owned(),
            format!("cargo clippy --target-dir {outside}"),
            // A shell's `-c` script, however the shell is started.
            "bash -c 'cp -r . /tmp/x'".to_owned(),
            "bash -lc \"cp -r . /tmp/x\"".to_owned(),
            "sudo sh -euo pipefail -c 'set -x; cp -r . /tmp/x'".to_owned(),
            "timeout 60 /bin/bash -O extglob -c -- 'cp -r . /tmp/x' _ a".to_owned(),
            "bash -c 'cd tomlctl && cp -r . /tmp/x'".to_owned(),
            "cd tomlctl && bash -c 'cp -r . /tmp/x'".to_owned(),
            "bash -c 'CARGO_TARGET_DIR=/tmp/t cargo clippy'".to_owned(),
            "bash -c \"sh -c 'cp -r . /tmp/x'\"".to_owned(),
            "bash -c 'cat <<E\nx\nE\ncp -r . /tmp/x'".to_owned(),
            // A substitution in double quotes, or in backquotes.
            "echo \"$(cp -r . /tmp/x)\"".to_owned(),
            "x=\"a$(true && cp -r . /tmp/x)b\"".to_owned(),
            "echo \"${y:-$(cp -r . /tmp/x)}\"".to_owned(),
            "echo \"$(echo \"$(cp -r . /tmp/x)\")\"".to_owned(),
            "echo `cp -r . /tmp/x`".to_owned(),
            "echo \"`true; cp -r . /tmp/x`\"".to_owned(),
            "bash -c \"echo $(cp -r . /tmp/x)\"".to_owned(),
        ] {
            assert!(tree_copy(&command, root).is_some(), "{command}");
        }
        for command in [
            "cp -r tests/fixtures/crate /tmp/copy",
            "cp -r tests/fixtures/crate/src /tmp/copy",
            "cp tomlctl/Cargo.toml /tmp/x",
            "cp -r docs /tmp/docs",
            "cp -r /tmp/a tomlctl",
            "cargo clippy --target-dir target/alt",
            "CARGO_TARGET_DIR=$PWD/target cargo clippy",
            "cd tomlctl && cargo clippy --target-dir ../target",
            "echo cp -r . /tmp/copy",
            "rg -n 'cp -r' src",
            "rsync -a \\\n  /data/a /data/b",
            "cp -r /tmp/a /tmp/b 2>/dev/null",
            "bash -c 'cp -r docs /tmp/docs'",
            "bash -c 'cat <<E\ncp -r . /tmp/x\nE'",
            "bash -c 'true' 'cp -r . /tmp/x'",
            "bash script.sh -c 'cp -r . /tmp/x'",
            "echo bash -c 'cp -r . /tmp/x'",
            "git commit -m 'stop `cp -r . /tmp/x`'",
            "git commit -m \"stop \\`cp -r . /tmp/x\\`\"",
            "echo '$(cp -r . /tmp/x)' \"\\$(cp -r . /tmp/x)\"",
            // A script's own `cd` ends with it.
            "bash -c 'cd tomlctl'; cp -r docs /tmp/docs",
        ] {
            assert_eq!(tree_copy(command, root), None, "{command}");
        }
        // The row shows the whole simple command that holds the script.
        let held = "ls && bash -c 'cp -r . /tmp/x' && pwd";
        assert_eq!(tree_copy(held, root).as_deref(), Some(held));

        let dir = tempfile::tempdir().unwrap();
        transcript(
            dir.path(),
            "agent-b2",
            &[
                ("Bash", json!({"command": "cp -r tomlctl /tmp/copy && ls"})),
                (
                    "Bash",
                    json!({"command": "cp -r tests/fixtures/crate /tmp/f"}),
                ),
            ],
        );
        assert_eq!(
            audit(dir.path(), Some(root), &[], &[], &[], &[]).unwrap(),
            json!([{"agent": "agent-b2", "command": "cp -r tomlctl /tmp/copy && ls"}])
        );
        assert_eq!(
            audit(dir.path(), None, &["^ls$".into()], &[], &[], &[]).unwrap(),
            json!([])
        );
    }

    #[test]
    fn window_counts_characters() {
        let long = format!(
            "{} cargo test {}",
            "é".repeat(COMMAND_CAP),
            "é".repeat(COMMAND_CAP)
        );
        let row = shown(&long, &[]).unwrap();
        let inner = row
            .strip_prefix("...")
            .unwrap()
            .strip_suffix("...")
            .unwrap();
        assert_eq!(inner.chars().count(), COMMAND_CAP);
        assert!(inner.contains("cargo test"), "{row}");
    }

    #[test]
    fn short_command_is_whole() {
        let command = "cd a  &&  cargo test";
        assert_eq!(shown(command, &[]).unwrap(), command);
        assert_eq!(shown(command, &["cd a && cargo"]).unwrap(), command);
        assert_eq!(shown("rg foo", &[]), None);
    }

    #[test]
    fn long_command_keeps_a_match_at_its_tail() {
        let command = format!(
            "{} && cargo nextest run -E 'test(x)'",
            "x".repeat(COMMAND_CAP * 2)
        );
        let row = shown(&command, &[]).unwrap();
        assert!(row.starts_with("..."), "{row}");
        assert!(!row.ends_with("..."), "{row}");
        assert!(row.ends_with("cargo nextest run -E 'test(x)'"), "{row}");
        assert_eq!(row.chars().count(), COMMAND_CAP + 3);
    }

    #[test]
    fn long_command_keeps_a_match_at_its_head() {
        let command = format!("cargo build && {}", "x".repeat(COMMAND_CAP * 2));
        let row = shown(&command, &[]).unwrap();
        assert!(row.starts_with("cargo build"), "{row}");
        assert!(row.ends_with("..."), "{row}");
    }

    #[test]
    fn long_command_windows_a_gate_match() {
        let command = format!("{}  &&  bash  scripts/gate.sh", "x".repeat(COMMAND_CAP * 2));
        let row = shown(&command, &["bash scripts/gate.sh"]).unwrap();
        assert!(row.starts_with("..."), "{row}");
        assert!(row.ends_with("&& bash scripts/gate.sh"), "{row}");
    }

    #[test]
    fn audit_ref_is_the_agent_and_8_hex_of_the_collapsed_command() {
        let id = short_ref("agent-a1", "cargo  build\n-p a");
        assert_eq!(id, short_ref("agent-a1", "cargo build -p a"));
        let (agent, hex) = id.split_once(':').expect("a colon");
        assert_eq!(agent, "agent-a1");
        assert_eq!(hex.len(), 8);
        assert!(
            hex.chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        );
        assert_ne!(id, short_ref("agent-b2", "cargo build -p a"));
        assert_ne!(id, short_ref("agent-a1", "cargo build -p b"));
    }
}
