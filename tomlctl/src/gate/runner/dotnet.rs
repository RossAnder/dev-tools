//! .NET's test runners: `dotnet test` under VSTest (runner `vstest`) and under
//! Microsoft.Testing.Platform (runner `mtp`). Both take the same command
//! words; the platform is the one `DOTNET_TEST_RUNNER` names among the
//! command's assignments, else the `test.runner` key of the `global.json`
//! that `dotnet` finds from the directory the run starts in, else VSTest.
//! Neither lists passed tests in its default console log, so each writes a
//! TRX report, whose `testName` is the id the console log names. An accept
//! check is proved from the report's fully qualified names, never from those
//! display names.
//!
//! The MTP forms are xUnit.net v3's: `--filter-method`, `--stop-on-fail` and
//! `--report-xunit-trx` are options xUnit.net registers, not the platform.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::report::{Outcome, ReportCase};
use super::{
    Adapter, Command, Field, Matcher, Naming, Negation, Pattern, Recognised, ReportFormat,
    ReportIds, ReportSpec, Selection, TestId, join_rel, nearest_up, normal_dir, rerun_text,
    selection_names_unless, selection_words, shell_word,
};
use crate::gates_config::Tier;

pub(super) struct Dotnet;

const VSTEST: &str = "vstest";
const MTP: &str = "mtp";

/// The values `global.json`'s `test.runner` and `DOTNET_TEST_RUNNER` take.
const VSTEST_NAME: &str = "VSTest";
const MTP_NAME: &str = "Microsoft.Testing.Platform";
const RUNNER_VARIABLE: &str = "DOTNET_TEST_RUNNER";

/// The report arguments, `{report_dir}` being the directory the caller reads
/// every `*.trx` of and `{report_name}` a prefix. A solution or a
/// multi-targeted project writes one report per project and framework, so no
/// fixed file name is given: VSTest's prefix gets the framework and a time
/// appended, and MTP names each report itself.
const VSTEST_REPORT: &str =
    "--results-directory {report_dir} --logger 'trx;LogFilePrefix={report_name}'";
const MTP_REPORT: &str = "--results-directory {report_dir} --report-xunit-trx";

/// MTP's exit code for a run that selected no test, which a solution rerun
/// gets from each project holding none of the failed tests.
const MTP_IGNORE_NO_TESTS: &str = "--ignore-exit-code 8";
/// The arguments that select the failed tests in a VSTest and an MTP rerun.
const VSTEST_RERUN: &str = "--filter {ids_filter:FullyQualifiedName}";
const MTP_RERUN: &str = "--filter-method {ids_methods}";

/// VSTest exits 0 when its filter selects no test unless this setting is on,
/// so a narrowed rerun whose ids match nothing would read as a pass.
const NO_TESTS_IS_ERROR: &str = "RunConfiguration.TreatNoTestsAsError=true";

/// Options that narrow which tests run. xUnit.net's MTP filters take every
/// following word up to the next option as a value.
const SELECTION_VALUED: &[&str] = &["--filter", "--treenode-filter", "--filter-uid"];
const SELECTION_MULTI: &[&str] = &[
    "--filter-class",
    "--filter-not-class",
    "--filter-method",
    "--filter-not-method",
    "--filter-namespace",
    "--filter-not-namespace",
    "--filter-trait",
    "--filter-not-trait",
    "--filter-query",
];
const SELECTION_BARE: &[&str] = &["-t", "--list-tests"];

/// How a .NET selection names tests: a filter value does, and the words an
/// xUnit.net `--filter-not-` option takes are tests left out.
const NAMING: Naming = Naming {
    not_naming: &[],
    filtersets: &[],
    excluding: Some("--filter-not-"),
};

/// A `--filter` value with a `!=` or `!~` condition runs every test but the
/// ones it leaves out, so names none the run is narrowed to.
const NEGATIONS: &[Negation] = &[("--filter", |value| {
    value.contains("!=") || value.contains("!~")
})];

/// Options naming the projects, solutions or modules a run covers.
const PATH_VALUED: &[&str] = &["--project", "--solution", "--test-modules"];

/// Options that take a value and can change what is built or run.
const SCOPE_VALUED: &[&str] = &[
    "-c",
    "--configuration",
    "-f",
    "--framework",
    "-r",
    "--runtime",
    "-a",
    "--arch",
    "--os",
    "-s",
    "--settings",
    "-e",
    "--environment",
    "-o",
    "--output",
    "--artifacts-path",
    "--test-adapter-path",
    "--config-file",
    "--root-directory",
    "-p",
    "--property",
    "/p",
    "/property",
];

/// Options that take a value and change only how a run reports or paces
/// itself.
const CONTROL_VALUED: &[&str] = &[
    "-v",
    "--verbosity",
    "-l",
    "--logger",
    "-d",
    "--diag",
    "--collect",
    "--blame-crash-dump-type",
    "--blame-hang-dump-type",
    "--blame-hang-timeout",
    "--results-directory",
    "--results-directory-layout",
    "--diagnostic-output-directory",
    "--minimum-expected-tests",
    "--max-parallel-test-modules",
    "--timeout",
    "--show-test-results",
    "--ignore-exit-code",
    "--report-trx-filename",
    "--report-xunit-trx-filename",
    "--report-junit-filename",
    "--report-xunit-junit-filename",
];

const CONTROL_BARE: &[&str] = &[
    "--no-build",
    "--no-restore",
    "--no-dependencies",
    "--nologo",
    "--no-logo",
    "--no-banner",
    "--no-ansi",
    "--no-progress",
    "--no-artifact-post-processing",
    "--interactive",
    "--disable-build-servers",
    "--blame",
    "--blame-crash",
    "--blame-crash-collect-always",
    "--blame-hang",
    "--no-launch-profile",
    "--no-launch-profile-arguments",
    "--report-trx",
    "--report-xunit-trx",
    "--report-junit",
    "--report-xunit-junit",
];

/// Options that end a run early: MTP's whole-run failure limit and xUnit.net's
/// stop after the first failure, when given `on`.
const MAX_FAILED: &str = "--maximum-failed-tests";
const STOP_ON_FAIL: &str = "--stop-on-fail";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Platform {
    VsTest,
    Mtp,
}

impl Platform {
    fn runner(self) -> &'static str {
        match self {
            Platform::VsTest => VSTEST,
            Platform::Mtp => MTP,
        }
    }

    fn of_runner(runner: &str) -> Option<Platform> {
        match runner {
            VSTEST => Some(Platform::VsTest),
            MTP => Some(Platform::Mtp),
            _ => None,
        }
    }
}

fn tool_name(word: &str) -> &str {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    base.strip_suffix(".exe").unwrap_or(base)
}

fn is_dotnet_test(words: &[String]) -> bool {
    matches!(words, [dotnet, test, ..] if tool_name(dotnet) == "dotnet" && test == "test")
}

/// Whether `command` is a `dotnet test` that runs what an earlier build left,
/// by a `--no-build` before any `--`.
pub(super) fn skips_build(command: &Command) -> bool {
    is_dotnet_test(&command.words)
        && command
            .words
            .iter()
            .take_while(|word| *word != "--")
            .any(|word| word == "--no-build")
}

/// Whether `command` is a `dotnet build`, a `dotnet msbuild` or an `msbuild`.
pub(super) fn is_build(command: &Command) -> bool {
    match command.words.as_slice() {
        [tool, verb, ..] if tool_name(tool) == "dotnet" => verb == "build" || verb == "msbuild",
        [tool, ..] => tool_name(tool).eq_ignore_ascii_case("msbuild"),
        [] => false,
    }
}

/// The platform a recognised value of `DOTNET_TEST_RUNNER` among the command's
/// assignments, else in the inherited environment, selects. An empty or
/// unrecognised value selects none, and `dotnet` falls back to `global.json`.
fn platform_of(env: &[String], inherited: Option<&str>) -> Option<Platform> {
    let value = env
        .iter()
        .rev()
        .find_map(|word| word.strip_prefix(RUNNER_VARIABLE)?.strip_prefix('='))
        .or(inherited)?;
    if value.eq_ignore_ascii_case(MTP_NAME) {
        Some(Platform::Mtp)
    } else if value.eq_ignore_ascii_case(VSTEST_NAME) {
        Some(Platform::VsTest)
    } else {
        None
    }
}

/// The platform the first `global.json` at or above `start` selects: VSTest
/// when there is none or it has no `test.runner`; none when one cannot be
/// read or names a runner the docs do not.
fn platform_from_global_json(start: &Path) -> Option<Platform> {
    let start = std::fs::canonicalize(start).unwrap_or_else(|_| start.to_path_buf());
    for dir in start.ancestors() {
        match std::fs::read(dir.join("global.json")) {
            Ok(bytes) => return platform_in(&bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    Some(Platform::VsTest)
}

/// The platform a `global.json` body selects.
fn platform_in(bytes: &[u8]) -> Option<Platform> {
    let text = std::str::from_utf8(bytes).ok()?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let root: Value = serde_json::from_str(&without_comments(text)).ok()?;
    let runner = match root.as_object()?.get("test") {
        None => return Some(Platform::VsTest),
        Some(test) => test.as_object()?.get("runner"),
    };
    match runner {
        None => Some(Platform::VsTest),
        Some(Value::String(name)) if name == MTP_NAME => Some(Platform::Mtp),
        Some(Value::String(name)) if name == VSTEST_NAME => Some(Platform::VsTest),
        Some(_) => None,
    }
}

/// `text` with its `//` and `/* */` comments outside strings turned to
/// spaces, so a `global.json` that carries comments parses as JSON.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_string = false;
    while let Some(c) = chars.next() {
        if in_string {
            out.push(c);
            if c == '\\' {
                if let Some(next) = chars.next() {
                    out.push(next);
                }
            } else if c == '"' {
                in_string = false;
            }
            continue;
        }
        match (c, chars.peek()) {
            ('"', _) => {
                in_string = true;
                out.push(c);
            }
            ('/', Some('/')) => {
                for skipped in chars.by_ref() {
                    if skipped == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            ('/', Some('*')) => {
                chars.next();
                let mut last = ' ';
                for skipped in chars.by_ref() {
                    if last == '*' && skipped == '/' {
                        break;
                    }
                    last = skipped;
                }
                out.push(' ');
            }
            _ => out.push(c),
        }
    }
    out
}

/// The directory a run starts in: the command's `cd` directory read from the
/// root its caller passed, else from the process's current directory.
fn start_dir(command: &Command) -> Option<PathBuf> {
    // With no root given, a gate command still starts at the repository root
    // the gate runs it from, not wherever tomlctl happens to run.
    let here = match &command.root {
        Some(root) => root.clone(),
        None => {
            let cwd = std::env::current_dir().ok()?;
            crate::discover_repo_root(&cwd).flatten().unwrap_or(cwd)
        }
    };
    Some(match &command.cd {
        Some(dir) => here.join(dir),
        None => here,
    })
}

#[derive(Default)]
struct Parsed {
    paths: Vec<String>,
    other: Vec<String>,
    selection: Vec<String>,
    /// The words a rerun keeps before any `--`: the head and every option but
    /// a selecting one.
    kept: Vec<String>,
    /// The words after a `--`, less any selecting option for MTP.
    after: Option<Vec<String>>,
    stops: bool,
    results_directory: bool,
    /// An option whose arity is unknown is followed by a word that may be its
    /// value, so which words are paths cannot be told.
    doubtful: bool,
}

/// A flag word split into its name and an inline value given after `:` or
/// `=`, as `--logger:trx` or `-p:A=B`.
fn split_flag(word: &str) -> (&str, Option<&str>) {
    match word.find([':', '=']) {
        Some(at) if at > 1 => (&word[..at], Some(&word[at + 1..])),
        _ => (word, None),
    }
}

fn takes_value(name: &str) -> bool {
    SELECTION_VALUED.contains(&name)
        || PATH_VALUED.contains(&name)
        || SCOPE_VALUED.contains(&name)
        || CONTROL_VALUED.contains(&name)
        || name == MAX_FAILED
        || name == STOP_ON_FAIL
}

fn known_bare(name: &str) -> bool {
    SELECTION_BARE.contains(&name) || CONTROL_BARE.contains(&name)
}

/// Whether `word` is an option: a dashed word or an MSBuild `/p:` property.
fn is_option(word: &str) -> bool {
    word.starts_with('-') || word.starts_with("/p:") || word.starts_with("/property:")
}

/// Reads the words after `dotnet test`. Under VSTest the words after `--`
/// are RunSettings; under MTP they reach the test application, which takes
/// the same options the words before it may carry.
fn parse_args(head: &[String], args: &[String], platform: Platform) -> Parsed {
    let mut parsed = Parsed {
        kept: head.to_vec(),
        ..Parsed::default()
    };
    let mut index = 0;
    let mut after_dashes = false;
    while index < args.len() {
        let word = args[index].as_str();
        index += 1;
        if word == "--" && !after_dashes {
            after_dashes = true;
            parsed.after = Some(Vec::new());
            if platform == Platform::VsTest {
                let settings = args[index..].to_vec();
                parsed.other.extend(settings.iter().cloned());
                parsed.after = Some(settings);
                break;
            }
            continue;
        }
        let mut words: Vec<String> = vec![word.to_string()];
        if !is_option(word) {
            parsed.paths.push(normal_dir(word));
            keep(&mut parsed, after_dashes, words);
            continue;
        }
        let (name, inline) = split_flag(word);
        let mut value = inline.map(str::to_string);
        if SELECTION_MULTI.contains(&name) {
            while let Some(next) = args.get(index).filter(|next| !is_option(next)) {
                words.push(next.clone());
                index += 1;
            }
            parsed.selection.extend(words);
            continue;
        }
        if takes_value(name) && inline.is_none() {
            if let Some(next) = args.get(index) {
                value = Some(next.clone());
                words.push(next.clone());
                index += 1;
            }
        } else if inline.is_none()
            && !known_bare(name)
            && args.get(index).is_some_and(|next| !is_option(next))
        {
            parsed.doubtful = true;
        }
        if SELECTION_VALUED.contains(&name) || SELECTION_BARE.contains(&name) {
            parsed.selection.extend(words);
            continue;
        }
        if PATH_VALUED.contains(&name) {
            if let Some(value) = &value {
                parsed.paths.push(normal_dir(value));
            }
        } else if name == MAX_FAILED {
            parsed.stops = true;
        } else if name == STOP_ON_FAIL {
            parsed.stops = value.as_deref() == Some("on");
        } else if name == "--results-directory" {
            parsed.results_directory = true;
        } else if !CONTROL_VALUED.contains(&name) && !CONTROL_BARE.contains(&name) {
            parsed.other.extend(words.iter().cloned());
        }
        keep(&mut parsed, after_dashes, words);
    }
    parsed.paths.sort();
    parsed.paths.dedup();
    parsed
}

fn keep(parsed: &mut Parsed, after_dashes: bool, words: Vec<String>) {
    match (&mut parsed.after, after_dashes) {
        (Some(after), true) => after.extend(words),
        _ => parsed.kept.extend(words),
    }
}

fn parse(command: &Command, platform: Platform) -> Option<Parsed> {
    if !is_dotnet_test(&command.words) {
        return None;
    }
    Some(parse_args(
        &command.words[..2],
        &command.words[2..],
        platform,
    ))
}

fn is_solution(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        ["sln", "slnx", "slnf"]
            .iter()
            .any(|solution| ext.eq_ignore_ascii_case(solution))
    })
}

/// Whether a run covers several test projects: it names more than one path,
/// or a solution, or a directory, the start directory when it names none,
/// that holds a solution file `dotnet test` would pick.
fn covers_many_projects(command: &Command, parsed: &Parsed) -> bool {
    match parsed.paths.as_slice() {
        [] => start_dir(command).is_some_and(|dir| holds_solution(&dir)),
        [path] => {
            is_solution(Path::new(path))
                || start_dir(command).is_some_and(|dir| holds_solution(&dir.join(path)))
        }
        _ => true,
    }
}

fn holds_solution(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .filter_map(Result::ok)
            .any(|entry| is_solution(&entry.path()) && entry.path().is_file())
    })
}

/// The platform of a recognised command, read back from its runner id.
fn platform(recognised: &Recognised) -> Option<Platform> {
    Platform::of_runner(recognised.runner.as_deref()?)
}

impl Adapter for Dotnet {
    fn runners(&self) -> &'static [&'static str] {
        &[VSTEST, MTP]
    }

    fn recognise(&self, command: &Command) -> Option<Recognised> {
        if !is_dotnet_test(&command.words) {
            return None;
        }
        let inherited = std::env::var(RUNNER_VARIABLE).ok();
        let platform = match platform_of(&command.env, inherited.as_deref()) {
            Some(platform) => platform,
            None => platform_from_global_json(&start_dir(command)?)?,
        };
        let parsed = parse(command, platform)?;
        let mut recognised = Recognised::new(Some(platform.runner()), Tier::Suite, command);
        recognised.scope.paths = parsed.paths.clone();
        recognised.scope.other = parsed.other.clone();
        recognised.selection = (!parsed.selection.is_empty()).then(|| Selection {
            words: parsed.selection.clone(),
        });
        recognised.stops_early = parsed.stops;
        recognised.parallel_safe = parsed.kept.iter().any(|word| word == "--no-build");
        recognised.needs_build = recognised.parallel_safe;
        recognised.report = (!parsed.results_directory)
            .then(|| self.report(platform.runner()))
            .flatten();
        Some(recognised)
    }

    fn names_tests(&self, recognised: &Recognised, _wrapped: bool) -> bool {
        selection_names_unless(selection_words(recognised), &NAMING, NEGATIONS)
    }

    fn is_pass_line(&self, line: &[u8]) -> bool {
        static PASS: LazyLock<regex::bytes::Regex> = LazyLock::new(|| {
            regex::bytes::Regex::new(
                r"^(Passed .+ \[(< ?)?[0-9][^\]]*\]|passed (\(try [0-9]+\) )?.+ \((< ?)?[0-9][^()]*\))$",
            )
            .expect("valid regex")
        });
        PASS.is_match(line)
    }

    fn summary(&self, lines: &[&str]) -> Vec<String> {
        static MTP_HEADER: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^Test run summary:").expect("valid regex"));
        static MTP_COUNT: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^ +(total|failed|succeeded|skipped): [0-9]+").expect("valid regex")
        });
        let mut pieces = Vec::new();
        let mut in_summary = false;
        for line in lines {
            if MTP_HEADER.is_match(line) {
                in_summary = true;
                pieces.push((*line).to_string());
            } else if in_summary && MTP_COUNT.is_match(line) {
                pieces.push((*line).to_string());
            } else {
                in_summary = false;
            }
        }
        pieces.extend(
            lines
                .iter()
                .filter(|line| VSTEST_SUMMARY.is_match(line))
                .map(|line| (*line).to_string()),
        );
        pieces
    }

    fn failed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        console_ids(lines, &MTP_FAILED, &VSTEST_FAILED)
    }

    fn passed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        console_ids(lines, &MTP_PASSED, &VSTEST_PASSED)
    }

    fn shares_build_lock(&self, _runner: &str) -> bool {
        true
    }

    fn report(&self, runner: &str) -> Option<ReportSpec> {
        let args = match Platform::of_runner(runner)? {
            Platform::VsTest => VSTEST_REPORT,
            Platform::Mtp => MTP_REPORT,
        };
        Some(ReportSpec {
            args: args.to_string(),
            format: ReportFormat::Trx,
        })
    }

    fn report_ids(
        &self,
        runner: &str,
        cases: &[ReportCase],
        _root: Option<&str>,
    ) -> Option<ReportIds> {
        Platform::of_runner(runner)?;
        let (passed, failed) = report_ids(cases);
        Some(ReportIds { passed, failed })
    }

    /// A pattern over fully qualified names, never display names, whose form
    /// the test framework decides. The check must run where the gate runs,
    /// with its paths, or as a project under the gate's solution, and the
    /// gate must select nothing.
    fn narrows(
        &self,
        check: &Recognised,
        gate: &Recognised,
        _extra: Option<&[String]>,
    ) -> Option<Pattern> {
        let platform = platform(check)?;
        let check_parsed = parse(&check.command, platform)?;
        let gate_parsed = parse(&gate.command, platform)?;
        if check_parsed.doubtful || gate_parsed.doubtful || gate.selection.is_some() {
            return None;
        }
        if check.scope.cd != gate.scope.cd || check.scope.other != gate.scope.other {
            return None;
        }
        if check.scope.paths != gate.scope.paths && project_under_solution(check, gate).is_none() {
            return None;
        }
        selection_pattern(&check_parsed.selection, platform)
    }

    /// VSTest reruns through one `--filter` of `FullyQualifiedName` terms, with
    /// no-tests-is-an-error set so a filter that matches nothing fails, unless
    /// the run covers a solution or several projects, where every project
    /// without a failed test would fail it. MTP reruns with one
    /// `--filter-method` naming each failed method, after `--`, ignoring the
    /// exit 8 of a project the filter selects no test in.
    fn default_rerun(&self, recognised: &Recognised) -> Option<String> {
        let platform = platform(recognised)?;
        let parsed = parse(&recognised.command, platform)?;
        if parsed.doubtful {
            return None;
        }
        let ignores_codes = parsed
            .kept
            .iter()
            .chain(parsed.after.iter().flatten())
            .any(|word| split_flag(word).0 == "--ignore-exit-code");
        let many = covers_many_projects(&recognised.command, &parsed);
        let after = parsed.after.unwrap_or_default();
        let quoted = |words: &[String]| -> String {
            words
                .iter()
                .map(|word| format!(" {}", shell_word(word)))
                .collect()
        };
        let tail = match platform {
            Platform::VsTest if many && after.is_empty() => format!(" {VSTEST_RERUN}"),
            Platform::VsTest if many => format!(" {VSTEST_RERUN} --{}", quoted(&after)),
            Platform::VsTest => format!(" {VSTEST_RERUN} --{} {NO_TESTS_IS_ERROR}", quoted(&after)),
            Platform::Mtp => {
                let ignore = if ignores_codes {
                    String::new()
                } else {
                    format!(" {MTP_IGNORE_NO_TESTS}")
                };
                format!(" --{}{ignore} {MTP_RERUN}", quoted(&after))
            }
        };
        Some(rerun_text(&recognised.command, &parsed.kept, &tail))
    }

    /// With no command to read, a run is taken to cover several projects, so
    /// VSTest's rerun sets no no-tests-is-an-error and MTP's ignores exit 8.
    fn rerun_args(&self, runner: &str) -> Option<String> {
        Some(match Platform::of_runner(runner)? {
            Platform::VsTest => VSTEST_RERUN.to_string(),
            Platform::Mtp => format!("-- {MTP_IGNORE_NO_TESTS} {MTP_RERUN}"),
        })
    }
}

static VSTEST_SUMMARY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(Passed|Failed)! +- Failed:").expect("valid regex"));
static MTP_FAILED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^failed (\(try [0-9]+\) )?(.+) \([^()]*\)$").expect("valid regex")
});
static MTP_PASSED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^passed (\(try [0-9]+\) )?(.+) \([^()]*\)$").expect("valid regex")
});
static VSTEST_FAILED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ +Failed (.+) \[[^\]]*\]$").expect("valid regex"));
static VSTEST_PASSED: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^ +Passed (.+) \[[^\]]*\]$").expect("valid regex"));

/// The ids of the lines `mtp` or `vstest` matches, each read only in a log
/// that carries that platform's summary, as the shell extractor reads them.
fn console_ids(lines: &[&str], mtp: &Regex, vstest: &Regex) -> Vec<TestId> {
    let mut ids = Vec::new();
    if lines
        .iter()
        .any(|line| line.starts_with("Test run summary:"))
    {
        ids.extend(
            lines
                .iter()
                .filter_map(|line| mtp.captures(line))
                .map(|capture| TestId::named(&capture[2])),
        );
    }
    if lines.iter().any(|line| VSTEST_SUMMARY.is_match(line)) {
        ids.extend(
            lines
                .iter()
                .filter_map(|line| vstest.captures(line))
                .map(|capture| TestId::named(&capture[1])),
        );
    }
    ids
}

/// The passed and failed ids of a TRX report either platform wrote, each
/// sorted and unique. A case's `testName` is the display name its console log
/// prints; a skipped case is in neither list.
pub(super) fn report_ids(cases: &[ReportCase]) -> (Vec<String>, Vec<String>) {
    let mut passed = BTreeSet::new();
    let mut failed = BTreeSet::new();
    for case in cases {
        match case.outcome {
            Outcome::Passed => {
                passed.insert(case.name.clone());
            }
            Outcome::Failed => {
                failed.insert(case.name.clone());
            }
            Outcome::Skipped => {}
        }
    }
    (passed.into_iter().collect(), failed.into_iter().collect())
}

/// The fully qualified names a .NET run's TRX reports give: for each id the
/// run names a test by, the names of its methods, and the assemblies the
/// reports ran, each the lowercase path as TRX spells it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Qualified {
    pub(crate) by_id: BTreeMap<String, BTreeSet<String>>,
    pub(crate) storages: BTreeSet<String>,
}

/// `<id file>.fqn`, the fully qualified names of an id file's ids.
pub(crate) fn qualified_path(id_file: &Path) -> PathBuf {
    let mut name = id_file.as_os_str().to_owned();
    name.push(".fqn");
    PathBuf::from(name)
}

/// `<log>.assemblies`, the assembly names a run's reports ran, one per line.
pub(crate) fn assemblies_path(log: &Path) -> PathBuf {
    let mut name = log.as_os_str().to_owned();
    name.push(".assemblies");
    PathBuf::from(name)
}

/// Whether `runner` is one this family proves accept checks of by fully
/// qualified name.
pub(crate) fn proves_by_qualified_name(runner: &str) -> bool {
    Platform::of_runner(runner).is_some()
}

/// The qualified names of the TRX report, or directory of them, at `path`;
/// none for another runner or a report that cannot be read.
pub(crate) fn read_qualified(runner: &str, path: &Path) -> Option<Qualified> {
    Platform::of_runner(runner)?;
    let cases = super::report::read_report(path, ReportFormat::Trx).ok()?;
    Some(qualified_of(&cases))
}

fn qualified_of(cases: &[ReportCase]) -> Qualified {
    let mut qualified = Qualified::default();
    for case in cases {
        if let Some(name) = &case.qualified {
            qualified
                .by_id
                .entry(case.name.clone())
                .or_default()
                .insert(without_arguments(name).to_string());
        }
        if let Some(storage) = &case.storage {
            qualified
                .storages
                .insert(storage.replace('\\', "/").to_lowercase());
        }
    }
    qualified
}

/// A method name less a theory's arguments, which `FullyQualifiedName` and
/// `--filter-method` never carry.
fn without_arguments(name: &str) -> &str {
    match name.find('(') {
        Some(at) if name.ends_with(')') => &name[..at],
        _ => name,
    }
}

/// Whether the run's log names as many assemblies as its reports ran: one
/// VSTest result line, or one MTP module line, per test assembly and target
/// framework. A project whose report is missing, as when its test host died,
/// leaves the reports short of the log.
pub(crate) fn reports_cover_log(qualified: &Qualified, log: &[u8]) -> bool {
    static VSTEST_ASSEMBLY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(?:Passed|Failed)! +- Failed:.* - (.+)$").expect("valid regex")
    });
    static MTP_MODULE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"^(\S.*\.(?:dll|exe) \([^()]*\)) (?:[a-z]|Zero tests ran)")
            .expect("valid regex")
    });
    let text = String::from_utf8_lossy(log);
    let assemblies: BTreeSet<&str> = text
        .lines()
        .map(|line| line.trim_end_matches('\r').trim_start())
        .filter_map(|line| {
            VSTEST_ASSEMBLY
                .captures(line)
                .or_else(|| MTP_MODULE.captures(line))
                .and_then(|capture| capture.get(1))
                .map(|found| found.as_str())
        })
        .collect();
    !assemblies.is_empty() && assemblies.len() == qualified.storages.len()
}

/// The assembly a TRX storage or a project names: its file name, lowercase,
/// less a `.dll`, `.exe` or project extension.
pub(crate) fn assembly_name(path: &str) -> String {
    let name = path
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(path)
        .to_lowercase();
    [".dll", ".exe", ".csproj", ".fsproj", ".vbproj"]
        .iter()
        .find_map(|ext| name.strip_suffix(ext))
        .map_or_else(|| name.clone(), str::to_string)
}

fn is_project_file(path: &Path) -> bool {
    path.extension().is_some_and(|ext| {
        ["csproj", "fsproj", "vbproj"]
            .iter()
            .any(|project| ext.eq_ignore_ascii_case(project))
    })
}

/// The assemblies a check's one project may build, when the check runs that
/// project under the gate's solution: the project file's name, or for a
/// directory the names of the project files in it, else the directory's.
/// None when the check is not such a run.
pub(crate) fn project_under_solution(check: &Recognised, gate: &Recognised) -> Option<Vec<String>> {
    if platform(check).is_none() || platform(check) != platform(gate) {
        return None;
    }
    let gate_is_solution = match gate.scope.paths.as_slice() {
        [path] => is_solution(Path::new(path)),
        [] => start_dir(&gate.command).is_some_and(|dir| holds_solution(&dir)),
        _ => false,
    };
    let [project] = check.scope.paths.as_slice() else {
        return None;
    };
    if !gate_is_solution || is_solution(Path::new(project)) || check.scope.cd != gate.scope.cd {
        return None;
    }
    if is_project_file(Path::new(project)) {
        return Some(vec![assembly_name(project)]);
    }
    let mut names: Vec<String> = start_dir(&check.command)
        .and_then(|dir| std::fs::read_dir(dir.join(project)).ok())
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_project_file(path))
        .filter_map(|path| path.to_str().map(assembly_name))
        .collect();
    if names.is_empty() {
        names.push(assembly_name(project));
    }
    names.sort();
    Some(names)
}

/// What makes a project file a test project: the property, or a reference to
/// either platform's test runner.
static TEST_PROJECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)<IsTestProject>\s*true\s*</IsTestProject>|Microsoft\.NET\.Test\.Sdk|Microsoft\.Testing\.Platform")
        .expect("valid regex")
});

impl Recognised {
    /// One run per test project the repo-relative `files` under `root` belong
    /// to: this `dotnet test` aimed at that project, less its selection and
    /// `--no-build`, filtered to the test classes those files declare. None
    /// when this is not a `dotnet test` whose words can be read.
    pub(crate) fn dotnet_class_checks(&self, root: &Path, files: &[String]) -> Option<Vec<String>> {
        let platform = platform(self)?;
        let parsed = parse(&self.command, platform)?;
        if parsed.doubtful || !self.command.plain {
            return None;
        }
        let base = match &self.command.cd {
            Some(dir) => join_rel("", dir)?,
            None => String::new(),
        };
        let mut by_project: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for file in files {
            let Some((project, fsharp)) = test_project_of(root, file) else {
                continue;
            };
            let Ok(text) = std::fs::read_to_string(root.join(file)) else {
                continue;
            };
            let classes = if fsharp {
                fsharp_classes(&text)
            } else {
                csharp_classes(&text)
            };
            if !classes.is_empty() {
                by_project.entry(project).or_default().extend(classes);
            }
        }
        Some(
            by_project
                .iter()
                .map(|(project, classes)| {
                    class_check(
                        &self.command,
                        &parsed,
                        platform,
                        &relative_from(&base, project),
                        classes,
                    )
                })
                .collect(),
        )
    }
}

/// The run of `classes` in `project`, written from where `command` runs:
/// `--project` under MTP or a positional path under VSTest in place of the
/// command's own paths, with MTP's no-tests exit ignored as its rerun does.
fn class_check(
    command: &Command,
    parsed: &Parsed,
    platform: Platform,
    project: &str,
    classes: &BTreeSet<String>,
) -> String {
    let quoted = |words: &[String]| -> String {
        words
            .iter()
            .map(|word| format!(" {}", shell_word(word)))
            .collect()
    };
    let mut words = parsed.kept[..2].to_vec();
    match platform {
        Platform::Mtp => words.extend(["--project".to_string(), project.to_string()]),
        Platform::VsTest => words.push(project.to_string()),
    }
    words.extend(without_target(&parsed.kept[2..]));
    let tail = match platform {
        Platform::Mtp => {
            let after = without_target(parsed.after.as_deref().unwrap_or_default());
            let ignores_codes = words
                .iter()
                .chain(&after)
                .any(|word| split_flag(word).0 == "--ignore-exit-code");
            let ignore = if ignores_codes {
                String::new()
            } else {
                format!(" {MTP_IGNORE_NO_TESTS}")
            };
            let classes: Vec<String> = classes.iter().cloned().collect();
            format!(
                " --{}{ignore} --filter-class{}",
                quoted(&after),
                quoted(&classes)
            )
        }
        Platform::VsTest => {
            let filter = classes
                .iter()
                .map(|class| format!("FullyQualifiedName~{class}."))
                .collect::<Vec<_>>()
                .join("|");
            let settings = parsed.after.as_deref().unwrap_or_default();
            let settings = if settings.is_empty() {
                String::new()
            } else {
                format!(" --{}", quoted(settings))
            };
            format!(" --filter {}{settings}", shell_word(&filter))
        }
    };
    rerun_text(command, &words, &tail)
}

/// `words` less every path a run is aimed at, positional or after a path
/// option, and less `--no-build`. Selecting words were already left out.
fn without_target(words: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut index = 0;
    while index < words.len() {
        let word = &words[index];
        index += 1;
        if !is_option(word) {
            continue;
        }
        let (name, inline) = split_flag(word);
        let valued = takes_value(name) && inline.is_none();
        if name == "--no-build" {
            continue;
        }
        if PATH_VALUED.contains(&name) {
            index += usize::from(valued);
            continue;
        }
        out.push(word.clone());
        if valued && let Some(value) = words.get(index) {
            out.push(value.clone());
            index += 1;
        }
    }
    out
}

/// The repo-relative `path` as written from the repo-relative directory `base`.
fn relative_from(base: &str, path: &str) -> String {
    let base: Vec<&str> = base.split('/').filter(|part| !part.is_empty()).collect();
    let path: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let shared = base
        .iter()
        .zip(&path)
        .take_while(|(left, right)| left == right)
        .count();
    let mut parts: Vec<&str> = vec![".."; base.len() - shared];
    parts.extend(&path[shared..]);
    parts.join("/")
}

/// The test project a `.cs` or `.fs` file belongs to, repo-relative, with
/// whether the file is F#: the project file in the nearest directory above it
/// that holds one, of the file's language when it holds several. None for any
/// other file, or one whose project is not a test project.
fn test_project_of(root: &Path, file: &str) -> Option<(String, bool)> {
    let ext = Path::new(file).extension()?.to_str()?.to_ascii_lowercase();
    let (wanted, fsharp) = match ext.as_str() {
        "cs" => ("csproj", false),
        "fs" => ("fsproj", true),
        _ => return None,
    };
    let start = file.rsplit_once('/').map_or("", |(dir, _)| dir);
    let dir = nearest_up(start, |dir| !project_files(root, dir).is_empty())?;
    let projects = project_files(root, &dir);
    let project = projects
        .iter()
        .find(|project| {
            Path::new(project)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case(wanted))
        })
        .or(projects.first())?;
    let text = std::fs::read_to_string(root.join(project)).ok()?;
    TEST_PROJECT
        .is_match(&text)
        .then(|| (project.clone(), fsharp))
}

/// The project files directly in the repo-relative `dir`, sorted.
fn project_files(root: &Path, dir: &str) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(root.join(dir))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && is_project_file(path))
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?;
            Some(if dir.is_empty() {
                name.to_string()
            } else {
                format!("{dir}/{name}")
            })
        })
        .collect();
    found.sort();
    found
}

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    Punct(char),
}

/// C# source as words and punctuation, comments, strings, characters and
/// preprocessor lines left out.
fn csharp_tokens(text: &str) -> Vec<Token> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut at = 0;
    let mut line_start = true;
    while at < chars.len() {
        let c = chars[at];
        let next = chars.get(at + 1).copied();
        if c == '\n' {
            line_start = true;
            at += 1;
            continue;
        }
        if c.is_whitespace() {
            at += 1;
            continue;
        }
        let starts_line = std::mem::replace(&mut line_start, false);
        match c {
            '#' if starts_line => {
                while at < chars.len() && chars[at] != '\n' {
                    at += 1;
                }
            }
            '/' if next == Some('/') => {
                while at < chars.len() && chars[at] != '\n' {
                    at += 1;
                }
            }
            '/' if next == Some('*') => {
                at += 2;
                while at < chars.len() && !(chars[at] == '*' && chars.get(at + 1) == Some(&'/')) {
                    at += 1;
                }
                at += 2;
            }
            '@' if next == Some('"') => at = skip_verbatim(&chars, at + 2),
            '@' if next == Some('$') && chars.get(at + 2) == Some(&'"') => {
                at = skip_verbatim(&chars, at + 3);
            }
            '$' if next == Some('@') && chars.get(at + 2) == Some(&'"') => {
                at = skip_verbatim(&chars, at + 3);
            }
            '"' => at = skip_string(&chars, at),
            '\'' => {
                at += 1;
                while at < chars.len() && chars[at] != '\'' && chars[at] != '\n' {
                    at += if chars[at] == '\\' { 2 } else { 1 };
                }
                at += 1;
            }
            c if c == '_' || c == '@' || c.is_alphanumeric() => {
                let from = at + usize::from(c == '@');
                at += 1;
                while at < chars.len() && (chars[at] == '_' || chars[at].is_alphanumeric()) {
                    at += 1;
                }
                let word: String = chars[from..at].iter().collect();
                tokens.push(Token::Word(if c == '@' {
                    format!("@{word}")
                } else {
                    word
                }));
            }
            c => {
                tokens.push(Token::Punct(c));
                at += 1;
            }
        }
    }
    tokens
}

/// The index past a verbatim string whose body starts at `at`.
fn skip_verbatim(chars: &[char], mut at: usize) -> usize {
    while at < chars.len() {
        if chars[at] == '"' {
            if chars.get(at + 1) == Some(&'"') {
                at += 2;
                continue;
            }
            return at + 1;
        }
        at += 1;
    }
    at
}

/// The index past a regular or raw string whose first quote is at `at`.
fn skip_string(chars: &[char], at: usize) -> usize {
    let quotes = chars[at..].iter().take_while(|c| **c == '"').count();
    if quotes >= 3 {
        let mut at = at + quotes;
        while at < chars.len() {
            if chars[at..].iter().take_while(|c| **c == '"').count() >= quotes {
                return at + quotes;
            }
            at += 1;
        }
        return at;
    }
    if quotes == 2 {
        return at + 2;
    }
    let mut at = at + 1;
    while at < chars.len() && chars[at] != '"' && chars[at] != '\n' {
        at += if chars[at] == '\\' { 2 } else { 1 };
    }
    at + 1
}

enum Block {
    Namespace(String),
    Class { name: String, generic: bool },
    Other,
}

/// The fully qualified names of the classes a C# file declares that a test
/// framework can run: not static, abstract or generic, nor inside a generic
/// class. A nested class is named after its outer one with `+`.
fn csharp_classes(text: &str) -> Vec<String> {
    let tokens = csharp_tokens(text);
    let word = |at: usize| match tokens.get(at) {
        Some(Token::Word(word)) => Some(word.as_str()),
        _ => None,
    };
    let punct = |at: usize| match tokens.get(at) {
        Some(Token::Punct(c)) => Some(*c),
        _ => None,
    };
    let mut file_namespace: Vec<String> = Vec::new();
    let mut stack: Vec<Block> = Vec::new();
    let mut pending: Option<Block> = None;
    let mut modifiers: Vec<&str> = Vec::new();
    let mut found = Vec::new();
    let mut at = 0;
    while at < tokens.len() {
        match (word(at), punct(at)) {
            (Some("namespace"), _) => {
                let mut name = Vec::new();
                at += 1;
                while let Some(part) = word(at) {
                    name.push(part.to_string());
                    at += 1;
                    if punct(at) != Some('.') {
                        break;
                    }
                    at += 1;
                }
                if punct(at) == Some(';') {
                    file_namespace = name;
                    at += 1;
                } else {
                    pending = Some(Block::Namespace(name.join(".")));
                }
                modifiers.clear();
                continue;
            }
            (Some("class"), _)
                if word(at + 1).is_some()
                    && !matches!(at.checked_sub(1).and_then(punct), Some(':' | ',')) =>
            {
                let name = word(at + 1).unwrap_or_default().to_string();
                let generic = punct(at + 2) == Some('<');
                let inside_generic = stack
                    .iter()
                    .any(|block| matches!(block, Block::Class { generic: true, .. }));
                if !generic
                    && !inside_generic
                    && !modifiers.contains(&"static")
                    && !modifiers.contains(&"abstract")
                {
                    found.push(qualified_class(&file_namespace, &stack, &name));
                }
                pending = Some(Block::Class { name, generic });
                at += 2;
                continue;
            }
            (Some(other), _) => modifiers.push(other),
            (_, Some('{')) => {
                stack.push(pending.take().unwrap_or(Block::Other));
                modifiers.clear();
            }
            (_, Some('}')) => {
                stack.pop();
                modifiers.clear();
            }
            (_, Some(';')) => {
                pending = None;
                modifiers.clear();
            }
            (_, Some(']')) => modifiers.clear(),
            _ => {}
        }
        at += 1;
    }
    found
}

/// `name` qualified by the file's namespace and the blocks around it.
fn qualified_class(file_namespace: &[String], stack: &[Block], name: &str) -> String {
    let mut namespace: Vec<&str> = file_namespace.iter().map(String::as_str).collect();
    let mut classes: Vec<&str> = Vec::new();
    for block in stack {
        match block {
            Block::Namespace(part) => namespace.push(part),
            Block::Class { name, .. } => classes.push(name),
            Block::Other => {}
        }
    }
    classes.push(name);
    let classes = classes.join("+");
    if namespace.is_empty() {
        classes
    } else {
        format!("{}.{classes}", namespace.join("."))
    }
}

/// The fully qualified names of the modules and the classes with a primary
/// constructor an F# file declares, read line by line: a top-level module is
/// qualified by its namespace, and what nests in a module is named after it
/// with `+`.
fn fsharp_classes(text: &str) -> Vec<String> {
    let mut namespace = String::new();
    let mut top: Option<String> = None;
    let mut nested: Vec<(usize, String)> = Vec::new();
    let mut found = Vec::new();
    for line in text.lines() {
        let code = line.split("//").next().unwrap_or_default();
        let trimmed = code.trim_start();
        if trimmed.is_empty() {
            continue;
        }
        let indent = code.len() - trimmed.len();
        while nested.last().is_some_and(|(level, _)| *level >= indent) {
            nested.pop();
        }
        let mut rest = trimmed;
        while let Some(attribute) = rest.strip_prefix("[<") {
            rest = attribute
                .split_once(">]")
                .map_or("", |(_, after)| after)
                .trim_start();
        }
        let Some((keyword, rest)) = rest.split_once(char::is_whitespace) else {
            continue;
        };
        let mut rest = rest.trim_start();
        for modifier in ["private ", "internal ", "public ", "rec "] {
            rest = rest.strip_prefix(modifier).unwrap_or(rest).trim_start();
        }
        let name_end = rest
            .find(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.'))
            .unwrap_or(rest.len());
        let (name, after) = rest.split_at(name_end);
        let after = after.trim_start();
        if name.is_empty() {
            continue;
        }
        let outer = |namespace: &str, top: &Option<String>, nested: &[(usize, String)]| {
            let mut path: Vec<&str> = top.iter().map(String::as_str).collect();
            path.extend(nested.iter().map(|(_, name)| name.as_str()));
            (namespace.to_string(), path.join("+"))
        };
        let qualify = |(namespace, path): (String, String), name: &str| {
            let inner = if path.is_empty() {
                name.to_string()
            } else {
                format!("{path}+{name}")
            };
            if namespace.is_empty() {
                inner
            } else {
                format!("{namespace}.{inner}")
            }
        };
        match keyword {
            "namespace" => {
                namespace = name.to_string();
                top = None;
                nested.clear();
            }
            "module" if after.starts_with('=') => {
                found.push(qualify(outer(&namespace, &top, &nested), name));
                nested.push((indent, name.to_string()));
            }
            "module" => {
                found.push(qualify((namespace.clone(), String::new()), name));
                top = Some(name.to_string());
                nested.clear();
            }
            "type" | "and" if after.starts_with('(') => {
                found.push(qualify(outer(&namespace, &top, &nested), name));
            }
            _ => {}
        }
    }
    found
}

/// The pattern a check's selecting words mean over fully qualified names:
/// one VSTest `--filter` of `FullyQualifiedName` terms or bare values, or
/// MTP `--filter-class` or `--filter-method` values, one kind only. Any other
/// form, or none, yields none.
fn selection_pattern(words: &[String], platform: Platform) -> Option<Pattern> {
    let mut groups: Vec<(&str, Vec<&str>)> = Vec::new();
    for word in words {
        if is_option(word) {
            let (name, inline) = split_flag(word);
            groups.push((name, inline.into_iter().collect()));
        } else {
            groups.last_mut()?.1.push(word);
        }
    }
    let kind = groups.first()?.0;
    if groups.iter().any(|(name, _)| *name != kind) {
        return None;
    }
    let values: Vec<&str> = groups.into_iter().flat_map(|(_, values)| values).collect();
    match (platform, kind) {
        (Platform::VsTest, "--filter") => match values.as_slice() {
            [expression] => vstest_filter(expression),
            _ => None,
        },
        (Platform::Mtp, "--filter-class") => any_of(&values, |value| {
            let (start, class, end) = wildcards(value)?;
            let class = if end { format!("{class}.*") } else { class };
            qualified_leaf(&format!("{start}{class}\\.[^.]+$"))
        }),
        (Platform::Mtp, "--filter-method") => any_of(&values, |value| {
            let (start, method, end) = wildcards(without_arguments(value))?;
            qualified_leaf(&format!("{start}{method}{}", if end { "" } else { "$" }))
        }),
        _ => None,
    }
}

/// The OR of each value's leaf; none when there is no value or any yields
/// none.
fn any_of(values: &[&str], leaf: impl Fn(&str) -> Option<Pattern>) -> Option<Pattern> {
    let mut leaves = values.iter().map(|value| leaf(value));
    let first = leaves.next()??;
    leaves.try_fold(first, |pattern, next| Some(pattern.or(next?)))
}

/// A value's regex start anchor, its escaped text and whether it ends in a
/// wildcard: a leading `*` drops the anchor. None for an empty value or one
/// with a `*` inside it.
fn wildcards(value: &str) -> Option<(&'static str, String, bool)> {
    let (start, rest) = match value.strip_prefix('*') {
        Some(rest) => ("", rest),
        None => ("^", value),
    };
    let (rest, end) = match rest.strip_suffix('*') {
        Some(rest) => (rest, true),
        None => (rest, false),
    };
    if rest.is_empty() || rest.contains('*') {
        return None;
    }
    Some((start, regex::escape(rest), end))
}

fn qualified_leaf(source: &str) -> Option<Pattern> {
    Matcher::regex(&format!("(?i){source}")).map(|matcher| Pattern::Leaf(Field::Qualified, matcher))
}

/// A VSTest filter expression whose terms are each `FullyQualifiedName=`,
/// `FullyQualifiedName~` or a bare value, joined by `|`.
fn vstest_filter(expression: &str) -> Option<Pattern> {
    let mut terms: Vec<String> = vec![String::new()];
    let mut chars = expression.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let term = terms.last_mut()?;
                term.push(c);
                term.push(chars.next()?);
            }
            '|' => terms.push(String::new()),
            '&' | '!' | '(' | ')' => return None,
            _ => terms.last_mut()?.push(c),
        }
    }
    let terms: Vec<&str> = terms.iter().map(String::as_str).collect();
    any_of(&terms, |term| {
        let operator = unescaped_operator(term);
        let (contains, value) = match operator {
            Some(at) => {
                let property = term[..at].trim();
                if !property.eq_ignore_ascii_case("FullyQualifiedName") {
                    return None;
                }
                (term[at..].starts_with('~'), &term[at + 1..])
            }
            None => (true, term),
        };
        let value = unescape_filter(value.trim())?;
        let (start, text, end) = wildcards(&value)?;
        if contains {
            qualified_leaf(&text)
        } else {
            qualified_leaf(&format!("{start}{text}{}", if end { "" } else { "$" }))
        }
    })
}

/// The byte offset of a term's first `=` or `~` that no `\` escapes.
fn unescaped_operator(term: &str) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in term.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '=' | '~' => return Some(at),
            _ => {}
        }
    }
    None
}

/// A filter value with `\x` read as `x` and `%2C` as `,`.
fn unescape_filter(value: &str) -> Option<String> {
    let value = value.replace("%2C", ",").replace("%2c", ",");
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' { chars.next()? } else { c });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::runner::report::read_report;
    use crate::gate::runner::{
        default_rerun, fill_rerun, narrows, parse_command, parse_log, recognise, with_run_all,
        without_passes,
    };
    use crate::gates_config::GatesConfig;

    const VSTEST_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/dotnet/vstest.log"
    ));
    const MTP_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/dotnet/mtp.log"
    ));

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/gate_runner/dotnet")
            .join(name)
    }

    fn config() -> GatesConfig {
        GatesConfig::default()
    }

    /// A directory holding `global.json` with `body`, or none, for a command
    /// to `cd` into so the platform does not depend on where the test runs.
    fn project(body: Option<&str>) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        if let Some(body) = body {
            std::fs::write(dir.path().join("global.json"), body).unwrap();
        }
        dir
    }

    const MTP_JSON: &str = r#"{ "sdk": { "version": "10.0.100" }, "test": { "runner": "Microsoft.Testing.Platform" } }"#;

    /// The directory as a command names it, quoted so a Windows path keeps
    /// the backslashes a shell would otherwise read as escapes.
    fn cd_word(dir: &Path) -> String {
        shell_word(&dir.display().to_string())
    }

    fn in_dir(dir: &tempfile::TempDir, rest: &str) -> String {
        format!("cd {} && {rest}", cd_word(dir.path()))
    }

    fn rec(command: &str) -> Recognised {
        recognise(command, &config()).expect("recognised")
    }

    #[test]
    fn the_vstest_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(VSTEST_LOG, None);
        assert_eq!(
            facts.summary,
            "Failed!  - Failed:     2, Passed:     3, Skipped:     0, Total:     5, \
             Duration: 31 ms - App.Tests.dll (net8.0)"
        );
        assert!(
            !facts.passed_any,
            "the shell rule reads no count before pass"
        );
        assert_eq!(facts.failed, ["Ns.Calc.Adds(a: 1)", "Ns.Parser.Rejects"]);
        assert_eq!(facts.flaky_markers, 0);
        assert!(facts.paths.is_empty());
        let own = parse_log(VSTEST_LOG, Some("vstest"));
        assert_eq!(own.summary, facts.summary);
        assert_eq!(own.failed, facts.failed);
    }

    #[test]
    fn the_mtp_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(MTP_LOG, None);
        assert_eq!(
            facts.summary,
            "Test run summary: Failed! - tests/App.Tests/bin/Debug/net10.0/App.Tests.dll \
             (net10.0|x64); total: 5; failed: 2; succeeded: 3; skipped: 0"
        );
        assert!(facts.passed_any);
        assert_eq!(facts.failed, ["Ns.Calc.Adds(a: 1)", "Ns.Net.Fetches"]);
        assert_eq!(facts.flaky_markers, 0);
        assert_eq!(facts, parse_log(MTP_LOG, Some("mtp")));
    }

    #[test]
    fn a_detailed_console_log_also_yields_the_passed_ids() {
        assert_eq!(
            parse_log(VSTEST_LOG, Some("vstest")).passed,
            [
                "Ns.Calc.Adds(a: 2)",
                "Ns.Calc.Subtracts",
                "Ns.Parser.Accepts"
            ]
        );
        assert_eq!(
            parse_log(MTP_LOG, Some("mtp")).passed,
            [
                "Ns.Calc.Adds(a: 2)",
                "Ns.Calc.Subtracts",
                "Ns.Parser.Accepts"
            ]
        );
    }

    #[test]
    fn a_result_line_without_its_platform_summary_is_no_id() {
        let log = "  Failed Ns.A [1 ms]\nfailed Ns.B (1ms)\n";
        let facts = parse_log(log.as_bytes(), Some("vstest"));
        assert!(facts.failed.is_empty());
        assert_eq!(facts.summary, "");
    }

    #[test]
    fn each_platforms_trx_report_yields_its_passed_and_failed_ids() {
        let vstest = read_report(&fixture("vstest.trx"), ReportFormat::Trx).unwrap();
        let (passed, failed) = report_ids(&vstest);
        assert_eq!(
            passed,
            [
                "Ns.Calc.Adds(a: 2)",
                "Ns.Calc.Subtracts",
                "Ns.Parser.Accepts"
            ]
        );
        assert_eq!(failed, ["Ns.Calc.Adds(a: 1)", "Ns.Parser.Rejects"]);
        assert_eq!(
            failed,
            parse_log(VSTEST_LOG, Some("vstest")).failed,
            "the report names a test as the console log does"
        );

        let mtp = read_report(&fixture("mtp.trx"), ReportFormat::Trx).unwrap();
        let (passed, failed) = report_ids(&mtp);
        assert_eq!(
            passed,
            [
                "Ns.Calc.Adds(a: 2)",
                "Ns.Calc.Subtracts",
                "Ns.Parser.Accepts"
            ]
        );
        assert_eq!(failed, parse_log(MTP_LOG, Some("mtp")).failed);
    }

    #[test]
    fn without_passes_drops_the_passed_lines_of_either_platform() {
        let log = "  Passed Ns.A [< 1 ms]\npassed (try 2) Ns.B (3ms)\n\
                   Passed!  - Failed:     0, Passed:     2\n  Failed Ns.C [1 ms]\n";
        let kept = "Passed!  - Failed:     0, Passed:     2\n  Failed Ns.C [1 ms]\n";
        assert_eq!(
            without_passes(log.as_bytes(), Some("vstest")),
            kept.as_bytes()
        );
        assert_eq!(without_passes(log.as_bytes(), None), kept.as_bytes());
    }

    #[test]
    fn dotnet_test_is_vstest_without_a_global_json_runner() {
        for body in [
            None,
            Some(r#"{ "sdk": { "version": "8.0.100" } }"#),
            Some(r#"{"test":{"runner":"VSTest"}}"#),
        ] {
            let dir = project(body);
            let recognised = rec(&in_dir(&dir, "dotnet test tests/App.Tests"));
            assert_eq!(recognised.runner.as_deref(), Some("vstest"), "{body:?}");
            assert_eq!(recognised.tier, Tier::Suite);
            assert_eq!(recognised.scope.paths, ["tests/App.Tests"]);
            assert!(!recognised.stops_early);
        }
    }

    #[test]
    fn the_platform_comes_from_the_inherited_environment() {
        let none: Vec<String> = Vec::new();
        assert_eq!(
            platform_of(&none, Some("microsoft.testing.platform")),
            Some(Platform::Mtp)
        );
        assert_eq!(platform_of(&none, None), None);
        assert_eq!(platform_of(&none, Some("")), None);
        assert_eq!(platform_of(&none, Some("other")), None);
        let own = vec![format!("{RUNNER_VARIABLE}={VSTEST_NAME}")];
        assert_eq!(
            platform_of(&own, Some(MTP_NAME)),
            Some(Platform::VsTest),
            "the command's own assignment wins"
        );
    }

    #[test]
    fn a_zero_test_module_line_is_read() {
        let cases = read_report(&fixture("mtp.trx"), ReportFormat::Trx).unwrap();
        let qualified = qualified_of(&cases);
        let log = b"App.Tests.dll (net10.0|x64) Zero tests ran\n";
        assert!(reports_cover_log(&qualified, log));
    }

    #[test]
    fn a_global_json_naming_the_testing_platform_makes_dotnet_test_mtp() {
        let dir = project(Some(MTP_JSON));
        assert_eq!(
            rec(&in_dir(&dir, "dotnet test --project tests/App.Tests"))
                .runner
                .as_deref(),
            Some("mtp")
        );
        std::fs::create_dir(dir.path().join("sub")).unwrap();
        let below = format!("cd {} && dotnet test", cd_word(&dir.path().join("sub")));
        assert_eq!(
            rec(&below).runner.as_deref(),
            Some("mtp"),
            "found from above"
        );
        let commented = project(Some(
            "// the runner\n{ /* MTP */ \"test\": { \"runner\": \"Microsoft.Testing.Platform\" } }",
        ));
        assert_eq!(
            rec(&in_dir(&commented, "dotnet test")).runner.as_deref(),
            Some("mtp")
        );
    }

    #[test]
    fn the_runner_variable_overrides_global_json_and_an_unknown_value_falls_back() {
        let dir = project(Some(MTP_JSON));
        let vstest = in_dir(&dir, "DOTNET_TEST_RUNNER=vstest dotnet test");
        assert_eq!(rec(&vstest).runner.as_deref(), Some("vstest"));
        let other = in_dir(&dir, "DOTNET_TEST_RUNNER=other dotnet test");
        assert_eq!(rec(&other).runner.as_deref(), Some("mtp"));
        let plain = project(None);
        let mtp = in_dir(
            &plain,
            "DOTNET_TEST_RUNNER=microsoft.testing.platform dotnet test",
        );
        assert_eq!(rec(&mtp).runner.as_deref(), Some("mtp"));
    }

    #[test]
    fn an_unreadable_or_unknown_global_json_runner_is_not_recognised() {
        for body in [
            "{ not json",
            r#"{"test":{"runner":"NUnit"}}"#,
            r#"{"test":"x"}"#,
        ] {
            let dir = project(Some(body));
            assert!(
                recognise(&in_dir(&dir, "dotnet test"), &config()).is_none(),
                "{body}"
            );
        }
    }

    #[test]
    fn other_dotnet_commands_are_not_test_runs() {
        let dir = project(None);
        for command in ["dotnet build", "dotnet tool run test", "dotnet"] {
            assert!(
                Dotnet
                    .recognise(&parse_command(&in_dir(&dir, command)))
                    .is_none(),
                "{command}"
            );
        }
    }

    #[test]
    fn a_dotnet_command_keeps_its_scope_and_selection() {
        let dir = project(None);
        let recognised = rec(&in_dir(
            &dir,
            "dotnet test ./tests/App.Tests/ -c Release -p:CI=true --no-build \
             --filter 'Category=Unit' -- RunConfiguration.MaxCpuCount=1",
        ));
        assert_eq!(recognised.scope.paths, ["tests/App.Tests"]);
        assert_eq!(
            recognised.scope.other,
            [
                "-c",
                "Release",
                "-p:CI=true",
                "RunConfiguration.MaxCpuCount=1"
            ]
        );
        assert_eq!(
            recognised.selection.unwrap().words,
            ["--filter", "Category=Unit"]
        );
        assert!(recognised.parallel_safe, "--no-build runs no build");
        assert!(!rec(&in_dir(&dir, "dotnet test")).parallel_safe);

        let mtp = project(Some(MTP_JSON));
        let recognised = rec(&in_dir(
            &mtp,
            "dotnet test --project tests/App.Tests -- --filter-method Ns.A Ns.B --output Detailed",
        ));
        assert_eq!(
            recognised.selection.unwrap().words,
            ["--filter-method", "Ns.A", "Ns.B"]
        );
        assert_eq!(recognised.scope.paths, ["tests/App.Tests"]);
    }

    #[test]
    fn a_failure_limit_or_stop_on_fail_stops_an_mtp_run_with_no_run_everything_argument() {
        let dir = project(Some(MTP_JSON));
        for command in [
            "dotnet test --maximum-failed-tests 1",
            "dotnet test -- --stop-on-fail on",
        ] {
            let recognised = rec(&in_dir(&dir, command));
            assert!(recognised.stops_early, "{command}");
            assert_eq!(recognised.run_all, None, "{command}");
            assert_eq!(with_run_all(command, &recognised), None);
        }
        assert!(!rec(&in_dir(&dir, "dotnet test -- --stop-on-fail off")).stops_early);
        assert!(!rec(&in_dir(&dir, "dotnet test")).stops_early);
    }

    #[test]
    fn each_platform_writes_a_trx_report_under_the_given_directory() {
        let vstest = rec(&in_dir(&project(None), "dotnet test"));
        let report = vstest.report.expect("report");
        assert_eq!(report.format, ReportFormat::Trx);
        assert_eq!(
            report.args,
            "--results-directory {report_dir} --logger 'trx;LogFilePrefix={report_name}'"
        );
        let mtp = rec(&in_dir(&project(Some(MTP_JSON)), "dotnet test"));
        let report = mtp.report.expect("report");
        assert_eq!(report.format, ReportFormat::Trx);
        assert_eq!(
            report.args,
            "--results-directory {report_dir} --report-xunit-trx"
        );
        let own = rec(&in_dir(
            &project(None),
            "dotnet test --results-directory out",
        ));
        assert_eq!(
            own.report, None,
            "a second results directory would conflict"
        );
    }

    /// The fully qualified names of the VSTest fixture report's passed and
    /// failed tests.
    fn fixture_names() -> (Vec<String>, Vec<String>) {
        let cases = read_report(&fixture("vstest.trx"), ReportFormat::Trx).unwrap();
        let qualified = qualified_of(&cases);
        let (passed, failed) = report_ids(&cases);
        let names = |ids: Vec<String>| -> Vec<String> {
            ids.iter()
                .flat_map(|id| qualified.by_id[id].iter().cloned())
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect()
        };
        (names(passed), names(failed))
    }

    /// The names among `names` the pattern `check` narrows `gate` to holds.
    fn selected(check: &str, gate: &str, names: &[String]) -> Vec<String> {
        let pattern = narrows(check, gate, &config()).unwrap_or_else(|| panic!("{check}"));
        names
            .iter()
            .filter(|name| pattern.matches_qualified(name) == Some(true))
            .cloned()
            .collect()
    }

    #[test]
    fn dotnet_fqn_proof_the_fixture_report_gives_each_test_its_qualified_name() {
        let (passed, failed) = fixture_names();
        assert_eq!(
            passed,
            ["Ns.Calc.Adds", "Ns.Calc.Subtracts", "Ns.Parser.Accepts"]
        );
        assert_eq!(failed, ["Ns.Calc.Adds", "Ns.Parser.Rejects"]);
        let cases = read_report(&fixture("vstest.trx"), ReportFormat::Trx).unwrap();
        assert_eq!(
            qualified_of(&cases)
                .storages
                .into_iter()
                .collect::<Vec<_>>(),
            ["/src/tests/app.tests/bin/debug/net8.0/app.tests.dll"]
        );
    }

    #[test]
    fn dotnet_fqn_proof_each_vstest_filter_form_selects_by_qualified_name() {
        let dir = project(None);
        let gate = in_dir(&dir, "dotnet test tests/App.Tests");
        let (passed, failed) = fixture_names();
        let all: Vec<String> = [passed, failed].concat();
        let check = |filter: &str| selected(&format!("{gate} --filter {filter}"), &gate, &all);
        assert_eq!(
            check("FullyQualifiedName=ns.calc.subtracts"),
            ["Ns.Calc.Subtracts"],
            "equality ignores case"
        );
        assert!(
            check("FullyQualifiedName=Ns.Calc").is_empty(),
            "equality is whole"
        );
        assert_eq!(
            check("FullyQualifiedName~Parser"),
            ["Ns.Parser.Accepts", "Ns.Parser.Rejects"]
        );
        assert_eq!(
            check("Parser.Acc"),
            ["Ns.Parser.Accepts"],
            "a bare value contains"
        );
        assert_eq!(
            check("'FullyQualifiedName=Ns.Calc.Subtracts|FullyQualifiedName~Rejects'"),
            ["Ns.Calc.Subtracts", "Ns.Parser.Rejects"]
        );
        assert_eq!(
            check("'FullyQualifiedName=Ns.Calc.*'"),
            ["Ns.Calc.Adds", "Ns.Calc.Subtracts", "Ns.Calc.Adds"]
        );
        assert_eq!(
            check("'FullyQualifiedName=*.Accepts'"),
            ["Ns.Parser.Accepts"]
        );
        assert_eq!(
            check(r"'FullyQualifiedName~Ns\.Parser\.Rej'"),
            ["Ns.Parser.Rejects"],
            "an escaped character is read as itself"
        );
        assert!(check("'Ns.Calc%2CX'").is_empty(), "%2C reads as a comma");
    }

    #[test]
    fn dotnet_fqn_proof_each_mtp_filter_form_selects_by_qualified_name() {
        let dir = project(Some(MTP_JSON));
        let gate = in_dir(&dir, "dotnet test --project tests/App.Tests");
        let names: Vec<String> = [
            "Ns.Calc.Adds",
            "Ns.Calc.AddsMore",
            "Ns.Calc.Sub.Inner",
            "Ns.Parser.Accepts",
        ]
        .map(String::from)
        .to_vec();
        let check = |tail: &str| selected(&format!("{gate} {tail}"), &gate, &names);
        assert_eq!(
            check("-- --filter-class Ns.Calc"),
            ["Ns.Calc.Adds", "Ns.Calc.AddsMore"],
            "the class part, not a nested namespace"
        );
        assert_eq!(
            check("--filter-class ns.parser Ns.Calc.Sub"),
            ["Ns.Calc.Sub.Inner", "Ns.Parser.Accepts"],
            "several values are OR-ed"
        );
        assert_eq!(check("-- --filter-class 'Ns.Calc*'").len(), 3);
        assert_eq!(check("-- --filter-method Ns.Calc.Adds"), ["Ns.Calc.Adds"]);
        assert_eq!(
            check("-- --filter-method 'Ns.Calc.Adds(a: 1)'"),
            ["Ns.Calc.Adds"],
            "a theory's arguments are dropped"
        );
        assert_eq!(
            check("-- --filter-method '*.Accepts' Ns.Calc.AddsMore"),
            ["Ns.Calc.AddsMore", "Ns.Parser.Accepts"]
        );
    }

    #[test]
    fn dotnet_fqn_proof_a_negated_trait_or_unknown_filter_yields_no_pattern() {
        let vstest = project(None);
        let gate = in_dir(&vstest, "dotnet test");
        for filter in [
            "FullyQualifiedName!=Ns.Calc.Adds",
            "'FullyQualifiedName!~Calc'",
            "Category=Unit",
            "'Name=Adds'",
            "'FullyQualifiedName~Calc&Category=Unit'",
            "'(FullyQualifiedName~Calc)'",
            "'FullyQualifiedName=Ns.*.Adds'",
        ] {
            let check = format!("{gate} --filter {filter}");
            assert_eq!(narrows(&check, &gate, &config()), None, "{filter}");
        }
        let mtp = project(Some(MTP_JSON));
        let gate = in_dir(&mtp, "dotnet test");
        for tail in [
            "-- --filter-not-class Ns.Calc",
            "-- --filter-trait Category=Unit",
            "-- --filter-not-method Ns.Calc.Adds",
            "-- --filter-namespace Ns",
            "-- --filter-class Ns.Calc --filter-method Ns.Parser.Accepts",
            "--filter FullyQualifiedName=Ns.Calc.Adds",
            "-- --treenode-filter /x",
        ] {
            let check = format!("{gate} {tail}");
            assert_eq!(narrows(&check, &gate, &config()), None, "{tail}");
        }
    }

    #[test]
    fn dotnet_fqn_proof_needs_the_gates_scope_and_no_gate_selection() {
        let dir = project(None);
        let gate = in_dir(&dir, "dotnet test tests/App.Tests");
        let filter = "--filter FullyQualifiedName~Calc";
        for check in [
            format!("{gate} -c Release {filter}"),
            in_dir(&dir, &format!("dotnet test tests/Other {filter}")),
            in_dir(&dir, &format!("dotnet test {filter}")),
            in_dir(
                &dir,
                &format!("dotnet test tests/App.Tests --unknown x {filter}"),
            ),
        ] {
            assert_eq!(narrows(&check, &gate, &config()), None, "{check}");
        }
        let selecting = format!("{gate} --filter Category=Unit");
        assert_eq!(
            narrows(&format!("{gate} {filter}"), &selecting, &config()),
            None,
            "a gate that selects proves nothing"
        );
        let pattern = narrows(&format!("{gate} {filter}"), &gate, &config()).unwrap();
        assert_eq!(
            pattern.matches(&TestId::named("Ns.Calc.Adds(a: 1)")),
            None,
            "a display name never answers"
        );
    }

    #[test]
    fn dotnet_fqn_proof_a_project_check_under_a_solution_gate_names_its_assembly() {
        let dir = project(None);
        std::fs::write(dir.path().join("App.sln"), "").unwrap();
        let tests = dir.path().join("tests/App.Tests");
        std::fs::create_dir_all(&tests).unwrap();
        std::fs::write(tests.join("App.Tests.csproj"), "<Project />").unwrap();
        let filter = "--filter FullyQualifiedName~Calc";
        let check = in_dir(&dir, &format!("dotnet test tests/App.Tests {filter}"));
        for gate in [
            in_dir(&dir, "dotnet test App.sln"),
            in_dir(&dir, "dotnet test"),
        ] {
            assert!(narrows(&check, &gate, &config()).is_some(), "{gate}");
            assert_eq!(
                crate::gate::runner::project_assemblies(&check, &gate, &config(), None),
                Some(vec!["app.tests".to_string()]),
                "{gate}"
            );
        }
        let file = in_dir(
            &dir,
            &format!("dotnet test tests/App.Tests/App.Tests.csproj {filter}"),
        );
        let gate = in_dir(&dir, "dotnet test App.sln");
        assert_eq!(
            crate::gate::runner::project_assemblies(&file, &gate, &config(), None),
            Some(vec!["app.tests".to_string()])
        );
        let project_gate = in_dir(&dir, "dotnet test tests/App.Tests");
        assert_eq!(
            crate::gate::runner::project_assemblies(&check, &project_gate, &config(), None),
            None,
            "a project gate holds the check's paths alike"
        );
        let mtp = project(Some(MTP_JSON));
        std::fs::write(mtp.path().join("App.slnx"), "<Solution />").unwrap();
        let check = in_dir(
            &mtp,
            "dotnet test --project tests/App.Tests -- --filter-class Ns.Calc",
        );
        let gate = in_dir(&mtp, "dotnet test --solution App.slnx");
        assert!(narrows(&check, &gate, &config()).is_some());
        assert_eq!(
            crate::gate::runner::project_assemblies(&check, &gate, &config(), None),
            Some(vec!["app.tests".to_string()]),
            "a directory with no project file names its own assembly"
        );
    }

    /// A repo holding a solution, one test project with a project file, and a
    /// gates config whose `bun run gates` wraps `dotnet test`.
    fn wrapper_repo() -> (tempfile::TempDir, GatesConfig) {
        let dir = project(None);
        std::fs::write(dir.path().join("App.sln"), "").unwrap();
        let tests = dir.path().join("tests/App.Tests");
        std::fs::create_dir_all(&tests).unwrap();
        std::fs::write(tests.join("App.Tests.csproj"), "<Project />").unwrap();
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
        std::fs::write(
            dir.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run gates$'\nrunners = [\n  \
             { runner = \"vstest\", report = \"reports/dotnet.trx\", match = '^dotnet test ' },\n]\n",
        )
        .unwrap();
        let config = crate::gates_config::load(dir.path()).unwrap();
        (dir, config)
    }

    #[test]
    fn dotnet_fqn_proof_a_project_check_through_a_wrapper_names_its_assembly() {
        let (dir, config) = wrapper_repo();
        let root = Some(dir.path());
        let check = "dotnet test tests/App.Tests --filter FullyQualifiedName~Calc";
        let gate = "bun run gates";
        let (_, inner) =
            crate::gate::runner::narrows_through_at(check, gate, &config, root).unwrap();
        assert_eq!(inner.as_deref(), Some(VSTEST));
        assert_eq!(
            crate::gate::runner::project_assemblies(check, gate, &config, root),
            Some(vec!["app.tests".to_string()]),
            "the wrapper's inner whole run covers the root's solution"
        );
        let file = "dotnet test tests/App.Tests/App.Tests.csproj --filter FullyQualifiedName~Calc";
        assert_eq!(
            crate::gate::runner::project_assemblies(file, gate, &config, root),
            Some(vec!["app.tests".to_string()])
        );
        let whole = "dotnet test --filter FullyQualifiedName~Calc";
        assert!(crate::gate::runner::narrows_through_at(whole, gate, &config, root).is_some());
        assert_eq!(
            crate::gate::runner::project_assemblies(whole, gate, &config, root),
            None,
            "a check over the whole solution runs no one project"
        );
    }

    #[test]
    fn dotnet_project_narrowing_reads_the_root_the_caller_passes_not_the_cwd() {
        let (dir, config) = wrapper_repo();
        let elsewhere = project(None);
        let check = "dotnet test tests/App.Tests --filter FullyQualifiedName~Calc";
        for gate in ["bun run gates", "dotnet test"] {
            assert!(
                crate::gate::runner::narrows_through_at(check, gate, &config, Some(dir.path()))
                    .is_some(),
                "{gate}"
            );
            assert_eq!(
                crate::gate::runner::project_assemblies(check, gate, &config, Some(dir.path())),
                Some(vec!["app.tests".to_string()]),
                "{gate}"
            );
            // A root with no solution keeps the project check unnarrowed,
            // wherever the process runs.
            assert_eq!(
                crate::gate::runner::narrows_through_at(
                    check,
                    gate,
                    &config,
                    Some(elsewhere.path())
                ),
                None,
                "{gate}"
            );
            assert_eq!(
                crate::gate::runner::project_assemblies(
                    check,
                    gate,
                    &config,
                    Some(elsewhere.path())
                ),
                None,
                "{gate}"
            );
        }
        // A relative `cd` is read under the root too.
        std::fs::write(dir.path().join("tests/Tests.sln"), "").unwrap();
        let nested = "cd tests && dotnet test App.Tests --filter FullyQualifiedName~Calc";
        assert_eq!(
            crate::gate::runner::project_assemblies(
                nested,
                "cd tests && dotnet test",
                &config,
                Some(dir.path())
            ),
            Some(vec!["app.tests".to_string()]),
            "the solution in the root's tests directory"
        );
    }

    #[test]
    fn dotnet_fqn_proof_the_reports_must_cover_every_assembly_the_log_names() {
        let cases = read_report(&fixture("vstest.trx"), ReportFormat::Trx).unwrap();
        let one = qualified_of(&cases);
        assert!(reports_cover_log(&one, VSTEST_LOG));
        let mut two = one.clone();
        two.storages
            .insert("/src/tests/other.tests/bin/other.tests.dll".into());
        assert!(!reports_cover_log(&two, VSTEST_LOG), "a report too many");
        let second = "Passed!  - Failed:     0, Passed:     1, Skipped:     0, Total:     1, \
                      Duration: 1 ms - Other.Tests.dll (net8.0)\n";
        let both = [VSTEST_LOG, second.as_bytes()].concat();
        assert!(reports_cover_log(&two, &both));
        assert!(!reports_cover_log(&one, &both), "a project with no report");
        assert!(reports_cover_log(&one, MTP_LOG), "one MTP module line");
        assert!(!reports_cover_log(&Qualified::default(), b"no summary\n"));
    }

    #[test]
    fn the_vstest_rerun_filters_by_fully_qualified_name_and_fails_on_no_tests() {
        let dir = project(None);
        let path = cd_word(dir.path());
        let rerun = default_rerun(&rec(&in_dir(
            &dir,
            "dotnet test tests/App.Tests --no-build --filter Category=Unit -- RunConfiguration.MaxCpuCount=1",
        )))
        .expect("rerun");
        assert_eq!(
            rerun,
            format!(
                "cd {path} && dotnet test tests/App.Tests --no-build \
                 --filter {{ids_filter:FullyQualifiedName}} \
                 -- RunConfiguration.MaxCpuCount=1 RunConfiguration.TreatNoTestsAsError=true"
            )
        );
    }

    #[test]
    fn the_mtp_rerun_names_each_failed_method_after_the_double_dash() {
        let dir = project(Some(MTP_JSON));
        let path = cd_word(dir.path());
        let rerun = default_rerun(&rec(&in_dir(
            &dir,
            "dotnet test --project tests/App.Tests -- --filter-class Ns.Calc --output Detailed",
        )))
        .expect("rerun");
        assert_eq!(
            rerun,
            format!(
                "cd {path} && dotnet test --project tests/App.Tests \
                 -- --output Detailed --ignore-exit-code 8 --filter-method {{ids_methods}}"
            )
        );
        assert_eq!(
            default_rerun(&rec(&in_dir(&dir, "dotnet test"))).as_deref(),
            Some(
                format!(
                    "cd {path} && dotnet test -- --ignore-exit-code 8 --filter-method {{ids_methods}}"
                )
                .as_str()
            )
        );
        assert_eq!(
            default_rerun(&rec(&in_dir(&dir, "dotnet test -- --ignore-exit-code 2"))).as_deref(),
            Some(
                format!(
                    "cd {path} && dotnet test -- --ignore-exit-code 2 --filter-method {{ids_methods}}"
                )
                .as_str()
            ),
            "a command's own exit-code list is kept alone"
        );
    }

    #[test]
    fn the_mtp_exit_8_of_a_project_without_the_failed_tests_is_ignored_in_a_solution_rerun() {
        let dir = project(Some(MTP_JSON));
        std::fs::write(dir.path().join("App.slnx"), "<Solution />").unwrap();
        let rerun =
            default_rerun(&rec(&in_dir(&dir, "dotnet test --solution App.slnx"))).expect("rerun");
        assert!(
            rerun.ends_with(" -- --ignore-exit-code 8 --filter-method {ids_methods}"),
            "{rerun}"
        );
    }

    #[test]
    fn a_vstest_rerun_of_a_solution_or_several_projects_lets_a_project_run_no_test() {
        let dir = project(None);
        let path = cd_word(dir.path());
        let one = default_rerun(&rec(&in_dir(&dir, "dotnet test tests/App.Tests"))).unwrap();
        assert!(one.ends_with(NO_TESTS_IS_ERROR), "{one}");
        for (command, tail) in [
            ("dotnet test App.sln", ""),
            ("dotnet test tests/A tests/B", ""),
            (
                "dotnet test App.sln -- RunConfiguration.MaxCpuCount=1",
                " -- RunConfiguration.MaxCpuCount=1",
            ),
        ] {
            let rerun = default_rerun(&rec(&in_dir(&dir, command))).expect("rerun");
            let words = command.split(" --").next().unwrap();
            assert_eq!(
                rerun,
                format!("cd {path} && {words} --filter {{ids_filter:FullyQualifiedName}}{tail}"),
                "{command}"
            );
        }
        std::fs::write(dir.path().join("App.sln"), "").unwrap();
        let found = default_rerun(&rec(&in_dir(&dir, "dotnet test"))).unwrap();
        assert!(
            !found.contains(NO_TESTS_IS_ERROR),
            "the start directory's solution: {found}"
        );
    }

    #[test]
    fn a_report_directory_yields_the_ids_of_every_trx_per_project() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::copy(fixture("vstest.trx"), dir.path().join("c1_net8.0_1.trx")).unwrap();
        std::fs::copy(fixture("mtp.trx"), dir.path().join("Other.Tests_x64.trx")).unwrap();
        std::fs::write(dir.path().join("c1.log"), "not a report").unwrap();
        let cases = read_report(dir.path(), ReportFormat::Trx).expect("the directory reads");
        let (passed, failed) = report_ids(&cases);
        assert_eq!(
            failed,
            ["Ns.Calc.Adds(a: 1)", "Ns.Net.Fetches", "Ns.Parser.Rejects"],
            "each project's failures"
        );
        assert_eq!(
            passed,
            [
                "Ns.Calc.Adds(a: 2)",
                "Ns.Calc.Subtracts",
                "Ns.Parser.Accepts"
            ]
        );
        let empty = tempfile::tempdir().unwrap();
        assert!(read_report(empty.path(), ReportFormat::Trx).is_err());
    }

    #[test]
    fn a_rerun_of_a_theory_names_its_method_without_the_arguments() {
        // An xUnit.net theory's display name carries its arguments, which
        // neither FullyQualifiedName nor --filter-method takes.
        let failed = parse_log(MTP_LOG, Some("mtp")).failed;
        assert_eq!(
            fill_rerun("dotnet test -- --filter-method {ids_methods}", &failed).as_deref(),
            Some("dotnet test -- --filter-method 'Ns.Calc.Adds' 'Ns.Net.Fetches'")
        );
        let failed = parse_log(VSTEST_LOG, Some("vstest")).failed;
        assert_eq!(
            fill_rerun(
                "dotnet test --filter {ids_filter:FullyQualifiedName}",
                &failed
            )
            .as_deref(),
            Some(
                "dotnet test --filter \
                 'FullyQualifiedName=Ns.Calc.Adds|FullyQualifiedName=Ns.Parser.Rejects'"
            )
        );
    }

    #[test]
    fn no_rerun_is_given_when_the_words_are_in_doubt() {
        let dir = project(None);
        assert_eq!(
            default_rerun(&rec(&in_dir(
                &dir,
                "dotnet test --unknown x tests/App.Tests"
            ))),
            None
        );
        assert_eq!(
            default_rerun(&rec(&in_dir(&dir, "dotnet test | tail"))),
            None
        );
    }

    #[test]
    fn dotnet_task_classes_a_csharp_file_names_its_runnable_classes() {
        let text = r#"
#region usings
using Xunit;
#endregion
namespace Ns.Calc;

// class Commented { }
[Collection("db")]
public sealed class CalcTests : IClassFixture<Db>
{
    private const string Text = "class Quoted { }";
    private const char Brace = '{';
    [Fact] public void Adds() { var s = @"verbatim "" class X {"; }
    public class Nested { void M<T>() where T : class { } }
}
public static class Helpers { }
public abstract class Base { }
internal class Generic<T> { class Inner { } }
"#;
        assert_eq!(
            csharp_classes(text),
            ["Ns.Calc.CalcTests", "Ns.Calc.CalcTests+Nested"]
        );
        let blocks = "namespace A { namespace B { class C { } } class D { } }";
        assert_eq!(csharp_classes(blocks), ["A.B.C", "A.D"]);
    }

    #[test]
    fn dotnet_task_classes_an_fsharp_file_names_its_modules_and_classes() {
        let text = "namespace Ns\n\n\
                    module CalcTests =\n    \
                    [<Fact>]\n    \
                    let adds () = ()\n\n    \
                    type Fixture() =\n        \
                    member _.X = 1\n\n\
                    type Parser (db: Db) =\n    \
                    member _.Y = 2\n\
                    type Record = { A: int }\n";
        assert_eq!(
            fsharp_classes(text),
            ["Ns.CalcTests", "Ns.CalcTests+Fixture", "Ns.Parser"]
        );
        assert_eq!(
            fsharp_classes("module App.Tests.Calc\n\nlet x = 1\n"),
            ["App.Tests.Calc"]
        );
    }

    /// A repository with a test project holding two C# test files, a library
    /// project and an F# test project.
    fn task_repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let write = |path: &str, body: &str| {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, body).unwrap();
        };
        write(
            "tests/App.Tests/App.Tests.csproj",
            r#"<Project><ItemGroup><PackageReference Include="Microsoft.NET.Test.Sdk" /></ItemGroup></Project>"#,
        );
        write(
            "tests/App.Tests/CalcTests.cs",
            "namespace App.Tests;\npublic class CalcTests { }\n",
        );
        write(
            "tests/App.Tests/Parsing/ParserTests.cs",
            "namespace App.Tests.Parsing { public class ParserTests { } public class LexerTests { } }",
        );
        write("src/App/App.csproj", "<Project />");
        write("src/App/Calc.cs", "namespace App; public class Calc { }");
        write(
            "tests/Fs.Tests/Fs.Tests.fsproj",
            "<Project><PropertyGroup><IsTestProject>true</IsTestProject></PropertyGroup></Project>",
        );
        write("tests/Fs.Tests/Tests.fs", "module Fs.Tests.Calc\n");
        dir
    }

    fn task_files() -> Vec<String> {
        [
            "tests/App.Tests/CalcTests.cs",
            "tests/App.Tests/Parsing/ParserTests.cs",
            "src/App/Calc.cs",
            "tests/Fs.Tests/Tests.fs",
            "README.md",
        ]
        .map(str::to_string)
        .to_vec()
    }

    #[test]
    fn dotnet_task_classes_one_vstest_run_per_test_project() {
        let repo = task_repo();
        let gate = rec(
            "DOTNET_TEST_RUNNER=VSTest dotnet test App.sln --no-build -c Release \
             --filter Category=Unit -- RunConfiguration.MaxCpuCount=1",
        );
        let checks = gate
            .dotnet_class_checks(repo.path(), &task_files())
            .expect("a dotnet test gate");
        assert_eq!(
            checks,
            [
                "DOTNET_TEST_RUNNER=VSTest dotnet test tests/App.Tests/App.Tests.csproj -c Release \
                 --filter 'FullyQualifiedName~App.Tests.CalcTests.|\
                 FullyQualifiedName~App.Tests.Parsing.LexerTests.|\
                 FullyQualifiedName~App.Tests.Parsing.ParserTests.' \
                 -- RunConfiguration.MaxCpuCount=1",
                "DOTNET_TEST_RUNNER=VSTest dotnet test tests/Fs.Tests/Fs.Tests.fsproj -c Release \
                 --filter 'FullyQualifiedName~Fs.Tests.Calc.' -- RunConfiguration.MaxCpuCount=1",
            ]
        );
    }

    #[test]
    fn dotnet_task_classes_one_mtp_run_per_test_project_from_the_gates_directory() {
        let repo = task_repo();
        let gate = rec(
            "cd tests && DOTNET_TEST_RUNNER=Microsoft.Testing.Platform dotnet test \
             --solution ../App.sln --no-build -- --filter-class Old.Class --report-xunit-trx",
        );
        let checks = gate
            .dotnet_class_checks(repo.path(), &task_files()[..2])
            .expect("a dotnet test gate");
        assert_eq!(
            checks,
            [
                "cd tests && DOTNET_TEST_RUNNER=Microsoft.Testing.Platform dotnet test \
              --project App.Tests/App.Tests.csproj -- --report-xunit-trx --ignore-exit-code 8 \
              --filter-class App.Tests.CalcTests App.Tests.Parsing.LexerTests \
              App.Tests.Parsing.ParserTests"
            ]
        );
        assert!(
            rec("cargo test")
                .dotnet_class_checks(repo.path(), &task_files())
                .is_none()
        );
        assert_eq!(
            gate.dotnet_class_checks(repo.path(), &task_files()[2..3]),
            Some(Vec::new())
        );
    }
}
