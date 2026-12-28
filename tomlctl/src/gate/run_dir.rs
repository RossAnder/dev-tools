//! The files of a gate run directory and their one codec: `list.toml`, the
//! command list `plan` writes and `gate run-list` runs; `result.json`, the
//! runner's record of every command; and the `<id>.log.ids` and
//! `<id>.log.passed` files naming each command's failed and passed ids, with
//! `<id>.<runner>.log.ids` and `.log.passed` for each inner runner of a
//! wrapper command. The outcome vocabulary those files spell is defined
//! here. It reads no flow store.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use regex::{Regex, RegexBuilder};
use serde_json::{Map, Value, json};
use toml::{Table, Value as TomlValue};

use super::run::valid_id;
use super::runner::ReportFormat;
use crate::errors::refusal;
use crate::io::{parse_toml_reason, slashed_display};

pub(crate) const LIST: &str = "list.toml";
pub(crate) const RESULT: &str = "result.json";
pub(crate) const CLEANUP_TIER: &str = "cleanup";
/// The tier of an entry that names none.
pub(crate) const DEFAULT_TIER: &str = "suite";
pub(crate) const DEFAULT_TIMEOUT_S: u64 = 900;
/// The `rerun_max_s` of an entry that names none.
pub(crate) const DEFAULT_RERUN_MAX_S: u64 = 300;
/// How many failed ids the printed object lists per command.
const SHOWN_IDS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Pass,
    /// Failed, then passed once its fix form ran.
    Fixed,
    Flaky,
    Fail,
    Timeout,
    NotRun,
}

impl Outcome {
    pub(crate) const ALL: [Outcome; 6] = [
        Outcome::Pass,
        Outcome::Fixed,
        Outcome::Flaky,
        Outcome::Fail,
        Outcome::Timeout,
        Outcome::NotRun,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fixed => "fixed",
            Outcome::Flaky => "flaky",
            Outcome::Fail => "fail",
            Outcome::Timeout => "timeout",
            Outcome::NotRun => "not_run",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<Outcome> {
        Outcome::ALL.into_iter().find(|o| o.as_str() == text)
    }

    /// `fixed` and `flaky` count as passes.
    pub(crate) fn passed(self) -> bool {
        matches!(self, Outcome::Pass | Outcome::Fixed | Outcome::Flaky)
    }
}

/// Why a failing command was run a second time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Retry {
    /// A transient pattern matched a failure that named no failed test.
    Transient,
    /// The entry's `retry` key, whatever the log said.
    Key,
}

impl Retry {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Retry::Transient => "transient",
            Retry::Key => "retry",
        }
    }

    fn parse(text: &str) -> Option<Retry> {
        [Retry::Transient, Retry::Key]
            .into_iter()
            .find(|retry| retry.as_str() == text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotRunReason {
    /// An earlier tier ended with a failure.
    Tier,
    Lock,
    Budget,
    /// A base list's placeholder.
    Skip,
    /// The runner was asked to stop.
    Stopped,
}

impl NotRunReason {
    const ALL: [NotRunReason; 5] = [
        NotRunReason::Tier,
        NotRunReason::Lock,
        NotRunReason::Budget,
        NotRunReason::Skip,
        NotRunReason::Stopped,
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            NotRunReason::Tier => "tier",
            NotRunReason::Lock => "lock",
            NotRunReason::Budget => "budget",
            NotRunReason::Skip => "skip",
            NotRunReason::Stopped => "stopped",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<NotRunReason> {
        NotRunReason::ALL.into_iter().find(|r| r.as_str() == text)
    }
}

/// Where a run stood when its `result.json` was last written. A runner that
/// was killed leaves `running`, its rows not yet ended `not_run` `stopped`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RunState {
    Running,
    Done,
    /// The runner was asked to stop and ended the run early.
    Stopped,
}

impl RunState {
    const ALL: [RunState; 3] = [RunState::Running, RunState::Done, RunState::Stopped];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            RunState::Running => "running",
            RunState::Done => "done",
            RunState::Stopped => "stopped",
        }
    }

    pub(crate) fn parse(text: &str) -> Option<RunState> {
        RunState::ALL.into_iter().find(|s| s.as_str() == text)
    }
}

/// The report an entry's script writes, at an absolute path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) path: PathBuf,
    pub(crate) format: ReportFormat,
}

/// One `[[command]]` of `list.toml`. An absent `tier` reads as
/// [`DEFAULT_TIER`] and is written absent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ListEntry {
    pub(crate) id: String,
    pub(crate) command: String,
    pub(crate) source: String,
    pub(crate) runner: Option<String>,
    pub(crate) tier: Option<String>,
    pub(crate) timeout_s: u64,
    pub(crate) rerun: Option<String>,
    pub(crate) locks: Vec<String>,
    pub(crate) build_lock: bool,
    pub(crate) fix: Option<String>,
    /// A base list's placeholder, which has no script.
    pub(crate) skip: bool,
    /// A failure of this entry, still recorded `fail`, does not stop the
    /// later tiers; a `setup` entry ignores it.
    pub(crate) continue_on_fail: bool,
    pub(crate) report: Option<Report>,
    /// Seconds the command is expected to take, when a run of it is known.
    pub(crate) expected_s: Option<u64>,
    /// Transient patterns for this command alone, beside the list's own.
    pub(crate) transient: Vec<String>,
    /// How many times a failing run is retried whatever its log says: 0 or 1.
    pub(crate) retry: u32,
    /// The longest a narrow rerun may be expected to take, and the cap on
    /// its timeout; none reads as [`DEFAULT_RERUN_MAX_S`] and is written
    /// absent.
    pub(crate) rerun_max_s: Option<u64>,
    /// The test runners a wrapper command runs, each read from its own
    /// report or, with no report format, from the log; empty for any other
    /// command.
    pub(crate) runners: Vec<InnerReport>,
}

/// One test runner of a wrapper command and the report it leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct InnerReport {
    /// A runner id, which also names the runner's id files.
    pub(crate) runner: String,
    /// A path or glob, relative to the directory the list runs in.
    pub(crate) report: String,
    /// None for a runner whose ids are read from the wrapper's log.
    pub(crate) format: Option<ReportFormat>,
}

impl ListEntry {
    pub(crate) fn tier(&self) -> &str {
        self.tier.as_deref().unwrap_or(DEFAULT_TIER)
    }

    pub(crate) fn rerun_max_s(&self) -> u64 {
        self.rerun_max_s.unwrap_or(DEFAULT_RERUN_MAX_S)
    }

    /// The entry's own transient patterns, compiled as [`read_list`] checked
    /// them.
    pub(crate) fn transient_regexes(&self) -> Result<Vec<Regex>> {
        self.transient
            .iter()
            .map(|pattern| transient_regex(pattern))
            .collect()
    }
}

/// The network failures every list treats as transient unless its
/// `transient_defaults` is `false`.
pub(crate) const NETWORK_TRANSIENT: [&str; 4] = [
    r"(?i)could not resolve host|temporary failure in name resolution|name or service not known|no such host is known|EAI_AGAIN|getaddrinfo ENOTFOUND",
    r"(?i)ETIMEDOUT|ECONNRESET|ESOCKETTIMEDOUT|connection (timed out|reset by peer)",
    r"(?i)502 Bad Gateway|503 Service Unavailable|504 Gateway Time-?out",
    r"NU1301",
];

/// `list.toml`. Its `keep_going` key is always written `true` and never read.
/// `transient_defaults` is written only when `false`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct List {
    pub(crate) transient: Vec<String>,
    /// Whether [`NETWORK_TRANSIENT`] is prepended to `transient`.
    pub(crate) transient_defaults: bool,
    pub(crate) entries: Vec<ListEntry>,
    /// Written at the top by `plan emit gate-list --run-dir`; absent on any
    /// other list.
    pub(crate) header: Option<ListHeader>,
}

/// The milestone gate run a list belongs to: its milestone, its round and
/// whether it runs the `full` or the `narrow` list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct ListHeader {
    pub(crate) milestone: String,
    pub(crate) round: u32,
    pub(crate) scope: String,
}

impl Default for List {
    fn default() -> Self {
        List {
            transient: Vec::new(),
            transient_defaults: true,
            entries: Vec::new(),
            header: None,
        }
    }
}

impl List {
    /// The transient patterns, the network defaults first when they apply,
    /// compiled as [`read_list`] checked them.
    pub(crate) fn transient_regexes(&self) -> Result<Vec<Regex>> {
        let defaults: &[&str] = if self.transient_defaults {
            &NETWORK_TRANSIENT
        } else {
            &[]
        };
        defaults
            .iter()
            .copied()
            .chain(self.transient.iter().map(String::as_str))
            .map(transient_regex)
            .collect()
    }
}

fn transient_regex(pattern: &str) -> Result<Regex> {
    RegexBuilder::new(pattern)
        .multi_line(true)
        .build()
        .map_err(|e| refusal(format!("{LIST}: transient pattern `{pattern}`: {e}")))
}

/// The document of `<dir>/list.toml`, its keys unchecked.
fn list_table(dir: &Path) -> Result<Table> {
    let path = dir.join(LIST);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse_toml_reason(&text).map_err(|reason| refusal(format!("{}: {reason}", path.display())))
}

/// Reads `<dir>/list.toml`, refusing a key of the wrong type, an id that is
/// not valid or named twice, a transient pattern that does not compile and
/// an unknown report format. A relative report path is taken from `dir`.
/// Keys it does not use are left unread.
pub(crate) fn read_list(dir: &Path) -> Result<List> {
    let table = list_table(dir)?;
    let header = list_header(&table)?;
    let transient = strings(&table, "transient", LIST)?;
    for pattern in &transient {
        transient_regex(pattern)?;
    }
    let transient_defaults = match table.get("transient_defaults") {
        None => true,
        Some(TomlValue::Boolean(b)) => *b,
        Some(_) => {
            return Err(refusal(format!(
                "{LIST}: `transient_defaults` must be a boolean"
            )));
        }
    };
    let rows = match table.get("command") {
        None => Vec::new(),
        Some(TomlValue::Array(rows)) => rows.clone(),
        Some(_) => {
            return Err(refusal(format!(
                "{LIST}: `command` must be an array of tables"
            )));
        }
    };
    let mut entries: Vec<ListEntry> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let TomlValue::Table(row) = row else {
            return Err(refusal(format!(
                "{LIST}: command {} is not a table",
                index + 1
            )));
        };
        let at = format!("{LIST}: command {}", index + 1);
        let id = string(row, "id", &at)?.ok_or_else(|| refusal(format!("{at} has no `id`")))?;
        if !valid_id(&id) {
            return Err(refusal(format!(
                "{at}: id `{id}` must be 1 to 64 letters, digits, `-` or `_`"
            )));
        }
        if entries.iter().any(|e| e.id == id) {
            return Err(refusal(format!("{at}: id `{id}` is named twice")));
        }
        let at = format!("{LIST}: command `{id}`");
        let command = string(row, "command", &at)?
            .ok_or_else(|| refusal(format!("{at} has no `command`")))?;
        let timeout_s = match row.get("timeout_s") {
            None => DEFAULT_TIMEOUT_S,
            Some(value) => value
                .as_integer()
                .and_then(|n| u64::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| refusal(format!("{at}: `timeout_s` must be a positive integer")))?,
        };
        let report = match row.get("report") {
            None => None,
            Some(TomlValue::Table(report)) => {
                let report_path = string(report, "path", &at)?
                    .ok_or_else(|| refusal(format!("{at}: `report` has no `path`")))?;
                let format_text = string(report, "format", &at)?
                    .ok_or_else(|| refusal(format!("{at}: `report` has no `format`")))?;
                let format = ReportFormat::parse(&format_text).ok_or_else(|| {
                    refusal(format!("{at}: unknown report format `{format_text}`"))
                })?;
                let report_path = PathBuf::from(report_path);
                let path = if report_path.is_absolute() {
                    report_path
                } else {
                    dir.join(report_path)
                };
                Some(Report { path, format })
            }
            Some(_) => return Err(refusal(format!("{at}: `report` must be a table"))),
        };
        let expected_s = match row.get("expected_s") {
            None => None,
            Some(value) => Some(
                value
                    .as_integer()
                    .and_then(|n| u64::try_from(n).ok())
                    .ok_or_else(|| refusal(format!("{at}: `expected_s` must be a whole number")))?,
            ),
        };
        let entry_transient = strings(row, "transient", &at)?;
        for pattern in &entry_transient {
            transient_regex(pattern)?;
        }
        let retry = match row.get("retry") {
            None => 0,
            Some(value) => value
                .as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .filter(|n| *n <= 1)
                .ok_or_else(|| refusal(format!("{at}: `retry` must be 0 or 1")))?,
        };
        let rerun_max_s = match row.get("rerun_max_s") {
            None => None,
            Some(value) => Some(
                value
                    .as_integer()
                    .and_then(|n| u64::try_from(n).ok())
                    .filter(|n| *n > 0)
                    .ok_or_else(|| {
                        refusal(format!("{at}: `rerun_max_s` must be a positive integer"))
                    })?,
            ),
        };
        let runners = inner_reports(row, &at)?;
        entries.push(ListEntry {
            runners,
            command,
            source: string(row, "source", &at)?.unwrap_or_default(),
            runner: string(row, "runner", &at)?,
            tier: string(row, "tier", &at)?,
            timeout_s,
            rerun: string(row, "rerun", &at)?,
            locks: strings(row, "locks", &at)?,
            build_lock: flag(row, "build_lock", &at)?,
            fix: string(row, "fix", &at)?,
            skip: flag(row, "skip", &at)?,
            continue_on_fail: flag(row, "continue_on_fail", &at)?,
            report,
            expected_s,
            transient: entry_transient,
            retry,
            rerun_max_s,
            id,
        });
    }
    Ok(List {
        transient,
        transient_defaults,
        entries,
        header,
    })
}

/// The header of `<dir>/list.toml` alone, `None` when it has none.
pub(crate) fn read_header(dir: &Path) -> Result<Option<ListHeader>> {
    list_header(&list_table(dir)?)
}

/// `milestone`, `round` and `scope`, all three or none.
fn list_header(table: &Table) -> Result<Option<ListHeader>> {
    let wrong = |key: &str, kind: &str| refusal(format!("{LIST}: `{key}` must be {kind}"));
    let text = |key: &str| match table.get(key) {
        None => Ok(None),
        Some(TomlValue::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(wrong(key, "a string")),
    };
    let milestone = text("milestone")?;
    let scope = text("scope")?;
    let round = match table.get("round") {
        None => None,
        Some(TomlValue::Integer(n)) => {
            Some(u32::try_from(*n).map_err(|_| wrong("round", "a round number"))?)
        }
        Some(_) => return Err(wrong("round", "an integer")),
    };
    match (milestone, round, scope) {
        (None, None, None) => Ok(None),
        (Some(milestone), Some(round), Some(scope)) => Ok(Some(ListHeader {
            milestone,
            round,
            scope,
        })),
        _ => Err(refusal(format!(
            "{LIST}: `milestone`, `round` and `scope` are written together"
        ))),
    }
}

/// A row's `runners`, each a table of a valid `runner` id named once, a
/// `report` and, unless its ids are read from the log, a `format` other than
/// `console`.
fn inner_reports(row: &Table, at: &str) -> Result<Vec<InnerReport>> {
    let items = match row.get("runners") {
        None => return Ok(Vec::new()),
        Some(TomlValue::Array(items)) => items,
        Some(_) => {
            return Err(refusal(format!(
                "{at}: `runners` must be an array of tables"
            )));
        }
    };
    let mut runners: Vec<InnerReport> = Vec::new();
    for item in items {
        let TomlValue::Table(table) = item else {
            return Err(refusal(format!(
                "{at}: `runners` must be an array of tables"
            )));
        };
        let field = |key: &str| -> Result<String> {
            string(table, key, at)?.ok_or_else(|| refusal(format!("{at}: a runner has no `{key}`")))
        };
        let runner = field("runner")?;
        if !valid_id(&runner) || runners.iter().any(|known| known.runner == runner) {
            return Err(refusal(format!(
                "{at}: runner `{runner}` must be a valid id named once"
            )));
        }
        let format = match string(table, "format", at)? {
            None => None,
            Some(format_text) => Some(
                ReportFormat::parse(&format_text)
                    .filter(|format| *format != ReportFormat::Console)
                    .ok_or_else(|| {
                        refusal(format!("{at}: unknown report format `{format_text}`"))
                    })?,
            ),
        };
        runners.push(InnerReport {
            runner,
            report: field("report")?,
            format,
        });
    }
    Ok(runners)
}

/// Writes `list` to `<dir>/list.toml`. A `skip` entry is written with no
/// `report`, no `runners` and no `fix`.
pub(crate) fn write_list(dir: &Path, list: &List) -> Result<()> {
    let mut table = Table::new();
    if let Some(header) = &list.header {
        table.insert(
            "milestone".into(),
            TomlValue::String(header.milestone.clone()),
        );
        table.insert("round".into(), TomlValue::Integer(i64::from(header.round)));
        table.insert("scope".into(), TomlValue::String(header.scope.clone()));
    }
    table.insert("keep_going".into(), TomlValue::Boolean(true));
    table.insert("transient".into(), toml_strings(&list.transient));
    if !list.transient_defaults {
        table.insert("transient_defaults".into(), TomlValue::Boolean(false));
    }
    let rows: Vec<TomlValue> = list
        .entries
        .iter()
        .map(|entry| TomlValue::Table(entry_table(entry)))
        .collect();
    table.insert("command".into(), TomlValue::Array(rows));
    let text = toml::to_string(&table).context("serialising list.toml")?;
    let path = dir.join(LIST);
    fs::write(&path, text).with_context(|| format!("writing {}", path.display()))
}

fn entry_table(entry: &ListEntry) -> Table {
    let mut row = Table::new();
    row.insert("id".into(), TomlValue::String(entry.id.clone()));
    row.insert("command".into(), TomlValue::String(entry.command.clone()));
    row.insert("source".into(), TomlValue::String(entry.source.clone()));
    if let Some(runner) = &entry.runner {
        row.insert("runner".into(), TomlValue::String(runner.clone()));
    }
    if let Some(tier) = &entry.tier {
        row.insert("tier".into(), TomlValue::String(tier.clone()));
    }
    let timeout_s = i64::try_from(entry.timeout_s).unwrap_or(i64::MAX);
    row.insert("timeout_s".into(), TomlValue::Integer(timeout_s));
    if let Some(rerun) = &entry.rerun {
        row.insert("rerun".into(), TomlValue::String(rerun.clone()));
    }
    row.insert("locks".into(), toml_strings(&entry.locks));
    row.insert("build_lock".into(), TomlValue::Boolean(entry.build_lock));
    if let Some(expected_s) = entry.expected_s {
        let expected_s = i64::try_from(expected_s).unwrap_or(i64::MAX);
        row.insert("expected_s".into(), TomlValue::Integer(expected_s));
    }
    if !entry.transient.is_empty() {
        row.insert("transient".into(), toml_strings(&entry.transient));
    }
    if entry.retry > 0 {
        row.insert("retry".into(), TomlValue::Integer(i64::from(entry.retry)));
    }
    if let Some(rerun_max_s) = entry.rerun_max_s {
        let rerun_max_s = i64::try_from(rerun_max_s).unwrap_or(i64::MAX);
        row.insert("rerun_max_s".into(), TomlValue::Integer(rerun_max_s));
    }
    if entry.continue_on_fail {
        row.insert("continue_on_fail".into(), TomlValue::Boolean(true));
    }
    if entry.skip {
        row.insert("skip".into(), TomlValue::Boolean(true));
        return row;
    }
    if let Some(report) = &entry.report {
        let mut written = Table::new();
        written.insert(
            "path".into(),
            TomlValue::String(slashed_display(&report.path)),
        );
        written.insert(
            "format".into(),
            TomlValue::String(report.format.as_str().into()),
        );
        row.insert("report".into(), TomlValue::Table(written));
    }
    if !entry.runners.is_empty() {
        let runners = entry
            .runners
            .iter()
            .map(|inner| {
                let mut written = Table::new();
                written.insert("runner".into(), TomlValue::String(inner.runner.clone()));
                written.insert("report".into(), TomlValue::String(inner.report.clone()));
                if let Some(format) = inner.format {
                    written.insert("format".into(), TomlValue::String(format.as_str().into()));
                }
                TomlValue::Table(written)
            })
            .collect();
        row.insert("runners".into(), TomlValue::Array(runners));
    }
    if let Some(fix) = &entry.fix {
        row.insert("fix".into(), TomlValue::String(fix.clone()));
    }
    row
}

fn toml_strings(items: &[String]) -> TomlValue {
    TomlValue::Array(items.iter().cloned().map(TomlValue::String).collect())
}

fn string(table: &Table, key: &str, at: &str) -> Result<Option<String>> {
    match table.get(key) {
        None => Ok(None),
        Some(TomlValue::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(refusal(format!("{at}: `{key}` must be a string"))),
    }
}

fn strings(table: &Table, key: &str, at: &str) -> Result<Vec<String>> {
    match table.get(key) {
        None => Ok(Vec::new()),
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|item| {
                item.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| refusal(format!("{at}: `{key}` must hold strings")))
            })
            .collect(),
        Some(_) => Err(refusal(format!(
            "{at}: `{key}` must be an array of strings"
        ))),
    }
}

fn flag(table: &Table, key: &str, at: &str) -> Result<bool> {
    match table.get(key) {
        None => Ok(false),
        Some(TomlValue::Boolean(b)) => Ok(*b),
        Some(_) => Err(refusal(format!("{at}: `{key}` must be a boolean"))),
    }
}

/// `<dir>/<id>.log`, the log of a command's last full run.
pub(crate) fn log_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.log"))
}

/// `<dir>/<id>.<runner>.log`, which no run writes: its id files hold the ids
/// of one inner runner of a wrapper command.
pub(crate) fn runner_log_path(dir: &Path, id: &str, runner: &str) -> PathBuf {
    dir.join(format!("{id}.{runner}.log"))
}

/// The two id files the runner writes beside a command's log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IdFile {
    /// `<log>.ids`: the ids failed after the last attempt.
    Failed,
    /// `<log>.passed`.
    Passed,
}

/// `<log>.ids` or `<log>.passed`.
pub(crate) fn id_path(log: &Path, kind: IdFile) -> PathBuf {
    let mut name = log.as_os_str().to_owned();
    name.push(match kind {
        IdFile::Failed => ".ids",
        IdFile::Passed => ".passed",
    });
    PathBuf::from(name)
}

/// Writes `ids` one per line to the `kind` id file of `log`.
pub(crate) fn write_ids(log: &Path, kind: IdFile, ids: &[String]) -> Result<()> {
    let path = id_path(log, kind);
    let body: String = ids.iter().map(|id| format!("{id}\n")).collect();
    fs::write(&path, body.as_bytes()).with_context(|| format!("writing {}", path.display()))
}

/// How many of a log's last lines a run's result and `gate extract` keep.
pub(crate) const TAIL_LINES: usize = 20;

/// The last `count` lines of `bytes`, as `tail -n` gives them: a last line
/// with no newline counts as a line.
pub(crate) fn tail(bytes: &[u8], count: usize) -> &[u8] {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut seen = 0;
    for (at, byte) in body.iter().enumerate().rev() {
        if *byte == b'\n' {
            seen += 1;
            if seen == count {
                return &bytes[at + 1..];
            }
        }
    }
    bytes
}

/// The ids of an id file's bytes, one per non-blank line, a CR ending
/// dropped.
pub(crate) fn parse_ids(bytes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(|id| id.trim_end_matches('\r'))
        .filter(|id| !id.trim().is_empty())
        .map(str::to_string)
        .collect()
}

/// A narrow rerun's filled command and how it ended, or why it was not run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RerunResult {
    pub(crate) command: String,
    /// None for a rerun that was skipped.
    pub(crate) exit: Option<i64>,
    pub(crate) summary: String,
    pub(crate) duration_s: u64,
    /// `long` when the failed cases' report time exceeded `rerun_max_s`.
    pub(crate) skipped: Option<String>,
    /// The failed cases' summed report time, rounded up, when the report
    /// gave one.
    pub(crate) estimate_s: Option<u64>,
}

impl RerunResult {
    fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("command".into(), json!(self.command));
        row.insert("exit".into(), json!(self.exit));
        row.insert("summary".into(), json!(self.summary));
        row.insert("duration_s".into(), json!(self.duration_s));
        if let Some(skipped) = &self.skipped {
            row.insert("skipped".into(), json!(skipped));
        }
        if let Some(estimate_s) = self.estimate_s {
            row.insert("estimate_s".into(), json!(estimate_s));
        }
        Value::Object(row)
    }

    fn from_json(rerun: &Map<String, Value>) -> Self {
        let text = |key: &str| rerun.get(key).and_then(Value::as_str).map(str::to_string);
        RerunResult {
            command: text("command").unwrap_or_default(),
            exit: rerun.get("exit").and_then(Value::as_i64),
            summary: text("summary").unwrap_or_default(),
            duration_s: rerun
                .get("duration_s")
                .and_then(Value::as_u64)
                .unwrap_or_default(),
            skipped: text("skipped"),
            estimate_s: rerun.get("estimate_s").and_then(Value::as_u64),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CommandResult {
    pub(crate) id: String,
    pub(crate) source: String,
    /// The command as `list.toml` stores it, which is what a block names.
    pub(crate) command: String,
    pub(crate) tier: String,
    pub(crate) outcome: Outcome,
    pub(crate) reason: Option<NotRunReason>,
    pub(crate) exit: Option<i64>,
    pub(crate) duration_s: u64,
    /// Seconds over every launch of the command: retries, its rerun, its
    /// fix and the run after the fix included.
    pub(crate) total_s: u64,
    pub(crate) summary: String,
    /// Every failed id after the last attempt, sorted.
    pub(crate) failed_ids: Vec<String>,
    /// The repo paths a failing log names, or for `fixed` the files the fix
    /// changed.
    pub(crate) paths: Vec<String>,
    /// The last lines of the log, for a `fail` or a `timeout` only.
    pub(crate) tail: String,
    /// Why the command was retried, when it was.
    pub(crate) retried: Option<Retry>,
    pub(crate) rerun: Option<RerunResult>,
    /// The log of the command's last full run, absolute, with `/`.
    pub(crate) log: Option<String>,
    /// The tree the outcome was reached on, as `gate::run_list::tree_digest`
    /// computes it; none for a command not run or where git cannot say.
    pub(crate) tree: Option<String>,
    /// The run directory, with `/`, whose pass on the same tree this row
    /// was credited from rather than run.
    pub(crate) credited_from: Option<String>,
}

impl CommandResult {
    pub(crate) fn not_run(entry: &ListEntry, reason: NotRunReason) -> Self {
        CommandResult {
            id: entry.id.clone(),
            source: entry.source.clone(),
            command: entry.command.clone(),
            tier: entry.tier().to_string(),
            outcome: Outcome::NotRun,
            reason: Some(reason),
            exit: None,
            duration_s: 0,
            total_s: 0,
            summary: String::new(),
            failed_ids: Vec::new(),
            paths: Vec::new(),
            tail: String::new(),
            retried: None,
            rerun: None,
            log: None,
            tree: None,
            credited_from: None,
        }
    }

    fn to_json(&self) -> Value {
        let rerun = self.rerun.as_ref().map(RerunResult::to_json);
        json!({
            "id": self.id,
            "source": self.source,
            "command": self.command,
            "tier": self.tier,
            "outcome": self.outcome.as_str(),
            "reason": self.reason.map(NotRunReason::as_str),
            "exit": self.exit,
            "duration_s": self.duration_s,
            "total_s": self.total_s,
            "summary": self.summary,
            "failed_ids": self.failed_ids,
            "paths": self.paths,
            "tail": self.tail,
            "retried": self.retried.is_some(),
            "retried_by": self.retried.map(Retry::as_str),
            "rerun": rerun,
            "log": self.log,
            "tree": self.tree,
            "credited_from": self.credited_from,
        })
    }

    /// A row of `result.json`; none without an `id` or a known `outcome`.
    /// Any other field that is absent or of the wrong type reads as empty.
    fn from_json(row: &Value) -> Option<CommandResult> {
        let text = |key: &str| row[key].as_str().unwrap_or_default().to_string();
        let texts = |key: &str| -> Vec<String> {
            row[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        };
        let rerun = row["rerun"].as_object().map(RerunResult::from_json);
        Some(CommandResult {
            id: row["id"].as_str()?.to_string(),
            source: text("source"),
            command: text("command"),
            tier: text("tier"),
            outcome: Outcome::parse(row["outcome"].as_str()?)?,
            reason: row["reason"].as_str().and_then(NotRunReason::parse),
            exit: row["exit"].as_i64(),
            duration_s: row["duration_s"].as_u64().unwrap_or_default(),
            total_s: row["total_s"].as_u64().unwrap_or_default(),
            summary: text("summary"),
            failed_ids: texts("failed_ids"),
            paths: texts("paths"),
            tail: text("tail"),
            // A `result.json` written before `retried_by` was kept reads
            // its retry as transient, the only kind it then printed.
            retried: row["retried_by"]
                .as_str()
                .and_then(Retry::parse)
                .or_else(|| {
                    row["retried"]
                        .as_bool()
                        .unwrap_or_default()
                        .then_some(Retry::Transient)
                }),
            rerun,
            log: row["log"].as_str().map(str::to_string),
            tree: row["tree"].as_str().map(str::to_string),
            credited_from: row["credited_from"].as_str().map(str::to_string),
        })
    }

    fn to_compact(&self) -> Value {
        let mut row = Map::new();
        row.insert("id".into(), json!(self.id));
        row.insert("source".into(), json!(self.source));
        row.insert("outcome".into(), json!(self.outcome.as_str()));
        if let Some(reason) = self.reason {
            row.insert("reason".into(), json!(reason.as_str()));
        }
        row.insert("summary".into(), json!(self.summary));
        let shown: Vec<&String> = self.failed_ids.iter().take(SHOWN_IDS).collect();
        row.insert("failed_ids".into(), json!(shown));
        row.insert("paths".into(), json!(self.paths));
        row.insert("tail".into(), json!(self.tail));
        if let Some(from) = &self.credited_from {
            row.insert("credited_from".into(), json!(from));
        }
        Value::Object(row)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunListResult {
    /// One per `[[command]]`, in list order.
    pub(crate) commands: Vec<CommandResult>,
    /// The tier whose failure left a later tier not run.
    pub(crate) stopped_after_tier: Option<String>,
    /// A file written before this key existed reads as `done`.
    pub(crate) state: RunState,
}

impl RunListResult {
    /// Every command passed, counting `fixed` and `flaky`, or is a `skip`
    /// placeholder; a cleanup entry's outcome is not counted.
    pub(crate) fn passed(&self) -> bool {
        self.commands.iter().all(|c| {
            c.tier == CLEANUP_TIER || c.outcome.passed() || c.reason == Some(NotRunReason::Skip)
        })
    }

    pub(crate) fn counts(&self) -> Value {
        let mut counts = Map::new();
        for outcome in Outcome::ALL {
            let n = self
                .commands
                .iter()
                .filter(|c| c.outcome == outcome)
                .count();
            counts.insert(outcome.as_str().into(), json!(n));
        }
        Value::Object(counts)
    }

    /// The printed object: counts, the tier a stop followed, and each
    /// command that did not pass outright. No passing command's log is in it.
    pub(crate) fn compact(&self) -> Value {
        let commands: Vec<Value> = self
            .commands
            .iter()
            .filter(|c| c.outcome != Outcome::Pass)
            .map(CommandResult::to_compact)
            .collect();
        json!({
            "counts": self.counts(),
            "stopped_after_tier": self.stopped_after_tier,
            "commands": commands,
        })
    }

    /// `result.json`: every command with every field.
    fn full(&self) -> Value {
        let commands: Vec<Value> = self.commands.iter().map(CommandResult::to_json).collect();
        json!({
            "state": self.state.as_str(),
            "counts": self.counts(),
            "stopped_after_tier": self.stopped_after_tier,
            "commands": commands,
        })
    }

    /// Replaces `<dir>/result.json` whole, so a reader never sees half of it.
    pub(crate) fn write(&self, dir: &Path) -> Result<()> {
        let full = serde_json::to_string_pretty(&self.full()).context("serialising the result")?;
        let path = dir.join(RESULT);
        crate::io::atomic_write(&path, format!("{full}\n").as_bytes())
            .with_context(|| format!("writing {}", path.display()))
    }

    /// The bytes of a `result.json`; none when they are not a JSON object
    /// with a `commands` array. A row [`CommandResult::from_json`] cannot
    /// read is left out.
    pub(crate) fn parse(bytes: &[u8]) -> Option<RunListResult> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        let commands = value["commands"]
            .as_array()?
            .iter()
            .filter_map(CommandResult::from_json)
            .collect();
        Some(RunListResult {
            commands,
            stopped_after_tier: value["stopped_after_tier"].as_str().map(str::to_string),
            state: value["state"]
                .as_str()
                .and_then(RunState::parse)
                .unwrap_or(RunState::Done),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str) -> ListEntry {
        ListEntry {
            id: id.into(),
            command: format!("echo {id}"),
            source: "gate".into(),
            runner: None,
            tier: None,
            timeout_s: DEFAULT_TIMEOUT_S,
            rerun: None,
            locks: Vec::new(),
            build_lock: false,
            fix: None,
            skip: false,
            continue_on_fail: false,
            report: None,
            expected_s: None,
            transient: Vec::new(),
            retry: 0,
            rerun_max_s: None,
            runners: Vec::new(),
        }
    }

    #[test]
    fn a_list_round_trips_through_its_writer_and_reader() {
        let dir = tempfile::tempdir().unwrap();
        let report = dir.path().join("c1.report");
        let list = List {
            transient: vec!["os error 5".into()],
            transient_defaults: false,
            entries: vec![
                ListEntry {
                    runner: Some("cargo-test".into()),
                    tier: Some("cheap".into()),
                    timeout_s: 30,
                    rerun: Some("cargo test {ids}".into()),
                    locks: vec!["target/.lock".into()],
                    build_lock: true,
                    fix: Some("cargo fmt".into()),
                    report: Some(Report {
                        path: PathBuf::from(report.to_string_lossy().replace('\\', "/")),
                        format: ReportFormat::Junit,
                    }),
                    expected_s: Some(42),
                    transient: vec!["flaky socket".into()],
                    retry: 1,
                    rerun_max_s: Some(60),
                    continue_on_fail: true,
                    ..entry("c1")
                },
                ListEntry {
                    skip: true,
                    ..entry("c2")
                },
                ListEntry {
                    runners: vec![
                        InnerReport {
                            runner: "vitest".into(),
                            report: "web/reports/vitest.json".into(),
                            format: Some(ReportFormat::VitestJson),
                        },
                        InnerReport {
                            runner: "bun".into(),
                            report: "reports/bun-*.xml".into(),
                            format: Some(ReportFormat::Junit),
                        },
                        InnerReport {
                            runner: "pytest".into(),
                            report: "reports/py.xml".into(),
                            format: None,
                        },
                    ],
                    ..entry("c3")
                },
            ],
            header: Some(ListHeader {
                milestone: "B".into(),
                round: 2,
                scope: "narrow".into(),
            }),
        };

        write_list(dir.path(), &list).unwrap();
        let read = read_list(dir.path()).unwrap();

        assert_eq!(read, list);
        assert_eq!(read_header(dir.path()).unwrap(), list.header);
        assert_eq!(read.entries[1].tier(), DEFAULT_TIER);
        assert_eq!(read.entries[0].rerun_max_s(), 60);
        assert_eq!(read.entries[1].rerun_max_s(), DEFAULT_RERUN_MAX_S);
        let first = fs::read_to_string(dir.path().join(LIST)).unwrap();
        write_list(dir.path(), &read).unwrap();
        assert_eq!(fs::read_to_string(dir.path().join(LIST)).unwrap(), first);
    }

    #[test]
    fn reading_a_list_refuses_a_bad_id_and_a_bad_pattern() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(LIST),
            "[[command]]\nid = \"a b\"\ncommand = \"x\"\n",
        )
        .unwrap();
        assert!(read_list(dir.path()).is_err());
        fs::write(dir.path().join(LIST), "transient = [\"(\"]\n").unwrap();
        assert!(read_list(dir.path()).is_err());
        fs::write(
            dir.path().join(LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"x\"\nretry = 2\n",
        )
        .unwrap();
        assert!(read_list(dir.path()).is_err());
        fs::write(
            dir.path().join(LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"x\"\nrerun_max_s = 0\n",
        )
        .unwrap();
        assert!(read_list(dir.path()).is_err());
        fs::write(
            dir.path().join(LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"x\"\ntransient = [\"(\"]\n",
        )
        .unwrap();
        assert!(read_list(dir.path()).is_err());
    }

    #[test]
    fn a_list_file_that_is_no_toml_is_refused_in_one_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(LIST);
        fs::write(&path, "transient = [\n").unwrap();
        for error in [
            read_list(dir.path()).unwrap_err(),
            read_header(dir.path()).unwrap_err(),
        ] {
            let message = error.to_string();
            let prefix = format!("{}: TOML parse error at line ", path.display());
            assert!(message.starts_with(&prefix), "{message}");
            assert!(!message.contains('\n'), "{message}");
        }
    }

    #[test]
    fn the_network_defaults_lead_the_transients_unless_turned_off() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(LIST), "transient = [\"os error 5\"]\n").unwrap();
        let list = read_list(dir.path()).unwrap();
        assert!(list.transient_defaults);
        let regexes = list.transient_regexes().unwrap();
        assert_eq!(regexes.len(), NETWORK_TRANSIENT.len() + 1);
        for line in [
            "curl: (6) Could not resolve host: example.com",
            "getaddrinfo ENOTFOUND registry.npmjs.org",
            "read ECONNRESET",
            "HTTP 503 Service Unavailable",
            "error NU1301: Unable to load the service index",
        ] {
            assert!(regexes.iter().any(|re| re.is_match(line)), "{line}");
        }
        assert!(!regexes.iter().any(|re| re.is_match("assertion failed")));
        fs::write(
            dir.path().join(LIST),
            "transient_defaults = false\ntransient = [\"os error 5\"]\n",
        )
        .unwrap();
        let list = read_list(dir.path()).unwrap();
        assert!(!list.transient_defaults);
        assert_eq!(list.transient_regexes().unwrap().len(), 1);
    }

    #[test]
    fn a_result_round_trips_through_its_writer_and_reader() {
        let dir = tempfile::tempdir().unwrap();
        let result = RunListResult {
            commands: vec![
                CommandResult {
                    outcome: Outcome::Flaky,
                    reason: None,
                    exit: Some(0),
                    duration_s: 12,
                    total_s: 31,
                    summary: "3 passed".into(),
                    failed_ids: vec!["a::b".into()],
                    paths: vec!["src/a.rs".into()],
                    tail: "last\n".into(),
                    retried: Some(Retry::Key),
                    rerun: Some(RerunResult {
                        command: "cargo test a::b".into(),
                        exit: Some(0),
                        summary: "1 passed".into(),
                        duration_s: 7,
                        skipped: None,
                        estimate_s: Some(5),
                    }),
                    log: Some("C:/runs/c1.log".into()),
                    tree: Some("ab12".into()),
                    credited_from: Some("C:/runs/r0".into()),
                    ..CommandResult::not_run(&entry("c1"), NotRunReason::Tier)
                },
                CommandResult {
                    outcome: Outcome::Fail,
                    reason: None,
                    exit: Some(1),
                    duration_s: 400,
                    total_s: 400,
                    rerun: Some(RerunResult {
                        command: "cargo test slow".into(),
                        skipped: Some("long".into()),
                        estimate_s: Some(390),
                        ..RerunResult::default()
                    }),
                    ..CommandResult::not_run(&entry("c3"), NotRunReason::Tier)
                },
                CommandResult::not_run(&entry("c2"), NotRunReason::Tier),
            ],
            stopped_after_tier: Some("cheap".into()),
            state: RunState::Running,
        };

        result.write(dir.path()).unwrap();
        let read = RunListResult::parse(&fs::read(dir.path().join(RESULT)).unwrap()).unwrap();

        assert_eq!(read, result);
    }

    #[test]
    fn the_outcome_vocabulary_parses_what_it_spells() {
        for outcome in Outcome::ALL {
            assert_eq!(Outcome::parse(outcome.as_str()), Some(outcome));
        }
        for reason in NotRunReason::ALL {
            assert_eq!(NotRunReason::parse(reason.as_str()), Some(reason));
        }
        for state in RunState::ALL {
            assert_eq!(RunState::parse(state.as_str()), Some(state));
        }
        assert_eq!(Outcome::parse("passed"), None);
    }

    #[test]
    fn id_files_round_trip_beside_their_log() {
        let dir = tempfile::tempdir().unwrap();
        let log = log_path(dir.path(), "c1");
        let ids = vec!["a::one".to_string(), "b::two".to_string()];
        write_ids(&log, IdFile::Passed, &ids).unwrap();
        write_ids(&log, IdFile::Failed, &[]).unwrap();

        assert!(dir.path().join("c1.log.passed").is_file());
        let passed = fs::read(id_path(&log, IdFile::Passed)).unwrap();
        assert_eq!(parse_ids(&passed), ids);
        let failed = fs::read(dir.path().join("c1.log.ids")).unwrap();
        assert!(parse_ids(&failed).is_empty());
        assert_eq!(parse_ids(b"x\r\n\n  \ny\n"), ["x", "y"]);
    }

    #[test]
    fn tail_keeps_the_last_lines_as_tail_does() {
        assert_eq!(tail(b"a\nb\nc\n", 2), b"b\nc\n");
        assert_eq!(tail(b"a\nb\nc", 2), b"b\nc");
        assert_eq!(tail(b"a\nb\n", 5), b"a\nb\n");
        assert_eq!(tail(b"a", 2), b"a");
        assert_eq!(tail(b"", 2), b"");
        assert_eq!(tail(b"\n\n\n", 2), b"\n\n");
    }
}
