//! What the tooling knows about a test runner or a format, lint or type-check
//! tool: which one a command runs and how it is scoped and narrowed, the
//! facts its log holds, and how a failed run is rerun narrowly. One file per
//! family holds the facts; this file holds the types and the dispatch.
//!
//! The module runs no command and reads no flow store.

// The gate list, the list runner and the audits call into this module one by
// one; until each does, some of it has no caller.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::iter::Peekable;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::str::CharIndices;
use std::sync::LazyLock;

use globset::{Glob, GlobMatcher};
use regex::Regex;

use crate::gates_config::{GatesConfig, Tier};

mod cargo;
mod cheap;
mod dotnet;
mod js;
mod python;
mod report;
mod rerun;

pub(crate) use dotnet::{
    Qualified, assemblies_path, assembly_name, proves_by_qualified_name, qualified_path,
    read_qualified, reports_cover_log,
};
pub(crate) use report::ReportError;
pub(crate) use rerun::fill_rerun;

use report::ReportCase;

/// The adapters, in the order a log with no runner is read: the summary
/// pieces of each come in this order, as the shell extractor printed them.
static ADAPTERS: [&(dyn Adapter + Sync); 4] =
    [&cargo::Cargo, &js::Js, &python::Python, &dotnet::Dotnet];

/// What one family of runners knows. A stub family answers nothing.
trait Adapter {
    /// The runner ids this family owns.
    fn runners(&self) -> &'static [&'static str];

    fn recognise(&self, command: &Command) -> Option<Recognised>;

    /// Whether `recognised`, a run of one of this family's runners, is
    /// narrowed to tests its selection names. `wrapped` is a run read from
    /// the words a `[[gate]]` entry's wrapper passes on, whose targets the
    /// wrapper picks.
    fn names_tests(&self, recognised: &Recognised, wrapped: bool) -> bool;

    /// Whether `line`, trimmed of ASCII whitespace, only reports a passing
    /// test.
    fn is_pass_line(&self, line: &[u8]) -> bool;

    /// The summary pieces of a log, in the order the extractor joins them.
    fn summary(&self, _lines: &[&str]) -> Vec<String> {
        Vec::new()
    }

    fn failed_ids(&self, _lines: &[&str]) -> Vec<TestId> {
        Vec::new()
    }

    fn passed_ids(&self, _lines: &[&str]) -> Vec<TestId> {
        Vec::new()
    }

    fn is_flaky_marker(&self, _line: &str) -> bool {
        false
    }

    /// Whether a run of `runner` takes a build lock other runs share.
    fn shares_build_lock(&self, _runner: &str) -> bool {
        false
    }

    /// The arguments that make `runner` write its ids to a report.
    fn report(&self, _runner: &str) -> Option<ReportSpec> {
        None
    }

    /// The ids of a `runner` report's cases, in the form the runner's log
    /// names them; none when the family maps no report of that runner.
    fn report_ids(
        &self,
        _runner: &str,
        _cases: &[ReportCase],
        _root: Option<&str>,
    ) -> Option<ReportIds> {
        None
    }

    /// The pattern over test ids that `check` selects as a narrowed run of
    /// `gate`. `extra` is the check's words after the gate's text, when the
    /// check is the gate followed by more words.
    fn narrows(
        &self,
        _check: &Recognised,
        _gate: &Recognised,
        _extra: Option<&[String]>,
    ) -> Option<Pattern> {
        None
    }

    fn default_rerun(&self, _recognised: &Recognised) -> Option<String> {
        None
    }

    /// The arguments that rerun `runner` over the failed ids alone, in the
    /// placeholders `fill_rerun` fills, as they follow the runner's own words
    /// when nothing in its command is known; none when it has no such form.
    fn rerun_args(&self, _runner: &str) -> Option<String> {
        None
    }

    /// Where `recognised`'s relative paths resolve and the root of the
    /// workspace it runs in, given `base`, the repo-relative directory it
    /// runs from; none when the command is not this family's.
    fn path_scope(&self, _recognised: &Recognised, _base: &str, _root: &Path) -> Option<PathScope> {
        None
    }
}

fn adapter_for(runner: &str) -> Option<&'static (dyn Adapter + Sync)> {
    ADAPTERS
        .iter()
        .copied()
        .find(|adapter| adapter.runners().contains(&runner))
}

/// A command split into shell words, quotes removed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Command {
    /// The directory of a leading `cd <dir> &&`.
    pub(crate) cd: Option<String>,
    /// Leading `NAME=value` words.
    pub(crate) env: Vec<String>,
    /// The words after the `cd` prefix and the assignments, up to the first
    /// operator or redirect.
    pub(crate) words: Vec<String>,
    /// No operator or redirect follows the `cd` prefix other than `2>&1`, and
    /// no word holds an expansion, so the words are exactly what runs.
    pub(crate) plain: bool,
    /// The byte offset in the text where the words end.
    run_end: usize,
    /// The directory the command starts in before any `cd`, the repo root a
    /// caller passes; none reads the process's current directory.
    pub(crate) root: Option<PathBuf>,
}

/// The arguments a runner needs to write a report of its ids, and the format
/// that report takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReportSpec {
    pub(crate) args: String,
    pub(crate) format: ReportFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReportFormat {
    Junit,
    Trx,
    VitestJson,
    /// The ids are in the runner's console log, which `parse_log` reads; no
    /// report file is written.
    Console,
}

impl ReportFormat {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            ReportFormat::Junit => "junit",
            ReportFormat::Trx => "trx",
            ReportFormat::VitestJson => "vitest-json",
            ReportFormat::Console => "console",
        }
    }

    /// The format `as_str` spells as `text`.
    pub(crate) fn parse(text: &str) -> Option<ReportFormat> {
        [
            ReportFormat::Junit,
            ReportFormat::Trx,
            ReportFormat::VitestJson,
            ReportFormat::Console,
        ]
        .into_iter()
        .find(|format| format.as_str() == text)
    }
}

/// The ids a report's cases give, each list sorted and unique; a skipped case
/// is in neither.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ReportIds {
    pub(crate) passed: Vec<String>,
    pub(crate) failed: Vec<String>,
}

/// What one read of a report gives: its ids as its runner names them, none
/// when the runner's adapter maps no report of that runner, and the summed
/// duration of its failed cases, none when no failed case gives one.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ReportRead {
    pub(crate) ids: Option<ReportIds>,
    pub(crate) failed_duration_s: Option<f64>,
}

/// The passed and failed ids of the `format` report at `path`, mapped by the
/// adapter that owns `runner`; `root` is the directory a report's absolute
/// file paths are made relative to. None, with nothing read, for a console
/// report or a runner no adapter owns, and none when the adapter maps no
/// report of that runner. A report that cannot be read is an error.
pub(crate) fn read_report_ids(
    runner: &str,
    path: &Path,
    format: ReportFormat,
    root: Option<&str>,
) -> Result<Option<ReportIds>, ReportError> {
    Ok(read_report_facts(runner, path, format, root)?.ids)
}

/// [`read_report_ids`] and the report's failed duration, from one read of
/// the report; nothing is read, and both are none, where `read_report_ids`
/// reads nothing.
pub(crate) fn read_report_facts(
    runner: &str,
    path: &Path,
    format: ReportFormat,
    root: Option<&str>,
) -> Result<ReportRead, ReportError> {
    if format == ReportFormat::Console {
        return Ok(ReportRead::default());
    }
    let Some(adapter) = adapter_for(runner) else {
        return Ok(ReportRead::default());
    };
    let cases = report::read_report(path, format)?;
    Ok(ReportRead {
        ids: adapter.report_ids(runner, &cases, root),
        failed_duration_s: report::failed_duration(&cases),
    })
}

/// A report spec's arguments with `{report}` filled by `path`, `{report_dir}`
/// by its parent directory and `{report_name}` by its file name. A value is
/// single-quoted where the arguments leave it unquoted, and written so the
/// shell reads it back unchanged inside quotes; none when that cannot be
/// done, or when `path` is not UTF-8 or lacks the part a placeholder names.
pub(crate) fn fill_report_args(spec: &ReportSpec, path: &Path) -> Option<String> {
    #[derive(Clone, Copy, PartialEq)]
    enum Quote {
        None,
        Single,
        Double,
    }
    let text = path.to_str();
    let dir = || {
        let parent = path.parent()?.to_str()?;
        Some(if parent.is_empty() { "." } else { parent })
    };
    let name = || path.file_name()?.to_str();
    let args = spec.args.as_str();
    let mut out = String::with_capacity(args.len());
    let mut quote = Quote::None;
    let mut chars = args.char_indices();
    while let Some((at, c)) = chars.next() {
        let value = if c != '{' {
            None
        } else if args[at..].starts_with("{report}") {
            Some(("{report}", text?))
        } else if args[at..].starts_with("{report_dir}") {
            Some(("{report_dir}", dir()?))
        } else if args[at..].starts_with("{report_name}") {
            Some(("{report_name}", name()?))
        } else {
            None
        };
        if let Some((placeholder, value)) = value {
            match quote {
                Quote::None => out.push_str(&format!("'{}'", value.replace('\'', r"'\''"))),
                Quote::Single => out.push_str(&value.replace('\'', r"'\''")),
                Quote::Double => {
                    if value.contains(['$', '`', '"', '\\', '!']) {
                        return None;
                    }
                    out.push_str(value);
                }
            }
            for _ in 1..placeholder.len() {
                chars.next();
            }
            continue;
        }
        out.push(c);
        match (quote, c) {
            (Quote::None, '\'') => quote = Quote::Single,
            (Quote::None, '"') => quote = Quote::Double,
            (Quote::Single, '\'') | (Quote::Double, '"') => quote = Quote::None,
            (Quote::None | Quote::Double, '\\') => {
                if let Some((_, next)) = chars.next() {
                    out.push(next);
                }
            }
            _ => {}
        }
    }
    (quote == Quote::None).then_some(out)
}

/// Where a command runs and over what. Two runs of one runner with equal
/// scopes run the same tests when neither narrows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scope {
    pub(crate) cd: Option<String>,
    pub(crate) manifest_path: Option<String>,
    /// `-p` and `--package` values, sorted.
    pub(crate) packages: Vec<String>,
    pub(crate) cwd: Option<String>,
    pub(crate) paths: Vec<String>,
    /// Any other argument that can change what runs, such as a feature or a
    /// profile, as written.
    pub(crate) other: Vec<String>,
}

/// The words of a command that narrow its run, in order, with any `--` kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Selection {
    pub(crate) words: Vec<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct Recognised {
    /// A runner id such as `nextest`; none for a command that runs no test.
    pub(crate) runner: Option<String>,
    pub(crate) tier: Tier,
    pub(crate) scope: Scope,
    /// None for a whole run.
    pub(crate) selection: Option<Selection>,
    pub(crate) stops_early: bool,
    /// The arguments that make the run continue past a failure; none where
    /// the command carries an argument of its own that would conflict.
    pub(crate) run_all: Option<String>,
    /// False when the command shares a build lock with other runs.
    pub(crate) parallel_safe: bool,
    pub(crate) report: Option<ReportSpec>,
    /// Whether a `[[gate]]` entry of the gates config matched.
    pub(crate) configured: bool,
    /// Whether the command runs what an earlier build gate built: a `dotnet
    /// test --no-build`, or a command whose `[[gate]]` entry has `needs`.
    pub(crate) needs_build: bool,
    /// The parsed command, for a rerun built from it.
    pub(crate) command: Command,
}

impl Recognised {
    fn new(runner: Option<&str>, tier: Tier, command: &Command) -> Self {
        Recognised {
            runner: runner.map(str::to_string),
            tier,
            scope: Scope {
                cd: command.cd.as_deref().map(normal_dir),
                ..Scope::default()
            },
            selection: None,
            stops_early: false,
            run_all: None,
            parallel_safe: true,
            report: None,
            configured: false,
            needs_build: false,
            command: command.clone(),
        }
    }
}

/// What a test's id is made of. `binary` is the binary id a runner names it
/// under, when its log names one.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct TestId {
    pub(crate) name: String,
    pub(crate) binary: Option<String>,
}

impl TestId {
    fn named(name: &str) -> Self {
        TestId {
            name: name.to_string(),
            binary: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct LogFacts {
    /// The summary pieces joined with `; `; empty when the log has none.
    pub(crate) summary: String,
    /// Failed ids, sorted and unique.
    pub(crate) failed: Vec<String>,
    /// Passed ids, sorted and unique.
    pub(crate) passed: Vec<String>,
    pub(crate) flaky_markers: usize,
    /// Whether the summary counts at least one passed test.
    pub(crate) passed_any: bool,
    /// The repo-relative file paths the log names at a line, sorted; of rustc's
    /// own locations, only its errors' when it located one.
    pub(crate) paths: Vec<String>,
    /// For each id the log names under a binary id, those binary ids.
    pub(crate) binaries: BTreeMap<String, BTreeSet<String>>,
}

/// The Playwright and Go lines the shell extractor read with no runner given.
struct Generic;

impl Generic {
    fn summary(lines: &[&str]) -> Vec<String> {
        static COUNT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^ +[0-9]+ (passed|failed|flaky|skipped|did not run|interrupted)")
                .expect("valid regex")
        });
        lines
            .iter()
            .filter(|line| COUNT.is_match(line))
            .map(|line| (*line).to_string())
            .collect()
    }

    fn failed_ids(lines: &[&str]) -> Vec<TestId> {
        static HEADER: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ +[0-9]+ (failed|flaky) *$").expect("valid regex"));
        static OTHER: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ +[0-9]+ [a-z]").expect("valid regex"));
        static AT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"[^ ]+:[0-9]+:[0-9]+").expect("valid regex"));
        static COLUMN: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r":[0-9]+$").expect("valid regex"));
        static GO: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ *--- FAIL: ").expect("valid regex"));
        let mut ids = Vec::new();
        let mut listing = false;
        for line in lines {
            if HEADER.is_match(line) {
                listing = true;
                continue;
            }
            if OTHER.is_match(line) {
                listing = false;
            }
            if listing && let Some(found) = AT.find(line) {
                ids.push(TestId::named(&COLUMN.replace(found.as_str(), "")));
            }
        }
        ids.extend(
            lines
                .iter()
                .filter(|line| GO.is_match(line))
                .filter_map(|line| field(line, 2))
                .map(TestId::named),
        );
        ids
    }

    fn is_flaky_marker(line: &str) -> bool {
        static MARKER: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ +[0-9]+ flaky *$|[0-9]+ rerun").expect("valid regex"));
        MARKER.is_match(line)
    }
}

/// The adapters a log of `runner` is read with: its own family, or every
/// family when no runner is given or none owns it.
fn readers(runner: Option<&str>) -> Vec<&'static (dyn Adapter + Sync)> {
    match runner.and_then(adapter_for) {
        Some(adapter) => vec![adapter],
        None => ADAPTERS.to_vec(),
    }
}

/// The facts a gate command's log holds. With no runner, or one no adapter
/// owns, every format is tried and the Playwright and Go lines are read too.
pub(crate) fn parse_log(bytes: &[u8], runner: Option<&str>) -> LogFacts {
    let text = String::from_utf8_lossy(bytes);
    let lines = log_lines(&text);
    let every = runner.and_then(adapter_for).is_none();
    let adapters = readers(runner);

    let mut pieces: Vec<String> = Vec::new();
    let mut failed: BTreeSet<TestId> = BTreeSet::new();
    let mut passed: BTreeSet<TestId> = BTreeSet::new();
    for (index, adapter) in adapters.iter().enumerate() {
        pieces.extend(adapter.summary(&lines));
        if every && index == 0 {
            pieces.extend(Generic::summary(&lines));
        }
        failed.extend(adapter.failed_ids(&lines));
        passed.extend(adapter.passed_ids(&lines));
    }
    if every {
        failed.extend(Generic::failed_ids(&lines));
    }
    let flaky_markers = lines
        .iter()
        .filter(|line| {
            adapters.iter().any(|adapter| adapter.is_flaky_marker(line))
                || (every && Generic::is_flaky_marker(line))
        })
        .count();

    let summary = pieces
        .iter()
        .map(|piece| piece.trim_start_matches(' '))
        .collect::<Vec<_>>()
        .join("; ");
    let mut binaries: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for id in failed.iter().chain(&passed) {
        if let Some(binary) = &id.binary {
            binaries
                .entry(id.name.clone())
                .or_default()
                .insert(binary.clone());
        }
    }
    let names = |ids: &BTreeSet<TestId>| -> Vec<String> {
        ids.iter()
            .map(|id| id.name.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    LogFacts {
        passed_any: passed_any(&summary),
        summary,
        failed: names(&failed),
        passed: names(&passed),
        flaky_markers,
        paths: log_paths(&lines),
        binaries,
    }
}

/// The lines of a log, each less its trailing carriage returns, with no empty
/// line for a final newline.
fn log_lines(text: &str) -> Vec<&str> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    if body.is_empty() {
        return Vec::new();
    }
    body.split('\n')
        .map(|line| line.trim_end_matches('\r'))
        .collect()
}

/// The whitespace-separated field at `index`, as awk numbers from 1 less one.
fn field(line: &str, index: usize) -> Option<&str> {
    line.split_whitespace().nth(index)
}

/// Whether a summary counts a passing test, by the shell extractor's rule.
fn passed_any(summary: &str) -> bool {
    static PASSED: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(^|[^0-9])[1-9][0-9]* pass(ed)?([^a-z]|$)|succeeded: [1-9]")
            .expect("valid regex")
    });
    PASSED.is_match(summary)
}

/// Each relative file path a line names as `<path>:<line>`, less any `..`
/// component; absolute paths are outside the repository. Once a rustc error is
/// located at such a path, the locations rustc gives its notes, help, labels
/// and warnings are left out: they are not where the failure is.
fn log_paths(lines: &[&str]) -> Vec<String> {
    static AT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?:^|[\s'"(\[`])((?:[A-Za-z0-9_.-]+/)*[A-Za-z0-9_-][A-Za-z0-9_.-]*\.[A-Za-z0-9]+):[0-9]+"#)
            .expect("valid regex")
    });
    static DIAGNOSTIC: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(error|warning)(?:\[E[0-9]+\])?: ").expect("valid regex"));
    static CHILD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^(?:note|help): ").expect("valid regex"));
    static LOCATION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^ *(-->|:::) ").expect("valid regex"));

    #[derive(Clone, Copy)]
    enum Part {
        Error,
        Aside,
    }

    let mut paths = BTreeSet::new();
    let mut errors = BTreeSet::new();
    let mut asides = BTreeSet::new();
    // The part of a rustc diagnostic the line is under; a blank line ends one.
    let mut part: Option<Part> = None;
    for line in lines {
        if line.is_empty() {
            part = None;
        } else if let Some(opened) = DIAGNOSTIC.captures(line) {
            part = Some(if &opened[1] == "error" {
                Part::Error
            } else {
                Part::Aside
            });
        } else if part.is_some() && CHILD.is_match(line) {
            part = Some(Part::Aside);
        }
        let arrow = LOCATION.captures(line).map(|found| found.extract::<1>().1);
        let named = match (part, arrow) {
            (Some(Part::Error), Some(["-->"])) => &mut errors,
            (Some(_), Some(_)) => &mut asides,
            _ => &mut paths,
        };
        for capture in AT.captures_iter(line) {
            let path = &capture[1];
            if !path.split('/').any(|part| part == "..") {
                named.insert(path.to_string());
            }
        }
    }
    if errors.is_empty() {
        paths.append(&mut asides);
    }
    paths.append(&mut errors);
    paths.into_iter().collect()
}

/// `bytes` less the lines that only report a passing test, by the adapter of
/// `runner`, or by every adapter when none is given or none owns it. A suite's
/// passes would otherwise fill a kept tail and push its failure detail out.
pub(crate) fn without_passes(bytes: &[u8], runner: Option<&str>) -> Vec<u8> {
    let adapters = readers(runner);
    bytes
        .split_inclusive(|byte| *byte == b'\n')
        .filter(|line| {
            let line = line.trim_ascii();
            !adapters.iter().any(|adapter| adapter.is_pass_line(line))
        })
        .flatten()
        .copied()
        .collect()
}

/// What runs `command`: the gates config's first matching `[[gate]]` entry
/// when there is one, otherwise a test runner or a cheap tool known by the
/// command's words after any `cd <dir> &&` prefix.
pub(crate) fn recognise(command: &str, config: &GatesConfig) -> Option<Recognised> {
    recognise_at(command, config, None)
}

/// [`recognise`], with the command starting in `root` rather than the
/// process's current directory when one is given, so what a .NET run finds on
/// disk, its `global.json` and any solution, is read under that root.
pub(crate) fn recognise_at(
    command: &str,
    config: &GatesConfig,
    root: Option<&Path>,
) -> Option<Recognised> {
    let mut parsed = parse_command(command);
    parsed.root = root.map(Path::to_path_buf);
    if let Some(entry) = config.lookup(command) {
        let runner = entry.runner.as_deref();
        let adapter = runner.and_then(adapter_for);
        let tier = entry
            .tier
            .unwrap_or(if runner.is_some() || !entry.runners.is_empty() {
                Tier::Suite
            } else {
                Tier::Cheap
            });
        let mut recognised = Recognised::new(runner, tier, &parsed);
        recognised.configured = true;
        recognised.needs_build = !entry.needs.is_empty() || dotnet::skips_build(&parsed);
        recognised.scope.cwd = flag_value(&parsed.words, "--cwd").map(normal_dir);
        let shares = match (adapter, runner) {
            (Some(adapter), Some(runner)) => adapter.shares_build_lock(runner),
            _ => false,
        };
        recognised.parallel_safe = !entry.build_lock.unwrap_or(shares);
        recognised.report = adapter.zip(runner).and_then(|(a, r)| a.report(r));
        return Some(recognised);
    }
    ADAPTERS
        .iter()
        .find_map(|adapter| adapter.recognise(&parsed))
        .or_else(|| cheap::recognise(&parsed))
}

/// Whether `recognised`, a test run, is narrowed to tests its selection
/// names, as its runner's adapter reads the selection. `wrapped` is a run read
/// from the words a `[[gate]]` entry's wrapper passes on. A run of no tier
/// suite, or of a runner no adapter owns, names none.
pub(crate) fn names_tests(recognised: &Recognised, wrapped: bool) -> bool {
    recognised.tier == Tier::Suite
        && recognised
            .runner
            .as_deref()
            .and_then(adapter_for)
            .is_some_and(|adapter| adapter.names_tests(recognised, wrapped))
}

/// How a family's selection words name tests, read by [`selection_names`].
pub(super) struct Naming {
    /// Valued flags whose value picks a target, a shard or the tests to leave
    /// out, so names no test the run is narrowed to.
    pub(super) not_naming: &'static [&'static str],
    /// Filterset flags, whose value names a test only through `test(`.
    pub(super) filtersets: &'static [&'static str],
    /// The prefix of flags whose following words, up to the next flag or a
    /// `--`, are tests left out.
    pub(super) excluding: Option<&'static str>,
}

/// A valued flag whose value names tests, with the check that reads a value
/// of it as leaving tests out instead, so naming none.
pub(super) type Negation = (&'static str, fn(&str) -> bool);

/// Whether a selection's words name a test under `naming`: a word that is no
/// flag, no value of a `not_naming` flag and no word an `excluding` flag
/// leaves out, or a filterset value that [`filterset_names`] reads as naming.
pub(super) fn selection_names(words: &[String], naming: &Naming) -> bool {
    selection_names_unless(words, naming, &[])
}

/// [`selection_names`], with the value of each flag `negations` names read as
/// naming a test unless its check finds it negated.
pub(super) fn selection_names_unless(
    words: &[String],
    naming: &Naming,
    negations: &[Negation],
) -> bool {
    let mut iter = words.iter();
    let mut excluding = false;
    while let Some(word) = iter.next() {
        if word == "--" {
            excluding = false;
            continue;
        }
        if !word.starts_with('-') || word == "-" {
            if !excluding {
                return true;
            }
            continue;
        }
        let (name, inline) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value.to_string())),
            None => match word.strip_prefix("-E").filter(|v| !v.is_empty()) {
                Some(value) if !word.starts_with("--") && naming.filtersets.contains(&"-E") => {
                    ("-E", Some(value.to_string()))
                }
                _ => (word.as_str(), None),
            },
        };
        excluding = naming
            .excluding
            .is_some_and(|prefix| name.starts_with(prefix));
        if let Some((_, negated)) = negations.iter().find(|(flag, _)| *flag == name) {
            let value = inline.or_else(|| iter.next().cloned());
            if value.is_some_and(|value| !negated(&value)) {
                return true;
            }
        } else if naming.filtersets.contains(&name) {
            let value = inline.or_else(|| iter.next().cloned());
            if value.is_some_and(|value| filterset_names(&value)) {
                return true;
            }
        } else if naming.not_naming.contains(&name) && inline.is_none() {
            iter.next();
        }
    }
    false
}

/// Whether a filterset narrows a run to tests it names: it holds a `test`
/// predicate, and outside every predicate's argument no `not` or `!`, no set
/// difference `-`, and no union (`|`, `+`, `or`) beside a predicate other
/// than `test`, any of which can widen it to most of the suite.
fn filterset_names(value: &str) -> bool {
    let mut skeleton = String::new();
    let mut predicates: Vec<String> = Vec::new();
    let mut ident = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c.is_ascii_alphanumeric() || c == '_' {
            ident.push(c);
            continue;
        }
        if c == '(' && !ident.is_empty() && !matches!(ident.as_str(), "not" | "and" | "or") {
            predicates.push(std::mem::take(&mut ident));
            let mut depth = 1;
            for inner in chars.by_ref() {
                match inner {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
            }
            skeleton.push_str(" p ");
            continue;
        }
        skeleton.push_str(&std::mem::take(&mut ident));
        skeleton.push(if c == '(' || c == ')' { ' ' } else { c });
    }
    skeleton.push_str(&ident);
    let words: Vec<&str> = skeleton.split_whitespace().collect();
    let negated = words.contains(&"not") || skeleton.contains('!');
    let difference = skeleton.contains('-');
    let union = words.contains(&"or") || skeleton.contains(['|', '+']);
    predicates.iter().any(|p| p == "test")
        && !negated
        && !difference
        && !(union && predicates.iter().any(|p| p != "test"))
}

/// The words of `recognised`'s selection; none for a whole run.
pub(super) fn selection_words(recognised: &Recognised) -> &[String] {
    recognised.selection.as_ref().map_or(&[], |s| &s.words)
}

/// The gates of `gates` that build what `command` runs, in `gates` order: the
/// ones its `[[gate]]` entry's `needs` names, else, for a `dotnet test
/// --no-build`, each dotnet `build` or `msbuild` gate before it, or every one
/// when `command` is not itself a gate. Never `command` itself.
pub(crate) fn build_gates(command: &str, gates: &[String], config: &GatesConfig) -> Vec<String> {
    let parsed = parse_command(command);
    let earlier = gates
        .iter()
        .position(|gate| gate == command)
        .unwrap_or(gates.len());
    let builds: Vec<&String> = match config.lookup(command) {
        Some(entry) if !entry.needs.is_empty() => gates
            .iter()
            .filter(|gate| entry.needs.contains(gate))
            .collect(),
        _ if dotnet::skips_build(&parsed) => gates[..earlier]
            .iter()
            .filter(|gate| dotnet::is_build(&parse_command(gate)))
            .collect(),
        _ => Vec::new(),
    };
    builds
        .into_iter()
        .filter(|gate| *gate != command)
        .cloned()
        .collect()
}

/// Where a command's paths resolve, both directories repo-relative and the
/// repository root written `""`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PathScope {
    /// The directory the relative paths of the command's log resolve
    /// against.
    pub(crate) dir: String,
    /// The root of the workspace the command's member belongs to.
    pub(crate) workspace_root: String,
}

/// Where `command`'s paths resolve under the repository at `root`. Its base
/// is its `cd` or `--cwd` directory, or for a command nothing recognises its
/// `cd` directory, else the repository root; the family that owns the command
/// then says its scope and workspace root, and with no owner both are the
/// base.
pub(crate) fn path_scope(command: &str, config: &GatesConfig, root: &Path) -> PathScope {
    let recognised = recognise(command, config)
        .unwrap_or_else(|| Recognised::new(None, Tier::Cheap, &parse_command(command)));
    let scope = &recognised.scope;
    let base = scope
        .cd
        .as_deref()
        .or(scope.cwd.as_deref())
        .and_then(|dir| join_rel("", dir))
        .unwrap_or_default();
    ADAPTERS
        .iter()
        .find_map(|adapter| adapter.path_scope(&recognised, &base, root))
        .unwrap_or_else(|| PathScope {
            dir: base.clone(),
            workspace_root: base,
        })
}

/// The nearest directory from the repo-relative `dir` up to the repository
/// root for which `declares` holds; none when no such directory does.
fn nearest_up(dir: &str, mut declares: impl FnMut(&str) -> bool) -> Option<String> {
    let mut dir = dir.to_string();
    loop {
        if declares(&dir) {
            return Some(dir);
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir
            .rsplit_once('/')
            .map_or(String::new(), |(up, _)| up.to_string());
    }
}

/// `path` joined under the repo-relative `dir`, `.` and `..` resolved; none
/// for an absolute path or one that leaves the repository.
pub(crate) fn join_rel(dir: &str, path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    if path.starts_with('/') || path.get(1..2) == Some(":") {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in dir.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// The pattern over test ids that `check` selects when it is a narrowed run
/// of `gate`: the same runner and scope, or `gate` followed by more words.
/// None when either is not a recognised suite, when `check` holds a shell
/// operator or an expansion past its `cd` prefix, or when its selection has
/// no documented meaning.
pub(crate) fn narrows(check: &str, gate: &str, config: &GatesConfig) -> Option<Pattern> {
    narrows_through(check, gate, config).map(|(pattern, _)| pattern)
}

/// [`narrows`], with the inner runner whose ids the pattern is judged over
/// when `gate` is a wrapper the gates config declares `runners` for. A
/// wrapper narrows only a check its own runner recognises whose command one
/// of those runners of the same id matches, as that runner's whole run
/// narrowed by the check's selection.
pub(crate) fn narrows_through(
    check: &str,
    gate: &str,
    config: &GatesConfig,
) -> Option<(Pattern, Option<String>)> {
    narrows_through_at(check, gate, config, None)
}

/// [`narrows_through`], with both commands starting in `root` when one is
/// given rather than in the process's current directory.
pub(crate) fn narrows_through_at(
    check: &str,
    gate: &str,
    config: &GatesConfig,
    root: Option<&Path>,
) -> Option<(Pattern, Option<String>)> {
    if !parse_command(check).plain {
        return None;
    }
    if is_wrapper(gate, config) {
        let (check_rec, whole_rec) = wrapped_pair(check, gate, config, root)?;
        let runner = check_rec.runner.clone()?;
        let pattern = adapter_for(&runner)?.narrows(&check_rec, &whole_rec, None)?;
        return Some((pattern, Some(runner)));
    }
    narrows_direct(check, gate, config, root).map(|pattern| (pattern, None))
}

/// Whether `gate` is a wrapper the gates config declares `runners` for.
fn is_wrapper(gate: &str, config: &GatesConfig) -> bool {
    config
        .lookup(gate)
        .is_some_and(|entry| !entry.runners.is_empty())
}

/// The plain `check` and its inner runner's whole run, both recognised from
/// `root`, when `gate` is a wrapper one of whose `runners` of the check's own
/// runner id matches the check; none otherwise.
fn wrapped_pair(
    check: &str,
    gate: &str,
    config: &GatesConfig,
    root: Option<&Path>,
) -> Option<(Recognised, Recognised)> {
    let entry = config
        .lookup(gate)
        .filter(|entry| !entry.runners.is_empty())?;
    let check_rec = recognise_at(check, config, root)?;
    if !check_rec.command.plain || check_rec.configured || check_rec.tier != Tier::Suite {
        return None;
    }
    let runner = check_rec.runner.clone()?;
    entry
        .runners
        .iter()
        .find(|inner| inner.runner == runner && inner.matches(check))?;
    let whole = Command {
        words: whole_words(&check_rec),
        ..check_rec.command.clone()
    };
    let whole_rec = adapter_for(&runner)?.recognise(&whole).filter(|rec| {
        rec.selection.is_none()
            && rec.scope.paths.is_empty()
            && rec.runner.as_deref() == Some(&runner)
    })?;
    Some((check_rec, whole_rec))
}

/// The words of `check` as a run of its whole suite: less its selection's
/// words, taken out in order, and less each word naming one of its scope's
/// paths.
fn whole_words(check: &Recognised) -> Vec<String> {
    let selection: &[String] = check.selection.as_ref().map_or(&[], |s| &s.words);
    let mut pending = selection.iter().peekable();
    check
        .command
        .words
        .iter()
        .filter(|word| {
            if pending.peek() == Some(word) {
                pending.next();
                return false;
            }
            !check.scope.paths.contains(&normal_dir(word))
        })
        .cloned()
        .collect()
}

/// The format a report of `runner` takes when the runner itself writes one;
/// none for a runner no adapter owns or whose ids are read from its log.
pub(crate) fn report_format(runner: &str) -> Option<ReportFormat> {
    adapter_for(runner)?
        .report(runner)
        .map(|spec| spec.format)
        .filter(|format| *format != ReportFormat::Console)
}

/// The pattern of a `check` with no shell operator, as a narrowed run of a
/// `gate` that is not a wrapper.
fn narrows_direct(
    check: &str,
    gate: &str,
    config: &GatesConfig,
    root: Option<&Path>,
) -> Option<Pattern> {
    let check_rec = recognise_at(check, config, root)?;
    let gate_rec = recognise_at(gate, config, root)?;
    if check_rec.tier != Tier::Suite || gate_rec.tier != Tier::Suite {
        return None;
    }
    let runner = check_rec.runner.as_deref()?;
    if gate_rec.runner.as_deref() != Some(runner) {
        return None;
    }
    let extra: Option<Vec<String>> = check
        .strip_prefix(gate)
        .filter(|rest| rest.starts_with(' '))
        .map(|rest| parse_command(rest).words);
    adapter_for(runner)?.narrows(&check_rec, &gate_rec, extra.as_deref())
}

/// The assemblies one of which a .NET `check` must find among its covering
/// `gate`'s reports to be proved there, when it runs one project under the
/// gate's solution; none for any other pair. Through a wrapper the solution is
/// the one its inner runner's whole run covers, as [`narrows_through_at`]
/// reads it. Both commands start in `root` when one is given.
pub(crate) fn project_assemblies(
    check: &str,
    gate: &str,
    config: &GatesConfig,
    root: Option<&Path>,
) -> Option<Vec<String>> {
    if is_wrapper(gate, config) {
        let (check, whole) = wrapped_pair(check, gate, config, root)?;
        return dotnet::project_under_solution(&check, &whole);
    }
    let check = recognise_at(check, config, root)?;
    let gate = recognise_at(gate, config, root)?;
    dotnet::project_under_solution(&check, &gate)
}

/// The runner's own narrow rerun template for a recognised suite, in the
/// placeholders `fill_rerun` fills.
pub(crate) fn default_rerun(recognised: &Recognised) -> Option<String> {
    let runner = recognised.runner.as_deref()?;
    if !recognised.command.plain {
        return None;
    }
    adapter_for(runner)?.default_rerun(recognised)
}

/// The arguments that rerun `runner` over the failed ids alone, in the
/// placeholders `fill_rerun` fills, for a command whose words the runner
/// module cannot read, such as one a `[[gate]]` entry wraps.
pub(crate) fn rerun_args(runner: &str) -> Option<String> {
    adapter_for(runner)?.rerun_args(runner)
}

/// `command` with its runner's run-everything arguments inserted before any
/// ` -- `, or at the end of its words; none when it does not stop early or
/// its runner has no such arguments.
pub(crate) fn with_run_all(command: &str, recognised: &Recognised) -> Option<String> {
    if !recognised.stops_early {
        return None;
    }
    let args = recognised.run_all.as_deref()?;
    let parsed = parse_command(command);
    let head = &command[..parsed.run_end];
    let at = head.find(" -- ").unwrap_or(head.trim_end().len());
    Some(format!("{} {args}{}", &command[..at], &command[at..]))
}

/// A set of test ids, as a nextest filterset spells one: a name matcher over
/// a test's name, binary, package or file, joined by `&` and `|`.
#[derive(Clone, Debug)]
pub(crate) enum Pattern {
    Leaf(Field, Matcher),
    And(Box<Pattern>, Box<Pattern>),
    Or(Box<Pattern>, Box<Pattern>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Name,
    Binary,
    Package,
    File,
    /// A .NET test's fully qualified name, read from a report's test
    /// definitions; no display name answers it.
    Qualified,
}

impl Field {
    fn word(self) -> &'static str {
        match self {
            Field::Name => "test",
            Field::Binary => "binary",
            Field::Package => "package",
            Field::File => "file",
            Field::Qualified => "fqn",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Matcher {
    Equal(String),
    Contains(String),
    Regex(Regex),
    Glob(String, GlobMatcher),
}

impl Matcher {
    pub(crate) fn regex(source: &str) -> Option<Matcher> {
        Regex::new(source).ok().map(Matcher::Regex)
    }

    pub(crate) fn glob(source: &str) -> Option<Matcher> {
        let glob = Glob::new(source).ok()?.compile_matcher();
        Some(Matcher::Glob(source.to_string(), glob))
    }

    fn is_match(&self, value: &str) -> bool {
        match self {
            Matcher::Equal(text) => value == text,
            Matcher::Contains(text) => value.contains(text.as_str()),
            Matcher::Regex(regex) => regex.is_match(value),
            Matcher::Glob(_, glob) => glob.is_match(value),
        }
    }
}

impl Pattern {
    pub(crate) fn and(self, other: Pattern) -> Pattern {
        Pattern::And(Box::new(self), Box::new(other))
    }

    pub(crate) fn or(self, other: Pattern) -> Pattern {
        Pattern::Or(Box::new(self), Box::new(other))
    }

    /// Whether `id` is in the set: none when the id lacks a field the pattern
    /// needs, such as a binary its log did not name.
    pub(crate) fn matches(&self, id: &TestId) -> Option<bool> {
        self.eval(&|field, matcher| {
            let value = match field {
                Field::Name => Some(id.name.clone()),
                Field::Binary => id.binary.as_deref().and_then(binary_name),
                Field::Package => id.binary.as_deref().map(package_name),
                Field::File | Field::Qualified => None,
            }?;
            Some(matcher.is_match(&value))
        })
    }

    /// Whether the test of fully qualified name `qualified` is in the set:
    /// none when the pattern needs any other field.
    pub(crate) fn matches_qualified(&self, qualified: &str) -> Option<bool> {
        self.eval(&|field, matcher| {
            (field == Field::Qualified).then(|| matcher.is_match(qualified))
        })
    }

    /// The pattern's answer, given each leaf's: an unknown leaf leaves the
    /// answer unknown unless the other side settles it.
    fn eval(&self, leaf: &dyn Fn(Field, &Matcher) -> Option<bool>) -> Option<bool> {
        match self {
            Pattern::Leaf(field, matcher) => leaf(*field, matcher),
            Pattern::And(left, right) => match (left.eval(leaf), right.eval(leaf)) {
                (Some(false), _) | (_, Some(false)) => Some(false),
                (Some(true), Some(true)) => Some(true),
                _ => None,
            },
            Pattern::Or(left, right) => match (left.eval(leaf), right.eval(leaf)) {
                (Some(true), _) | (_, Some(true)) => Some(true),
                (Some(false), Some(false)) => Some(false),
                _ => None,
            },
        }
    }

    /// Whether the id `name` of a log's facts is in the set, over every
    /// binary the log ran it in: none when those binaries disagree or the
    /// pattern needs one the log did not name.
    pub(crate) fn matches_in(&self, name: &str, facts: &LogFacts) -> Option<bool> {
        let Some(binaries) = facts.binaries.get(name).filter(|set| !set.is_empty()) else {
            return self.matches(&TestId::named(name));
        };
        let mut answers = binaries.iter().map(|binary| {
            self.matches(&TestId {
                name: name.to_string(),
                binary: Some(binary.clone()),
            })
        });
        let first = answers.next()?;
        answers.all(|answer| answer == first).then_some(first)?
    }

    /// The filterset this pattern was rendered as, read back.
    pub(crate) fn parse(text: &str) -> Option<Pattern> {
        cargo::parse_filterset(text)
    }
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let operand = |f: &mut fmt::Formatter<'_>, pattern: &Pattern| match pattern {
            Pattern::Leaf(..) => write!(f, "{pattern}"),
            _ => write!(f, "({pattern})"),
        };
        match self {
            Pattern::Leaf(field, matcher) => {
                let word = field.word();
                match matcher {
                    Matcher::Equal(text) => write!(f, "{word}(={text})"),
                    Matcher::Contains(text) => write!(f, "{word}(~{text})"),
                    Matcher::Regex(regex) => {
                        write!(f, "{word}(/{}/)", regex.as_str().replace('/', r"\/"))
                    }
                    Matcher::Glob(text, _) => write!(f, "{word}(#{text})"),
                }
            }
            Pattern::And(left, right) => {
                operand(f, left)?;
                f.write_str(" & ")?;
                operand(f, right)
            }
            Pattern::Or(left, right) => {
                operand(f, left)?;
                f.write_str(" | ")?;
                operand(f, right)
            }
        }
    }
}

/// The package of a nextest binary id: the text before its `::`.
fn package_name(binary_id: &str) -> String {
    binary_id
        .split_once("::")
        .map_or(binary_id, |(package, _)| package)
        .to_string()
}

/// The binary name of a nextest binary id: the target after `::`, less any
/// `<kind>/` prefix, or for a unit-test binary the crate name. A package name
/// holding `-` gives no answer, since its crate name is not read from the log.
fn binary_name(binary_id: &str) -> Option<String> {
    match binary_id.split_once("::") {
        Some((_, target)) => Some(
            target
                .split_once('/')
                .map_or(target, |(_, name)| name)
                .to_string(),
        ),
        None if binary_id.contains('-') => None,
        None => Some(binary_id.to_string()),
    }
}

/// A directory as written, with `\` as `/`, no leading `./` and no trailing
/// `/`, so two spellings of one compare equal.
fn normal_dir(dir: &str) -> String {
    let dir = dir.replace('\\', "/");
    let dir = dir.trim_start_matches("./");
    let trimmed = dir.trim_end_matches('/');
    if trimmed.is_empty() {
        ".".to_string()
    } else {
        trimmed.to_string()
    }
}

/// The value of `flag` among `words`, as `--flag value` or `--flag=value`.
fn flag_value<'a>(words: &'a [String], flag: &str) -> Option<&'a str> {
    let mut iter = words.iter();
    while let Some(word) = iter.next() {
        if word == flag {
            return iter.next().map(String::as_str);
        }
        if let Some(value) = word
            .strip_prefix(flag)
            .and_then(|rest| rest.strip_prefix('='))
        {
            return Some(value);
        }
    }
    None
}

/// One lexed token: a word with its byte span and whether it held an
/// expansion, an operator or redirection with its byte span, or a line break
/// that ends a command. A word has no end when it holds a quote that is never
/// closed. The span of a redirection starts at its descriptor, which its text
/// leaves out except in `2>&1`.
pub(crate) enum Token {
    Word {
        text: String,
        start: usize,
        end: Option<usize>,
        expands: bool,
    },
    Op {
        text: String,
        start: usize,
        end: usize,
    },
    Break {
        start: usize,
    },
}

/// What a redirection does with the word it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Redirect {
    /// A file the command reads: `< file` or `<> file`.
    Read,
    /// Any other: a file written, a heredoc delimiter, a here-string or a
    /// descriptor duplicated.
    Other,
}

impl Redirect {
    /// What the operator `op` of a [`Token::Op`] does with the word after it;
    /// `None` for one that is no redirection, and for `2>&1`, which holds its
    /// own target.
    pub(crate) fn of(op: &str) -> Option<Redirect> {
        match op {
            "2>&1" => None,
            "<" | "<>" => Some(Redirect::Read),
            _ => op.contains(['<', '>']).then_some(Redirect::Other),
        }
    }
}

/// The tool a command word names: its file name, less `.exe` or `.cmd`.
pub(crate) fn tool_name(word: &str) -> &str {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    base.strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".cmd"))
        .unwrap_or(base)
}

/// Reads on from a backslash inside double quotes, where it escapes only
/// `"`, `\`, `$` and a backquote, joins two lines before a line break, and
/// stands for itself before anything else.
fn quoted_backslash(chars: &mut Peekable<CharIndices<'_>>, word: &mut String) {
    match chars.next_if(|&(_, next)| matches!(next, '"' | '\\' | '$' | '`' | '\n')) {
        Some((_, '\n')) => {}
        Some((_, escaped)) => word.push(escaped),
        None => word.push('\\'),
    }
}

/// Whether the backslash outside quotes just read joins its line to the next;
/// if so, the line break is taken and no word is begun or ended.
fn unquoted_continuation(chars: &mut Peekable<CharIndices<'_>>) -> bool {
    chars.next_if(|&(_, next)| next == '\n').is_some()
}

/// What a character of shell text can stand inside.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Inside {
    Single,
    /// `$'…'`, where a backslash escapes a quote.
    Escaped,
    Double,
    /// `${…}`.
    Braces,
    /// `((…))` or `$((…))`, where a `#` opens no comment and a `<<` is a shift
    /// that starts no heredoc.
    Arithmetic,
    Parens,
    Backquotes,
}

impl Inside {
    /// Whether a line break here ends no command.
    fn quotes(self) -> bool {
        use Inside::{Braces, Double, Escaped, Single};
        matches!(self, Single | Escaped | Double | Braces)
    }
}

/// Whether `at` lies in one of `ranges`, which are in order and apart.
fn within(ranges: &[Range<usize>], at: usize) -> bool {
    let next = ranges.partition_point(|range| range.end <= at);
    ranges.get(next).is_some_and(|range| range.contains(&at))
}

/// The quotes and brackets open at a point of a shell text, carried from one
/// read to the next. It tells [`lex`] where a double-quoted string ends, which
/// in `"$(a "b # c")"` is the last quote, and that a `"$(cat <<E` starts a
/// heredoc.
#[derive(Default)]
pub(crate) struct Nesting {
    /// Each with whether the text after its end goes on with the same word.
    open: Vec<(Inside, bool)>,
    in_word: bool,
    /// Whether what was read last is a line break after a backslash.
    continued: bool,
}

/// What a [`Nesting`] found in the text it read: the byte range of each
/// comment, the offset of the first apostrophe of each `$'…'`, the offset of
/// each `<<` that starts a heredoc, and the byte range of what each command
/// substitution holds that [`lex`] leaves inside a word: a `$( )` in double
/// quotes, or backquotes. One inside another is not listed.
#[derive(Default)]
pub(crate) struct Marks {
    comments: Vec<Range<usize>>,
    escaped: Vec<usize>,
    /// What each double-quoted string holds, one inside another and one never
    /// closed left out.
    strings: Vec<Range<usize>>,
    /// What each `$( )`, `${ }` or pair of backquotes right inside such a
    /// string holds, that of a string never closed included.
    held: Vec<Range<usize>>,
    pub(crate) heredocs: Vec<usize>,
    pub(crate) substitutions: Vec<Range<usize>>,
}

impl Nesting {
    /// Whether the line read last, its line break included, goes on with the
    /// next: the break is escaped, or stands inside a quote.
    pub(crate) fn line_goes_on(&self) -> bool {
        self.continued || self.open.last().is_some_and(|open| open.0.quotes())
    }

    /// Whether a quote is still open, at any depth, so that text read next
    /// would be taken into it.
    pub(crate) fn in_quote(&self) -> bool {
        self.open.iter().any(|open| open.0.quotes())
    }

    pub(crate) fn read(&mut self, text: &str) -> Marks {
        use Inside::*;
        let bytes = text.as_bytes();
        let mut marks = Marks::default();
        // The byte before, a space standing for an escaped one.
        let mut last = b' ';
        let mut at = 0;
        // The substitution being read: how deep it stands and where its text
        // starts.
        let mut substitution: Option<(usize, usize)> = None;
        // The same of the double-quoted string, and of what it holds.
        let mut string: Option<(usize, usize)> = None;
        let mut held: Option<(usize, usize)> = None;
        while let Some(&c) = bytes.get(at) {
            let here = at;
            at += 1;
            let depth = self.open.len();
            let before = std::mem::replace(&mut last, c);
            // `$$` is the shell's own id, so its second `$` opens nothing.
            if (before, c) == (b'$', b'$') {
                last = b' ';
            }
            self.continued = false;
            let next = bytes.get(at).copied();
            match (self.open.last().map(|open| open.0), c) {
                (Some(Single | Escaped), b'\'')
                | (Some(Double), b'"')
                | (Some(Braces), b'}')
                | (Some(Parens | Arithmetic), b')') => self.close(),
                (Some(Single), _) => {}
                (_, b'\\') => {
                    at += 1;
                    last = b' ';
                    self.continued = next == Some(b'\n');
                    self.in_word |= !self.continued;
                }
                (Some(Escaped), _) => {}
                (_, b'`') => {
                    let opened = self.open.iter().rposition(|open| open.0 == Backquotes);
                    match opened {
                        Some(opened) => {
                            self.open.truncate(opened + 1);
                            self.close();
                        }
                        None => self.enter(Backquotes, true),
                    }
                }
                (_, b'"') => self.enter(Double, true),
                (_, b'{') if before == b'$' => self.enter(Braces, true),
                (inside, b'(') if before == b'$' || !matches!(inside, Some(Double | Braces)) => {
                    let sums = next == Some(b'(') || (inside == Some(Arithmetic) && before != b'$');
                    let goes_on = self.in_word || matches!(before, b'<' | b'>');
                    self.enter(if sums { Arithmetic } else { Parens }, goes_on);
                }
                (_, b'\'') if !self.in_double() => {
                    if before == b'$' {
                        marks.escaped.push(here);
                        self.enter(Escaped, true);
                    } else {
                        self.enter(Single, true);
                    }
                }
                (Some(Double | Braces), _) => {}
                (inside, b'#') if !self.in_word && inside != Some(Arithmetic) => {
                    at = self.comment_end(text, here);
                    marks.comments.push(here..at);
                }
                (inside, b'<') if next == Some(b'<') && inside != Some(Arithmetic) => {
                    self.in_word = false;
                    at += 1;
                    if bytes.get(at) == Some(&b'<') {
                        at += 1;
                    } else {
                        marks.heredocs.push(here);
                    }
                }
                (_, b' ' | b'\t' | b'\r' | b'\n' | b';' | b'&' | b'|' | b'<' | b'>') => {
                    self.in_word = false;
                }
                _ => self.in_word = true,
            }
            match substitution {
                Some((outer, start)) if self.open.len() <= outer => {
                    marks.substitutions.push(start..here);
                    substitution = None;
                }
                None if self.open.len() > depth && self.in_substitution() => {
                    substitution = Some((depth, at));
                }
                _ => {}
            }
            let now = self.open.len();
            match held {
                Some((outer, start)) if now <= outer => {
                    marks.held.push(start..here);
                    held = None;
                }
                None if now > depth && string.is_some() => held = Some((depth, at)),
                _ => {}
            }
            match string {
                Some((outer, start)) if now <= outer => {
                    marks.strings.push(start..here);
                    string = None;
                }
                None if now > depth && self.open.last().is_some_and(|open| open.0 == Double) => {
                    string = Some((depth, at));
                }
                _ => {}
            }
        }
        if let Some((_, start)) = substitution {
            marks.substitutions.push(start..text.len());
        }
        if let Some((_, start)) = held {
            marks.held.push(start..text.len());
        }
        marks
    }

    /// Whether the innermost thing open is a command substitution [`lex`]
    /// leaves inside a word.
    fn in_substitution(&self) -> bool {
        let quoted = || self.open.iter().any(|open| open.0 == Inside::Double);
        match self.open.last() {
            Some((Inside::Backquotes, _)) => true,
            Some((Inside::Parens, _)) => quoted(),
            _ => false,
        }
    }

    fn enter(&mut self, inside: Inside, goes_on: bool) {
        self.open.push((inside, goes_on));
        self.in_word = false;
    }

    fn close(&mut self) {
        self.in_word = self.open.pop().is_some_and(|(_, goes_on)| goes_on);
    }

    /// Whether an apostrophe is a plain character here, as in `"${x:-'}"`.
    fn in_double(&self) -> bool {
        let mut open = self.open.iter().rev().map(|open| open.0);
        open.find(|inside| *inside != Inside::Braces) == Some(Inside::Double)
    }

    /// Where the comment starting at `start` ends: at its line break, or at
    /// the backquote, escaped or not, that may close what it stands in.
    fn comment_end(&self, text: &str, start: usize) -> usize {
        let backquoted = self.open.iter().any(|open| open.0 == Inside::Backquotes);
        let rest = &text[start..];
        let len = rest
            .find(|c| c == '\n' || (backquoted && c == '`'))
            .unwrap_or(rest.len());
        let escaped = rest[len..].starts_with('`') && rest[..len].ends_with('\\');
        start + len - usize::from(escaped)
    }
}

/// The word naming the end of the heredoc whose `<<` `text` starts with, and
/// whether it is the tab-stripping `<<-` form; none when it names no word.
pub(crate) fn heredoc_delimiter(text: &str) -> Option<(String, bool)> {
    let mut tokens = lex(text).into_iter();
    match (tokens.next()?, tokens.next()?) {
        (Token::Op { text: op, .. }, Token::Word { text: word, .. }) if !word.is_empty() => {
            Some((word, op == "<<-"))
        }
        _ => None,
    }
}

/// Splits `text` into shell words and operators. Quotes are removed; a `$`,
/// a backquote, an unquoted glob character, `{` or a leading `~` marks the
/// word as one the shell would expand. An unclosed quote reads as an
/// expansion, so the command is never taken as plain. A `$'…'` keeps its `$`
/// and every escape but `\'`, `\"` and `\\`, which lose their backslash. What
/// a `$( )`, a `${ }` or backquotes in double quotes hold is kept as written,
/// its own quotes included.
///
/// A `#` that starts a word is an operator of no width, and a comment is read
/// on as words, the first holding the `#`, with its quotes and backslashes
/// as plain characters. Digits glued to a redirection are its descriptor and
/// part of its operator.
pub(crate) fn lex(text: &str) -> Vec<Token> {
    let Marks {
        comments,
        escaped,
        strings,
        held,
        ..
    } = Nesting::default().read(text);
    let mut tokens = Vec::new();
    let mut chars = text.char_indices().peekable();
    let mut word = String::new();
    let mut start: Option<usize> = None;
    let mut expands = false;
    let mut last_end = Some(text.len());
    let flush = |tokens: &mut Vec<Token>,
                 word: &mut String,
                 start: &mut Option<usize>,
                 expands: &mut bool,
                 end: Option<usize>| {
        if let Some(at) = start.take() {
            tokens.push(Token::Word {
                text: std::mem::take(word),
                start: at,
                end,
                expands: std::mem::take(expands),
            });
        }
    };
    while let Some((at, c)) = chars.next() {
        if c == '#' && start.is_none() {
            tokens.push(Token::Op {
                text: "#".to_string(),
                start: at,
                end: at,
            });
        }
        match c {
            ' ' | '\t' | '\n' | '\r' => {
                flush(&mut tokens, &mut word, &mut start, &mut expands, Some(at));
                if c == '\n' {
                    tokens.push(Token::Break { start: at });
                }
            }
            '\'' | '"' | '\\' if within(&comments, at) => {
                start.get_or_insert(at);
                word.push(c);
            }
            '\'' => {
                start.get_or_insert(at);
                let escapes = escaped.contains(&at);
                let mut closed = false;
                while let Some((_, q)) = chars.next() {
                    match q {
                        '\'' => {
                            closed = true;
                            break;
                        }
                        '\\' if escapes => {
                            let Some((_, next)) = chars.next() else {
                                word.push(q);
                                break;
                            };
                            if !matches!(next, '\'' | '"' | '\\') {
                                word.push(q);
                            }
                            word.push(next);
                        }
                        _ => word.push(q),
                    }
                }
                if !closed {
                    expands = true;
                    last_end = None;
                }
            }
            '"' => {
                start.get_or_insert(at);
                let string = strings
                    .binary_search_by_key(&(at + 1), |string| string.start)
                    .ok()
                    .map(|found| strings[found].end);
                let end = string.unwrap_or(text.len());
                while let Some((here, q)) = chars.next_if(|&(here, _)| here < end) {
                    match q {
                        _ if within(&held, here) => word.push(q),
                        '\\' => quoted_backslash(&mut chars, &mut word),
                        '$' | '`' => {
                            expands = true;
                            word.push(q);
                        }
                        _ => word.push(q),
                    }
                }
                if string.is_some() {
                    // A string cut off by the backquote closing what it stands
                    // in has no quote of its own at its end.
                    chars.next_if(|&(_, q)| q == '"');
                } else {
                    expands = true;
                    last_end = None;
                }
            }
            '\\' => {
                if unquoted_continuation(&mut chars) {
                    continue;
                }
                start.get_or_insert(at);
                if let Some((_, next)) = chars.next() {
                    word.push(next);
                }
            }
            '&' | '|' | ';' | '<' | '>' | '(' | ')' => {
                let redirect_fd = matches!(c, '<' | '>')
                    && start.is_some()
                    && !word.is_empty()
                    && word.chars().all(|d| d.is_ascii_digit());
                let mut op_start = at;
                if redirect_fd {
                    op_start = start.take().unwrap_or(at);
                    let fd = std::mem::take(&mut word);
                    expands = false;
                    // The digits of a `2>&1>f` belong to the second
                    // redirection.
                    let duplicates = text[at..].strip_prefix(">&1").is_some_and(|rest| {
                        !rest
                            .trim_start_matches(|d: char| d.is_ascii_digit())
                            .starts_with(['<', '>'])
                    });
                    if fd == "2" && duplicates {
                        chars.next();
                        chars.next();
                        tokens.push(Token::Op {
                            text: "2>&1".to_string(),
                            start: op_start,
                            end: at + ">&1".len(),
                        });
                        continue;
                    }
                }
                flush(&mut tokens, &mut word, &mut start, &mut expands, Some(at));
                let mut op = c.to_string();
                let mut take = |wanted: &[char]| {
                    let next = chars.next_if(|(_, next)| wanted.contains(next));
                    op.extend(next.map(|(_, next)| next));
                    next.map(|(_, next)| next)
                };
                match c {
                    '&' | '|' => {
                        take(&[c]);
                    }
                    '>' => {
                        take(&['>', '|']);
                        take(&['&']);
                    }
                    '<' => {
                        if take(&['<', '&', '>']) == Some('<') {
                            take(&['<', '-']);
                        }
                    }
                    _ => {}
                }
                tokens.push(Token::Op {
                    end: at + op.len(),
                    text: op,
                    start: op_start,
                });
            }
            _ => {
                if start.is_none() && c == '~' {
                    expands = true;
                }
                if matches!(c, '$' | '`' | '*' | '?' | '[' | '{') {
                    expands = true;
                }
                start.get_or_insert(at);
                word.push(c);
            }
        }
    }
    flush(&mut tokens, &mut word, &mut start, &mut expands, last_end);
    tokens
}

/// `text` after its first word; `None` when it opens with no word or with one
/// holding a quote that is never closed. The `(` of a `$(` ends the word, so
/// what a substitution runs stays in the text returned.
pub(crate) fn after_first_word(text: &str) -> Option<&str> {
    let first = lex(text)
        .into_iter()
        .find(|token| !matches!(token, Token::Break { .. }))?;
    match first {
        Token::Word { end, .. } => end.map(|end| &text[end..]),
        Token::Op { .. } | Token::Break { .. } => None,
    }
}

/// The run `text` opens with. A line break only parts words here, so a run
/// goes on over the lines below until an operator ends it.
pub(crate) fn parse_command(text: &str) -> Command {
    let mut tokens = lex(text);
    tokens.retain(|token| !matches!(token, Token::Break { .. }));
    let mut rest = &tokens[..];
    let mut cd = None;
    if let [
        Token::Word { text: verb, .. },
        Token::Word {
            text: dir,
            expands: false,
            ..
        },
        Token::Op { text: op, .. },
        tail @ ..,
    ] = rest
        && verb == "cd"
        && op == "&&"
    {
        cd = Some(dir.clone());
        rest = tail;
    }
    let mut env = Vec::new();
    let mut words = Vec::new();
    let mut plain = true;
    let mut run_end = text.len();
    let mut in_words = false;
    for token in rest {
        match token {
            Token::Word {
                text: word,
                expands,
                ..
            } => {
                plain &= !expands;
                if run_end != text.len() {
                    continue;
                }
                if !in_words && is_assignment(word) {
                    env.push(word.clone());
                } else {
                    in_words = true;
                    words.push(word.clone());
                }
            }
            Token::Op {
                text: op, start, ..
            } => {
                if run_end == text.len() {
                    run_end = *start;
                }
                if op != "2>&1" {
                    plain = false;
                }
            }
            Token::Break { .. } => {}
        }
    }
    Command {
        cd,
        env,
        words,
        plain,
        run_end,
        root: None,
    }
}

/// Whether the text before the first `=` of `word` is a shell variable name.
pub(crate) fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| {
        !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !name.starts_with(|c: char| c.is_ascii_digit())
    })
}

/// A word as a shell reads it back: bare when it holds only characters no
/// shell treats specially, else single-quoted.
fn shell_word(word: &str) -> String {
    let bare = !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./:=@%+,".contains(c));
    if bare {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// The text of a rerun: the `cd` prefix, the assignments and `words`, each
/// quoted as a shell needs, then `tail` as written.
fn rerun_text(command: &Command, words: &[String], tail: &str) -> String {
    let mut out = String::new();
    if let Some(dir) = &command.cd {
        out.push_str(&format!("cd {} && ", shell_word(dir)));
    }
    let body: Vec<String> = command
        .env
        .iter()
        .chain(words)
        .map(|word| shell_word(word))
        .collect();
    out.push_str(&body.join(" "));
    out.push_str(tail);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GENERIC_LOG: &str = "Running 4 tests using 2 workers\n\n  \
1) [chromium] › tests/login.spec.ts:12:5 › login › rejects a bad password ─\n\n    \
Error: expect(received).toBe(expected)\n\n  2 failed\n    \
[chromium] › tests/login.spec.ts:12:5 › login › rejects a bad password ─\n    \
[firefox] › tests/cart.spec.ts:30:7 › cart › adds an item ─\n  1 flaky\n    \
[chromium] › tests/nav.spec.ts:8:3 › nav › opens the menu ─\n  1 passed (4.2s)\n\
--- FAIL: TestParse (0.00s)\n    parse_test.go:14: want 2, got 3\nFAIL\n";

    fn words(command: &str) -> Vec<String> {
        parse_command(command).words
    }

    fn loaded(text: &str) -> GatesConfig {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
        std::fs::write(dir.path().join(crate::gates_config::CONFIG), text).unwrap();
        crate::gates_config::load(dir.path()).unwrap()
    }

    #[test]
    fn wrapper_runners_narrow_a_check_only_through_its_own_runner() {
        let config = loaded(
            "[[gate]]\nmatch = '^bun run gates$'\nrunners = [\n  \
             { runner = \"vitest\", report = \"reports/vitest.json\", match = '.' },\n  \
             { runner = \"pytest\", report = \"reports/py.xml\", match = '^pytest ', format = \"junit\" },\n]\n",
        );
        let gate = "bun run gates";
        assert_eq!(recognise(gate, &config).unwrap().tier, Tier::Suite);

        let (pattern, runner) = narrows_through("npx vitest run src/cart", gate, &config).unwrap();
        assert_eq!(runner.as_deref(), Some("vitest"));
        assert_eq!(pattern.to_string(), r"test(/(?i)src\/cart/)");
        assert_eq!(
            narrows("npx vitest run src/cart", gate, &config),
            Some(pattern)
        );

        // The vitest runner's `match` takes every command, yet a pytest check
        // is narrowed only through the pytest runner.
        let (_, runner) = narrows_through("pytest tests/test_a.py", gate, &config).unwrap();
        assert_eq!(runner.as_deref(), Some("pytest"));

        let vitest_only = loaded(
            "[[gate]]\nmatch = '^bun run gates$'\nrunners = [\n  \
             { runner = \"vitest\", report = \"reports/vitest.json\", match = '.' },\n]\n",
        );
        assert_eq!(
            narrows_through("pytest tests/test_a.py", gate, &vitest_only),
            None
        );
        assert_eq!(
            narrows_through("bun run gates -- src/cart", gate, &vitest_only),
            None
        );
        assert_eq!(
            narrows_through("npx vitest run src/cart && true", gate, &vitest_only),
            None
        );

        // A gate that is not a wrapper keeps its own path, with no runner.
        let (_, runner) =
            narrows_through("npx vitest run src/cart", "npx vitest run", &config).unwrap();
        assert_eq!(runner, None);
    }

    #[test]
    fn a_log_with_no_runner_reads_the_playwright_and_go_lines_as_the_shell_extractor_does() {
        let facts = parse_log(GENERIC_LOG.as_bytes(), None);
        assert_eq!(facts.summary, "2 failed; 1 flaky; 1 passed (4.2s)");
        assert!(facts.passed_any);
        assert_eq!(
            facts.failed,
            [
                "TestParse",
                "tests/cart.spec.ts:30",
                "tests/login.spec.ts:12",
                "tests/nav.spec.ts:8"
            ]
        );
        assert_eq!(facts.flaky_markers, 1);
        assert_eq!(
            facts.paths,
            [
                "parse_test.go",
                "tests/cart.spec.ts",
                "tests/login.spec.ts",
                "tests/nav.spec.ts"
            ]
        );
    }

    #[test]
    fn a_log_read_as_one_runner_skips_the_other_formats() {
        let facts = parse_log(GENERIC_LOG.as_bytes(), Some("nextest"));
        assert_eq!(facts.summary, "");
        assert!(facts.failed.is_empty());
        assert!(!facts.passed_any);
    }

    #[test]
    fn an_empty_log_has_no_facts() {
        assert_eq!(parse_log(b"", None), LogFacts::default());
    }

    #[test]
    fn passed_any_follows_the_shell_rule() {
        assert!(passed_any("6 tests run: 5 passed, 1 failed"));
        assert!(passed_any("3 pass; 0 fail"));
        assert!(passed_any("succeeded: 2"));
        assert!(!passed_any("0 passed; 2 failed"));
        assert!(!passed_any("10 passing"));
    }

    #[test]
    fn absolute_and_parent_paths_are_not_repo_paths() {
        let lines = [
            "thread 'x' panicked at /rustc/abc/library/core/src/ops.rs:1:2:",
            "   --> ../elsewhere/lib.rs:3:4",
            "   --> src/main.rs:5:6",
            "at C:/work/src/a.rs:7:8",
        ];
        assert_eq!(log_paths(&lines), ["src/main.rs"]);
    }

    fn paths_of(log: &str) -> Vec<String> {
        parse_log(log.as_bytes(), None).paths
    }

    #[test]
    fn a_rustc_error_names_its_own_location_and_not_its_notes() {
        let log = "\
error[E0425]: cannot find function `helpr` in this scope
 --> src/caller.rs:2:14
  |
2 | pub fn s() { helpr(); }
  |              ^^^^^ not found in this scope
  |
note: similarly named function `helper` defined here
 --> src/helper.rs:1:1
  |
1 | pub fn helper() {}
  | ^^^^^^^^^^^^^^^
help: this trait has no implementations, consider adding one
 --> src/traits.rs:3:1

error[E0308]: mismatched types
  --> src/macros.rs:20:85
   |
20 |     let _y: u32 = \"a\";
   |                   ^^^ expected `u32`, found `&str`
   |
  ::: src/user.rs:12:14
   |
12 | pub fn q() { crate::mm!(2); }
   |              ------------- in this macro invocation

warning: unused variable: `a`
 --> src/warned.rs:5:18
  |
  = note: `#[warn(unused_variables)]` on by default

error: could not compile `x` (lib) due to 2 previous errors; 1 warning emitted
";
        assert_eq!(paths_of(log), ["src/caller.rs", "src/macros.rs"]);
        assert_eq!(
            paths_of(&log.replace('\n', "\r\n")),
            ["src/caller.rs", "src/macros.rs"]
        );
    }

    #[test]
    fn a_log_with_no_located_rustc_error_keeps_every_path() {
        let warned = "\
warning: unused variable: `a`
 --> src/warned.rs:5:18
note: the lint level is defined here
 --> src/lib.rs:1:9

error: linking with `cc` failed: exit status: 1
";
        assert_eq!(paths_of(warned), ["src/lib.rs", "src/warned.rs"]);

        let outside = "\
error[E0080]: evaluation panicked
 --> /rustc/abc/library/core/src/panic.rs:1:1
note: the above error was encountered while instantiating `fn f`
 --> src/user.rs:4:5
";
        assert_eq!(paths_of(outside), ["src/user.rs"]);
    }

    #[test]
    fn a_line_that_is_no_rustc_location_counts_beside_an_error() {
        let log = "\
F401 `os` imported but unused
 --> tools/gen.py:1:8

error: mismatched types
 --> src/caller.rs:2:14

  --> docs/page.md:3:1
thread 'x' panicked at tests/it.rs:7:9:
web/app.ts:4:2 - error TS2322
";
        assert_eq!(
            paths_of(log),
            [
                "docs/page.md",
                "src/caller.rs",
                "tests/it.rs",
                "tools/gen.py",
                "web/app.ts"
            ]
        );
    }

    #[test]
    fn a_cd_prefix_and_assignments_are_split_from_the_words() {
        let command = parse_command("cd web && CI=1 bun test 'a b' \"c$X\"");
        assert_eq!(command.cd.as_deref(), Some("web"));
        assert_eq!(command.env, ["CI=1"]);
        assert_eq!(command.words, ["bun", "test", "a b", "c$X"]);
        assert!(!command.plain, "a $ in double quotes expands");
        assert!(parse_command("cargo test 2>&1").plain);
    }

    #[test]
    fn a_line_break_after_a_backslash_continues_the_word() {
        assert_eq!(
            words("cargo test \"par\\\nse\" x"),
            ["cargo", "test", "parse", "x"]
        );
        assert_eq!(words(r#"echo "a\b\"\\\$""#), ["echo", r#"a\b"\$"#]);
    }

    #[test]
    fn an_unquoted_line_continuation_joins_the_lines() {
        let whole = ["cargo", "test", "--lib", "parse"];
        for command in [
            "cargo test --lib parse",
            "cargo test \\\n  --lib parse",
            "cargo test\\\n --lib parse",
            "cargo test --lib par\\\nse",
            "\\\ncargo test --lib parse \\\n",
        ] {
            let parsed = parse_command(command);
            assert_eq!(parsed.words, whole, "{command:?}");
            assert!(parsed.plain, "{command:?}");
        }
        assert_eq!(words(r"echo a\ b"), ["echo", "a b"]);
        assert_eq!(words("echo \\"), ["echo", ""]);
    }

    #[test]
    fn a_line_break_parts_the_words_of_a_run_and_a_comment_ends_them() {
        let command = parse_command("cd web\n&& cargo test\n--lib");
        assert_eq!(command.cd.as_deref(), Some("web"));
        assert_eq!(command.words, ["cargo", "test", "--lib"]);
        assert!(command.plain);

        let text = "cargo test # it's a;b\n--lib";
        let command = parse_command(text);
        assert_eq!(command.words, ["cargo", "test"]);
        assert!(!command.plain);
        assert_eq!(&text[..command.run_end], "cargo test ");
        assert_eq!(after_first_word("\na b"), Some(" b"));
        assert_eq!(after_first_word("# a"), None);
    }

    #[test]
    fn a_descriptor_belongs_to_its_redirection_and_is_no_argument() {
        for (text, run) in [
            ("cargo test 2>log", "cargo test "),
            ("cargo test 2>>log", "cargo test "),
            ("cargo test 1>&2", "cargo test "),
            ("cargo test 0<in", "cargo test "),
            ("cargo test 12>&1", "cargo test "),
            ("cargo test 2>&1>log", "cargo test "),
        ] {
            let command = parse_command(text);
            assert_eq!(command.words, ["cargo", "test"], "{text}");
            assert_eq!(&text[..command.run_end], run, "{text}");
            assert!(!command.plain, "{text}");
        }
        assert_eq!(words("cargo test 2 >log"), ["cargo", "test", "2"]);
        assert_eq!(words("cargo test a2>log"), ["cargo", "test", "a2"]);
        let config = GatesConfig::default();
        for (command, narrowed) in [
            ("cargo nextest run 2>log", false),
            ("cargo nextest run 2 >log", true),
        ] {
            let recognised = recognise(command, &config).expect("recognised");
            assert_eq!(names_tests(&recognised, false), narrowed, "{command}");
        }
    }

    #[test]
    fn a_substitution_inside_a_word_is_found_whole_and_an_inner_one_is_not_listed() {
        for (text, held) in [
            (r#"a "$(b c)" d"#, vec!["b c"]),
            (r#"a "x$(b "$(c)")y$(d)""#, vec![r#"b "$(c)""#, "d"]),
            (r#"a "${x:-$(b)}""#, vec!["b"]),
            (r#"a "$(( 1 + $(b) ))""#, vec!["b"]),
            ("a `b c` \"`d`\"", vec!["b c", "d"]),
            (r#"a "$(b (c); d)""#, vec!["b (c); d"]),
            (r#"a "$(b"#, vec!["b"]),
            // `lex` splits an unquoted one, and nothing runs in the rest.
            ("a $(b c) (d)", vec![]),
            (r#"a '$(b)' "\$(c)" "\`d\`" # "$(e)""#, vec![]),
        ] {
            let marks = Nesting::default().read(text);
            let found: Vec<&str> = marks
                .substitutions
                .into_iter()
                .map(|at| &text[at])
                .collect();
            assert_eq!(found, held, "{text}");
        }
    }

    #[test]
    fn a_quote_escaped_after_a_dollar_apostrophe_ends_no_word() {
        for (text, read) in [
            (r"echo $'it\'s' b", vec!["echo", "$it's", "b"]),
            (r"echo $'a\\' b", vec!["echo", r"$a\", "b"]),
            (r#"echo $'a\n\"b' c"#, vec!["echo", r#"$a\n"b"#, "c"]),
            (r"echo x$'a\'b'c d", vec!["echo", "x$a'bc", "d"]),
            // The first `$` of each pair takes the second.
            (r"echo $$'a\' b", vec!["echo", r"$$a\", "b"]),
            (r"echo $$$'a\'b' c", vec!["echo", "$$$a'b", "c"]),
            // No `$` that opens a quote.
            (r"echo \$'a\' b", vec!["echo", r"$a\", "b"]),
            (r#"echo "$"'a\' b"#, vec!["echo", r"$a\", "b"]),
            (r"echo 'a\' b", vec!["echo", r"a\", "b"]),
            // Never closed.
            (r"echo $'a\' b", vec!["echo", "$a' b"]),
            (r"echo $'a\", vec!["echo", r"$a\"]),
        ] {
            assert_eq!(words(text), read, "{text}");
        }
        assert!(!parse_command(r"echo $'a'").plain);
        assert_eq!(after_first_word(r"$'a\'b' c"), Some(" c"));
        assert_eq!(after_first_word(r"$'a\' c"), None);
    }

    #[test]
    fn a_line_goes_on_after_an_escaped_break_or_inside_a_quote() {
        for (line, goes_on) in [
            ("a \\\n", true),
            ("a 'b\n", true),
            ("a \"$(b \\\n", true),
            ("a\n", false),
            ("a \\\\\n", false),
            ("a 'b\\'\n", false),
            ("a # b \\\n", false),
            ("a \\\nb\n", false),
        ] {
            let mut nesting = Nesting::default();
            nesting.read(line);
            assert_eq!(nesting.line_goes_on(), goes_on, "{line:?}");
        }
    }

    #[test]
    fn a_heredoc_is_named_by_the_whole_word_after_its_operator() {
        for (text, delimiter) in [
            ("<<E; a", Some(("E", false))),
            ("<<-E", Some(("E", true))),
            ("<< 'A B' c", Some(("A B", false))),
            ("<<A\\ \"B\"'C'", Some(("A BC", false))),
            ("<<''", None),
            ("<<\nE", None),
            ("<<2>f", None),
        ] {
            let read = heredoc_delimiter(text);
            let read = read.as_ref().map(|(word, dash)| (word.as_str(), *dash));
            assert_eq!(read, delimiter, "{text:?}");
        }
    }

    #[test]
    fn the_text_after_the_first_word_starts_where_the_shell_ends_the_word() {
        for (text, after) in [
            ("a b", Some(" b")),
            ("a", Some("")),
            ("  a;b", Some(";b")),
            ("'a b'\"c d\"&&e", Some("&&e")),
            ("a\\ b\\\nc d", Some(" d")),
            ("a it's", Some(" it's")),
            ("a'b c", None),
            ("a\"b c", None),
            ("; a", None),
            ("", None),
        ] {
            assert_eq!(after_first_word(text), after, "{text:?}");
        }
    }

    #[test]
    fn a_tool_is_named_without_its_directory_or_executable_suffix() {
        for word in ["npx", "npx.cmd", "npx.exe", "/usr/bin/npx", r"C:\n\npx.cmd"] {
            assert_eq!(tool_name(word), "npx", "{word}");
        }
        assert_eq!(tool_name("run.sh"), "run.sh");
    }

    #[test]
    fn an_operator_after_the_cd_prefix_ends_the_words_and_the_plain_form() {
        for command in [
            "cargo test && echo ok",
            "cargo test || true",
            "cargo test; echo",
            "cargo test | grep ok",
            "cargo test > out.log",
            "cargo test 2>&1 | tail",
        ] {
            let parsed = parse_command(command);
            assert!(!parsed.plain, "{command}");
            assert_eq!(parsed.words, ["cargo", "test"], "{command}");
        }
        assert_eq!(
            words("cargo test '|' \"a;b\""),
            ["cargo", "test", "|", "a;b"]
        );
        assert!(parse_command("cargo test '|' \"a;b\"").plain);
    }

    #[test]
    fn the_run_everything_argument_goes_before_the_double_dash_or_at_the_end_of_the_words() {
        let config = GatesConfig::default();
        let at = |command: &str| {
            let recognised = recognise(command, &config).expect("recognised");
            with_run_all(command, &recognised)
        };
        assert_eq!(
            at("cargo nextest run -- --exact a").as_deref(),
            Some("cargo nextest run --no-fail-fast -- --exact a")
        );
        assert_eq!(
            at("cargo test --lib 2>&1 | tail -n 5").as_deref(),
            Some("cargo test --lib --no-fail-fast 2>&1 | tail -n 5")
        );
        assert_eq!(
            at("cargo test --lib 2>log | tail -n 5").as_deref(),
            Some("cargo test --lib --no-fail-fast 2>log | tail -n 5")
        );
        assert_eq!(at("cargo nextest run --no-fail-fast"), None);
    }

    #[test]
    fn a_gates_config_entry_wins_over_the_adapters() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
        std::fs::write(
            dir.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^just test'\nrunner = \"nextest\"\n\n\
             [[gate]]\nmatch = '^cargo test'\ntier = \"cheap\"\n",
        )
        .unwrap();
        let config = crate::gates_config::load(dir.path()).unwrap();
        let wrapped = recognise("just test --cwd web", &config).unwrap();
        assert_eq!(wrapped.runner.as_deref(), Some("nextest"));
        assert_eq!(wrapped.tier, Tier::Suite);
        assert!(wrapped.configured);
        assert!(!wrapped.parallel_safe, "nextest shares cargo's build lock");
        assert_eq!(wrapped.scope.cwd.as_deref(), Some("web"));
        let cheap = recognise("cargo test", &config).unwrap();
        assert_eq!(cheap.runner, None);
        assert_eq!(cheap.tier, Tier::Cheap);
    }

    fn scope_of(root: &Path, command: &str) -> (String, String) {
        let scope = path_scope(command, &GatesConfig::default(), root);
        (scope.dir, scope.workspace_root)
    }

    fn write(root: &Path, path: &str, text: &str) {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn path_scope_resolves_a_cargo_manifest_to_its_workspace_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            root,
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/a\"]\n",
        );
        write(root, "crates/a/Cargo.toml", "[package]\nname = \"a\"\n");
        write(root, "solo/Cargo.toml", "[package]\nname = \"solo\"\n");
        let ws = (String::new(), String::new());
        assert_eq!(
            scope_of(
                root,
                "cargo nextest run --manifest-path crates/a/Cargo.toml"
            ),
            ws
        );
        assert_eq!(
            scope_of(root, "cargo clippy --manifest-path crates/a/Cargo.toml"),
            ws
        );
        assert_eq!(
            scope_of(root, "cd crates && cargo test --manifest-path a/Cargo.toml"),
            ws
        );
        assert_eq!(
            scope_of(root, "cargo test --manifest-path ../x/Cargo.toml"),
            ws,
            "a manifest outside the repository leaves the base"
        );
        assert_eq!(
            scope_of(root, "cd crates/a && cargo test"),
            ("crates/a".to_string(), String::new())
        );
    }

    #[test]
    fn path_scope_gives_an_excluded_cargo_member_its_own_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(
            root,
            "Cargo.toml",
            "[workspace] # root\nmembers = [\"crates/*\"]\nexclude = [\"crates/skip\"]\n",
        );
        write(root, "crates/a/Cargo.toml", "[package]\nname = \"a\"\n");
        write(
            root,
            "crates/skip/Cargo.toml",
            "[package]\nname = \"skip\"\n",
        );
        write(root, "other/Cargo.toml", "[package]\nname = \"other\"\n");
        let own = |path: &str| (path.to_string(), path.to_string());
        assert_eq!(
            scope_of(root, "cargo clippy --manifest-path crates/skip/Cargo.toml"),
            own("crates/skip")
        );
        assert_eq!(
            scope_of(root, "cargo clippy --manifest-path other/Cargo.toml"),
            own("other")
        );
        assert_eq!(
            scope_of(root, "cargo clippy --manifest-path crates/a/Cargo.toml"),
            (String::new(), String::new())
        );
    }

    #[test]
    fn path_scope_resolves_a_package_json_workspace_member_to_the_workspace_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "web/package.json", r#"{"workspaces": ["apps/*"]}"#);
        write(root, "web/apps/site/package.json", r#"{"name": "site"}"#);
        write(root, "pn/pnpm-workspace.yaml", "packages:\n  - 'pkgs/*'\n");
        write(root, "pn/pkgs/ui/package.json", r#"{"name": "ui"}"#);
        write(root, "lone/package.json", r#"{"name": "lone"}"#);
        let member = |dir: &str, ws: &str| (dir.to_string(), ws.to_string());
        assert_eq!(
            scope_of(root, "cd web/apps/site && bunx vitest run"),
            member("web/apps/site", "web")
        );
        assert_eq!(
            scope_of(root, "bunx eslint --cwd web/apps/site src"),
            member("web/apps/site", "web")
        );
        assert_eq!(
            scope_of(root, "cd pn/pkgs/ui && npx jest"),
            member("pn/pkgs/ui", "pn")
        );
        assert_eq!(
            scope_of(root, "cd lone && bun test"),
            member("lone", "lone")
        );
        assert_eq!(
            scope_of(root, "cd web/apps/site && make check"),
            member("web/apps/site", "web"),
            "an unrecognised command keeps its cd directory"
        );
    }

    #[test]
    fn path_scope_of_a_command_no_family_owns_is_its_base() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        assert_eq!(
            scope_of(root, "cd py && pytest -q"),
            ("py".to_string(), "py".to_string())
        );
        assert_eq!(scope_of(root, "make all"), (String::new(), String::new()));
        assert_eq!(join_rel("a/b", "../c\\d.rs").as_deref(), Some("a/c/d.rs"));
        assert_eq!(join_rel("", "../x"), None);
        assert_eq!(join_rel("a", "/abs"), None);
    }

    #[test]
    fn narrow_build_gates_come_from_needs_or_an_earlier_dotnet_build() {
        let gates: Vec<String> = [
            "dotnet build Feeds.sln",
            "dotnet test Feeds.sln --no-build",
            "msbuild Late.sln",
            "bun run build",
            "bun run test",
        ]
        .map(str::to_string)
        .to_vec();
        let none = GatesConfig::default();
        assert_eq!(
            build_gates("dotnet test Feeds.sln --no-build", &gates, &none),
            ["dotnet build Feeds.sln"]
        );
        assert_eq!(
            build_gates("dotnet test A.csproj --no-build --filter X", &gates, &none),
            ["dotnet build Feeds.sln", "msbuild Late.sln"]
        );
        assert!(build_gates("dotnet test Feeds.sln", &gates, &none).is_empty());
        assert!(build_gates("dotnet test Feeds.sln -- --no-build", &gates, &none).is_empty());
        assert!(build_gates("bun run test", &gates, &none).is_empty());
        let config = loaded(
            "[[gate]]\nmatch = '^bun run test'\nneeds = [\"bun run build\", \"bun run gone\"]\n",
        );
        assert_eq!(
            build_gates("bun run test", &gates, &config),
            ["bun run build"]
        );
        assert!(recognise("bun run test", &config).unwrap().needs_build);
        assert!(
            recognise("dotnet test Feeds.sln --no-build", &none)
                .unwrap()
                .needs_build
        );
        assert!(
            !recognise("dotnet test Feeds.sln", &none)
                .unwrap()
                .needs_build
        );
    }

    #[test]
    fn an_unknown_command_is_not_recognised() {
        assert!(recognise("make all", &GatesConfig::default()).is_none());
    }

    #[test]
    fn without_passes_drops_only_the_lines_the_adapter_reads_as_passes() {
        let log = "        PASS [   0.010s] it a\ntest b ... ok\r\ntest c ... FAILED\n";
        let kept = without_passes(log.as_bytes(), None);
        assert_eq!(kept, b"test c ... FAILED\n");
        assert_eq!(
            without_passes(log.as_bytes(), Some("nextest")),
            b"test c ... FAILED\n"
        );
    }

    #[test]
    fn a_pattern_renders_as_a_filterset_and_reads_back() {
        let pattern = Pattern::Leaf(Field::Name, Matcher::Contains("a".into()))
            .or(Pattern::Leaf(Field::Name, Matcher::Equal("b".into())))
            .and(Pattern::Leaf(Field::Binary, Matcher::glob("it").unwrap()))
            .or(Pattern::Leaf(Field::Name, Matcher::regex("x/y").unwrap()));
        let text = pattern.to_string();
        assert_eq!(
            text,
            r"((test(~a) | test(=b)) & binary(#it)) | test(/x\/y/)"
        );
        assert_eq!(Pattern::parse(&text), Some(pattern));
    }

    #[test]
    fn a_binary_or_package_leaf_has_no_answer_without_a_binary() {
        let package = Pattern::Leaf(Field::Package, Matcher::Equal("tomlctl".into()));
        assert_eq!(package.matches(&TestId::named("a")), None);
        let either = package.or(Pattern::Leaf(Field::Name, Matcher::Equal("a".into())));
        assert_eq!(either.matches(&TestId::named("a")), Some(true));
    }

    fn fixture(family: &str, name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/gate_runner")
            .join(family)
            .join(name)
    }

    fn ids(passed: &[&str], failed: &[&str]) -> ReportIds {
        let owned = |list: &[&str]| list.iter().map(|id| (*id).to_string()).collect();
        ReportIds {
            passed: owned(passed),
            failed: owned(failed),
        }
    }

    /// The report spec `runner`'s adapter gives, as `recognise` carries it.
    fn spec(runner: &str) -> ReportSpec {
        adapter_for(runner)
            .and_then(|adapter| adapter.report(runner))
            .expect("a report spec")
    }

    #[test]
    fn a_report_format_reads_back_from_its_text() {
        for format in [
            ReportFormat::Junit,
            ReportFormat::Trx,
            ReportFormat::VitestJson,
            ReportFormat::Console,
        ] {
            assert_eq!(ReportFormat::parse(format.as_str()), Some(format));
        }
        assert_eq!(ReportFormat::parse("JUnit"), None);
        assert_eq!(ReportFormat::parse(""), None);
    }

    #[test]
    fn each_js_and_dotnet_report_maps_to_its_runners_ids() {
        let read = |runner: &str, family: &str, name: &str, root: Option<&str>| {
            let format = spec(runner).format;
            read_report_ids(runner, &fixture(family, name), format, root)
                .expect("the fixture reads")
                .expect("the runner maps its report")
        };
        assert_eq!(
            read("vitest", "js", "vitest.json", Some("/repo")),
            ids(&["src/util.test.ts"], &["src/cart.test.ts"])
        );
        assert_eq!(
            read("jest", "js", "jest.json", Some("/repo")),
            ids(
                &["src/price/format.test.js", "src/util.test.js"],
                &["src/cart.test.js"]
            )
        );
        let bun = read("bun", "js", "bun-junit.xml", None);
        assert_eq!(bun.passed, ["add > returns the sum", "adds two"]);
        assert_eq!(
            bun.failed,
            parse_log(
                &std::fs::read(fixture("js", "bun.log")).unwrap(),
                Some("bun")
            )
            .failed
        );
        let passed = [
            "Ns.Calc.Adds(a: 2)",
            "Ns.Calc.Subtracts",
            "Ns.Parser.Accepts",
        ];
        assert_eq!(
            read("vstest", "dotnet", "vstest.trx", None),
            ids(&passed, &["Ns.Calc.Adds(a: 1)", "Ns.Parser.Rejects"])
        );
        assert_eq!(
            read("mtp", "dotnet", "mtp.trx", None),
            ids(&passed, &["Ns.Calc.Adds(a: 1)", "Ns.Net.Fetches"])
        );
    }

    #[test]
    fn a_console_report_or_an_unmapped_runner_has_no_report_ids() {
        let missing = Path::new("no/such/report");
        assert_eq!(
            read_report_ids("pytest", missing, ReportFormat::Console, None).unwrap(),
            None
        );
        assert_eq!(
            read_report_ids("make", missing, ReportFormat::Junit, None).unwrap(),
            None
        );
        let junit = fixture("js", "bun-junit.xml");
        assert_eq!(
            read_report_ids("nextest", &junit, ReportFormat::Junit, None).unwrap(),
            None,
            "the cargo adapter maps no report"
        );
        assert!(read_report_ids("bun", missing, ReportFormat::Junit, None).is_err());
    }

    #[test]
    fn report_arguments_are_filled_for_a_path() {
        let path = Path::new("/run/dir/vitest.report.json");
        assert_eq!(
            fill_report_args(&spec("vitest"), path).as_deref(),
            Some(
                "--reporter=default --reporter=json \
                 --outputFile.json='/run/dir/vitest.report.json'"
            )
        );
        assert_eq!(
            fill_report_args(&spec("bun"), path).as_deref(),
            Some("--reporter=junit --reporter-outfile='/run/dir/vitest.report.json'")
        );
        let trx = Path::new("/run/dir/a.trx");
        assert_eq!(
            fill_report_args(&spec("vstest"), trx).as_deref(),
            Some("--results-directory '/run/dir' --logger 'trx;LogFilePrefix=a.trx'")
        );
        assert_eq!(
            fill_report_args(&spec("mtp"), trx).as_deref(),
            Some("--results-directory '/run/dir' --report-xunit-trx")
        );
        let console = spec("pytest");
        assert_eq!(fill_report_args(&console, path), Some(console.args.clone()));
    }

    #[test]
    fn a_path_the_shell_would_split_or_expand_is_quoted_or_refused() {
        let odd = Path::new("/run/it's a $HOME/r`x`.trx");
        let filled = |args: &str| {
            let spec = ReportSpec {
                args: args.to_string(),
                format: ReportFormat::Trx,
            };
            fill_report_args(&spec, odd)
        };
        assert_eq!(
            filled("--out={report}").as_deref(),
            Some(r"--out='/run/it'\''s a $HOME/r`x`.trx'")
        );
        assert_eq!(
            filled("--logger 'trx;LogFileName={report_name}' --dir {report_dir}").as_deref(),
            Some(r"--logger 'trx;LogFileName=r`x`.trx' --dir '/run/it'\''s a $HOME'")
        );
        assert_eq!(
            filled("--out=\"{report}\""),
            None,
            "$ expands in double quotes"
        );
        assert_eq!(
            filled("\\{report} {other}").as_deref(),
            Some(r"\{report} {other}"),
            "an escaped brace is no placeholder"
        );
        assert_eq!(filled("'{report}"), None, "an unclosed quote");
        let plain = Path::new("/run/a b/r.trx");
        let spec = ReportSpec {
            args: "--out=\"{report}\"".to_string(),
            format: ReportFormat::Trx,
        };
        assert_eq!(
            fill_report_args(&spec, plain).as_deref(),
            Some("--out=\"/run/a b/r.trx\"")
        );
    }

    #[test]
    fn a_binary_id_gives_its_package_and_binary_name() {
        assert_eq!(package_name("tomlctl::it"), "tomlctl");
        assert_eq!(package_name("tomlctl"), "tomlctl");
        assert_eq!(binary_name("tomlctl::it").as_deref(), Some("it"));
        assert_eq!(binary_name("my-crate::bin/tool").as_deref(), Some("tool"));
        assert_eq!(binary_name("tomlctl").as_deref(), Some("tomlctl"));
        assert_eq!(binary_name("my-crate"), None);
    }
}
