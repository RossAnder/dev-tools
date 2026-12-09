//! The files of a gate run directory and their one codec: `list.toml`, the
//! command list `plan` writes and `gate run-list` runs; `result.json`, the
//! runner's record of every command; and the `<id>.log.ids` and
//! `<id>.log.passed` files naming each command's failed and passed ids. The
//! outcome vocabulary those files spell is defined here. It reads no flow
//! store.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use regex::{Regex, RegexBuilder};
use serde_json::{Map, Value, json};
use toml::{Table, Value as TomlValue};

use super::run::valid_id;
use super::runner::ReportFormat;
use crate::errors::{ErrorKind, tagged_err};

pub(crate) const LIST: &str = "list.toml";
pub(crate) const RESULT: &str = "result.json";
pub(crate) const CLEANUP_TIER: &str = "cleanup";
/// The tier of an entry that names none.
pub(crate) const DEFAULT_TIER: &str = "suite";
pub(crate) const DEFAULT_TIMEOUT_S: u64 = 900;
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
    pub(crate) report: Option<Report>,
}

impl ListEntry {
    pub(crate) fn tier(&self) -> &str {
        self.tier.as_deref().unwrap_or(DEFAULT_TIER)
    }
}

/// `list.toml`. Its `keep_going` key is always written `true` and never read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct List {
    pub(crate) transient: Vec<String>,
    pub(crate) entries: Vec<ListEntry>,
}

impl List {
    /// The transient patterns, compiled as [`read_list`] checked them.
    pub(crate) fn transient_regexes(&self) -> Result<Vec<Regex>> {
        self.transient
            .iter()
            .map(|pattern| transient_regex(pattern))
            .collect()
    }
}

fn transient_regex(pattern: &str) -> Result<Regex> {
    RegexBuilder::new(pattern)
        .multi_line(true)
        .build()
        .map_err(|e| refusal(format!("{LIST}: transient pattern `{pattern}`: {e}")))
}

fn refusal(message: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

/// Reads `<dir>/list.toml`, refusing a key of the wrong type, an id that is
/// not valid or named twice, a transient pattern that does not compile and
/// an unknown report format. A relative report path is taken from `dir`.
/// Keys it does not use are left unread.
pub(crate) fn read_list(dir: &Path) -> Result<List> {
    let path = dir.join(LIST);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let table: Table = text
        .parse()
        .map_err(|e| refusal(format!("{} does not parse: {e}", path.display())))?;
    let transient = strings(&table, "transient", LIST)?;
    for pattern in &transient {
        transient_regex(pattern)?;
    }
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
        entries.push(ListEntry {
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
            report,
            id,
        });
    }
    Ok(List { transient, entries })
}

/// Writes `list` to `<dir>/list.toml`. A `skip` entry is written with no
/// `report` and no `fix`.
pub(crate) fn write_list(dir: &Path, list: &List) -> Result<()> {
    let mut table = Table::new();
    table.insert("keep_going".into(), TomlValue::Boolean(true));
    table.insert("transient".into(), toml_strings(&list.transient));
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
    if entry.skip {
        row.insert("skip".into(), TomlValue::Boolean(true));
        return row;
    }
    if let Some(report) = &entry.report {
        let mut written = Table::new();
        written.insert(
            "path".into(),
            TomlValue::String(report.path.to_string_lossy().replace('\\', "/")),
        );
        written.insert(
            "format".into(),
            TomlValue::String(report.format.as_str().into()),
        );
        row.insert("report".into(), TomlValue::Table(written));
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

/// A narrow rerun's filled command and how it ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RerunResult {
    pub(crate) command: String,
    pub(crate) exit: i64,
    pub(crate) summary: String,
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
    pub(crate) summary: String,
    /// Every failed id after the last attempt, sorted.
    pub(crate) failed_ids: Vec<String>,
    /// The repo paths a failing log names, or for `fixed` the files the fix
    /// changed.
    pub(crate) paths: Vec<String>,
    /// The last lines of the log, for a `fail` or a `timeout` only.
    pub(crate) tail: String,
    pub(crate) retried: bool,
    pub(crate) rerun: Option<RerunResult>,
    /// The log of the command's last full run, absolute, with `/`.
    pub(crate) log: Option<String>,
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
            summary: String::new(),
            failed_ids: Vec::new(),
            paths: Vec::new(),
            tail: String::new(),
            retried: false,
            rerun: None,
            log: None,
        }
    }

    fn to_json(&self) -> Value {
        let rerun = self
            .rerun
            .as_ref()
            .map(|r| json!({"command": r.command, "exit": r.exit, "summary": r.summary}));
        json!({
            "id": self.id,
            "source": self.source,
            "command": self.command,
            "tier": self.tier,
            "outcome": self.outcome.as_str(),
            "reason": self.reason.map(NotRunReason::as_str),
            "exit": self.exit,
            "duration_s": self.duration_s,
            "summary": self.summary,
            "failed_ids": self.failed_ids,
            "paths": self.paths,
            "tail": self.tail,
            "retried": self.retried,
            "rerun": rerun,
            "log": self.log,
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
        let rerun = row["rerun"].as_object().map(|rerun| RerunResult {
            command: rerun
                .get("command")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            exit: rerun
                .get("exit")
                .and_then(Value::as_i64)
                .unwrap_or_default(),
            summary: rerun
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
        });
        Some(CommandResult {
            id: row["id"].as_str()?.to_string(),
            source: text("source"),
            command: text("command"),
            tier: text("tier"),
            outcome: Outcome::parse(row["outcome"].as_str()?)?,
            reason: row["reason"].as_str().and_then(NotRunReason::parse),
            exit: row["exit"].as_i64(),
            duration_s: row["duration_s"].as_u64().unwrap_or_default(),
            summary: text("summary"),
            failed_ids: texts("failed_ids"),
            paths: texts("paths"),
            tail: text("tail"),
            retried: row["retried"].as_bool().unwrap_or_default(),
            rerun,
            log: row["log"].as_str().map(str::to_string),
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
        Value::Object(row)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunListResult {
    /// One per `[[command]]`, in list order.
    pub(crate) commands: Vec<CommandResult>,
    /// The tier whose failure left a later tier not run.
    pub(crate) stopped_after_tier: Option<String>,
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
            "counts": self.counts(),
            "stopped_after_tier": self.stopped_after_tier,
            "commands": commands,
        })
    }

    /// Writes `<dir>/result.json`.
    pub(crate) fn write(&self, dir: &Path) -> Result<()> {
        let full = serde_json::to_string_pretty(&self.full()).context("serialising the result")?;
        let path = dir.join(RESULT);
        fs::write(&path, format!("{full}\n").as_bytes())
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
            report: None,
        }
    }

    #[test]
    fn a_list_round_trips_through_its_writer_and_reader() {
        let dir = tempfile::tempdir().unwrap();
        let report = dir.path().join("c1.report");
        let list = List {
            transient: vec!["os error 5".into()],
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
                    ..entry("c1")
                },
                ListEntry {
                    skip: true,
                    ..entry("c2")
                },
            ],
        };

        write_list(dir.path(), &list).unwrap();
        let read = read_list(dir.path()).unwrap();

        assert_eq!(read, list);
        assert_eq!(read.entries[1].tier(), DEFAULT_TIER);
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
                    summary: "3 passed".into(),
                    failed_ids: vec!["a::b".into()],
                    paths: vec!["src/a.rs".into()],
                    tail: "last\n".into(),
                    retried: true,
                    rerun: Some(RerunResult {
                        command: "cargo test a::b".into(),
                        exit: 0,
                        summary: "1 passed".into(),
                    }),
                    log: Some("C:/runs/c1.log".into()),
                    ..CommandResult::not_run(&entry("c1"), NotRunReason::Tier)
                },
                CommandResult::not_run(&entry("c2"), NotRunReason::Tier),
            ],
            stopped_after_tier: Some("cheap".into()),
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
}
