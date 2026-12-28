//! `review survey` — the vocabulary's deterministic detectors, recorded as a
//! run's signals.
//!
//! Stack detectors run over `git ls-files`, diff detectors over the run's
//! `base..head` patch inside its scope (`base..HEAD` when the run records no
//! `head`), and health detectors over the tree at HEAD or a `git log` window;
//! a commits-per-file detector's evidence keeps only files in the run's
//! scope, though it counts their commits repo-wide. A true signal is recorded
//! with `source = "detector"` and its `roots`; a detector that cannot be
//! evaluated is recorded with `source = "unknown"` and the reason as its only
//! `evidence`, never dropped as false. Re-running replaces both and keeps judged signals.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Result;
use clap::Args;
use globset::{Glob, GlobSet, GlobSetBuilder};
use jiff::SignedDuration;
use regex::bytes::Regex;
use serde_json::{Value as JsonValue, json};
use toml::Table;
use toml::Value as TomlValue;

use super::catalogue::{SignalKind, run_catalogue};
use super::cells::parent_dir;
use super::store::{self, Run, Signal, Target};
use crate::cli::{ReviewStore, WriteIntegrityArgs};
use crate::generated::PathGlobs;
use crate::git_stdin::{git_at, git_failed, git_not_started, git_stdout, output_with_input};
use crate::io::{repo_or_cwd_root, strip_bom};
use crate::output::print_json_compact;
use crate::query::compile_user_bytes_regex;
use crate::ui_capture;

#[derive(Args)]
pub(crate) struct ReviewSurveyArgs {
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[arg(long = "run", value_name = "RUN")]
    pub(crate) run: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

impl super::Verb for ReviewSurveyArgs {
    fn run(self) -> Result<()> {
        run(&super::store_target(&self.store)?, self)
    }
}

const DETECTOR: &str = "detector";
const UNKNOWN: &str = "unknown";

/// The signal whose `files` globs name a project's test files.
const TESTS_SIGNAL: &str = "tests-touched";

/// The longest health `window`, in days: a century.
const MAX_WINDOW_DAYS: i64 = 36_500;

pub(crate) fn run(target: &Target, args: ReviewSurveyArgs) -> Result<()> {
    let verb = "review survey";
    let root = repo_or_cwd_root()?;
    let stored = store::load(&target.path, &store::read_args(&args.integrity))?;
    let run = store::find_run(&stored, &args.run, &target.path, verb)?;
    store::refuse_finished(run, verb)?;
    let catalogue = run_catalogue(&root, run)?;
    let detected = evaluate(&root, run, &catalogue.detectors());

    let fresh: Vec<Signal> = detected.iter().filter_map(Detected::signal).collect();
    let names: BTreeSet<&str> = detected.iter().map(|d| d.name.as_str()).collect();
    store::mutate(&target.path, &args.integrity, |store| {
        let run = store::find_run_mut(store, &args.run, &target.path, verb)?;
        store::refuse_finished(run, verb)?;
        let kept: Vec<Signal> = run
            .signals
            .drain(..)
            .filter(|s| s.source != DETECTOR && s.source != UNKNOWN)
            .filter(|s| !names.contains(s.name.as_str()))
            .collect();
        run.signals = fresh.iter().cloned().chain(kept).collect();
        Ok(())
    })?;

    let mut signals = Vec::new();
    let mut unknown = Vec::new();
    for d in &detected {
        match &d.outcome {
            Outcome::True { roots, evidence } => {
                let mut row = json!({"name": d.name, "kind": d.kind.as_str(), "roots": roots});
                if !evidence.is_empty() {
                    row["evidence"] = json!(evidence);
                }
                signals.push(row);
            }
            Outcome::Unknown(reason) => {
                unknown.push(json!({"name": d.name, "kind": d.kind.as_str(), "reason": reason}))
            }
            Outcome::False => {}
        }
    }
    print_json_compact(&json!({
        "ok": true,
        "run": args.run,
        "signals": signals,
        "unknown": unknown,
    }))
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    True {
        roots: Vec<String>,
        evidence: Vec<String>,
    },
    False,
    Unknown(String),
}

impl Outcome {
    fn found(roots: BTreeSet<String>) -> Self {
        Self::True {
            roots: roots.into_iter().collect(),
            evidence: Vec::new(),
        }
    }

    /// True when anything passed, else unknown when any input failed, else false.
    fn settle(roots: BTreeSet<String>, errors: &[String]) -> Self {
        if !roots.is_empty() {
            Self::found(roots)
        } else if let Some(first) = errors.first() {
            Self::Unknown(match errors.len() {
                1 => first.clone(),
                n => format!("{first} (and {} more)", n - 1),
            })
        } else {
            Self::False
        }
    }

    /// True with the roots of both when either is true, else unknown when
    /// either is, else false.
    fn or(self, other: Self) -> Self {
        match (self, other) {
            (
                Self::True { roots, evidence },
                Self::True {
                    roots: more_roots,
                    evidence: more_evidence,
                },
            ) => Self::True {
                roots: roots
                    .into_iter()
                    .chain(more_roots)
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .collect(),
                evidence: evidence.into_iter().chain(more_evidence).collect(),
            },
            (found @ Self::True { .. }, _) | (_, found @ Self::True { .. }) => found,
            (unknown @ Self::Unknown(_), _) | (_, unknown @ Self::Unknown(_)) => unknown,
            (Self::False, Self::False) => Self::False,
        }
    }
}

struct Detected {
    name: String,
    kind: SignalKind,
    outcome: Outcome,
}

impl Detected {
    fn signal(&self) -> Option<Signal> {
        let (source, roots, evidence) = match &self.outcome {
            Outcome::True { roots, evidence } => (DETECTOR, roots.clone(), evidence.clone()),
            Outcome::Unknown(reason) => (UNKNOWN, Vec::new(), vec![reason.clone()]),
            Outcome::False => return None,
        };
        Some(Signal {
            name: self.name.clone(),
            source: source.to_string(),
            roots,
            accepted: None,
            evidence,
        })
    }
}

/// Stacks first, since a health `count` entry is evaluated only where its
/// stack signal is true.
fn evaluate(root: &Path, run: &Run, detectors: &[&super::catalogue::Signal]) -> Vec<Detected> {
    let mut repo = Repo {
        root,
        base: &run.base,
        head: run.head.as_deref(),
        scope: &run.scope,
        tracked: list_tracked(root),
        test_files: test_files(detectors),
        diff: None,
        capture: None,
    };
    let mut out: Vec<Detected> = Vec::new();
    for kind in [SignalKind::Stack, SignalKind::Diff, SignalKind::Health] {
        for signal in detectors.iter().filter(|s| s.kind == kind) {
            let outcome = match signal
                .detect
                .as_ref()
                .ok_or_else(|| "no `detect` table".to_string())
                .and_then(|table| Detect::parse(table).map_err(|e| e.to_string()))
            {
                Err(reason) => Outcome::Unknown(reason),
                Ok(detect) => match kind {
                    SignalKind::Stack => repo.stack(&detect),
                    SignalKind::Diff => repo.diff_signal(&detect),
                    _ => repo.health(&detect, &out),
                },
            };
            out.push(Detected {
                name: signal.name.clone(),
                kind,
                outcome,
            });
        }
    }
    out
}

/// The `files` globs of the [`TESTS_SIGNAL`] detector, which say what a test
/// file is for `test_lines`.
fn test_files(detectors: &[&super::catalogue::Signal]) -> Result<GlobSet, String> {
    let detect = detectors
        .iter()
        .find(|s| s.name == TESTS_SIGNAL)
        .and_then(|s| s.detect.as_ref())
        .map(Detect::parse)
        .transpose()
        .map_err(|e| format!("`test_lines` reads the `{TESTS_SIGNAL}` signal: {e}"))?;
    detect.and_then(|d| d.files).ok_or_else(|| {
        format!("`test_lines` needs a `{TESTS_SIGNAL}` signal with `files` globs in the catalogue")
    })
}

// ------------------------------------------------------------ detect table

/// What is wrong with one key of a detect table.
#[derive(Debug)]
pub(super) struct DetectProblem {
    /// Dotted when the fault lies inside the key's value.
    pub(super) key: String,
    pub(super) problem: String,
}

impl fmt::Display for DetectProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` {}", self.key, self.problem)
    }
}

fn bad(key: &str, problem: impl Into<String>) -> DetectProblem {
    DetectProblem {
        key: key.to_string(),
        problem: problem.into(),
    }
}

/// Why the survey would refuse `table` as the detector of a `kind` signal in
/// every run, whatever the repository holds.
pub(super) fn detect_problem(kind: SignalKind, table: &Table) -> Option<DetectProblem> {
    match Detect::parse(table) {
        Err(problem) => Some(problem),
        Ok(detect) if kind == SignalKind::Health => detect.measure().err(),
        Ok(_) => None,
    }
}

#[derive(Debug)]
enum Threshold {
    AtLeast(i64),
    PerKloc(i64),
}

impl Threshold {
    fn reached(&self, measure: i64, lines: i64) -> bool {
        match *self {
            Self::AtLeast(n) => measure >= n,
            Self::PerKloc(n) => {
                lines > 0 && measure.saturating_mul(1000) >= n.saturating_mul(lines)
            }
        }
    }
}

struct CountEntry {
    stack: String,
    files: GlobSet,
    patterns: Vec<Vec<u8>>,
}

struct Detect {
    files: Option<GlobSet>,
    contains: Vec<Regex>,
    manifest: Vec<Vec<String>>,
    count: Option<Vec<CountEntry>>,
    window: Option<i64>,
    threshold: Option<Threshold>,
    /// Test lines per 1000 production lines that also raise a count signal.
    test_lines: Option<i64>,
    /// A diff detector also selects a changed file under the `paths` of the
    /// project's capture config; without `files` it selects only those.
    ui_capture_paths: bool,
}

/// What a health detector measures.
enum Measure<'d> {
    /// Literal occurrences, at HEAD or with a window over its commits.
    Count {
        entries: &'d [CountEntry],
        window: Option<i64>,
        threshold: &'d Threshold,
    },
    CommitsPerFile {
        days: i64,
        min: i64,
    },
}

/// The threshold a `test_lines` value sets; `None` when it has another shape.
fn per_kloc_source(value: &TomlValue) -> Option<i64> {
    let table = value.as_table().filter(|t| t.len() == 1)?;
    table
        .get("per_kloc_source")?
        .as_integer()
        .filter(|n| *n > 0)
}

fn strings(value: &TomlValue, key: &str) -> Result<Vec<String>, DetectProblem> {
    match value {
        TomlValue::String(s) => Ok(vec![s.clone()]),
        TomlValue::Array(items) => items
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| bad(key, "must hold strings"))
            })
            .collect(),
        _ => Err(bad(key, "must be a string or an array of strings")),
    }
}

fn globset(globs: &[String], key: &str) -> Result<GlobSet, DetectProblem> {
    let mut builder = GlobSetBuilder::new();
    for glob in globs {
        builder.add(Glob::new(glob).map_err(|e| bad(key, format!("glob {glob:?}: {e}")))?);
    }
    builder
        .build()
        .map_err(|e| bad(key, format!("globs do not compile together: {e}")))
}

impl Detect {
    fn parse(table: &Table) -> Result<Self, DetectProblem> {
        let files = match table.get("files") {
            Some(v) => Some(globset(&strings(v, "files")?, "files")?),
            None => None,
        };
        let contains = match table.get("contains") {
            Some(v) => strings(v, "contains")?
                .iter()
                .map(|p| {
                    compile_user_bytes_regex(p).map_err(|e| {
                        bad("contains", format!("pattern {p:?} does not compile: {e}"))
                    })
                })
                .collect::<Result<_, _>>()?,
            None => Vec::new(),
        };
        let manifest = match table.get("manifest") {
            Some(v) => strings(v, "manifest")?
                .iter()
                .map(|p| p.split('.').map(str::to_string).collect())
                .collect(),
            None => Vec::new(),
        };
        let count = match table.get("count") {
            None => None,
            Some(TomlValue::Table(entries)) => Some(
                entries
                    .iter()
                    .map(|(stack, value)| CountEntry::parse(stack, value))
                    .collect::<Result<_, _>>()?,
            ),
            Some(_) => return Err(bad("count", "must be a table keyed by stack signal")),
        };
        let window = match table.get("window") {
            None => None,
            Some(TomlValue::Integer(n)) if *n > MAX_WINDOW_DAYS => {
                return Err(bad(
                    "window",
                    format!("must be at most {MAX_WINDOW_DAYS} days, got {n}"),
                ));
            }
            Some(TomlValue::Integer(n)) if *n > 0 => Some(*n),
            Some(_) => return Err(bad("window", "must be a positive number of days")),
        };
        let threshold = match table.get("threshold") {
            None => None,
            Some(TomlValue::Integer(n)) => Some(Threshold::AtLeast(*n)),
            Some(TomlValue::Table(t)) => match (t.len(), t.get("per_kloc")) {
                (1, Some(TomlValue::Integer(n))) => Some(Threshold::PerKloc(*n)),
                _ => {
                    return Err(bad("threshold", "table must be `{ per_kloc = <integer> }`"));
                }
            },
            Some(_) => {
                return Err(bad("threshold", "must be an integer or `{ per_kloc = N }`"));
            }
        };
        let test_lines = match table.get("test_lines") {
            None => None,
            Some(value) => Some(per_kloc_source(value).ok_or_else(|| {
                bad(
                    "test_lines",
                    "must be `{ per_kloc_source = <positive integer> }`",
                )
            })?),
        };
        let ui_capture_paths = match table.get("ui_capture_paths") {
            None => false,
            Some(TomlValue::Boolean(b)) => *b,
            Some(_) => return Err(bad("ui_capture_paths", "must be a boolean")),
        };
        Ok(Self {
            files,
            contains,
            manifest,
            count,
            window,
            threshold,
            test_lines,
            ui_capture_paths,
        })
    }

    /// What the table measures on a health signal.
    fn measure(&self) -> Result<Measure<'_>, DetectProblem> {
        let threshold = self
            .threshold
            .as_ref()
            .ok_or_else(|| bad("threshold", "is required on a health signal"))?;
        match (&self.count, self.window) {
            (Some(entries), window) => Ok(Measure::Count {
                entries,
                window,
                threshold,
            }),
            (None, _) if self.test_lines.is_some() => {
                Err(bad("test_lines", "needs `count` entries"))
            }
            (None, Some(days)) if self.files.is_some() => match *threshold {
                Threshold::AtLeast(min) => Ok(Measure::CommitsPerFile { days, min }),
                Threshold::PerKloc(_) => Err(bad(
                    "threshold",
                    "must be an integer on a signal that counts commits per file",
                )),
            },
            _ => Err(bad(
                "count",
                "is required on a health signal without both `files` and `window`",
            )),
        }
    }

    fn selects(&self, path: &str) -> bool {
        self.files.as_ref().is_none_or(|g| g.is_match(path))
    }

    fn contains_passes(&self, haystack: &[u8]) -> bool {
        self.contains.is_empty() || self.contains.iter().any(|re| re.is_match(haystack))
    }
}

impl CountEntry {
    fn parse(stack: &str, value: &TomlValue) -> Result<Self, DetectProblem> {
        let at = format!("count.{stack}");
        let table = value
            .as_table()
            .ok_or_else(|| bad(&at, "must be `{ files = [...], patterns = [...] }`"))?;
        if let Some(key) = table.keys().find(|k| *k != "files" && *k != "patterns") {
            return Err(bad(
                &format!("{at}.{key}"),
                "is not a count key; expected files, patterns",
            ));
        }
        let required = |key: &str| {
            table
                .get(key)
                .ok_or_else(|| bad(&format!("{at}.{key}"), "is required"))
        };
        let files = required("files")?;
        let patterns = required("patterns")?;
        let patterns: Vec<Vec<u8>> = strings(patterns, &format!("{at}.patterns"))?
            .into_iter()
            .filter(|p| !p.is_empty())
            .map(String::into_bytes)
            .collect();
        Ok(Self {
            stack: stack.to_string(),
            files: globset(&strings(files, &format!("{at}.files"))?, &at)?,
            patterns,
        })
    }

    /// Non-overlapping literal occurrences in one line, matched with `\n`
    /// prepended so a pattern starting `\n` anchors at the line start.
    fn occurrences(&self, line: &[u8]) -> i64 {
        let mut haystack = Vec::with_capacity(line.len() + 1);
        haystack.push(b'\n');
        haystack.extend_from_slice(line.strip_suffix(b"\r").unwrap_or(line));
        let n: usize = self
            .patterns
            .iter()
            .map(|p| memchr::memmem::find_iter(&haystack, p).count())
            .sum();
        i64::try_from(n).unwrap_or(i64::MAX)
    }
}

// ------------------------------------------------------------ git inputs

fn git(root: &Path) -> Command {
    let mut cmd = git_at(root);
    cmd.args(["-c", "core.quotePath=false"]);
    cmd
}

/// The Unix second a window of `days` ending now starts at, or none when the
/// window reaches the epoch.
fn window_cutoff(days: i64) -> Option<i64> {
    let cutoff = days
        .checked_mul(24)
        .and_then(SignedDuration::try_from_hours)
        .and_then(|span| crate::time::now().checked_sub(span).ok())?
        .as_second();
    (cutoff > 0).then_some(cutoff)
}

/// The `git log` filter for a window of `days` ending now, or none when the
/// window reaches the epoch, since a negative `--max-age` makes git list no
/// commits at all.
fn window_filter(days: i64) -> Option<String> {
    window_cutoff(days).map(|cutoff| format!("--max-age={cutoff}"))
}

fn git_output(cmd: &mut Command, what: &str) -> Result<Vec<u8>, String> {
    git_stdout(cmd, what).map_err(|e| e.to_string())
}

fn list_tracked(root: &Path) -> Result<Vec<String>, String> {
    let out = git_output(
        git(root).args(["ls-files", "-z", "--full-name"]),
        "git ls-files",
    )?;
    Ok(String::from_utf8_lossy(&out)
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect())
}

/// The regular files of `rev`'s tree that `selects` accepts, with their
/// bytes, all read by one `git cat-file --batch`.
fn read_tree(
    root: &Path,
    rev: &str,
    selects: impl Fn(&str) -> bool,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let listed = git_output(
        git(root).args(["ls-tree", "-r", "-z", "--full-tree", rev]),
        "git ls-tree",
    )?;
    let mut paths = Vec::new();
    let mut request = String::new();
    for entry in String::from_utf8_lossy(&listed).split('\0') {
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        let mut fields = meta.split(' ');
        let regular = fields.next().is_some_and(|mode| mode.starts_with("100"));
        if let Some(id) = fields.nth(1).filter(|_| regular && selects(path)) {
            request.push_str(id);
            request.push('\n');
            paths.push(path.to_string());
        }
    }
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let what = "git cat-file --batch";
    let (out, written) = output_with_input(
        git(root)
            .args(["cat-file", "--batch"])
            .stderr(Stdio::piped()),
        request.as_bytes(),
    )
    .map_err(|e| git_not_started(what, &e).to_string())?;
    if !out.status.success() {
        return Err(git_failed(what, &out).to_string());
    }
    written.map_err(|e| format!("git cat-file input: {e}"))?;
    let mut rest = out.stdout.as_slice();
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        let (bytes, after) = split_blob(rest)
            .ok_or_else(|| format!("git cat-file --batch gave no blob for {rev}:{path}"))?;
        files.push((path, bytes.to_vec()));
        rest = after;
    }
    Ok(files)
}

/// The first blob of a `git cat-file --batch` answer, `<id> blob <size>` and
/// then its bytes, and what follows it.
fn split_blob(answer: &[u8]) -> Option<(&[u8], &[u8])> {
    let newline = memchr::memchr(b'\n', answer)?;
    let header = std::str::from_utf8(&answer[..newline]).ok()?;
    let size: usize = header.split_once(" blob ")?.1.parse().ok()?;
    let body = &answer[newline + 1..];
    Some((body.get(..size)?, body.get(size + 1..)?))
}

fn line_count(bytes: &[u8]) -> i64 {
    let newlines = bytes.iter().filter(|&&b| b == b'\n').count();
    let unterminated = bytes.last().is_some_and(|&b| b != b'\n');
    i64::try_from(newlines + usize::from(unterminated)).unwrap_or(i64::MAX)
}

// ------------------------------------------------------------ test lines

/// The test and production lines of one stack's files in one tree.
#[derive(Clone, Default)]
struct StackLines {
    /// Test lines by the directory of the file holding them.
    tests: BTreeMap<String, i64>,
    production: i64,
}

impl StackLines {
    fn add(&mut self, path: &str, bytes: &[u8], test_files: &GlobSet) {
        let all = line_count(bytes);
        let tests = if test_files.is_match(path) {
            all
        } else if path.ends_with(".rs") {
            rust_test_module_lines(bytes)
        } else {
            0
        };
        if tests > 0 {
            *self.tests.entry(parent_dir(path).to_string()).or_default() += tests;
        }
        self.production += all - tests;
    }

    fn since(mut self, earlier: Self) -> Self {
        for (dir, lines) in earlier.tests {
            *self.tests.entry(dir).or_default() -= lines;
        }
        self.production -= earlier.production;
        self
    }

    fn test_lines(&self) -> i64 {
        self.tests.values().sum()
    }

    fn reach(&self, per_kloc_source: i64) -> bool {
        let tests = self.test_lines();
        tests > 0 && tests.saturating_mul(1000) >= per_kloc_source.saturating_mul(self.production)
    }
}

/// Lines from each `#[cfg(test)]` attribute on an inline `mod` through the
/// module's closing brace.
fn rust_test_module_lines(source: &[u8]) -> i64 {
    let code = rust_code(source);
    let mut lines = 0;
    let mut at = 0;
    while let Some(found) = memchr::memchr(b'#', &code[at..]) {
        let start = at + found;
        at = match test_module_end(&code, start) {
            Some(end) => {
                lines += line_count(&code[start..end]);
                end
            }
            None => start + 1,
        };
    }
    lines
}

/// `source` with every byte of a comment, string or character literal
/// blanked, line breaks kept, so each brace left is a delimiter.
fn rust_code(source: &[u8]) -> Vec<u8> {
    let mut code = source.to_vec();
    let mut at = 0;
    while at < source.len() {
        let rest = &source[at..];
        let blank = if rest.starts_with(b"//") {
            memchr::memchr(b'\n', rest).unwrap_or(rest.len())
        } else if rest.starts_with(b"/*") {
            block_comment_len(rest)
        } else if rest[0] == b'"' {
            quoted_len(rest, b'"')
        } else if rest[0] == b'\'' {
            char_literal_len(rest)
        } else if is_ident_byte(rest[0]) {
            let word = rest.iter().take_while(|b| is_ident_byte(**b)).count();
            at += word;
            match &rest[..word] {
                b"r" | b"br" | b"cr" => raw_string_len(&rest[word..]),
                _ => 0,
            }
        } else {
            at += 1;
            0
        };
        for byte in &mut code[at..at + blank] {
            if *byte != b'\n' {
                *byte = b' ';
            }
        }
        // A `'` that opens a lifetime blanks nothing.
        at += if blank == 0 && rest[0] == b'\'' {
            1
        } else {
            blank
        };
    }
    code
}

fn is_ident_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

/// The length of the block comment `text` opens with; Rust's nest.
fn block_comment_len(text: &[u8]) -> usize {
    let mut depth = 0usize;
    let mut at = 0;
    while at < text.len() {
        if text[at..].starts_with(b"/*") {
            depth += 1;
            at += 2;
        } else if text[at..].starts_with(b"*/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
        } else {
            at += 1;
        }
    }
    text.len()
}

/// The length of the literal `text` opens with, through the next `quote` no
/// backslash escapes.
fn quoted_len(text: &[u8], quote: u8) -> usize {
    let mut at = 1;
    while at < text.len() {
        match text[at] {
            b'\\' => at += 2,
            b if b == quote => return at + 1,
            _ => at += 1,
        }
    }
    text.len()
}

/// The length of the character literal `text` opens with, or 0 for a lifetime.
fn char_literal_len(text: &[u8]) -> usize {
    let width = match text.get(1) {
        Some(b'\\') => return quoted_len(text, b'\''),
        Some(0xf0..) => 4,
        Some(0xe0..) => 3,
        Some(0xc0..) => 2,
        _ => 1,
    };
    if text.get(1 + width) == Some(&b'\'') {
        width + 2
    } else {
        0
    }
}

/// The length of the hashes and quoted text after a raw string's prefix, or 0
/// when `text` opens none, as after `r` in a raw identifier.
fn raw_string_len(text: &[u8]) -> usize {
    let hashes = text.iter().take_while(|b| **b == b'#').count();
    if text.get(hashes) != Some(&b'"') {
        return 0;
    }
    let mut close = vec![b'"'];
    close.resize(hashes + 1, b'#');
    let body = hashes + 1;
    memchr::memmem::find(&text[body..], &close).map_or(text.len(), |n| body + n + close.len())
}

/// The end of the inline module a `#[cfg(test)]` at `start` gates; `None` for
/// any other attribute, or one on another item or on a bodiless `mod x;`.
fn test_module_end(code: &[u8], start: usize) -> Option<usize> {
    let mut at = ["#", "[", "cfg", "(", "test", ")", "]"]
        .iter()
        .try_fold(start, |at, token| after_token(code, at, token))?;
    while let Some(attribute) = after_token(code, at, "#") {
        at = after_block(code, attribute, b'[', b']')?;
    }
    if let Some(vis) = after_token(code, at, "pub") {
        at = after_block(code, vis, b'(', b')').unwrap_or(vis);
    }
    at = skip_space(code, after_token(code, at, "mod")?);
    at += code[at..].iter().take_while(|b| is_ident_byte(**b)).count();
    after_block(code, at, b'{', b'}')
}

fn skip_space(code: &[u8], at: usize) -> usize {
    at + code[at..]
        .iter()
        .take_while(|b| b.is_ascii_whitespace())
        .count()
}

fn after_token(code: &[u8], at: usize, token: &str) -> Option<usize> {
    let start = skip_space(code, at);
    let rest = code[start..].strip_prefix(token.as_bytes())?;
    let word = token.bytes().all(is_ident_byte);
    let cut_short = word && rest.first().is_some_and(|b| is_ident_byte(*b));
    (!cut_short).then_some(start + token.len())
}

/// The end of the balanced `open`..`close` block that comes next.
fn after_block(code: &[u8], at: usize, open: u8, close: u8) -> Option<usize> {
    let start = skip_space(code, at);
    if code.get(start) != Some(&open) {
        return None;
    }
    let mut depth = 0usize;
    for (offset, &byte) in code[start..].iter().enumerate() {
        if byte == open {
            depth += 1;
        } else if byte == close {
            depth -= 1;
            if depth == 0 {
                return Some(start + offset + 1);
            }
        }
    }
    None
}

// ------------------------------------------------------------ patches

/// Pins the patch format [`walk_patch`] and [`Repo::load_diff`] read, whatever
/// the user's git config says.
const PATCH_FORMAT: [&str; 6] = [
    "--no-ext-diff",
    "--no-textconv",
    "--no-color",
    "--src-prefix=a/",
    "--dst-prefix=b/",
    "--submodule=short",
];

struct Changed {
    path: String,
    old: Option<String>,
    /// The file's patch without its `---` / `+++` lines.
    patch: Vec<u8>,
}

/// Adds and removals of one file within a `git log -p` or `git diff` patch.
enum PatchLine<'a> {
    Added(&'a [u8]),
    Removed(&'a [u8]),
}

/// Walks a `-p` patch, handing each hunk's added and removed lines to `f`
/// with the file they belong to.
fn walk_patch(patch: &[u8], mut f: impl FnMut(&str, PatchLine<'_>)) {
    let mut file = String::new();
    let mut in_hunk = false;
    for line in patch.split(|&b| b == b'\n') {
        if line.starts_with(b"diff --git ") {
            file.clear();
            in_hunk = false;
        } else if line.starts_with(b"@@") {
            in_hunk = true;
        } else if !in_hunk {
            if let Some(path) = line.strip_prefix(b"--- a/") {
                file = header_path(path);
            } else if let Some(path) = line.strip_prefix(b"+++ b/") {
                file = header_path(path);
            }
        } else if let Some(rest) = line.strip_prefix(b"+") {
            f(&file, PatchLine::Added(rest));
        } else if let Some(rest) = line.strip_prefix(b"-") {
            f(&file, PatchLine::Removed(rest));
        }
    }
}

/// Git ends a header path that holds a space with a tab.
fn header_path(raw: &[u8]) -> String {
    let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
    String::from_utf8_lossy(raw)
        .trim_end_matches('\t')
        .to_string()
}

/// The range a run reviews: `base..head`, or `base..HEAD` when it records no `head`.
pub(super) fn run_range(base: &str, head: Option<&str>) -> String {
    format!("{base}..{}", head.unwrap_or("HEAD"))
}

/// A run's `scope` entries as git glob pathspecs.
pub(super) fn scope_pathspecs(scope: &[String]) -> Vec<String> {
    scope.iter().map(|s| format!(":(glob){s}")).collect()
}

/// A `count` entry whose stack is true, with that stack's roots (`None` for `"*"`).
type LiveEntry<'e> = (&'e CountEntry, Option<&'e [String]>);

struct Repo<'a> {
    root: &'a Path,
    base: &'a str,
    head: Option<&'a str>,
    scope: &'a [String],
    tracked: Result<Vec<String>, String>,
    test_files: Result<GlobSet, String>,
    diff: Option<Result<Vec<Changed>, String>>,
    capture: Option<Result<PathGlobs, String>>,
}

impl Repo<'_> {
    fn tracked(&self) -> Result<&[String], String> {
        self.tracked.as_deref().map_err(Clone::clone)
    }

    fn pathspecs(&self) -> Vec<String> {
        scope_pathspecs(self.scope)
    }

    /// A changed file's bytes at the run's `head`, or in the working tree when
    /// the run records none; empty when the file is absent there.
    fn changed_bytes(root: &Path, head: Option<&str>, path: &str) -> Vec<u8> {
        match head {
            Some(head) => git_output(
                git(root).args(["show", "--end-of-options", &format!("{head}:{path}")]),
                "git show",
            )
            .unwrap_or_default(),
            None => fs::read(root.join(path)).unwrap_or_default(),
        }
    }

    // -------------------------------------------------------- stack

    fn stack(&self, detect: &Detect) -> Outcome {
        let tracked = match self.tracked() {
            Ok(t) => t,
            Err(e) => return Outcome::Unknown(e),
        };
        let mut roots = BTreeSet::new();
        let mut errors = Vec::new();
        for path in tracked.iter().filter(|p| detect.selects(p)) {
            if detect.manifest.is_empty() && detect.contains.is_empty() {
                roots.insert(parent_dir(path).to_string());
                continue;
            }
            let bytes = match fs::read(self.root.join(path)) {
                Ok(b) => b,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => {
                    errors.push(format!("{path}: {e}"));
                    continue;
                }
            };
            match manifest_passes(path, &bytes, &detect.manifest) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(e) => {
                    errors.push(e);
                    continue;
                }
            }
            if detect.contains_passes(&bytes) {
                roots.insert(parent_dir(path).to_string());
            }
        }
        Outcome::settle(roots, &errors)
    }

    // -------------------------------------------------------- diff

    /// The `paths` globs of the capture config, read once per survey: empty with
    /// no config or no `paths`, and `Err` naming the file when it cannot be read.
    fn capture_paths(&mut self) -> Result<PathGlobs, String> {
        if self.capture.is_none() {
            self.capture = Some(
                ui_capture::load_paths(self.root)
                    .map_err(|e| format!("`{}`: {e}", ui_capture::CONFIG)),
            );
        }
        self.capture.clone().expect("filled above")
    }

    fn changed(&mut self) -> Result<&[Changed], String> {
        if self.diff.is_none() {
            self.diff = Some(self.load_diff());
        }
        match self.diff.as_ref().expect("filled above") {
            Ok(files) => Ok(files),
            Err(e) => Err(e.clone()),
        }
    }

    /// Pairs `--name-status` entries with the patch's `diff --git` sections;
    /// both come from the same diff queue in the same order, but a type change
    /// (`T`) is one entry with two sections, a delete and a create.
    /// `--end-of-options` keeps a stored range from reaching git as an option.
    fn load_diff(&self) -> Result<Vec<Changed>, String> {
        if self.base.is_empty() {
            return Err("the run records no base".into());
        }
        let range = run_range(self.base, self.head);
        let specs = self.pathspecs();
        let names = git_output(
            git(self.root)
                .args(["diff", "--name-status", "-z", "-M"])
                .args(PATCH_FORMAT)
                .args(["--end-of-options", &range])
                .arg("--")
                .args(&specs),
            "git diff --name-status",
        )?;
        let patch = git_output(
            git(self.root)
                .args(["diff", "-p", "-M"])
                .args(PATCH_FORMAT)
                .args(["--end-of-options", &range])
                .arg("--")
                .args(&specs),
            "git diff",
        )?;

        // Each entry's path, old path and number of patch sections.
        let mut entries: Vec<(String, Option<String>, usize)> = Vec::new();
        let mut fields = names.split(|&b| b == 0).filter(|f| !f.is_empty());
        while let Some(status) = fields.next() {
            let text = |f: Option<&[u8]>| f.map(|b| String::from_utf8_lossy(b).into_owned());
            if matches!(status.first(), Some(b'R' | b'C')) {
                let old = text(fields.next());
                let new = text(fields.next()).ok_or("truncated `git diff --name-status`")?;
                entries.push((new, old, 1));
            } else {
                let path = text(fields.next()).ok_or("truncated `git diff --name-status`")?;
                let count = if status.first() == Some(&b'T') { 2 } else { 1 };
                entries.push((path, None, count));
            }
        }

        let mut sections: Vec<Vec<u8>> = Vec::new();
        let mut in_hunk = false;
        for line in patch.split_inclusive(|&b| b == b'\n') {
            if line.starts_with(b"diff --git ") {
                sections.push(Vec::new());
                in_hunk = false;
            } else if line.starts_with(b"@@") {
                in_hunk = true;
            }
            let Some(current) = sections.last_mut() else {
                continue;
            };
            let file_header = line.starts_with(b"--- ") || line.starts_with(b"+++ ");
            if in_hunk || !file_header {
                current.extend_from_slice(line);
            }
        }
        let expected: usize = entries.iter().map(|(_, _, count)| count).sum();
        if sections.len() != expected {
            return Err(format!(
                "git diff listed {} changed files, {expected} patch sections, but its patch has {}",
                entries.len(),
                sections.len()
            ));
        }
        let mut sections = sections.into_iter();
        Ok(entries
            .into_iter()
            .map(|(path, old, count)| Changed {
                path,
                old,
                patch: sections.by_ref().take(count).flatten().collect(),
            })
            .collect())
    }

    fn diff_signal(&mut self, detect: &Detect) -> Outcome {
        let (root, head) = (self.root, self.head);
        let capture = if detect.ui_capture_paths {
            match self.capture_paths() {
                Ok(globs) => Some(globs),
                Err(e) => return Outcome::Unknown(e),
            }
        } else {
            None
        };
        let selects = |path: &str| match &capture {
            None => detect.selects(path),
            Some(globs) => {
                globs.is_match(path) || detect.files.as_ref().is_some_and(|g| g.is_match(path))
            }
        };
        let changed = match self.changed() {
            Ok(changed) => changed,
            Err(e) => return Outcome::Unknown(e),
        };
        let mut roots = BTreeSet::new();
        let mut errors = Vec::new();
        for file in changed {
            let selected = selects(&file.path) || file.old.as_deref().is_some_and(&selects);
            if !selected || !detect.contains_passes(&file.patch) {
                continue;
            }
            if !detect.manifest.is_empty() {
                let bytes = Self::changed_bytes(root, head, &file.path);
                match manifest_passes(&file.path, &bytes, &detect.manifest) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(e) => {
                        errors.push(e);
                        continue;
                    }
                }
            }
            roots.insert(parent_dir(&file.path).to_string());
        }
        Outcome::settle(roots, &errors)
    }

    // -------------------------------------------------------- health

    fn health(&self, detect: &Detect, earlier: &[Detected]) -> Outcome {
        let (entries, window, threshold) = match detect.measure() {
            Err(e) => return Outcome::Unknown(e.to_string()),
            Ok(Measure::CommitsPerFile { days, min }) => {
                return self.commits_per_file(detect, days, min);
            }
            Ok(Measure::Count {
                entries,
                window,
                threshold,
            }) => (entries, window, threshold),
        };
        let counted = match window {
            None => self.count_at_head(entries, threshold, earlier),
            Some(days) => self.count_in_window(entries, days, threshold, earlier),
        };
        let Some(per_kloc_source) = detect.test_lines else {
            return counted;
        };
        let test_files = match &self.test_files {
            Ok(globs) => globs,
            Err(e) => return Outcome::Unknown(e.clone()),
        };
        // `counted` already carries the reason of an entry whose stack is unknown.
        let (live, _) = Self::live_entries(entries, earlier);
        let measured = match self.stack_lines(&live, window, test_files) {
            Ok(measured) => measured,
            Err(e) => return counted.or(Outcome::Unknown(e)),
        };
        let mut roots = BTreeSet::new();
        for ((_, stack_roots), lines) in live.iter().zip(&measured) {
            let growing = window.is_none() || lines.production > 0;
            if !growing || !lines.reach(per_kloc_source) {
                continue;
            }
            match stack_roots {
                Some(r) => roots.extend(r.iter().cloned()),
                None => {
                    let held = lines.tests.iter().filter(|(_, n)| **n > 0);
                    roots.extend(held.map(|(dir, _)| dir.clone()));
                }
            }
        }
        let mut outcome = counted.or(Outcome::settle(roots, &[]));
        if let Outcome::True { evidence, .. } = &mut outcome {
            evidence.extend(live.iter().zip(&measured).map(|((entry, _), lines)| {
                let (stack, tests) = (&entry.stack, lines.test_lines());
                let production = lines.production;
                match window {
                    None => format!(
                        "{stack}: {tests} test lines, {production} production lines at HEAD"
                    ),
                    Some(days) => format!(
                        "{stack}: {tests:+} net test lines, {production:+} net production lines \
                         in {days} days"
                    ),
                }
            }));
        }
        outcome
    }

    /// Each live entry's test and production lines at HEAD, or with a window
    /// their net growth since the newest first-parent commit older than it. A
    /// merged side branch's commit may lack older mainline work, which would
    /// then count as growth.
    fn stack_lines(
        &self,
        live: &[LiveEntry<'_>],
        window: Option<i64>,
        test_files: &GlobSet,
    ) -> Result<Vec<StackLines>, String> {
        if live.is_empty() {
            return Ok(Vec::new());
        }
        let at_head = self.tree_lines("HEAD", live, test_files)?;
        let Some(cutoff) = window.and_then(window_cutoff) else {
            return Ok(at_head);
        };
        // `--min-age` keeps commits at its second too, which the window holds.
        let found = git_output(
            git(self.root).args([
                "rev-list",
                "-1",
                "--first-parent",
                &format!("--min-age={}", cutoff - 1),
                "HEAD",
            ]),
            "git rev-list",
        )?;
        let start = String::from_utf8_lossy(&found).trim().to_string();
        if start.is_empty() {
            return Ok(at_head);
        }
        let before = self.tree_lines(&start, live, test_files)?;
        Ok(at_head
            .into_iter()
            .zip(before)
            .map(|(now, then)| now.since(then))
            .collect())
    }

    fn tree_lines(
        &self,
        rev: &str,
        live: &[LiveEntry<'_>],
        test_files: &GlobSet,
    ) -> Result<Vec<StackLines>, String> {
        let files = read_tree(self.root, rev, |path| {
            live.iter().any(|(entry, _)| entry.files.is_match(path))
        })?;
        let mut stacks = vec![StackLines::default(); live.len()];
        for (path, bytes) in &files {
            for ((entry, _), lines) in live.iter().zip(&mut stacks) {
                if entry.files.is_match(path) {
                    lines.add(path, bytes, test_files);
                }
            }
        }
        Ok(stacks)
    }

    /// The entries whose stack is true, plus the reasons any entry could not
    /// be evaluated.
    fn live_entries<'e>(
        entries: &'e [CountEntry],
        earlier: &'e [Detected],
    ) -> (Vec<LiveEntry<'e>>, Vec<String>) {
        let mut live = Vec::new();
        let mut errors = Vec::new();
        for entry in entries {
            if entry.stack == "*" {
                live.push((entry, None));
                continue;
            }
            match earlier
                .iter()
                .find(|d| d.name == entry.stack && d.kind == SignalKind::Stack)
                .map(|d| &d.outcome)
            {
                Some(Outcome::True { roots, .. }) => live.push((entry, Some(roots.as_slice()))),
                Some(Outcome::False) => {}
                Some(Outcome::Unknown(reason)) => {
                    errors.push(format!("stack `{}` is unknown: {reason}", entry.stack));
                }
                None => errors.push(format!("`count.{}` names no stack signal", entry.stack)),
            }
        }
        (live, errors)
    }

    fn count_at_head(
        &self,
        entries: &[CountEntry],
        threshold: &Threshold,
        earlier: &[Detected],
    ) -> Outcome {
        let tracked = match self.tracked() {
            Ok(t) => t,
            Err(e) => return Outcome::Unknown(e),
        };
        let (live, mut errors) = Self::live_entries(entries, earlier);
        let mut roots = BTreeSet::new();
        for (entry, stack_roots) in live {
            let mut measure = 0i64;
            let mut lines = 0i64;
            let mut contributed = BTreeSet::new();
            for path in tracked.iter().filter(|p| entry.files.is_match(p.as_str())) {
                let bytes = match fs::read(self.root.join(path)) {
                    Ok(b) => b,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(e) => {
                        errors.push(format!("{path}: {e}"));
                        continue;
                    }
                };
                lines += line_count(&bytes);
                let found: i64 = bytes
                    .split(|&b| b == b'\n')
                    .map(|line| entry.occurrences(line))
                    .sum();
                if found > 0 {
                    contributed.insert(parent_dir(path).to_string());
                }
                measure += found;
            }
            if threshold.reached(measure, lines) {
                match stack_roots {
                    Some(r) => roots.extend(r.iter().cloned()),
                    None => roots.extend(contributed),
                }
            }
        }
        Outcome::settle(roots, &errors)
    }

    fn count_in_window(
        &self,
        entries: &[CountEntry],
        days: i64,
        threshold: &Threshold,
        earlier: &[Detected],
    ) -> Outcome {
        let (live, errors) = Self::live_entries(entries, earlier);
        if live.is_empty() {
            return Outcome::settle(BTreeSet::new(), &errors);
        }
        let patch = match git_output(
            git(self.root)
                .args([
                    "log",
                    "--no-merges",
                    "--format=",
                    "--no-show-signature",
                    "-p",
                    "-U0",
                    "--no-renames",
                ])
                .args(PATCH_FORMAT)
                .args(window_filter(days)),
            "git log -p",
        ) {
            Ok(p) => p,
            Err(e) => return Outcome::Unknown(e),
        };
        // Per live entry: net occurrences, lines added, contributing dirs.
        let mut tallies: Vec<(i64, i64, BTreeSet<String>)> =
            vec![(0, 0, BTreeSet::new()); live.len()];
        let mut selected: HashMap<String, Vec<usize>> = HashMap::new();
        walk_patch(&patch, |file, line| {
            let picks = selected.entry(file.to_string()).or_insert_with(|| {
                live.iter()
                    .enumerate()
                    .filter(|(_, (e, _))| e.files.is_match(file))
                    .map(|(i, _)| i)
                    .collect()
            });
            for &i in picks.iter() {
                let (entry, _) = live[i];
                let tally = &mut tallies[i];
                match line {
                    PatchLine::Added(text) => {
                        let found = entry.occurrences(text);
                        tally.0 += found;
                        tally.1 += 1;
                        if found > 0 {
                            tally.2.insert(parent_dir(file).to_string());
                        }
                    }
                    PatchLine::Removed(text) => tally.0 -= entry.occurrences(text),
                }
            }
        });
        let mut roots = BTreeSet::new();
        for ((_, stack_roots), (measure, added, contributed)) in live.iter().zip(tallies) {
            if threshold.reached(measure, added) {
                match stack_roots {
                    Some(r) => roots.extend(r.iter().cloned()),
                    None => roots.extend(contributed),
                }
            }
        }
        Outcome::settle(roots, &errors)
    }

    /// Commits in the window touching each tracked file in the run's scope
    /// that the `files` globs select; `contains` filters the commits by
    /// subject line. The files that reach the threshold are the evidence, most
    /// commits first.
    fn commits_per_file(&self, detect: &Detect, days: i64, min: i64) -> Outcome {
        let tracked: BTreeSet<&str> = match self.tracked() {
            Ok(t) => t.iter().map(String::as_str).collect(),
            Err(e) => return Outcome::Unknown(e),
        };
        let log = match git_output(
            git(self.root)
                .args([
                    "log",
                    "--no-merges",
                    "--name-only",
                    "--no-renames",
                    "--no-show-signature",
                    "--format=%x1e%s",
                ])
                .args(window_filter(days))
                .arg("--")
                .args(self.pathspecs()),
            "git log --name-only",
        ) {
            Ok(l) => l,
            Err(e) => return Outcome::Unknown(e),
        };
        let mut commits: BTreeMap<String, i64> = BTreeMap::new();
        for record in log.split(|&b| b == 0x1e).filter(|r| !r.is_empty()) {
            let mut lines = record
                .split(|&b| b == b'\n')
                .map(|l| l.strip_suffix(b"\r").unwrap_or(l));
            let subject = lines.next().unwrap_or_default();
            if !detect.contains_passes(subject) {
                continue;
            }
            let files: BTreeSet<String> = lines
                .filter(|l| !l.is_empty())
                .map(|l| String::from_utf8_lossy(l).into_owned())
                .filter(|p| tracked.contains(p.as_str()) && detect.selects(p))
                .collect();
            for path in files {
                *commits.entry(path).or_default() += 1;
            }
        }
        let mut hot: Vec<(String, i64)> = commits.into_iter().filter(|(_, n)| *n >= min).collect();
        if hot.is_empty() {
            return Outcome::False;
        }
        hot.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        Outcome::True {
            roots: hot
                .iter()
                .map(|(p, _)| parent_dir(p).to_string())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect(),
            evidence: hot.into_iter().map(|(p, _)| p).collect(),
        }
    }
}

/// Whether any `manifest` key path exists in the file, read as TOML or JSON
/// by extension. A file of any other type never passes; one that does not
/// parse is an error.
fn manifest_passes(path: &str, bytes: &[u8], keys: &[Vec<String>]) -> Result<bool, String> {
    if keys.is_empty() {
        return Ok(true);
    }
    let text = String::from_utf8_lossy(bytes);
    let text = strip_bom(&text);
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".toml") {
        let doc: Table =
            toml::from_str(text).map_err(|e| format!("{path} does not parse as TOML: {e}"))?;
        Ok(keys.iter().any(|key| {
            let mut node = doc.get(&key[0]);
            for seg in &key[1..] {
                node = node.and_then(|n| n.as_table()).and_then(|t| t.get(seg));
            }
            node.is_some()
        }))
    } else if lower.ends_with(".json") {
        let doc: JsonValue = serde_json::from_str(text)
            .map_err(|e| format!("{path} does not parse as JSON: {e}"))?;
        Ok(keys.iter().any(|key| {
            key.iter()
                .try_fold(&doc, |node, seg| node.get(seg.as_str()))
                .is_some()
        }))
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lines_of_rust_modules_end_at_their_closing_brace() {
        let measured = |source: &str| rust_test_module_lines(source.as_bytes());

        let code = "fn a() {}\n";
        let module =
            "#[cfg(test)]\n#[allow(dead_code)]\npub(crate) mod tests {\n    fn b() {}\n}\n";
        assert_eq!(measured(&format!("{code}{module}{code}")), 5);
        assert_eq!(measured(&format!("{module}{code}{module}")), 10);
        assert_eq!(measured(&module.replace('\n', "\r\n")), 5);

        for body in [
            "let s = \"}\\\"}\";",
            "let s = r#\"\n}\n\"}\"#;",
            "let c = ['}', '\\'', '\"', '\u{e9}'];",
            "fn f<'a>(s: &'a str) {} // }",
            "/* } /* } */ } */",
            "let r#type = b'}';",
        ] {
            let source = format!("#[cfg(test)]\nmod t {{\n{body}\n}}\n{code}");
            let expected = 4 + i64::try_from(body.matches('\n').count()).unwrap();
            assert_eq!(measured(&source), expected, "{source}");
        }

        for source in [
            "#[cfg(test)]\nmod tests;\nfn a() {}\n",
            "#[cfg(test)]\nuse helper;\nmod real {\n}\n",
            "#[cfg(test)]\nfn helper() {\n}\n",
            "#[cfg(not(test))]\nmod real {\n}\n",
            "// #[cfg(test)]\nmod real {\n}\n",
            "const S: &str = \"#[cfg(test)] mod t { }\";\n",
        ] {
            assert_eq!(measured(source), 0, "{source}");
        }
    }

    /// `run start` and the catalogue drift check keep an uncompilable pattern
    /// out of new runs, so only a legacy store reaches this branch.
    #[test]
    fn uncompilable_contains_pattern_is_recorded_unknown_with_its_reason() {
        let table: Table = toml::from_str(r#"contains = ["ok", "(unclosed"]"#).unwrap();
        let reason = Detect::parse(&table)
            .err()
            .expect("parse must fail")
            .to_string();
        assert!(
            reason.starts_with(r#"`contains` pattern "(unclosed" does not compile: "#),
            "reason must name the pattern: {reason}"
        );

        let detected = Detected {
            name: "legacy".to_string(),
            kind: SignalKind::Stack,
            outcome: Outcome::Unknown(reason.clone()),
        };
        let signal = detected.signal().expect("an unknown outcome is recorded");
        assert_eq!(signal.source, UNKNOWN);
        assert!(signal.roots.is_empty());
        assert_eq!(signal.evidence, vec![reason]);
    }
}
