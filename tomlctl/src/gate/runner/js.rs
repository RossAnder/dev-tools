//! JavaScript test runners: vitest (runner `vitest`), jest (`jest`) and
//! `bun test` (`bun`). vitest and jest name a failed test by its file in their
//! console log, and bun by its `describe` labels and title joined with ` > `;
//! an id read from a report takes the same form. vitest and bun list no
//! passed test in a log that is not a terminal, so passed ids come from the
//! report each runner writes beside its console output.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::report::{Outcome, ReportCase};
use super::{
    Adapter, Command, Field, Matcher, Naming, PathScope, Pattern, Recognised, ReportFormat,
    ReportIds, ReportSpec, Selection, TestId, nearest_up, rerun_text, selection_names,
    selection_words,
};
use crate::gates_config::Tier;

pub(super) struct Js;

const VITEST: &str = "vitest";
const JEST: &str = "jest";
const BUN: &str = "bun";

/// The placeholder a report argument holds for the report's path, which the
/// writer of a gate's scripts fills.
pub(super) const REPORT_PATH: &str = "{report}";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Runner {
    Vitest,
    Jest,
    Bun,
}

impl Runner {
    fn id(self) -> &'static str {
        match self {
            Runner::Vitest => VITEST,
            Runner::Jest => JEST,
            Runner::Bun => BUN,
        }
    }

    fn from_id(id: &str) -> Option<Runner> {
        match id {
            VITEST => Some(Runner::Vitest),
            JEST => Some(Runner::Jest),
            BUN => Some(Runner::Bun),
            _ => None,
        }
    }
}

/// Launchers that run a package's binary named by their next word.
const LAUNCHERS: &[&[&str]] = &[
    &["npx"],
    &["bunx"],
    &["pnpx"],
    &["pnpm", "exec"],
    &["pnpm", "dlx"],
    &["yarn", "exec"],
    &["yarn", "dlx"],
    &["bun", "x"],
    &["pnpm"],
    &["yarn"],
];

/// What a flag does to a run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// `-t`: a pattern over test names.
    Name,
    /// A selection with no translation into a pattern, taking a value.
    SelectValued,
    SelectBare,
    /// Stops the run after a number of failures.
    Bail,
    /// Changes only how the run reports or paces itself.
    RunValued,
    RunBare,
    /// Changes which tests exist or how they are built.
    ScopeValued,
    ScopeBare,
}

const VITEST_FLAGS: &[(&str, Kind)] = &[
    ("-t", Kind::Name),
    ("--testNamePattern", Kind::Name),
    ("--test-name-pattern", Kind::Name),
    ("--shard", Kind::SelectValued),
    ("--exclude", Kind::SelectValued),
    ("--changed", Kind::SelectBare),
    ("--bail", Kind::Bail),
    ("--reporter", Kind::RunValued),
    ("--outputFile", Kind::RunValued),
    ("--pool", Kind::RunValued),
    ("--maxWorkers", Kind::RunValued),
    ("--minWorkers", Kind::RunValued),
    ("--testTimeout", Kind::RunValued),
    ("--hookTimeout", Kind::RunValued),
    ("--retry", Kind::RunValued),
    ("--run", Kind::RunBare),
    ("--silent", Kind::RunBare),
    ("--color", Kind::RunBare),
    ("--no-color", Kind::RunBare),
    ("--watch", Kind::RunBare),
    ("--no-watch", Kind::RunBare),
    ("--passWithNoTests", Kind::RunBare),
    ("--hideSkippedTests", Kind::RunBare),
    ("--no-file-parallelism", Kind::RunBare),
    ("--logHeapUsage", Kind::RunBare),
    ("--root", Kind::ScopeValued),
    ("-r", Kind::ScopeValued),
    ("--dir", Kind::ScopeValued),
    ("--config", Kind::ScopeValued),
    ("-c", Kind::ScopeValued),
    ("--project", Kind::ScopeValued),
    ("--mode", Kind::ScopeValued),
    ("--environment", Kind::ScopeValued),
];

const JEST_FLAGS: &[(&str, Kind)] = &[
    ("-t", Kind::Name),
    ("--testNamePattern", Kind::Name),
    ("--testPathPatterns", Kind::SelectValued),
    ("--testPathPattern", Kind::SelectValued),
    ("--testPathIgnorePatterns", Kind::SelectValued),
    ("--shard", Kind::SelectValued),
    ("--changedSince", Kind::SelectValued),
    ("--selectProjects", Kind::SelectValued),
    ("--onlyChanged", Kind::SelectBare),
    ("-o", Kind::SelectBare),
    ("--onlyFailures", Kind::SelectBare),
    ("-f", Kind::SelectBare),
    ("--lastCommit", Kind::SelectBare),
    ("--findRelatedTests", Kind::SelectBare),
    ("--runTestsByPath", Kind::SelectBare),
    ("--bail", Kind::Bail),
    ("-b", Kind::Bail),
    ("--maxWorkers", Kind::RunValued),
    ("-w", Kind::RunValued),
    ("--testTimeout", Kind::RunValued),
    ("--reporters", Kind::RunValued),
    ("--outputFile", Kind::RunValued),
    ("--seed", Kind::RunValued),
    ("--ci", Kind::RunBare),
    ("--silent", Kind::RunBare),
    ("--verbose", Kind::RunBare),
    ("--colors", Kind::RunBare),
    ("--json", Kind::RunBare),
    ("--runInBand", Kind::RunBare),
    ("-i", Kind::RunBare),
    ("--passWithNoTests", Kind::RunBare),
    ("--detectOpenHandles", Kind::RunBare),
    ("--forceExit", Kind::RunBare),
    ("--no-cache", Kind::RunBare),
    ("--useStderr", Kind::RunBare),
    ("--logHeapUsage", Kind::RunBare),
    ("--watchAll", Kind::RunBare),
    ("--config", Kind::ScopeValued),
    ("-c", Kind::ScopeValued),
    ("--rootDir", Kind::ScopeValued),
    ("--testEnvironment", Kind::ScopeValued),
];

const BUN_FLAGS: &[(&str, Kind)] = &[
    ("-t", Kind::Name),
    ("--test-name-pattern", Kind::Name),
    ("--only", Kind::SelectBare),
    ("--todo", Kind::SelectBare),
    ("--bail", Kind::Bail),
    ("--timeout", Kind::RunValued),
    ("--reporter", Kind::RunValued),
    ("--reporter-outfile", Kind::RunValued),
    ("--rerun-each", Kind::RunValued),
    ("--seed", Kind::RunValued),
    ("--pass-with-no-tests", Kind::RunBare),
    ("--randomize", Kind::RunBare),
    ("--preload", Kind::ScopeValued),
    ("--coverage-reporter", Kind::ScopeValued),
    ("--coverage-dir", Kind::ScopeValued),
    ("--coverage", Kind::ScopeBare),
    ("--update-snapshots", Kind::ScopeBare),
    ("-u", Kind::ScopeBare),
];

/// How a JS selection names tests: a file filter or a `-t` pattern does, and
/// a shard, an exclusion or a change or project pick does not.
const NAMING: Naming = Naming {
    not_naming: &[
        "--shard",
        "--exclude",
        "--testPathIgnorePatterns",
        "--changedSince",
        "--selectProjects",
    ],
    filtersets: &[],
    excluding: None,
};

fn flags(runner: Runner) -> &'static [(&'static str, Kind)] {
    match runner {
        Runner::Vitest => VITEST_FLAGS,
        Runner::Jest => JEST_FLAGS,
        Runner::Bun => BUN_FLAGS,
    }
}

/// A flag's kind; a dotted `--outputFile.<reporter>` is vitest's per-reporter
/// output file.
fn kind_of(runner: Runner, name: &str) -> Option<Kind> {
    if runner == Runner::Vitest && name.starts_with("--outputFile.") {
        return Some(Kind::RunValued);
    }
    flags(runner)
        .iter()
        .find(|(flag, _)| *flag == name)
        .map(|(_, kind)| *kind)
}

fn tool_name(word: &str) -> &str {
    let base = word.rsplit(['/', '\\']).next().unwrap_or(word);
    base.strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".cmd"))
        .unwrap_or(base)
}

/// The runner a command's words start, and how many words its head takes:
/// any launcher with its flags, the runner's name, and `run` or `test`.
fn runner_head(words: &[String]) -> Option<(Runner, usize)> {
    let mut start = 0;
    for launcher in LAUNCHERS {
        if words.len() > launcher.len() && words.iter().zip(launcher.iter()).all(|(w, l)| w == l) {
            let rest = &words[launcher.len()..];
            let skip = rest.iter().take_while(|w| w.starts_with('-')).count();
            if rest
                .get(skip)
                .is_some_and(|w| matches!(tool_name(w), "vitest" | "jest"))
            {
                start = launcher.len() + skip;
                break;
            }
        }
    }
    let first = tool_name(words.get(start)?);
    let next = words.get(start + 1).map(String::as_str);
    match first {
        "vitest" => match next {
            Some("run") => Some((Runner::Vitest, start + 2)),
            Some("list" | "bench" | "watch" | "dev" | "init" | "related") => None,
            _ => Some((Runner::Vitest, start + 1)),
        },
        "jest" => Some((Runner::Jest, start + 1)),
        "bun" if start == 0 && next == Some("test") => Some((Runner::Bun, 2)),
        _ => None,
    }
}

/// A runner command's arguments, sorted by what each does to the run.
#[derive(Debug, Default)]
struct Args {
    /// File filters, as written.
    files: Vec<String>,
    /// `-t` values.
    names: Vec<String>,
    /// A selection with no translation, or a word whose role is unclear.
    untranslatable: bool,
    bail: bool,
    /// Scope flags with their values, and any flag this adapter does not
    /// know, as written.
    other: Vec<String>,
    /// The words that select tests, in order.
    selection: Vec<String>,
    /// The head and every word but the selection: what a rerun keeps.
    kept: Vec<String>,
}

fn parse_args(runner: Runner, head: &[String], args: &[String]) -> Args {
    let mut parsed = Args {
        kept: head.to_vec(),
        ..Args::default()
    };
    let mut index = 0;
    while index < args.len() {
        let word = args[index].as_str();
        index += 1;
        if word == "--" {
            parsed.untranslatable = true;
            parsed.selection.extend(args[index - 1..].iter().cloned());
            break;
        }
        if !word.starts_with('-') || word == "-" {
            parsed.files.push(word.to_string());
            parsed.selection.push(word.to_string());
            continue;
        }
        let (name, inline) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (word, None),
        };
        let kind = kind_of(runner, name);
        let valued = matches!(
            kind,
            Some(Kind::Name | Kind::SelectValued | Kind::RunValued | Kind::ScopeValued)
        );
        let mut words = vec![word.to_string()];
        let mut value = inline.map(str::to_string);
        if valued && inline.is_none() {
            if let Some(next) = args.get(index) {
                value = Some(next.clone());
                words.push(next.clone());
                index += 1;
            }
        } else if kind == Some(Kind::Bail)
            && inline.is_none()
            && let Some(next) = args.get(index)
            && !next.is_empty()
            && next.chars().all(|c| c.is_ascii_digit())
        {
            words.push(next.clone());
            index += 1;
        }
        match kind {
            Some(Kind::Name) => {
                parsed.names.extend(value);
                parsed.selection.extend(words);
            }
            Some(Kind::SelectValued | Kind::SelectBare) => {
                parsed.untranslatable = true;
                parsed.selection.extend(words);
            }
            Some(Kind::Bail) => {
                parsed.bail = true;
                parsed.kept.extend(words);
            }
            Some(Kind::RunValued | Kind::RunBare) => parsed.kept.extend(words),
            Some(Kind::ScopeValued | Kind::ScopeBare) => {
                parsed.other.extend(words.iter().cloned());
                parsed.kept.extend(words);
            }
            None => {
                if inline.is_none() && args.get(index).is_some_and(|next| !next.starts_with('-')) {
                    parsed.untranslatable = true;
                }
                parsed.other.extend(words.iter().cloned());
                parsed.kept.extend(words);
            }
        }
    }
    parsed
}

/// A command's runner and its arguments, when its words run one directly.
fn parse_direct(words: &[String]) -> Option<(Runner, Args)> {
    let (runner, head_len) = runner_head(words)?;
    Some((
        runner,
        parse_args(runner, &words[..head_len], &words[head_len..]),
    ))
}

impl Adapter for Js {
    fn runners(&self) -> &'static [&'static str] {
        &[VITEST, JEST, BUN]
    }

    fn recognise(&self, command: &Command) -> Option<Recognised> {
        let (runner, args) = parse_direct(&command.words)?;
        let mut recognised = Recognised::new(Some(runner.id()), Tier::Suite, command);
        recognised.scope.other = args.other;
        recognised.selection = (!args.selection.is_empty()).then_some(Selection {
            words: args.selection,
        });
        recognised.stops_early = args.bail;
        recognised.report = self.report(runner.id());
        Some(recognised)
    }

    fn names_tests(&self, recognised: &Recognised, _wrapped: bool) -> bool {
        selection_names(selection_words(recognised), &NAMING)
    }

    fn is_pass_line(&self, line: &[u8]) -> bool {
        line.starts_with(b"(pass) ") || line.starts_with("✓ ".as_bytes()) || is_jest_pass(line)
    }

    fn summary(&self, lines: &[&str]) -> Vec<String> {
        static VITEST_SUMMARY: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"^ +(Test Files|Tests) +[0-9]").expect("valid regex"));
        static BUN_SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^ *[0-9]+ (pass|fail|skip|todo) *$").expect("valid regex")
        });
        static JEST_SUMMARY: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^(Test Suites|Tests): |^Ran [0-9]+ tests? across").expect("valid regex")
        });
        [&*VITEST_SUMMARY, &*BUN_SUMMARY, &*JEST_SUMMARY]
            .into_iter()
            .flat_map(|regex| {
                lines
                    .iter()
                    .filter(|line| regex.is_match(line))
                    .map(|line| (*line).to_string())
            })
            .collect()
    }

    fn failed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        static FILE_FAIL: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^ *FAIL(ED)? +(\|[^|]*\| +)?([^ \[|][^ ]*)").expect("valid regex")
        });
        let mut ids: Vec<TestId> = lines
            .iter()
            .filter_map(|line| FILE_FAIL.captures(line))
            .map(|capture| TestId::named(&capture[3]))
            .collect();
        ids.extend(bun_ids(lines, "(fail) "));
        ids
    }

    fn passed_ids(&self, lines: &[&str]) -> Vec<TestId> {
        static FILE_PASS: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"^ *PASS +(\|[^|]*\| +)?([^ \[|][^ ]*)").expect("valid regex")
        });
        let mut ids: Vec<TestId> = lines
            .iter()
            .filter_map(|line| FILE_PASS.captures(line))
            .map(|capture| TestId::named(&capture[2]))
            .collect();
        ids.extend(bun_ids(lines, "(pass) "));
        ids
    }

    fn report(&self, runner: &str) -> Option<ReportSpec> {
        let (args, format) = match Runner::from_id(runner)? {
            Runner::Vitest => (
                format!("--reporter=default --reporter=json --outputFile.json={REPORT_PATH}"),
                ReportFormat::VitestJson,
            ),
            Runner::Jest => (
                format!("--json --outputFile={REPORT_PATH}"),
                ReportFormat::VitestJson,
            ),
            Runner::Bun => (
                format!("--reporter=junit --reporter-outfile={REPORT_PATH}"),
                ReportFormat::Junit,
            ),
        };
        Some(ReportSpec { args, format })
    }

    fn report_ids(
        &self,
        runner: &str,
        cases: &[ReportCase],
        root: Option<&str>,
    ) -> Option<ReportIds> {
        report_ids(runner, cases, root)
    }

    fn narrows(
        &self,
        check: &Recognised,
        gate: &Recognised,
        extra: Option<&[String]>,
    ) -> Option<Pattern> {
        let runner = Runner::from_id(check.runner.as_deref()?)?;
        let direct = |recognised: &Recognised| {
            parse_direct(&recognised.command.words).filter(|(found, _)| *found == runner)
        };
        let args = match (direct(check), direct(gate)) {
            (Some((_, mine)), Some((_, theirs))) => {
                if !theirs.selection.is_empty()
                    || theirs.untranslatable
                    || mine.other != theirs.other
                    || check.scope.cd != gate.scope.cd
                {
                    return None;
                }
                mine
            }
            _ if gate.configured => {
                let args = parse_args(runner, &[], extra?);
                if !args.other.is_empty() || args.bail {
                    return None;
                }
                args
            }
            _ => return None,
        };
        selection_pattern(runner, &args)
    }

    fn default_rerun(&self, recognised: &Recognised) -> Option<String> {
        let (runner, args) = parse_direct(&recognised.command.words)?;
        let rerun = self.rerun_args(runner.id())?;
        Some(rerun_text(
            &recognised.command,
            &args.kept,
            &format!(" {rerun}"),
        ))
    }

    fn rerun_args(&self, runner: &str) -> Option<String> {
        let args = match Runner::from_id(runner)? {
            Runner::Vitest | Runner::Jest => "{ids}",
            Runner::Bun => "-t {ids_regex}",
        };
        Some(args.to_string())
    }

    /// A JS command, run by one of these runners or by a tool in a directory
    /// holding a `package.json`, resolves against its base, the member; its
    /// workspace root is the nearest directory up from there that declares
    /// workspaces, else the member.
    fn path_scope(&self, recognised: &Recognised, base: &str, root: &Path) -> Option<PathScope> {
        let owned = match recognised.runner.as_deref() {
            Some(runner) => self.runners().contains(&runner),
            None => root.join(base).join("package.json").is_file(),
        };
        if !owned {
            return None;
        }
        let workspace_root = nearest_up(base, |dir| declares_workspaces(&root.join(dir)))
            .unwrap_or_else(|| base.to_string());
        Some(PathScope {
            dir: base.to_string(),
            workspace_root,
        })
    }
}

/// Whether `dir` holds a `pnpm-workspace.yaml` or a `package.json` with a
/// `workspaces` key.
fn declares_workspaces(dir: &Path) -> bool {
    dir.join("pnpm-workspace.yaml").is_file()
        || fs::read_to_string(dir.join("package.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .is_some_and(|value| value.get("workspaces").is_some())
}

/// jest's line for a test file whose tests all passed.
fn is_jest_pass(line: &[u8]) -> bool {
    line.strip_prefix(b"PASS ")
        .is_some_and(|rest| !rest.trim_ascii_start().starts_with(b"["))
}

/// The ids of bun's `(fail)` or `(pass)` lines, less the trailing timing.
fn bun_ids(lines: &[&str], marker: &str) -> Vec<TestId> {
    static TIMING: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r" \[[0-9.]+ ?m?s\]$").expect("valid regex"));
    lines
        .iter()
        .filter_map(|line| line.trim_start_matches(' ').strip_prefix(marker))
        .filter(|rest| !rest.is_empty())
        .map(|rest| TestId::named(&TIMING.replace(rest, "")))
        .collect()
}

/// The pattern a selection means over the runner's ids. `None` is a form with
/// no translation, and a whole run, which narrows nothing.
///
/// vitest keeps a test file whose path, relative to its project, holds a
/// filter in any case; its ids are such paths, so a filter that is a plain
/// relative path translates and a `-t` pattern, which picks tests inside a
/// file, does not. jest matches its filters as regexes against absolute paths
/// its ids do not hold. bun's ids hold no file, and its `-t` regex is matched
/// against the `describe` labels and title joined with spaces, so only a
/// literal holding no space, `>` or regex metacharacter means the same over
/// an id joined with ` > `.
fn selection_pattern(runner: Runner, args: &Args) -> Option<Pattern> {
    if args.untranslatable {
        return None;
    }
    let leaves: Vec<Pattern> = match runner {
        Runner::Vitest => {
            if !args.names.is_empty() || !args.other.is_empty() {
                return None;
            }
            args.files
                .iter()
                .map(|filter| vitest_filter(filter))
                .collect::<Option<_>>()?
        }
        Runner::Jest => {
            if !args.names.is_empty() || !args.files.is_empty() {
                return None;
            }
            Vec::new()
        }
        Runner::Bun => {
            if !args.files.is_empty() || args.names.len() > 1 {
                return None;
            }
            args.names
                .iter()
                .map(|name| bun_literal(name))
                .collect::<Option<_>>()?
        }
    };
    leaves.into_iter().reduce(Pattern::or)
}

fn vitest_filter(filter: &str) -> Option<Pattern> {
    let plain = !filter.is_empty()
        && !filter.starts_with(['/', '.', '~'])
        && filter
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./@+".contains(c));
    plain.then(|| {
        let regex = format!("(?i){}", regex::escape(filter));
        Pattern::Leaf(
            Field::Name,
            Matcher::regex(&regex).expect("an escaped literal"),
        )
    })
}

fn bun_literal(name: &str) -> Option<Pattern> {
    let literal = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-:'\"".contains(c));
    literal.then(|| Pattern::Leaf(Field::Name, Matcher::Contains(name.to_string())))
}

/// The ids of a `runner` report's cases, in the form the runner's log names
/// them. A vitest or jest id is a test file, relative to `root` when the
/// report names it under `root`; it failed when any of its tests failed and
/// passed when none failed and one passed. A bun id is a test's `describe`
/// labels and title, its file's own suite left out. None for another runner.
pub(super) fn report_ids(
    runner: &str,
    cases: &[ReportCase],
    root: Option<&str>,
) -> Option<ReportIds> {
    let mut failed = BTreeSet::new();
    let mut passed = BTreeSet::new();
    match Runner::from_id(runner)? {
        Runner::Vitest | Runner::Jest => {
            let mut files: BTreeMap<String, (bool, bool)> = BTreeMap::new();
            for case in cases {
                let Some(file) = &case.file else { continue };
                let entry = files.entry(relative(file, root)).or_default();
                entry.0 |= case.outcome == Outcome::Failed;
                entry.1 |= case.outcome == Outcome::Passed;
            }
            for (file, (any_failed, any_passed)) in files {
                if any_failed {
                    failed.insert(file);
                } else if any_passed {
                    passed.insert(file);
                }
            }
        }
        Runner::Bun => {
            for case in cases {
                let suites = match (case.suites.first(), &case.file) {
                    (Some(first), Some(file)) if first == file => &case.suites[1..],
                    _ => &case.suites[..],
                };
                let id = suites
                    .iter()
                    .map(String::as_str)
                    .chain([case.name.as_str()])
                    .collect::<Vec<_>>()
                    .join(" > ");
                match case.outcome {
                    Outcome::Failed => failed.insert(id),
                    Outcome::Passed => passed.insert(id),
                    Outcome::Skipped => false,
                };
            }
        }
    }
    Some(ReportIds {
        failed: failed.into_iter().collect(),
        passed: passed.into_iter().collect(),
    })
}

/// `path` with `\` as `/`, less `root` and the `/` after it when it starts
/// there.
fn relative(path: &str, root: Option<&str>) -> String {
    let path = path.replace('\\', "/");
    let Some(root) = root else { return path };
    let root = root.replace('\\', "/");
    let root = root.trim_end_matches('/');
    path.strip_prefix(root)
        .and_then(|rest| rest.strip_prefix('/'))
        .map_or_else(|| path.clone(), str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::runner::report::read_report;
    use crate::gate::runner::{
        LogFacts, default_rerun, narrows, parse_command, parse_log, recognise, without_passes,
    };
    use crate::gates_config::GatesConfig;

    const VITEST_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/js/vitest.log"
    ));
    const JEST_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/js/jest.log"
    ));
    const BUN_LOG: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/gate_runner/js/bun.log"
    ));

    fn config() -> GatesConfig {
        GatesConfig::default()
    }

    fn rec(command: &str) -> Recognised {
        recognise(command, &config()).expect("recognised")
    }

    fn report(name: &str, runner: &str, root: Option<&str>) -> ReportIds {
        let format = Js.report(runner).expect("a report spec").format;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/gate_runner/js")
            .join(name);
        let cases = read_report(&path, format).expect("the fixture reads");
        report_ids(runner, &cases, root).expect("a js runner")
    }

    /// The ids among `ids` the pattern surely selects.
    fn selected(pattern: &Pattern, ids: &[String]) -> Vec<String> {
        ids.iter()
            .filter(|id| pattern.matches(&TestId::named(id)) == Some(true))
            .cloned()
            .collect()
    }

    fn assert_shell_facts(facts: &LogFacts, summary: &str, failed: &[&str]) {
        assert_eq!(facts.summary, summary);
        assert!(facts.passed_any);
        assert_eq!(facts.failed, failed);
        assert_eq!(facts.flaky_markers, 0);
    }

    #[test]
    fn the_vitest_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(VITEST_LOG, None);
        assert_shell_facts(
            &facts,
            "Test Files  1 failed | 1 passed (2); Tests  2 failed | 2 passed | 1 skipped (5)",
            &["src/cart.test.ts"],
        );
        assert!(facts.passed.is_empty(), "vitest names no passed test here");
        assert_eq!(facts.paths, ["src/cart.test.ts"]);
        assert_eq!(facts, parse_log(VITEST_LOG, Some("vitest")));
    }

    #[test]
    fn the_jest_fixture_yields_what_the_shell_extractor_prints_and_its_passed_files() {
        let facts = parse_log(JEST_LOG, None);
        assert_shell_facts(
            &facts,
            "Test Suites: 1 failed, 2 passed, 3 total; Tests:       1 failed, 4 passed, 5 total",
            &["src/cart.test.js"],
        );
        assert_eq!(
            facts.passed,
            ["src/price/format.test.js", "src/util.test.js"]
        );
        assert_eq!(facts.paths, ["src/cart.test.js"]);
        assert_eq!(facts, parse_log(JEST_LOG, Some("jest")));
    }

    #[test]
    fn the_bun_fixture_yields_what_the_shell_extractor_prints() {
        let facts = parse_log(BUN_LOG, None);
        assert_shell_facts(
            &facts,
            "2 pass; 1 skip; 2 fail; Ran 5 tests across 2 files. [25.00ms]",
            &["add > negative numbers > keeps the sign", "loads"],
        );
        assert!(facts.passed.is_empty());
        assert_eq!(facts, parse_log(BUN_LOG, Some("bun")));
    }

    #[test]
    fn a_crlf_log_reads_as_its_lf_form() {
        for log in [VITEST_LOG, JEST_LOG, BUN_LOG] {
            let crlf: Vec<u8> = String::from_utf8_lossy(log)
                .replace('\n', "\r\n")
                .into_bytes();
            assert_eq!(parse_log(&crlf, None), parse_log(log, None));
        }
    }

    #[test]
    fn a_bun_pass_line_is_a_passed_id_less_its_timing() {
        let facts = parse_log(
            b"(pass) add > returns the sum [0.10ms]\n(pass) loads\n",
            Some("bun"),
        );
        assert_eq!(facts.passed, ["add > returns the sum", "loads"]);
    }

    #[test]
    fn without_passes_drops_the_js_pass_lines() {
        let log = " ✓ src/util.test.ts (1 test) 2ms\n(pass) a > b [1.00ms]\nPASS src/a.test.js\n\
                   FAIL src/b.test.js\n(fail) c [1.00ms]\n";
        for runner in [None, Some("vitest"), Some("jest"), Some("bun")] {
            assert_eq!(
                without_passes(log.as_bytes(), runner),
                b"FAIL src/b.test.js\n(fail) c [1.00ms]\n",
                "{runner:?}"
            );
        }
    }

    #[test]
    fn the_vitest_report_yields_file_ids_relative_to_the_root() {
        let ids = report("vitest.json", "vitest", Some("/repo/"));
        assert_eq!(ids.failed, ["src/cart.test.ts"]);
        assert_eq!(ids.passed, ["src/util.test.ts"]);
        let facts = parse_log(VITEST_LOG, Some("vitest"));
        assert_eq!(ids.failed, facts.failed, "the report and the log agree");
        let absolute = report("vitest.json", "vitest", None);
        assert_eq!(absolute.passed, ["/repo/src/util.test.ts"]);
    }

    #[test]
    fn the_jest_report_yields_the_files_its_log_names() {
        let ids = report("jest.json", "jest", Some("/repo"));
        let facts = parse_log(JEST_LOG, Some("jest"));
        assert_eq!(ids.failed, facts.failed);
        assert_eq!(ids.passed, facts.passed);
    }

    #[test]
    fn the_bun_report_yields_the_ids_its_log_names() {
        let ids = report("bun-junit.xml", "bun", None);
        let facts = parse_log(BUN_LOG, Some("bun"));
        assert_eq!(ids.failed, facts.failed);
        assert_eq!(ids.passed, ["add > returns the sum", "adds two"]);
    }

    #[test]
    fn another_runners_report_has_no_js_ids() {
        assert_eq!(report_ids("nextest", &[], None), None);
    }

    #[test]
    fn vitest_jest_and_bun_commands_are_recognised() {
        for (command, runner) in [
            ("vitest", "vitest"),
            ("npx vitest run", "vitest"),
            ("bunx vitest run --reporter=dot", "vitest"),
            ("pnpm exec vitest run src/a", "vitest"),
            ("cd web && node_modules/.bin/vitest run", "vitest"),
            ("jest", "jest"),
            ("npx --yes jest --ci", "jest"),
            ("yarn jest", "jest"),
            ("bun test", "bun"),
            ("cd web && CI=1 bun test src", "bun"),
        ] {
            let recognised = rec(command);
            assert_eq!(recognised.runner.as_deref(), Some(runner), "{command}");
            assert_eq!(recognised.tier, Tier::Suite, "{command}");
            assert!(recognised.parallel_safe, "{command}");
            assert!(!recognised.stops_early, "{command}");
            assert_eq!(recognised.run_all, None, "{command}");
        }
    }

    #[test]
    fn other_js_commands_are_not_test_runners() {
        for command in [
            "vitest list",
            "vitest bench",
            "npx vitest watch",
            "bun run test",
            "bun x vitest-other",
            "npm test",
            "npm run test",
        ] {
            assert!(Js.recognise(&parse_command(command)).is_none(), "{command}");
        }
    }

    #[test]
    fn a_js_command_is_recognised_with_its_scope_selection_and_report() {
        let recognised =
            rec("cd web && npx vitest run --config vitest.ci.ts src/cart -t 'adds tax'");
        assert_eq!(recognised.scope.cd.as_deref(), Some("web"));
        assert_eq!(recognised.scope.other, ["--config", "vitest.ci.ts"]);
        assert_eq!(
            recognised.selection.unwrap().words,
            ["src/cart", "-t", "adds tax"]
        );
        assert_eq!(
            recognised.report,
            Some(ReportSpec {
                args: "--reporter=default --reporter=json --outputFile.json={report}".into(),
                format: ReportFormat::VitestJson
            })
        );
        assert_eq!(rec("jest").report.unwrap().format, ReportFormat::VitestJson);
        assert_eq!(rec("bun test").report.unwrap().format, ReportFormat::Junit);
        assert!(rec("bun test --timeout 500").selection.is_none());
    }

    #[test]
    fn a_js_run_stops_early_when_bail_is_given() {
        for command in [
            "vitest run --bail 1",
            "vitest run --bail=1",
            "jest --bail",
            "jest -b",
            "bun test --bail",
            "bun test --bail=3",
        ] {
            let recognised = rec(command);
            assert!(recognised.stops_early, "{command}");
            assert_eq!(recognised.run_all, None, "{command}");
            assert!(recognised.selection.is_none(), "{command}");
        }
    }

    #[test]
    fn the_default_rerun_drops_the_selection() {
        let rerun = |command: &str| default_rerun(&rec(command));
        assert_eq!(
            rerun("cd web && npx vitest run --reporter=dot src/cart -t x").as_deref(),
            Some("cd web && npx vitest run --reporter=dot {ids}")
        );
        assert_eq!(
            rerun("jest --ci 'src/a b'").as_deref(),
            Some("jest --ci {ids}")
        );
        assert_eq!(
            rerun("CI=1 bun test src --timeout 500").as_deref(),
            Some("CI=1 bun test --timeout 500 -t {ids_regex}")
        );
        assert_eq!(rerun("bun test | tail"), None);
    }

    #[test]
    fn narrows_vitest_file_filters_to_the_report_files_they_hold_in_any_case() {
        let ids = report("vitest.json", "vitest", Some("/repo"));
        let all: Vec<String> = ids.passed.iter().chain(&ids.failed).cloned().collect();
        let pattern = narrows("npx vitest run SRC/Util", "npx vitest run", &config()).unwrap();
        assert_eq!(pattern.to_string(), r"test(/(?i)SRC\/Util/)");
        assert_eq!(selected(&pattern, &all), ["src/util.test.ts"]);
        let both = narrows("vitest run cart util", "vitest", &config()).unwrap();
        assert_eq!(selected(&both, &all), all);
        assert_eq!(Pattern::parse(&both.to_string()), Some(both));
    }

    #[test]
    fn narrows_a_bun_literal_name_to_the_ids_holding_it() {
        let ids = report("bun-junit.xml", "bun", None);
        let all: Vec<String> = ids.passed.iter().chain(&ids.failed).cloned().collect();
        let pattern = narrows("bun test -t negative", "bun test", &config()).unwrap();
        assert_eq!(pattern.to_string(), "test(~negative)");
        assert_eq!(
            selected(&pattern, &all),
            ["add > negative numbers > keeps the sign"]
        );
    }

    #[test]
    fn narrows_the_words_after_a_configured_gate() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
        std::fs::write(
            dir.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run --cwd web test'\nrunner = \"vitest\"\n",
        )
        .unwrap();
        let config = crate::gates_config::load(dir.path()).unwrap();
        let gate = "bun run --cwd web test --";
        let pattern = narrows(&format!("{gate} src/cart"), gate, &config).unwrap();
        assert_eq!(pattern.to_string(), r"test(/(?i)src\/cart/)");
        assert_eq!(
            narrows(&format!("{gate} --root x src"), gate, &config),
            None
        );
        assert_eq!(narrows(&format!("{gate} -t cart"), gate, &config), None);
    }

    #[test]
    fn narrows_no_undocumented_or_unsound_form() {
        for (check, gate) in [
            ("vitest run -t adds", "vitest run"),
            ("vitest run src/a -t adds", "vitest run"),
            ("vitest run ./src/a", "vitest run"),
            ("vitest run /repo/src/a", "vitest run"),
            ("vitest run src/a.test.ts:12", "vitest run"),
            ("vitest run --shard 1/2", "vitest run"),
            ("vitest run --root web src/a", "vitest run --root web"),
            ("vitest run --config b.ts src/a", "vitest run"),
            ("vitest run --frob x src/a", "vitest run --frob x"),
            ("vitest run src/a", "vitest run src"),
            ("vitest run -- src/a", "vitest run"),
            ("jest src/cart", "jest"),
            ("jest -t adds", "jest"),
            ("jest --onlyChanged", "jest"),
            ("bun test src/math", "bun test"),
            ("bun test -t 'add negative'", "bun test"),
            ("bun test -t 'a.*b'", "bun test"),
            ("bun test -t a -t b", "bun test"),
            ("bun test --only", "bun test"),
            ("vitest run src/a", "jest"),
        ] {
            assert_eq!(
                narrows(check, gate, &config()),
                None,
                "{check} against {gate}"
            );
        }
        assert_eq!(narrows("vitest run", "vitest run", &config()), None);
    }

    #[test]
    fn narrows_no_check_holding_a_shell_operator() {
        for check in [
            "vitest run src/a | grep -q ok",
            "vitest run src/a && echo ok",
            "vitest run src/a > out.log",
            "bun test -t a; echo",
        ] {
            let gate = if check.starts_with("bun") {
                "bun test"
            } else {
                "vitest run"
            };
            assert_eq!(narrows(check, gate, &config()), None, "{check}");
        }
        assert!(narrows("vitest run src/a 2>&1", "vitest run", &config()).is_some());
    }
}
