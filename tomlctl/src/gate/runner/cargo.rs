//! cargo's test runners: `cargo nextest run` (runner `nextest`) and
//! `cargo test` (runner `libtest`). Both print every passed and failed test
//! in their console log, so neither needs a report.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::{
    Adapter, Command, Field, Matcher, Naming, PathScope, Pattern, Recognised, Scope, Selection,
    TestId, field, join_rel, nearest_up, normal_dir, rerun_text, selection_names, selection_words,
};
use crate::gates_config::Tier;

pub(super) struct Cargo;

const NEXTEST: &str = "nextest";
const LIBTEST: &str = "libtest";
const NO_FAIL_FAST: &str = "--no-fail-fast";

/// Flags that take a value and change only how a run reports or paces itself.
const RUN_CONTROL_VALUED: &[&str] = &[
    "--no-tests",
    "--retries",
    "--status-level",
    "--final-status-level",
    "--success-output",
    "--failure-output",
    "--color",
    "--test-threads",
    "-j",
    "--jobs",
    "--show-progress",
    "--message-format",
    "--max-progress-running",
];

/// Flags that take no value and change only how a run reports or builds.
const RUN_CONTROL_BARE: &[&str] = &[
    "--no-capture",
    "--nocapture",
    "-v",
    "--verbose",
    "-q",
    "--quiet",
    "--hide-progress-bar",
    "--cargo-quiet",
    "--cargo-verbose",
    "--locked",
    "--frozen",
    "--offline",
    "--no-run",
];

/// Target and test-set flags that take a value: a selection with no
/// translation into a pattern.
const TARGET_VALUED: &[&str] = &[
    "--bin",
    "--test",
    "--example",
    "--bench",
    "--run-ignored",
    "--partition",
];

const TARGET_BARE: &[&str] = &[
    "--lib",
    "--bins",
    "--tests",
    "--examples",
    "--benches",
    "--all-targets",
    "--doc",
    "--ignored",
    "--include-ignored",
];

/// Flags that take a value and change what is built or which tests exist.
const SCOPE_VALUED: &[&str] = &[
    "--profile",
    "-P",
    "--features",
    "-F",
    "--target",
    "--cargo-profile",
    "--exclude",
    "--target-dir",
    "--config",
];

/// libtest arguments after `--` that change only how the run reports.
const LIBTEST_RUN_CONTROL: &[&str] = &[
    "--nocapture",
    "--no-capture",
    "--show-output",
    "-q",
    "--quiet",
];

const LIBTEST_RUN_CONTROL_VALUED: &[&str] = &["--color", "--test-threads"];

/// How a cargo selection names tests: a target or test-set flag's value and
/// a libtest `--skip` value name none, and a nextest filterset names one only
/// through `test(`.
const NAMING: Naming = Naming {
    not_naming: &[
        "--bin",
        "--test",
        "--example",
        "--bench",
        "--run-ignored",
        "--partition",
        "--skip",
    ],
    filtersets: &["-E", "--filterset", "--filter-expr"],
    excluding: None,
};

/// The words that start a cargo command, less any `+toolchain`.
fn cargo_words(words: &[String]) -> Option<&[String]> {
    let (first, rest) = words.split_first()?;
    let name = first.rsplit(['/', '\\']).next().unwrap_or(first);
    if name != "cargo" && name != "cargo.exe" {
        return None;
    }
    Some(match rest.first() {
        Some(toolchain) if toolchain.starts_with('+') => &rest[1..],
        _ => rest,
    })
}

/// A flag word split into its name and an inline `=` value, or a short flag
/// with its value attached, such as `-pfoo`.
fn split_flag<'a>(word: &'a str, valued: &[&str]) -> (&'a str, Option<&'a str>) {
    if let Some((name, value)) = word.split_once('=')
        && name.starts_with('-')
    {
        return (name, Some(value));
    }
    for short in ["-p", "-E", "-F", "-j", "-P"] {
        if valued.contains(&short)
            && let Some(value) = word.strip_prefix(short)
            && !value.is_empty()
            && !word.starts_with("--")
        {
            return (short, Some(value));
        }
    }
    (word, None)
}

#[derive(Default)]
struct Parsed {
    scope: Scope,
    selection: Vec<String>,
    no_fail_fast: bool,
    explicit_stop: bool,
    /// `--no-run`: the command only builds, so no test runs to stop early,
    /// and nextest refuses `--no-fail-fast` beside it.
    no_run: bool,
    /// The words a rerun keeps: everything but the selection and what
    /// follows `--`.
    kept: Vec<String>,
}

fn parse_args(head: &[String], args: &[String], nextest: bool) -> Parsed {
    let mut parsed = Parsed {
        kept: head.to_vec(),
        ..Parsed::default()
    };
    let filter_flags: &[&str] = if nextest {
        &["-E", "--filterset", "--filter-expr"]
    } else {
        &[]
    };
    let stop_flags: &[&str] = if nextest {
        &["--fail-fast", "--max-fail"]
    } else {
        &[]
    };
    let valued: Vec<&str> = [
        &["--manifest-path", "-p", "--package"][..],
        filter_flags,
        RUN_CONTROL_VALUED,
        TARGET_VALUED,
        SCOPE_VALUED,
        &["--max-fail"],
    ]
    .concat();
    let mut index = 0;
    while index < args.len() {
        let word = args[index].as_str();
        if word == "--" {
            let after = &args[index + 1..];
            if !after.is_empty() {
                let mut selection = vec!["--".to_string()];
                let mut iter = after.iter();
                while let Some(arg) = iter.next() {
                    let name = arg.split_once('=').map_or(arg.as_str(), |(n, _)| n);
                    if LIBTEST_RUN_CONTROL.contains(&name) {
                        continue;
                    }
                    if LIBTEST_RUN_CONTROL_VALUED.contains(&name) {
                        if !arg.contains('=') {
                            iter.next();
                        }
                        continue;
                    }
                    selection.push(arg.clone());
                }
                if selection.len() > 1 {
                    parsed.selection.extend(selection);
                }
            }
            break;
        }
        let (name, inline) = split_flag(word, &valued);
        let takes_value = valued.contains(&name);
        let value = if takes_value && inline.is_none() {
            index += 1;
            args.get(index).map(String::as_str)
        } else {
            inline
        };
        let words_here: Vec<String> = if takes_value && inline.is_none() {
            args[index.saturating_sub(1)..=index.min(args.len() - 1)].to_vec()
        } else {
            vec![word.to_string()]
        };
        index += 1;
        if name == "--manifest-path" {
            parsed.scope.manifest_path = value.map(normal_dir);
            parsed.kept.extend(words_here);
        } else if name == "-p" || name == "--package" {
            if let Some(value) = value {
                parsed.scope.packages.push(value.to_string());
            }
            parsed.kept.extend(words_here);
        } else if filter_flags.contains(&name) || TARGET_VALUED.contains(&name) {
            parsed.selection.extend(words_here);
        } else if TARGET_BARE.contains(&name) {
            parsed.selection.push(word.to_string());
        } else if name == NO_FAIL_FAST {
            parsed.no_fail_fast = true;
            parsed.kept.push(word.to_string());
        } else if stop_flags.contains(&name) {
            parsed.explicit_stop = true;
            parsed.kept.extend(words_here);
        } else if RUN_CONTROL_VALUED.contains(&name) || RUN_CONTROL_BARE.contains(&name) {
            parsed.no_run |= name == "--no-run";
            parsed.kept.extend(words_here);
        } else if word.starts_with('-') {
            parsed.scope.other.extend(words_here.iter().cloned());
            parsed.kept.extend(words_here);
        } else {
            parsed.selection.push(word.to_string());
        }
    }
    parsed.scope.packages.sort();
    parsed.scope.packages.dedup();
    parsed
}

impl Adapter for Cargo {
    fn runners(&self) -> &'static [&'static str] {
        &[NEXTEST, LIBTEST]
    }

    fn recognise(&self, command: &Command) -> Option<Recognised> {
        let words = cargo_words(&command.words)?;
        let cut = command.words.len() - words.len();
        let (runner, head_len) = match words {
            [sub, run, ..] if sub == "nextest" && run == "run" => (NEXTEST, 2),
            [sub, ..] if sub == "test" => (LIBTEST, 1),
            _ => return None,
        };
        let head = &command.words[..cut + head_len];
        let parsed = parse_args(head, &words[head_len..], runner == NEXTEST);
        let mut recognised = Recognised::new(Some(runner), Tier::Suite, command);
        recognised.scope = Scope {
            cd: recognised.scope.cd.take(),
            ..parsed.scope
        };
        recognised.selection = (!parsed.selection.is_empty()).then_some(Selection {
            words: parsed.selection,
        });
        recognised.stops_early = !parsed.no_run && (parsed.explicit_stop || !parsed.no_fail_fast);
        recognised.run_all =
            (!parsed.explicit_stop && !parsed.no_run).then(|| NO_FAIL_FAST.to_string());
        recognised.parallel_safe = false;
        recognised.command.words = parsed.kept;
        Some(recognised)
    }

    /// A libtest run must also hold `--lib`, so a filter never builds every
    /// test target, unless a wrapper picks its targets.
    fn names_tests(&self, recognised: &Recognised, wrapped: bool) -> bool {
        let words = selection_words(recognised);
        let targets_one = wrapped
            || recognised.runner.as_deref() != Some(LIBTEST)
            || words.iter().any(|word| word == "--lib");
        targets_one && selection_names(words, &NAMING)
    }

    fn is_pass_line(&self, line: &[u8]) -> bool {
        line.starts_with(b"PASS [") || (line.starts_with(b"test ") && line.ends_with(b" ... ok"))
    }

    fn summary(&self, lines: &[&str]) -> Vec<String> {
        static NEXTEST_SUMMARY: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ *Summary \[").expect("valid regex"));
        let mut pieces: Vec<String> = lines
            .iter()
            .rev()
            .find(|line| NEXTEST_SUMMARY.is_match(line))
            .map(|line| (*line).to_string())
            .into_iter()
            .collect();
        let mut binaries = 0usize;
        let mut passed = 0.0f64;
        let mut failed = 0.0f64;
        for line in lines.iter().filter(|line| line.starts_with("test result:")) {
            binaries += 1;
            let fields: Vec<&str> = line.split_whitespace().collect();
            for pair in fields.windows(2) {
                if pair[1].starts_with("passed") {
                    passed += awk_number(pair[0]);
                }
                if pair[1].starts_with("failed") {
                    failed += awk_number(pair[0]);
                }
            }
        }
        if binaries > 0 {
            pieces.push(format!(
                "libtest x{binaries}: {} passed; {} failed",
                awk_format(passed),
                awk_format(failed)
            ));
        }
        pieces
    }

    fn failed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        static LIBTEST_FAIL: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^test .+ \.\.\. FAILED$").expect("valid regex"));
        let mut ids: Vec<TestId> = nextest_final(lines)
            .into_iter()
            .filter(|(_, passed)| !passed)
            .map(|(id, _)| id)
            .collect();
        ids.extend(
            lines
                .iter()
                .filter(|line| LIBTEST_FAIL.is_match(line))
                .filter_map(|line| field(line, 1))
                .map(TestId::named),
        );
        ids
    }

    fn passed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        static LIBTEST_PASS: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^test .+ \.\.\. ok$").expect("valid regex"));
        let mut ids: Vec<TestId> = nextest_final(lines)
            .into_iter()
            .filter(|(_, passed)| *passed)
            .map(|(id, _)| id)
            .collect();
        ids.extend(
            lines
                .iter()
                .filter(|line| LIBTEST_PASS.is_match(line))
                .filter_map(|line| field(line, 1))
                .map(TestId::named),
        );
        ids
    }

    /// nextest's final `FLAKY n/m` line, and the `TRY n PASS` line it prints
    /// when a retry passes.
    fn is_flaky_marker(&self, line: &str) -> bool {
        static FLAKY: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ *(FLAKY |TRY [0-9]+ PASS +\[)").expect("valid regex"));
        FLAKY.is_match(line)
    }

    fn shares_build_lock(&self, _runner: &str) -> bool {
        true
    }

    fn narrows(
        &self,
        check: &Recognised,
        gate: &Recognised,
        _extra: Option<&[String]>,
    ) -> Option<Pattern> {
        if check.runner.as_deref() != Some(NEXTEST) || gate.selection.is_some() {
            return None;
        }
        let (mine, theirs) = (&check.scope, &gate.scope);
        if mine.cd != theirs.cd
            || mine.manifest_path != theirs.manifest_path
            || mine.cwd != theirs.cwd
            || mine.paths != theirs.paths
            || mine.other != theirs.other
        {
            return None;
        }
        let mut pattern = check
            .selection
            .as_ref()
            .map(|selection| selection_pattern(&selection.words))
            .unwrap_or(Some(None))?;
        if mine.packages != theirs.packages && !mine.packages.is_empty() {
            if !theirs.packages.is_empty()
                && !mine.packages.iter().all(|p| theirs.packages.contains(p))
            {
                return None;
            }
            let packages = union(
                mine.packages
                    .iter()
                    .map(|package| {
                        if package.contains(['@', '*', '?', '[', ':']) {
                            None
                        } else {
                            Some(Pattern::Leaf(
                                Field::Package,
                                Matcher::Equal(package.clone()),
                            ))
                        }
                    })
                    .collect::<Option<Vec<_>>>()?,
            )?;
            pattern = Some(match pattern {
                Some(pattern) => packages.and(pattern),
                None => packages,
            });
        } else if mine.packages != theirs.packages {
            return None;
        }
        pattern
    }

    fn default_rerun(&self, recognised: &Recognised) -> Option<String> {
        let args = self.rerun_args(recognised.runner.as_deref()?)?;
        Some(rerun_text(
            &recognised.command,
            &recognised.command.words,
            &format!(" {args}"),
        ))
    }

    fn rerun_args(&self, runner: &str) -> Option<String> {
        self.runners()
            .contains(&runner)
            .then(|| "-- --exact {ids}".to_string())
    }

    /// A command naming a `--manifest-path` resolves against the workspace
    /// root of that manifest's package, as cargo prints its paths; any other
    /// cargo command against its base.
    fn path_scope(&self, recognised: &Recognised, base: &str, root: &Path) -> Option<PathScope> {
        let owned = recognised
            .runner
            .as_deref()
            .is_some_and(|runner| self.runners().contains(&runner))
            || cargo_words(&recognised.command.words).is_some();
        let manifest = recognised.scope.manifest_path.as_deref();
        if !owned && manifest.is_none() {
            return None;
        }
        let member = match manifest {
            Some(manifest) => match manifest.rsplit_once('/') {
                Some((dir, _)) => join_rel(base, dir),
                None => Some(base.to_string()),
            },
            None => None,
        };
        let Some(member) = member else {
            let workspace_root = workspace_root(root, base).unwrap_or_else(|| base.to_string());
            return Some(PathScope {
                dir: base.to_string(),
                workspace_root,
            });
        };
        let dir = workspace_root(root, &member).unwrap_or(member);
        Some(PathScope {
            dir: dir.clone(),
            workspace_root: dir,
        })
    }
}

/// The nearest directory from the repo-relative `member` up to the
/// repository root whose `Cargo.toml` declares a `[workspace]` that owns the
/// member: the member is the root itself, or is listed in `members` and not
/// under an `exclude` entry.
fn workspace_root(root: &Path, member: &str) -> Option<String> {
    nearest_up(member, |dir| {
        let Ok(text) = fs::read_to_string(root.join(dir).join("Cargo.toml")) else {
            return false;
        };
        let Ok(manifest) = text.parse::<toml::Table>() else {
            return false;
        };
        let Some(workspace) = manifest.get("workspace").and_then(|v| v.as_table()) else {
            return false;
        };
        if dir == member {
            return true;
        }
        let rel = if dir.is_empty() {
            member
        } else {
            member
                .strip_prefix(dir)
                .map_or(member, |r| r.trim_start_matches('/'))
        };
        let entries = |key: &str| -> Vec<String> {
            workspace
                .get(key)
                .and_then(|v| v.as_array())
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.as_str())
                        .map(|item| {
                            item.trim_start_matches("./")
                                .trim_end_matches('/')
                                .to_string()
                        })
                        .collect()
                })
                .unwrap_or_default()
        };
        let excluded = entries("exclude")
            .iter()
            .any(|entry| rel == entry || rel.starts_with(&format!("{entry}/")));
        let listed = entries("members").iter().any(|entry| {
            globset::GlobBuilder::new(entry)
                .literal_separator(true)
                .build()
                .is_ok_and(|glob| glob.compile_matcher().is_match(rel))
        });
        listed && !excluded
    })
}

/// Each test a nextest log names on a status line, with whether the last of
/// its status lines passed. A test retried prints one line per try and, in
/// the final section, its outcome again, so only its last line counts: a
/// `TRY 1 FAIL` then `TRY 2 PASS` and `FLAKY 2/2` is a pass, and a
/// `FLKY-FL 2/2` after a passing try is a fail. The statuses are those of
/// nextest's status-line snapshot of every variant.
fn nextest_final(lines: &[&str]) -> BTreeMap<TestId, bool> {
    static STATUS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"^ *(?:TRY [0-9]+ )?(?:(PASS|LEAK|TIMEOUT-PASS|SLOW|SLOW \+ LEAK|SLOW\+TMPASS|FLAKY)|(FAIL|FAIL \+ LEAK|XFAIL|LEAK-FAIL|TIMEOUT|ABORT|SIG[A-Z0-9]+|FLKY-FL|FL\+LK|LKFAIL|TMT))(?: [0-9]+/[0-9]+)? +\[",
        )
        .expect("valid regex")
    });
    let mut last = BTreeMap::new();
    for line in lines {
        let Some(captures) = STATUS.captures(line) else {
            continue;
        };
        let rest = &line[captures.get(0).map_or(0, |whole| whole.end())..];
        if rest.trim_start().starts_with('>') {
            continue;
        }
        if let Some(id) = nextest_id(line) {
            last.insert(id, captures.get(1).is_some());
        }
    }
    last
}

/// The test name and binary id of a nextest status line: its last field, and
/// the one before when that is not the timing or the `(n/m)` counter.
fn nextest_id(line: &str) -> Option<TestId> {
    let fields: Vec<&str> = line.split_whitespace().collect();
    let name = (*fields.last()?).to_string();
    let binary = fields
        .len()
        .checked_sub(2)
        .map(|index| fields[index])
        .filter(|before| !before.ends_with(']') && !before.ends_with(')'))
        .map(str::to_string);
    Some(TestId { name, binary })
}

/// A field read as awk reads a number: its leading numeric prefix, else 0.
fn awk_number(text: &str) -> f64 {
    let end = text
        .char_indices()
        .take_while(|(index, c)| {
            c.is_ascii_digit() || *c == '.' || (*index == 0 && matches!(c, '+' | '-'))
        })
        .last()
        .map_or(0, |(index, c)| index + c.len_utf8());
    text[..end].parse().unwrap_or(0.0)
}

/// A sum printed as awk prints it: a whole number without a fraction.
fn awk_format(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{value:.0}")
    } else {
        value.to_string()
    }
}

/// The union of `patterns`, none when there are none.
fn union(patterns: Vec<Pattern>) -> Option<Pattern> {
    patterns.into_iter().reduce(Pattern::or)
}

/// The pattern a nextest selection means: the union of its filtersets
/// intersected with the union of its names after `--`, each name matched as
/// a substring or, under `--exact`, whole. `Some(None)` is no selection; none
/// is a form with no translation.
fn selection_pattern(words: &[String]) -> Option<Option<Pattern>> {
    let mut filtersets: Vec<Pattern> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut exact = false;
    let mut iter = words.iter();
    while let Some(word) = iter.next() {
        let (name, inline) = split_flag(word, &["-E"]);
        match name {
            "-E" | "--filterset" | "--filter-expr" => {
                let text = match inline {
                    Some(text) => text,
                    None => iter.next()?.as_str(),
                };
                filtersets.push(parse_filterset(text)?);
            }
            "--" => {
                for arg in iter.by_ref() {
                    if arg == "--exact" {
                        exact = true;
                    } else if arg.starts_with('-') || !renderable(arg) {
                        return None;
                    } else {
                        names.push(arg.clone());
                    }
                }
            }
            _ => return None,
        }
    }
    let names = union(
        names
            .into_iter()
            .map(|name| {
                let matcher = if exact {
                    Matcher::Equal(name)
                } else {
                    Matcher::Contains(name)
                };
                Pattern::Leaf(Field::Name, matcher)
            })
            .collect(),
    );
    let filtersets = union(filtersets);
    Some(match (filtersets, names) {
        (Some(sets), Some(names)) => Some(sets.and(names)),
        (sets, names) => sets.or(names),
    })
}

/// Whether a matcher's text can be written inside a filterset predicate and
/// read back unchanged.
fn renderable(text: &str) -> bool {
    !text.is_empty()
        && text.trim() == text
        && !text.contains(['(', ')', ',', '\\'])
        && !text.starts_with(['=', '~', '/', '#'])
}

/// A nextest filterset of `test()`, `binary()` and `package()` predicates
/// joined by `&` and `|`, with parentheses; `&` binds tighter than `|`. Every
/// other predicate or operator, and a matcher holding an escape, gives none.
pub(super) fn parse_filterset(text: &str) -> Option<Pattern> {
    let mut parser = Parser { text, at: 0 };
    let pattern = parser.or()?;
    parser.skip_space();
    (parser.at == text.len()).then_some(pattern)
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn skip_space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start().len();
    }

    fn eat(&mut self, token: char) -> bool {
        self.skip_space();
        if self.rest().starts_with(token) {
            self.at += token.len_utf8();
            true
        } else {
            false
        }
    }

    fn or(&mut self) -> Option<Pattern> {
        let mut pattern = self.and()?;
        while self.eat('|') {
            pattern = pattern.or(self.and()?);
        }
        Some(pattern)
    }

    fn and(&mut self) -> Option<Pattern> {
        let mut pattern = self.atom()?;
        while self.eat('&') {
            pattern = pattern.and(self.atom()?);
        }
        Some(pattern)
    }

    fn atom(&mut self) -> Option<Pattern> {
        if self.eat('(') {
            let pattern = self.or()?;
            return self.eat(')').then_some(pattern);
        }
        self.skip_space();
        let rest = self.rest();
        let name_len = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let field = match &rest[..name_len] {
            "test" => Field::Name,
            "binary" => Field::Binary,
            "package" => Field::Package,
            _ => return None,
        };
        self.at += name_len;
        if !self.rest().starts_with('(') {
            return None;
        }
        self.at += 1;
        let matcher = self.matcher(field)?;
        Some(Pattern::Leaf(field, matcher))
    }

    /// A name matcher up to its closing `)`. `test()` defaults to contains
    /// and takes `=`, `~` and `/regex/`; `binary()` and `package()` default to
    /// glob and take every matcher.
    fn matcher(&mut self, field: Field) -> Option<Matcher> {
        let rest = self.rest();
        if let Some(body) = rest.strip_prefix('/') {
            let end = body.find("/)")?;
            let source = &body[..end];
            self.at += 1 + end + 2;
            return Matcher::regex(&source.replace(r"\/", "/"));
        }
        let end = rest.find(')')?;
        let raw = &rest[..end];
        self.at += end + 1;
        let (kind, text) = match raw.chars().next()? {
            prefix @ ('=' | '~' | '#') => (Some(prefix), &raw[1..]),
            _ => (None, raw),
        };
        if !renderable(text) {
            return None;
        }
        match (kind, field) {
            (Some('='), _) => Some(Matcher::Equal(text.to_string())),
            (Some('~'), _) => Some(Matcher::Contains(text.to_string())),
            (None, Field::Name) => Some(Matcher::Contains(text.to_string())),
            (Some('#'), Field::Name) => None,
            (_, Field::Binary | Field::Package) => Matcher::glob(text),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::runner::{LogFacts, narrows, parse_log, recognise};
    use crate::gates_config::GatesConfig;

    const NEXTEST_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/cargo/nextest.log"
    ));
    const LIBTEST_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/cargo/libtest.log"
    ));
    const GATE: &str = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast";

    fn config() -> GatesConfig {
        GatesConfig::default()
    }

    fn rec(command: &str) -> Recognised {
        recognise(command, &config()).expect("recognised")
    }

    /// The ids of the fixture log the pattern surely selects, passed and
    /// failed alike.
    fn selected(pattern: &Pattern, facts: &LogFacts) -> Vec<String> {
        facts
            .passed
            .iter()
            .chain(&facts.failed)
            .filter(|name| pattern.matches_in(name, facts) == Some(true))
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect()
    }

    fn narrowed(check: &str) -> Option<Pattern> {
        narrows(check, GATE, &config())
    }

    #[test]
    fn the_nextest_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(NEXTEST_LOG, None);
        assert_eq!(
            facts.summary,
            "Summary [  61.500s] 8 tests run: 6 passed (1 flaky), 2 failed, 1 skipped"
        );
        assert!(facts.passed_any);
        assert_eq!(
            facts.failed,
            [
                "gate::runner::cargo::tests::a_slow_case",
                "plan_view::a_failing_case"
            ]
        );
        assert_eq!(facts.flaky_markers, 2);
        assert_eq!(facts, parse_log(NEXTEST_LOG, Some("nextest")));
    }

    #[test]
    fn a_test_that_passed_on_retry_is_not_failed() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        assert!(
            facts
                .passed
                .iter()
                .any(|id| id == "plan_emit::a_flaky_case")
        );
        assert!(
            !facts
                .failed
                .iter()
                .any(|id| id == "plan_emit::a_flaky_case")
        );
        assert!(facts.flaky_markers >= 1);
    }

    #[test]
    fn a_test_is_read_by_its_last_status_line() {
        let log = b"   TRY 1 FAIL [   0.100s] (  1/100) bin a_flaky_fail
  TRY 2 PASS [   0.200s] (  1/100) bin a_flaky_fail
           - test configured to fail if flaky
  TRY 1 FAIL [   0.100s] (  2/100) bin a_retried_fail
   TRY 2 TMT [  60.000s] (  2/100) bin a_retried_fail
        SLOW [> 60.000s] bin a_slow_pass
SLOW+TMPASS [ 300.000s] (  3/100) bin a_slow_pass
 TRY 2 FL+LK [   1.000s] (  4/100) bin a_leaky_fail
        LEAK [   2.000s] (  5/100) bin a_leaky_pass
TIMEOUT-PASS [ 240.000s] (  6/100) bin a_timeout_pass
       XFAIL [   1.000s] (  7/100) bin an_exec_fail
     SIGSEGV [   1.000s] (  8/100) bin a_crash
     Summary [ 400.000s] 8 tests run: 3 passed, 5 failed
 FLKY-FL 2/2 [   0.200s] (  1/100) bin a_flaky_fail
";
        let facts = parse_log(log, Some("nextest"));
        assert_eq!(
            facts.failed,
            [
                "a_crash",
                "a_flaky_fail",
                "a_leaky_fail",
                "a_retried_fail",
                "an_exec_fail"
            ]
        );
        assert_eq!(
            facts.passed,
            ["a_leaky_pass", "a_slow_pass", "a_timeout_pass"]
        );
    }

    #[test]
    fn an_interim_slow_notice_is_neither_passed_nor_failed() {
        let log = b"        SLOW [> 60.000s] bin a_killed\n";
        let facts = parse_log(log, Some("nextest"));
        assert!(facts.passed.is_empty());
        assert!(facts.failed.is_empty());
    }

    #[test]
    fn the_nextest_fixture_yields_passed_ids_binaries_and_paths() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        assert_eq!(
            facts.passed,
            [
                "gate::runner::cargo::tests::a_unit_case",
                "plan::gate::list::tests::a_list_case",
                "plan_check::a_passing_case",
                "plan_check::another_passing_case",
                "plan_emit::a_flaky_case",
                "plan_emit::a_steady_case"
            ]
        );
        assert_eq!(
            facts.binaries["plan_check::a_passing_case"]
                .iter()
                .collect::<Vec<_>>(),
            ["tomlctl::it"]
        );
        assert_eq!(
            facts.binaries["plan::gate::list::tests::a_list_case"]
                .iter()
                .collect::<Vec<_>>(),
            ["tomlctl"]
        );
        assert_eq!(facts.paths, ["tomlctl/tests/plan_view.rs"]);
    }

    #[test]
    fn the_libtest_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(LIBTEST_LOG, None);
        assert_eq!(facts.summary, "libtest x2: 3 passed; 1 failed");
        assert!(facts.passed_any);
        assert_eq!(
            facts.failed,
            ["gate::runner::rerun::tests::a_broken_template"]
        );
        assert_eq!(facts.flaky_markers, 0);
        assert_eq!(
            facts.passed,
            [
                "gate::runner::rerun::tests::a_filled_template",
                "plan_check::a_checked_plan",
                "plan_check::another_checked_plan"
            ]
        );
        assert_eq!(facts.paths, ["tomlctl/src/gate/runner/rerun.rs"]);
    }

    #[test]
    fn a_crlf_log_reads_as_its_lf_form() {
        let crlf: Vec<u8> = String::from_utf8_lossy(NEXTEST_LOG)
            .replace('\n', "\r\n")
            .into_bytes();
        assert_eq!(parse_log(&crlf, None), parse_log(NEXTEST_LOG, None));
    }

    #[test]
    fn a_nextest_command_is_recognised_with_its_scope_and_selection() {
        let recognised = rec(
            "cd tomlctl && cargo nextest run --manifest-path ./Cargo.toml -p tomlctl \
             --features x -E 'test(a)' --no-tests=fail",
        );
        assert_eq!(recognised.runner.as_deref(), Some("nextest"));
        assert_eq!(recognised.tier, Tier::Suite);
        assert_eq!(recognised.scope.cd.as_deref(), Some("tomlctl"));
        assert_eq!(
            recognised.scope.manifest_path.as_deref(),
            Some("Cargo.toml")
        );
        assert_eq!(recognised.scope.packages, ["tomlctl"]);
        assert_eq!(recognised.scope.other, ["--features", "x"]);
        assert_eq!(
            recognised.selection.as_ref().map(|s| s.words.clone()),
            Some(vec!["-E".to_string(), "test(a)".to_string()])
        );
        assert!(recognised.stops_early);
        assert_eq!(recognised.run_all.as_deref(), Some("--no-fail-fast"));
        assert!(!recognised.parallel_safe);
        assert!(recognised.report.is_none());
    }

    #[test]
    fn a_libtest_command_is_recognised_with_its_selection() {
        let recognised = rec("cargo test --manifest-path tomlctl/Cargo.toml --lib -- --exact a");
        assert_eq!(recognised.runner.as_deref(), Some("libtest"));
        assert_eq!(
            recognised.scope.manifest_path.as_deref(),
            Some("tomlctl/Cargo.toml")
        );
        assert_eq!(
            recognised.selection.unwrap().words,
            ["--lib", "--", "--exact", "a"]
        );
        assert!(recognised.stops_early);
        assert!(!recognised.parallel_safe);
        assert!(rec("cargo test").selection.is_none());
        assert!(rec("cargo test -- --nocapture").selection.is_none());
    }

    #[test]
    fn cargo_test_stops_early_unless_no_fail_fast_is_given() {
        assert!(rec("cargo test").stops_early);
        assert!(!rec("cargo test --no-fail-fast").stops_early);
        assert!(!rec("cargo +nightly nextest run --no-fail-fast").stops_early);
    }

    #[test]
    fn a_nextest_run_naming_a_profile_stops_early_and_takes_no_fail_fast() {
        // nextest's profile `fail-fast` defaults to true and `--no-fail-fast`
        // overrides it, so a named profile still stops early.
        let recognised = rec("cargo nextest run --profile ci");
        assert!(recognised.stops_early);
        assert_eq!(recognised.run_all.as_deref(), Some("--no-fail-fast"));
    }

    #[test]
    fn an_explicit_stop_argument_leaves_no_run_everything_argument() {
        for command in [
            "cargo nextest run --max-fail 3",
            "cargo nextest run --max-fail=3",
            "cargo nextest run --fail-fast",
        ] {
            let recognised = rec(command);
            assert!(recognised.stops_early, "{command}");
            assert_eq!(recognised.run_all, None, "{command}");
        }
    }

    #[test]
    fn a_no_run_build_takes_no_run_everything_argument() {
        for command in [
            "cargo nextest run --no-run",
            "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-run",
            "cargo test --test it --no-run",
        ] {
            let recognised = rec(command);
            assert!(!recognised.stops_early, "{command}");
            assert_eq!(recognised.run_all, None, "{command}");
        }
    }

    #[test]
    fn other_cargo_commands_are_not_test_runners() {
        assert!(
            Cargo
                .recognise(&super::super::parse_command("cargo build"))
                .is_none()
        );
        assert!(
            Cargo
                .recognise(&super::super::parse_command("cargo nextest list"))
                .is_none()
        );
        assert!(
            Cargo
                .recognise(&super::super::parse_command("make test"))
                .is_none()
        );
    }

    #[test]
    fn the_default_rerun_keeps_the_scope_and_drops_the_selection() {
        let recognised = rec(
            "cd tomlctl && CARGO_INCREMENTAL=0 cargo nextest run --manifest-path 'a b/Cargo.toml' \
             -E 'test(x)' --no-fail-fast -- --exact y",
        );
        assert_eq!(
            super::super::default_rerun(&recognised).as_deref(),
            Some(
                "cd tomlctl && CARGO_INCREMENTAL=0 cargo nextest run --manifest-path \
                 'a b/Cargo.toml' --no-fail-fast -- --exact {ids}"
            )
        );
        assert_eq!(
            super::super::default_rerun(&rec("cargo test -p tomlctl --lib")).as_deref(),
            Some("cargo test -p tomlctl -- --exact {ids}")
        );
        assert_eq!(super::super::default_rerun(&rec("cargo test | tail")), None);
    }

    #[test]
    fn narrows_a_regex_filterset_to_exactly_the_ids_it_selects() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(
            "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail \
             -E 'test(/^plan_check::/) | test(/::a_failing/)'",
        )
        .expect("narrowed");
        assert_eq!(
            pattern.to_string(),
            "test(/^plan_check::/) | test(/::a_failing/)"
        );
        assert_eq!(
            selected(&pattern, &facts),
            [
                "plan_check::a_passing_case",
                "plan_check::another_passing_case",
                "plan_view::a_failing_case"
            ]
        );
    }

    #[test]
    fn narrows_test_with_no_prefix_as_contains_per_the_nextest_filterset_reference() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(&format!("{GATE} -E 'test(another)'")).expect("narrowed");
        assert_eq!(
            pattern.to_string(),
            "test(~another)",
            "nextest filterset reference, Default matchers: test() defaults to contains"
        );
        assert_eq!(
            selected(&pattern, &facts),
            ["plan_check::another_passing_case"]
        );
    }

    #[test]
    fn narrows_test_equality_to_the_one_named_id() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(&format!("{GATE} -E 'test(=plan_emit::a_steady_case)'")).unwrap();
        assert_eq!(selected(&pattern, &facts), ["plan_emit::a_steady_case"]);
    }

    #[test]
    fn narrows_binary_with_no_prefix_as_glob_per_the_nextest_filterset_reference() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(&format!("{GATE} -E 'binary(i*) & test(plan_)'")).unwrap();
        assert_eq!(
            pattern.to_string(),
            "binary(#i*) & test(~plan_)",
            "nextest filterset reference, Default matchers: binary() defaults to glob"
        );
        assert_eq!(
            selected(&pattern, &facts),
            [
                "plan_check::a_passing_case",
                "plan_check::another_passing_case",
                "plan_emit::a_flaky_case",
                "plan_emit::a_steady_case",
                "plan_view::a_failing_case"
            ]
        );
    }

    #[test]
    fn narrows_package_with_no_prefix_as_glob_per_the_nextest_filterset_reference() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(&format!("{GATE} -E 'package(toml*) & test(::tests::)'")).unwrap();
        assert_eq!(
            pattern.to_string(),
            "package(#toml*) & test(~::tests::)",
            "nextest filterset reference, Default matchers: package() defaults to glob"
        );
        assert_eq!(
            selected(&pattern, &facts),
            [
                "gate::runner::cargo::tests::a_slow_case",
                "gate::runner::cargo::tests::a_unit_case",
                "plan::gate::list::tests::a_list_case"
            ]
        );
    }

    #[test]
    fn narrows_and_before_or_per_the_nextest_operator_precedence() {
        let pattern = narrowed(&format!("{GATE} -E 'test(a) | test(b) & test(c)'")).unwrap();
        assert_eq!(
            pattern.to_string(),
            "test(~a) | (test(~b) & test(~c))",
            "nextest filterset reference, Operator precedence: and binds tighter than or"
        );
    }

    #[test]
    fn narrows_several_filtersets_as_their_union_and_names_after_the_double_dash_as_an_intersection()
     {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(&format!(
            "{GATE} -E 'test(plan_check)' -E 'test(plan_emit)' -- steady passing"
        ))
        .unwrap();
        assert_eq!(
            pattern.to_string(),
            "(test(~plan_check) | test(~plan_emit)) & (test(~steady) | test(~passing))",
            "nextest filtersets: the union of all filtersets is intersected with the union of \
             substring filters"
        );
        assert_eq!(
            selected(&pattern, &facts),
            [
                "plan_check::a_passing_case",
                "plan_check::another_passing_case",
                "plan_emit::a_steady_case"
            ]
        );
    }

    #[test]
    fn narrows_exact_names_after_the_double_dash_to_equality() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(&format!("{GATE} -- --exact plan_check::a_passing_case")).unwrap();
        assert_eq!(pattern.to_string(), "test(=plan_check::a_passing_case)");
        assert_eq!(selected(&pattern, &facts), ["plan_check::a_passing_case"]);
    }

    #[test]
    fn narrows_a_package_flag_to_a_package_equality() {
        let gate = "cargo nextest run --no-fail-fast";
        let pattern = narrows("cargo nextest run -p tomlctl -- --exact a", gate, &config());
        assert_eq!(
            pattern.map(|p| p.to_string()).as_deref(),
            Some("package(=tomlctl) & test(=a)")
        );
        assert_eq!(
            narrows(
                "cargo nextest run -p other",
                "cargo nextest run -p tomlctl",
                &config()
            ),
            None
        );
        assert_eq!(
            narrows("cargo nextest run -p 'toml*'", gate, &config()),
            None
        );
    }

    #[test]
    fn narrows_the_plans_own_accept_check_against_its_suite_gate() {
        let facts = parse_log(NEXTEST_LOG, Some("nextest"));
        let pattern = narrowed(
            "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail \
             -E 'test(/gate::runner::cargo::/) | test(/gate::runner::cheap::/)'",
        )
        .unwrap();
        assert_eq!(
            selected(&pattern, &facts),
            [
                "gate::runner::cargo::tests::a_slow_case",
                "gate::runner::cargo::tests::a_unit_case"
            ]
        );
    }

    #[test]
    fn narrows_no_undocumented_form() {
        for check in [
            "-E 'not test(a)'",
            "-E 'test(a) - test(b)'",
            "-E 'test(a) + test(b)'",
            "-E 'test(a) and test(b)'",
            "-E 'test(#a*)'",
            "-E 'kind(lib)'",
            "-E 'binary_id(tomlctl::it)'",
            "-E 'all()'",
            "-E 'test(a\\)b)'",
            "-E 'test( a )'",
            "-E 'test(/[/)'",
            "--test it",
            "--lib",
            "plan_check",
            "-- --skip a",
            "-- --ignored",
            "--profile ci -E 'test(a)'",
            "--features x -E 'test(a)'",
        ] {
            assert_eq!(narrowed(&format!("{GATE} {check}")), None, "{check}");
        }
    }

    #[test]
    fn narrows_no_check_holding_a_shell_operator() {
        for tail in [
            "-E 'test(a)' | grep -q a",
            "-E 'test(a)' && echo ok",
            "-E 'test(a)' || true",
            "-E 'test(a)'; echo",
            "-E 'test(a)' > out.log",
            "-E \"test($X)\"",
        ] {
            assert_eq!(narrowed(&format!("{GATE} {tail}")), None, "{tail}");
        }
        assert!(narrowed(&format!("{GATE} -E 'test(a)' 2>&1")).is_some());
        assert!(
            narrows(
                &format!("cd . && {GATE} -E 'test(a)'"),
                &format!("cd . && {GATE}"),
                &config()
            )
            .is_some()
        );
    }

    #[test]
    fn narrows_nothing_across_runners_scopes_or_a_narrowed_gate() {
        assert_eq!(
            narrows("cargo test -- --exact a", "cargo test", &config()),
            None,
            "libtest filters are not translated"
        );
        assert_eq!(
            narrows(
                "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(a)'",
                GATE,
                &config()
            ),
            None
        );
        assert_eq!(
            narrows("cargo nextest run -E 'test(a)'", "cargo test", &config()),
            None
        );
        assert_eq!(
            narrows(
                "cargo nextest run -E 'test(a)'",
                "cargo nextest run -E 'test(b)'",
                &config()
            ),
            None
        );
        assert_eq!(narrowed(GATE), None, "a whole run is not narrowed");
    }
}
