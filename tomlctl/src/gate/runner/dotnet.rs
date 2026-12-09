//! .NET's test runners: `dotnet test` under VSTest (runner `vstest`) and under
//! Microsoft.Testing.Platform (runner `mtp`). Both take the same command
//! words; the platform is the one `DOTNET_TEST_RUNNER` names among the
//! command's assignments, else the `test.runner` key of the `global.json`
//! that `dotnet` finds from the directory the run starts in, else VSTest.
//! Neither lists passed tests in its default console log, so each writes a
//! TRX report, whose `testName` is the id the console log names.
//!
//! The MTP forms are xUnit.net v3's: `--filter-method`, `--stop-on-fail` and
//! `--report-xunit-trx` are options xUnit.net registers, not the platform.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::report::{Outcome, ReportCase};
use super::{
    Adapter, Command, Pattern, Recognised, ReportFormat, ReportIds, ReportSpec, Selection, TestId,
    normal_dir, rerun_text, shell_word,
};
use crate::gates_config::Tier;

pub(super) struct Dotnet;

const VSTEST: &str = "vstest";
const MTP: &str = "mtp";

/// The values `global.json`'s `test.runner` and `DOTNET_TEST_RUNNER` take.
const VSTEST_NAME: &str = "VSTest";
const MTP_NAME: &str = "Microsoft.Testing.Platform";
const RUNNER_VARIABLE: &str = "DOTNET_TEST_RUNNER";

/// The report arguments, `{report_dir}` and `{report_name}` being the
/// directory and file name of the report the caller reads. MTP takes a file
/// name only, written under the results directory, so both platforms are
/// given the directory that way.
const VSTEST_REPORT: &str =
    "--results-directory {report_dir} --logger 'trx;LogFileName={report_name}'";
const MTP_REPORT: &str =
    "--results-directory {report_dir} --report-xunit-trx --report-xunit-trx-filename {report_name}";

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

/// The platform a recognised value of `DOTNET_TEST_RUNNER` among the command's
/// assignments selects. An empty or unrecognised value selects none, and
/// `dotnet` falls back to `global.json`.
fn platform_of_variable(env: &[String]) -> Option<Platform> {
    let value = env
        .iter()
        .rev()
        .find_map(|word| word.strip_prefix(RUNNER_VARIABLE)?.strip_prefix('='))?;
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
/// current one.
fn start_dir(command: &Command) -> Option<PathBuf> {
    let here = std::env::current_dir().ok()?;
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
        let platform = match platform_of_variable(&command.env) {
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
        recognised.report = (!parsed.results_directory)
            .then(|| self.report(platform.runner()))
            .flatten();
        Some(recognised)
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

    /// No selection translates: a VSTest filter or an xUnit.net method filter
    /// names a fully qualified method, while the id a log or report gives is
    /// the test's display name, whose form the test framework decides.
    fn narrows(
        &self,
        _check: &Recognised,
        _gate: &Recognised,
        _extra: Option<&[String]>,
    ) -> Option<Pattern> {
        None
    }

    /// VSTest reruns through one `--filter` of `FullyQualifiedName` terms, with
    /// no-tests-is-an-error set so a filter that matches nothing fails. MTP
    /// reruns with one `--filter-method` naming each failed method, after
    /// `--`; a run that selects no test exits 8 there.
    fn default_rerun(&self, recognised: &Recognised) -> Option<String> {
        let platform = platform(recognised)?;
        let parsed = parse(&recognised.command, platform)?;
        if parsed.doubtful {
            return None;
        }
        let after = parsed.after.unwrap_or_default();
        let quoted = |words: &[String]| -> String {
            words
                .iter()
                .map(|word| format!(" {}", shell_word(word)))
                .collect()
        };
        let tail = match platform {
            Platform::VsTest => format!(
                " --filter {{ids_filter:FullyQualifiedName}} --{} {NO_TESTS_IS_ERROR}",
                quoted(&after)
            ),
            Platform::Mtp => format!(" --{} --filter-method {{ids_methods}}", quoted(&after)),
        };
        Some(rerun_text(&recognised.command, &parsed.kept, &tail))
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
            "--results-directory {report_dir} --logger 'trx;LogFileName={report_name}'"
        );
        let mtp = rec(&in_dir(&project(Some(MTP_JSON)), "dotnet test"));
        let report = mtp.report.expect("report");
        assert_eq!(report.format, ReportFormat::Trx);
        assert_eq!(
            report.args,
            "--results-directory {report_dir} --report-xunit-trx \
             --report-xunit-trx-filename {report_name}"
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

    #[test]
    fn narrows_no_dotnet_selection() {
        let dir = project(None);
        let gate = in_dir(&dir, "dotnet test");
        for tail in [
            "--filter FullyQualifiedName=Ns.Calc.Adds",
            "--filter Ns.Calc",
            "--filter-method Ns.Calc.Adds",
        ] {
            assert_eq!(
                narrows(&format!("{gate} {tail}"), &gate, &config()),
                None,
                "{tail}"
            );
        }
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
                 -- --output Detailed --filter-method {{ids_methods}}"
            )
        );
        assert_eq!(
            default_rerun(&rec(&in_dir(&dir, "dotnet test"))).as_deref(),
            Some(format!("cd {path} && dotnet test -- --filter-method {{ids_methods}}").as_str())
        );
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
}
