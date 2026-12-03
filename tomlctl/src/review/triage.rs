//! `review triage` — finding dispositions with a compare-and-set on status.
//!
//! Each call applies one disposition to its ids. Under `--expect-status`, an
//! id no longer at that status lands under `skipped_stale` instead of moving;
//! the check runs inside the locked write. A row already in the requested end
//! state is reported `unchanged`, so a replayed call writes nothing. A move
//! clears every disposition companion before recording its own. `--convert`
//! mints the advisory's replacement through the field catalogue and routing,
//! records an `orchestrator` verdict on it and marks the advisory
//! `converted` in one write; the replacement stays `unverified` for its route.
//! An advisory whose run is finished converts only into the open run `--run`
//! names, which then cannot finish until the replacement is verified.
//! `--answer-file` records the user's answer on an open finding blocked on a
//! decision and clears the block, leaving its status alone. `--addressed`
//! resolves plan findings the author fixed by hand, recording the targets
//! edited as `addressed`, and refuses the whole id set when any id fails.
//! `--picks` records the ids as the run's `apply_picks` and moves no finding.

use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::Args;
use serde_json::{Map, Value as JsonValue, json};
use toml::Value as TomlValue;
use toml::value::Datetime;

use super::add::{self, str_of};
use super::catalogue::run_catalogue;
use super::fields::{self, BlockedOn, Family, FindingStatus, Kind, Record, Route};
use super::invalid;
use super::matching::{self, Site};
use super::store::{self, Cell, Finding, Minted, Run, Store, Target, Verdict};
use super::target;
use super::tier::Tier;
use crate::cli::{ReadIntegrityArgs, ReviewStore, WriteIntegrityArgs};
use crate::io::{read_ndjson_source, read_prose, repo_or_cwd_root};
use crate::output::print_json_compact;

#[derive(Args)]
pub(crate) struct ReviewTriageArgs {
    #[arg(
        value_name = "ID,...",
        required = true,
        num_args = 1..,
        value_delimiter = ',',
        help = "Finding ids, comma- or space-separated"
    )]
    pub(crate) ids: Vec<String>,
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[command(flatten)]
    pub(crate) mode: ReviewTriageMode,
    #[arg(
        long = "trigger",
        value_name = "TEXT",
        group = "trigger_src",
        conflicts_with = "trigger_file",
        conflicts_with_all = NOT_DEFER,
        help = "Companion to --defer: what reopens the finding"
    )]
    pub(crate) trigger: Option<String>,
    #[arg(
        long = "trigger-file",
        value_name = "PATH",
        group = "trigger_src",
        conflicts_with = "trigger",
        conflicts_with_all = NOT_DEFER,
        help = "Read the --defer trigger from a file"
    )]
    pub(crate) trigger_file: Option<PathBuf>,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        conflicts_with_all = NOT_CONVERT,
        help = "The converted finding as one JSON object: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: Option<String>,
    #[arg(
        long = "run",
        value_name = "RUN",
        conflicts_with_all = NOT_RUN,
        help = "Companion to --convert: the open run the replacement is minted in when the advisory's run is finished; with --picks: the run the picks are recorded on"
    )]
    pub(crate) run: Option<String>,
    #[arg(
        long = "targets",
        value_name = "TARGET,...",
        value_delimiter = ',',
        conflicts_with_all = NOT_ADDRESSED,
        help = "Companion to --addressed: the plan targets the hand edit changed; defaults to each finding's own target"
    )]
    pub(crate) targets: Vec<String>,
    #[arg(
        long = "expect-status",
        value_name = "STATUS",
        help = "Move only the ids still at this status; the rest land under `skipped_stale`"
    )]
    pub(crate) expect_status: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

// A companion flag's `requires` on a member of the required mode group goes
// unenforced, so each companion instead conflicts with every other mode.
const NOT_DEFER: &[&str] = &[
    "dismiss",
    "dismiss_file",
    "reopen",
    "reopen_file",
    "park",
    "park_file",
    "resolve",
    "resolve_file",
    "backlog_ref",
    "convert",
    "answer_file",
    "addressed",
    "addressed_file",
    "picks",
];
const NOT_CONVERT: &[&str] = &[
    "dismiss",
    "dismiss_file",
    "defer",
    "defer_file",
    "reopen",
    "reopen_file",
    "park",
    "park_file",
    "resolve",
    "resolve_file",
    "backlog_ref",
    "answer_file",
    "addressed",
    "addressed_file",
    "picks",
];
// `--run` serves both `--convert` and `--picks`.
const NOT_RUN: &[&str] = &[
    "dismiss",
    "dismiss_file",
    "defer",
    "defer_file",
    "reopen",
    "reopen_file",
    "park",
    "park_file",
    "resolve",
    "resolve_file",
    "backlog_ref",
    "answer_file",
    "addressed",
    "addressed_file",
];
const NOT_ADDRESSED: &[&str] = &[
    "dismiss",
    "dismiss_file",
    "defer",
    "defer_file",
    "reopen",
    "reopen_file",
    "park",
    "park_file",
    "resolve",
    "resolve_file",
    "backlog_ref",
    "convert",
    "answer_file",
    "picks",
];

/// The `review triage` dispositions, exactly one per call. Each prose
/// disposition has a `-file` twin so user text is staged in a file rather
/// than quoted through a shell.
#[derive(Args, Clone)]
#[group(required = true, multiple = false)]
pub(crate) struct ReviewTriageMode {
    #[arg(long = "dismiss", value_name = "REASON", help = "Status → dismissed")]
    pub(crate) dismiss: Option<String>,
    #[arg(
        long = "dismiss-file",
        value_name = "PATH",
        help = "--dismiss with the reason read from a file"
    )]
    pub(crate) dismiss_file: Option<PathBuf>,
    #[arg(
        long = "defer",
        value_name = "REASON",
        requires = "trigger_src",
        help = "Status → deferred; takes --trigger"
    )]
    pub(crate) defer: Option<String>,
    #[arg(
        long = "defer-file",
        value_name = "PATH",
        requires = "trigger_src",
        help = "--defer with the reason read from a file"
    )]
    pub(crate) defer_file: Option<PathBuf>,
    #[arg(long = "reopen", value_name = "REASON", help = "Status → open")]
    pub(crate) reopen: Option<String>,
    #[arg(
        long = "reopen-file",
        value_name = "PATH",
        help = "--reopen with the reason read from a file"
    )]
    pub(crate) reopen_file: Option<PathBuf>,
    #[arg(long = "park", value_name = "REASON", help = "Status → parked")]
    pub(crate) park: Option<String>,
    #[arg(
        long = "park-file",
        value_name = "PATH",
        help = "--park with the reason read from a file"
    )]
    pub(crate) park_file: Option<PathBuf>,
    #[arg(
        long = "resolve",
        value_name = "RESOLUTION",
        help = "Status → resolved"
    )]
    pub(crate) resolve: Option<String>,
    #[arg(
        long = "resolve-file",
        value_name = "PATH",
        help = "--resolve with the resolution read from a file"
    )]
    pub(crate) resolve_file: Option<PathBuf>,
    #[arg(
        long = "backlog-ref",
        value_name = "B-ID",
        help = "Status → backlogged, recording the backlog item id"
    )]
    pub(crate) backlog_ref: Option<String>,
    #[arg(
        long = "convert",
        value_name = "KIND",
        requires = "ndjson",
        help = "cleanup|defect: mint the advisory's replacement from --ndjson; status → converted"
    )]
    pub(crate) convert: Option<String>,
    #[arg(
        long = "answer-file",
        value_name = "PATH",
        help = "Answer an open finding blocked on a decision with the text of a file; clears the block, keeping its options"
    )]
    pub(crate) answer_file: Option<PathBuf>,
    #[arg(
        long = "addressed",
        value_name = "TEXT",
        help = "Status → resolved: the author fixed the plan finding by hand; records --targets as `addressed`"
    )]
    pub(crate) addressed: Option<String>,
    #[arg(
        long = "addressed-file",
        value_name = "PATH",
        help = "--addressed with the text read from a file"
    )]
    pub(crate) addressed_file: Option<PathBuf>,
    #[arg(
        long = "picks",
        help = "Record the ids as the user's apply picks (`apply_picks`) on the run they share, or on --run, replacing any earlier picks; no status changes"
    )]
    pub(crate) picks: bool,
}

impl super::Verb for ReviewTriageArgs {
    fn run(self) -> Result<()> {
        run(&super::store_target(&self.store)?, self)
    }
}

const VERB: &str = "review triage";

/// The kinds `--convert` mints an advisory's replacement as.
pub(crate) const CONVERT_KINDS: &[&str] = &["cleanup", "defect"];
/// The reopenable statuses in the order the `--reopen` refusal names them;
/// a unit test holds it to [`FindingStatus::is_reopenable`].
const REOPENABLE_ORDER: &[FindingStatus] = &[
    FindingStatus::Dismissed,
    FindingStatus::Deferred,
    FindingStatus::Parked,
    FindingStatus::Backlogged,
    FindingStatus::Refuted,
    FindingStatus::Resolved,
];

enum Mode {
    Dismiss(String),
    Defer {
        reason: String,
        trigger: String,
    },
    Reopen(String),
    Park(String),
    Resolve(String),
    Backlog(String),
    Convert(Kind),
    /// The user's answer to a finding blocked on a decision. The finding
    /// stays `open`; the answer is not a status companion.
    Answer(String),
    /// A plan finding the author fixed by hand: resolved, with the targets
    /// the edit changed as `addressed`. Empty `targets` means each finding's
    /// own `target`.
    Addressed {
        resolution: String,
        targets: Vec<String>,
    },
}

impl Mode {
    fn name(&self) -> &'static str {
        match self {
            Self::Dismiss(_) => "dismiss",
            Self::Defer { .. } => "defer",
            Self::Reopen(_) => "reopen",
            Self::Park(_) => "park",
            Self::Resolve(_) => "resolve",
            Self::Backlog(_) => "backlog-ref",
            Self::Convert(_) => "convert",
            Self::Answer(_) => "answer",
            Self::Addressed { .. } => "addressed",
        }
    }

    fn status(&self) -> FindingStatus {
        match self {
            Self::Dismiss(_) => FindingStatus::Dismissed,
            Self::Defer { .. } => FindingStatus::Deferred,
            Self::Reopen(_) | Self::Answer(_) => FindingStatus::Open,
            Self::Park(_) => FindingStatus::Parked,
            Self::Resolve(_) | Self::Addressed { .. } => FindingStatus::Resolved,
            Self::Backlog(_) => FindingStatus::Backlogged,
            Self::Convert(_) => FindingStatus::Converted,
        }
    }

    /// The text companions this disposition records. `resolved` also stamps
    /// the date, which a replay on a later day does not count as a change.
    fn companions(&self) -> Vec<(&'static str, &str)> {
        match self {
            Self::Dismiss(r) => vec![("dismiss_reason", r)],
            Self::Defer { reason, trigger } => {
                vec![("defer_reason", reason), ("defer_trigger", trigger)]
            }
            Self::Reopen(r) => vec![("reopen_reason", r)],
            Self::Park(r) => vec![("park_reason", r)],
            Self::Resolve(r) | Self::Addressed { resolution: r, .. } => vec![("resolution", r)],
            Self::Backlog(id) => vec![("backlog_ref", id)],
            Self::Convert(_) | Self::Answer(_) => Vec::new(),
        }
    }

    /// The `addressed` list this mode records on `finding`: the `--targets`
    /// given, else the finding's own non-empty `target`.
    fn addressed(&self, finding: &Finding) -> Option<Vec<String>> {
        let Self::Addressed { targets, .. } = self else {
            return None;
        };
        if !targets.is_empty() {
            return Some(targets.clone());
        }
        finding
            .text("target")
            .filter(|t| !t.is_empty())
            .map(|t| vec![t.to_string()])
    }

    /// Whether `finding` already carries what this mode records.
    fn recorded(&self, finding: &Finding) -> bool {
        match self {
            Self::Answer(answer) => {
                finding.text("decision_answer") == Some(answer.as_str())
                    && finding.text("unblocked_by") == Some("user")
                    && fields::blocked_on(finding).is_none()
            }
            Self::Addressed { resolution, .. } => {
                let stored: Option<Vec<&str>> = finding
                    .rest
                    .get("addressed")
                    .and_then(TomlValue::as_array)
                    .map(|list| list.iter().filter_map(TomlValue::as_str).collect());
                let wanted = self.addressed(finding);
                finding.text("resolution") == Some(resolution.as_str())
                    && wanted.is_some_and(|w| {
                        stored.is_some_and(|s| s.iter().copied().eq(w.iter().map(String::as_str)))
                    })
            }
            _ => self
                .companions()
                .into_iter()
                .all(|(key, value)| finding.text(key) == Some(value)),
        }
    }

    fn advisory_only(&self) -> bool {
        matches!(self, Self::Park(_) | Self::Convert(_))
    }
}

/// What one id's disposition comes to against the store as it stands.
enum Step {
    Apply,
    Unchanged,
    Stale(String),
    Refused(Vec<String>),
}

#[derive(Default)]
struct Outcome {
    applied: Vec<JsonValue>,
    unchanged: Vec<String>,
    stale: Vec<JsonValue>,
    refused: Vec<JsonValue>,
    minted: Vec<JsonValue>,
}

impl Outcome {
    fn landed_nothing(&self) -> bool {
        self.applied.is_empty() && self.unchanged.is_empty() && self.stale.is_empty()
    }

    fn print(&self, mode: &Mode) -> Result<()> {
        let mut out = json!({
            "ok": true,
            "mode": mode.name(),
            "applied": self.applied,
            "unchanged": self.unchanged,
            "skipped_stale": self.stale,
            "refused": self.refused,
        });
        if matches!(mode, Mode::Convert(_)) {
            out["minted"] = json!(self.minted);
        }
        print_json_compact(&out)
    }
}

pub(crate) fn run(target: &Target, args: ReviewTriageArgs) -> Result<()> {
    if args.mode.picks {
        return record_picks(target, &args);
    }
    let mode = read_mode(&args)?;
    let expect = args.expect_status.as_deref();
    if let Some(status) = expect
        && !fields::FINDING_STATUSES.contains(&status)
    {
        return Err(invalid(format!(
            "{VERB}: --expect-status is {status:?}; expected one of {}",
            fields::FINDING_STATUSES.join(", ")
        )));
    }
    let ids = distinct_ids(&args.ids)?;
    let read = ReadIntegrityArgs {
        verify_integrity: args.integrity.verify_integrity,
        strict_read: true,
    };
    let today = crate::time::today_toml_date()?;
    let current = store::load(&target.path, &read)?;

    if let Mode::Convert(kind) = mode {
        let [id] = ids.as_slice() else {
            return Err(invalid(format!(
                "{VERB}: --convert takes exactly one advisory id; got {}",
                ids.join(", ")
            )));
        };
        let src = args.ndjson.as_deref().ok_or_else(|| {
            invalid(format!(
                "{VERB}: --convert needs the replacement as --ndjson"
            ))
        })?;
        let outcome = convert(target, &args, &current, id, kind, src, expect, today)?;
        return outcome.print(&mode);
    }

    // A replay of a call that landed finds its moves already made and writes
    // nothing. A failed write leaves the TOML as it was, since the sidecar
    // is committed before it.
    let slug = add::store_slug(target);
    let mut trial = current.clone();
    let preview = dispose_all(&mut trial, &ids, &mode, expect, today, slug.as_deref());
    refuse_if_nothing_landed(&preview)?;
    refuse_addressed_set(&preview, &mode)?;
    let outcome = if trial == current {
        preview
    } else {
        store::mutate(&target.path, &args.integrity, |store| {
            let outcome = dispose_all(store, &ids, &mode, expect, today, slug.as_deref());
            refuse_if_nothing_landed(&outcome)?;
            refuse_addressed_set(&outcome, &mode)?;
            Ok(outcome)
        })?
    };
    outcome.print(&mode)
}

/// The positional ids, trimmed and deduplicated in the order given.
fn distinct_ids(raw: &[String]) -> Result<Vec<String>> {
    let mut ids: Vec<String> = Vec::new();
    for id in raw.iter().map(|i| i.trim()).filter(|i| !i.is_empty()) {
        if !ids.iter().any(|seen| seen == id) {
            ids.push(id.to_string());
        }
    }
    if ids.is_empty() {
        return Err(invalid(format!("{VERB}: no finding ids given")));
    }
    Ok(ids)
}

/// `--picks`: the ids replace the run's `apply_picks` whole, in the order
/// given, and no finding moves. Any refused id writes nothing; a replay of
/// the stored list writes nothing either.
fn record_picks(target: &Target, args: &ReviewTriageArgs) -> Result<()> {
    if args.expect_status.is_some() {
        return Err(invalid(format!(
            "{VERB}: --picks changes no status, so --expect-status does not apply"
        )));
    }
    let picks = distinct_ids(&args.ids)?;
    let named = args.run.as_deref();
    let read = ReadIntegrityArgs {
        verify_integrity: args.integrity.verify_integrity,
        strict_read: true,
    };
    let current = store::load(&target.path, &read)?;
    let run = picks_run(&current, &picks, named)?;
    let (run, unchanged) = if stored_picks(&current, &run).as_deref() == Some(picks.as_slice()) {
        (run, true)
    } else {
        let run = store::mutate(&target.path, &args.integrity, |store| {
            let run = picks_run(store, &picks, named)?;
            let row = store
                .runs
                .iter_mut()
                .find(|r| r.id == run)
                .expect("picks_run names a stored run");
            let list = picks.iter().cloned().map(TomlValue::String).collect();
            row.rest
                .insert("apply_picks".into(), TomlValue::Array(list));
            Ok(run)
        })?;
        (run, false)
    };
    print_json_compact(&json!({
        "ok": true,
        "mode": "picks",
        "run": run,
        "apply_picks": picks,
        "unchanged": unchanged,
    }))
}

/// The run `picks` are recorded on: `named` when given, else the newest run
/// every pick belongs to. A finding belongs to its own run and to each run in
/// its `seen_in`, as the run's report lists it.
fn picks_run(store: &Store, picks: &[String], named: Option<&str>) -> Result<String> {
    let unknown: Vec<&str> = picks
        .iter()
        .filter(|id| !store.findings.iter().any(|f| &f.id == *id))
        .map(String::as_str)
        .collect();
    if !unknown.is_empty() {
        return Err(invalid(format!(
            "{VERB}: --picks names {}, not in this store",
            unknown.join(", ")
        )));
    }
    let rows: Vec<&Finding> = picks
        .iter()
        .filter_map(|id| store.findings.iter().find(|f| &f.id == id))
        .collect();
    let belongs = |f: &Finding, run: &str| f.run == run || f.seen_in.iter().any(|r| r == run);
    if let Some(named) = named {
        if !store.runs.iter().any(|r| r.id == named) {
            return Err(invalid(format!(
                "{VERB}: --run {named} is not in this store"
            )));
        }
        let outside: Vec<String> = rows
            .iter()
            .filter(|f| !belongs(f, named))
            .map(|f| format!("{} (run {})", f.id, f.run))
            .collect();
        if !outside.is_empty() {
            return Err(invalid(format!(
                "{VERB}: --picks names findings outside run {named}: {}",
                outside.join(", ")
            )));
        }
        return Ok(named.to_string());
    }
    if let Some(run) = store
        .runs
        .iter()
        .rev()
        .find(|r| rows.iter().all(|f| belongs(f, &r.id)))
    {
        return Ok(run.id.clone());
    }
    let mut runs: Vec<&str> = Vec::new();
    for f in &rows {
        if !runs.contains(&f.run.as_str()) {
            runs.push(&f.run);
        }
    }
    let each: Vec<String> = rows
        .iter()
        .map(|f| format!("{} (run {})", f.id, f.run))
        .collect();
    Err(invalid(format!(
        "{VERB}: the picks span runs {}, and no run holds them all: {}; name the run with --run",
        runs.join(", "),
        each.join(", ")
    )))
}

/// The run's stored `apply_picks`, when it has a list.
fn stored_picks(store: &Store, run: &str) -> Option<Vec<String>> {
    let list = store
        .runs
        .iter()
        .find(|r| r.id == run)?
        .rest
        .get("apply_picks")?
        .as_array()?;
    Some(
        list.iter()
            .filter_map(TomlValue::as_str)
            .map(str::to_string)
            .collect(),
    )
}

/// The one disposition the mode group carries, its prose read and checked.
fn read_mode(args: &ReviewTriageArgs) -> Result<Mode> {
    let m = &args.mode;
    if let Some(reason) = prose("dismiss", &m.dismiss, &m.dismiss_file)? {
        return Ok(Mode::Dismiss(reason));
    }
    if let Some(reason) = prose("defer", &m.defer, &m.defer_file)? {
        let trigger = prose("trigger", &args.trigger, &args.trigger_file)?
            .ok_or_else(|| invalid(format!("{VERB}: --defer needs --trigger or --trigger-file")))?;
        return Ok(Mode::Defer { reason, trigger });
    }
    if let Some(reason) = prose("reopen", &m.reopen, &m.reopen_file)? {
        return Ok(Mode::Reopen(reason));
    }
    if let Some(reason) = prose("park", &m.park, &m.park_file)? {
        return Ok(Mode::Park(reason));
    }
    if let Some(resolution) = prose("resolve", &m.resolve, &m.resolve_file)? {
        return Ok(Mode::Resolve(resolution));
    }
    if let Some(resolution) = prose("addressed", &m.addressed, &m.addressed_file)? {
        let mut targets: Vec<String> = Vec::new();
        for raw in args
            .targets
            .iter()
            .map(|t| t.trim())
            .filter(|t| !t.is_empty())
        {
            target::parse(raw).map_err(|err| invalid(format!("{VERB}: --targets: {err:#}")))?;
            if !targets.iter().any(|seen| seen == raw) {
                targets.push(raw.to_string());
            }
        }
        if targets.is_empty() && !args.targets.is_empty() {
            return Err(invalid(format!("{VERB}: --targets names no target")));
        }
        return Ok(Mode::Addressed {
            resolution,
            targets,
        });
    }
    if let Some(reference) = &m.backlog_ref {
        let reference = reference.trim();
        let hex = reference.strip_prefix("B-").unwrap_or_default();
        if hex.is_empty() || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid(format!(
                "{VERB}: --backlog-ref is {reference:?}; expected a backlog id such as B-1a2b3c4d"
            )));
        }
        return Ok(Mode::Backlog(reference.to_string()));
    }
    if let Some(answer) = read_prose(VERB, "answer", None, m.answer_file.as_deref())? {
        fields::check_cap(
            VERB,
            "the --answer-file text",
            Record::Finding,
            "decision_answer",
            &answer,
        )?;
        return Ok(Mode::Answer(answer));
    }
    if let Some(kind) = &m.convert {
        return match Kind::parse(kind).filter(|_| CONVERT_KINDS.contains(&kind.as_str())) {
            Some(kind) => Ok(Mode::Convert(kind)),
            None => Err(invalid(format!(
                "{VERB}: --convert is {kind:?}; expected cleanup or defect"
            ))),
        };
    }
    Err(invalid(format!("{VERB}: no disposition given")))
}

/// A prose flag or its `-file` twin; refused when it comes to nothing, since
/// a disposition without its reason teaches calibration nothing.
fn prose(flag: &str, literal: &Option<String>, file: &Option<PathBuf>) -> Result<Option<String>> {
    read_prose(VERB, flag, literal.as_deref(), file.as_deref())
}

/// A single id that was refused, or a call whose every id was, is an error;
/// otherwise the refusals are reported beside what landed.
fn refuse_if_nothing_landed(outcome: &Outcome) -> Result<()> {
    if outcome.refused.is_empty() || !outcome.landed_nothing() {
        return Ok(());
    }
    let lines: Vec<String> = outcome.refused.iter().map(JsonValue::to_string).collect();
    Err(invalid(format!(
        "{VERB}: every id was refused; nothing was written:\n{}",
        lines.join("\n")
    )))
}

/// `--addressed` lands on every id or none: a partial write would leave a
/// hand edit recorded on some findings and missing from the re-check on others.
fn refuse_addressed_set(outcome: &Outcome, mode: &Mode) -> Result<()> {
    if !matches!(mode, Mode::Addressed { .. }) || outcome.refused.is_empty() {
        return Ok(());
    }
    let lines: Vec<String> = outcome.refused.iter().map(JsonValue::to_string).collect();
    Err(invalid(format!(
        "{VERB}: --addressed refuses the whole id set; nothing was written:\n{}",
        lines.join("\n")
    )))
}

/// Unchanged first, so a replay never reads as stale; then the
/// compare-and-set; then whether the move is one this row can make.
fn judge(store: &Store, id: &str, mode: &Mode, expect: Option<&str>) -> Step {
    let Some(finding) = store.findings.iter().find(|f| f.id == id) else {
        return Step::Refused(vec![format!("{id} is not in this store")]);
    };
    let current = finding.status();
    let status = current.as_str();
    if current == mode.status() && mode.recorded(finding) {
        return Step::Unchanged;
    }
    if let Some(expected) = expect
        && status != expected
    {
        return Step::Stale(status.to_string());
    }
    let mut reasons = Vec::new();
    if current.is_settled() {
        reasons.push(format!(
            "{id} is {status}; triage does not move a {status} finding"
        ));
    }
    if mode.advisory_only() && finding.kind != Kind::Advisory {
        reasons.push(format!(
            "--{} applies to advisory findings; {id} is {}",
            mode.name(),
            finding.kind.as_str()
        ));
    }
    let users = finding
        .text("tier")
        .and_then(Tier::parse)
        .filter(|tier| tier.is_users());
    if let (Mode::Park(_), Some(tier)) = (mode, users) {
        reasons.push(format!(
            "{id} is {} tier, which the user answers; close it with --resolve, or --dismiss \
             on a veto, rather than parking it",
            tier.as_str()
        ));
    }
    if matches!(mode, Mode::Reopen(_)) && !current.is_settled() && !current.is_reopenable() {
        let reopenable: Vec<&str> = REOPENABLE_ORDER.iter().map(|s| s.as_str()).collect();
        reasons.push(format!(
            "{id} is {status}; --reopen moves a finding that is {}",
            reopenable.join(", ")
        ));
    }
    if let Mode::Addressed { targets, .. } = mode {
        if finding.family != Family::Plan {
            reasons.push(format!(
                "--addressed applies to plan findings; {id} is a {} finding",
                finding.family.as_str()
            ));
        } else if targets.is_empty() {
            match finding.text("target").filter(|t| !t.is_empty()) {
                None => reasons.push(format!(
                    "{id} has no target; name the targets the hand edit changed with --targets"
                )),
                Some(own) => {
                    if let Err(err) = target::parse(own) {
                        reasons.push(format!("{id}: {err:#}; name its targets with --targets"));
                    }
                }
            }
        }
    }
    if matches!(mode, Mode::Answer(_)) {
        if !current.is_settled() && current != FindingStatus::Open {
            reasons.push(format!(
                "{id} is {status}; --answer-file answers an open finding"
            ));
        }
        match fields::blocked_on(finding) {
            Some(BlockedOn::Decision) => {}
            Some(other) => reasons.push(format!(
                "{id} is blocked on {}; --answer-file answers a finding blocked on decision",
                other.as_str()
            )),
            None => reasons.push(format!(
                "{id} is not blocked; --answer-file answers a finding blocked on decision"
            )),
        }
    }
    if reasons.is_empty() {
        Step::Apply
    } else {
        Step::Refused(reasons)
    }
}

/// Moves `finding` to `status` through [`Finding::set_status`], recording the
/// text `companions` and, for a resolve, the `resolved` date.
fn dispose(
    finding: &mut Finding,
    status: FindingStatus,
    companions: &[(&'static str, &str)],
    resolved: Option<Datetime>,
) {
    let mut values: Vec<(&str, TomlValue)> = companions
        .iter()
        .map(|(key, value)| (*key, TomlValue::String((*value).to_string())))
        .collect();
    if let Some(date) = resolved {
        values.push(("resolved", TomlValue::Datetime(date)));
    }
    finding.set_status(status, &values);
}

fn dispose_all(
    store: &mut Store,
    ids: &[String],
    mode: &Mode,
    expect: Option<&str>,
    today: Datetime,
    slug: Option<&str>,
) -> Outcome {
    let mut outcome = Outcome::default();
    for id in ids {
        match judge(store, id, mode, expect) {
            Step::Apply => {
                let finding = store
                    .findings
                    .iter_mut()
                    .find(|f| &f.id == id)
                    .expect("judge applies only to a stored finding");
                let verdicts: Vec<&Verdict> =
                    store.verdicts.iter().filter(|v| &v.finding == id).collect();
                let from = finding.status().as_str();
                if let Mode::Answer(answer) = mode {
                    answer_decision(finding, answer);
                    outcome
                        .applied
                        .push(json!({"id": id, "from": from, "status": from}));
                    continue;
                }
                let resolved =
                    matches!(mode, Mode::Resolve(_) | Mode::Addressed { .. }).then_some(today);
                let addressed = mode.addressed(finding);
                // A reopened finding no longer follows its v1 row: sync would
                // undo the reopen, and a re-export mints a regression instead.
                if matches!(mode, Mode::Reopen(_)) {
                    finding.retire_link();
                }
                dispose(finding, mode.status(), &mode.companions(), resolved);
                if let Some(addressed) = addressed {
                    let list = addressed.into_iter().map(TomlValue::String).collect();
                    finding
                        .rest
                        .insert("addressed".into(), TomlValue::Array(list));
                }
                if matches!(mode, Mode::Reopen(_))
                    && let Some(slug) = slug
                {
                    // An unreadable store leaves the tier absent; the reopen still lands.
                    let _ = super::tier::stamp(finding, slug, &verdicts);
                }
                outcome
                    .applied
                    .push(json!({"id": id, "from": from, "status": mode.status().as_str()}));
            }
            Step::Unchanged => outcome.unchanged.push(id.clone()),
            Step::Stale(found) => outcome.stale.push(stale_entry(id, expect, &found)),
            Step::Refused(reasons) => outcome.refused.push(json!({"id": id, "reasons": reasons})),
        }
    }
    outcome
}

/// Clears a decision block, keeping `blocked_options` as what the answer
/// chose among, and records the answer as the user's.
fn answer_decision(finding: &mut Finding, answer: &str) {
    fields::clear_block(finding, &["blocked_options"]);
    finding.rest.insert(
        "decision_answer".into(),
        TomlValue::String(answer.to_string()),
    );
    finding
        .rest
        .insert("unblocked_by".into(), TomlValue::String("user".into()));
}

fn stale_entry(id: &str, expect: Option<&str>, found: &str) -> JsonValue {
    json!({"id": id, "field": "status", "expected": expect, "found": found})
}

/// `--convert`: the advisory's replacement is built and checked before the
/// lock; the compare-and-set, the mint, the `converted` move and the
/// `orchestrator` verdict happen under it in one write.
#[allow(clippy::too_many_arguments)]
fn convert(
    target: &Target,
    args: &ReviewTriageArgs,
    current: &Store,
    id: &str,
    kind: Kind,
    src: &str,
    expect: Option<&str>,
    today: Datetime,
) -> Result<Outcome> {
    let mode = Mode::Convert(kind);
    let mut outcome = Outcome::default();
    match judge(current, id, &mode, expect) {
        Step::Apply => {}
        Step::Unchanged => {
            outcome.unchanged.push(id.to_string());
            outcome.minted.extend(replacement_of(current, id));
            return Ok(outcome);
        }
        Step::Stale(found) => {
            outcome.stale.push(stale_entry(id, expect, &found));
            return Ok(outcome);
        }
        Step::Refused(reasons) => {
            outcome.refused.push(json!({"id": id, "reasons": reasons}));
            refuse_if_nothing_landed(&outcome)?;
            return Ok(outcome);
        }
    }
    let advisory = current
        .findings
        .iter()
        .find(|f| f.id == id)
        .expect("judge applies only to a stored finding");
    let named = args.run.as_deref();
    let run = target_run(current, advisory, named)?;
    let root = repo_or_cwd_root()?;
    let slug = add::store_slug(target);
    let given = one_object(src, VERB, "replacement")?;
    let row = replacement_row(
        &root,
        slug.as_deref(),
        current,
        &Source::Advisory(advisory),
        run,
        kind,
        given,
    )?;
    let run_id = run.id.clone();
    let today_iso = today.to_string();

    store::mutate_minting(
        &target.path,
        &args.integrity,
        |doc| {
            let locked = store::from_toml(doc)?;
            let step = judge(&locked, id, &mode, expect);
            if !matches!(step, Step::Apply) {
                return Ok((step, None));
            }
            let advisory = locked
                .findings
                .iter()
                .find(|f| f.id == id)
                .expect("judge applies only to a stored finding");
            target_run(&locked, advisory, named)?;
            let row = finish_row(
                row.clone(),
                &Source::Advisory(advisory),
                &run_id,
                &locked.findings,
                &today_iso,
            );
            let minted = store::mint(doc, Minted::Findings, std::slice::from_ref(&row))?;
            let new_id = minted.into_iter().next().expect("one row mints one id");
            Ok((Step::Apply, Some((new_id, row))))
        },
        |store, (step, minted)| {
            match step {
                Step::Apply => {}
                Step::Unchanged => {
                    outcome.unchanged.push(id.to_string());
                    outcome.minted.extend(replacement_of(store, id));
                    return Ok(outcome);
                }
                Step::Stale(found) => {
                    outcome.stale.push(stale_entry(id, expect, &found));
                    return Ok(outcome);
                }
                Step::Refused(reasons) => {
                    outcome.refused.push(json!({"id": id, "reasons": reasons}));
                    refuse_if_nothing_landed(&outcome)?;
                    return Ok(outcome);
                }
            }
            let (new_id, row) = minted.expect("an applied conversion minted its row");
            let advisory = store
                .findings
                .iter_mut()
                .find(|f| f.id == id)
                .expect("judge applies only to a stored finding");
            let from = advisory.status().as_str();
            dispose(
                advisory,
                FindingStatus::Converted,
                &[("converted_to", &new_id)],
                None,
            );
            store.verdicts.push(orchestrator_verdict(
                &new_id,
                &run_id,
                &row,
                format!("converted from advisory {id} at triage"),
            ));
            outcome.applied.push(json!({
                "id": id,
                "from": from,
                "status": "converted",
                "converted_to": new_id,
            }));
            outcome.minted.push(minted_entry(&new_id, &row));
            Ok(outcome)
        },
    )
}

/// The `{id, kind, severity, route, status}` of the finding an already
/// converted advisory names, for a replayed `--convert`.
fn replacement_of(store: &Store, advisory: &str) -> Option<JsonValue> {
    let converted_to = store
        .findings
        .iter()
        .find(|f| f.id == advisory)?
        .text("converted_to")?;
    let f = store.findings.iter().find(|f| f.id == converted_to)?;
    Some(json!({
        "id": f.id,
        "kind": f.kind.as_str(),
        "severity": f.text("severity"),
        "route": f.route.unwrap_or(Route::Unrouted).as_str(),
        "status": f.status().as_str(),
    }))
}

/// The open run the replacement is minted in: the advisory's own while it is
/// open, else the `--run` named, which must be open and of the advisory's
/// family. A finished run cannot verify the replacement, so it never hosts one.
fn target_run<'a>(store: &'a Store, advisory: &Finding, named: Option<&str>) -> Result<&'a Run> {
    let own = store
        .runs
        .iter()
        .find(|r| r.id == advisory.run)
        .ok_or_else(|| {
            invalid(format!(
                "{VERB}: {} names run {}, which is not in this store",
                advisory.id, advisory.run
            ))
        })?;
    if own.finished.is_empty() {
        return match named {
            Some(named) if named != own.id => Err(invalid(format!(
                "{VERB}: --run is {named}, but {} belongs to run {}, which is open; its replacement is minted there",
                advisory.id, own.id
            ))),
            _ => Ok(own),
        };
    }
    let Some(named) = named else {
        return Err(invalid(format!(
            "{VERB}: {} belongs to run {}, which is finished; its replacement could not be verified there — name an open run with --run",
            advisory.id, own.id
        )));
    };
    let run = store
        .runs
        .iter()
        .find(|r| r.id == named)
        .ok_or_else(|| invalid(format!("{VERB}: --run {named} is not in this store")))?;
    if !run.finished.is_empty() {
        return Err(invalid(format!(
            "{VERB}: --run {named} is finished; the replacement needs an open run"
        )));
    }
    if run.family != advisory.family {
        return Err(invalid(format!(
            "{VERB}: --run {named} is a {} run; {} is a {} finding",
            run.family.as_str(),
            advisory.id,
            advisory.family.as_str()
        )));
    }
    Ok(run)
}

/// What a finding minted at triage comes from: the advisory `--convert`
/// replaces, or the escalation `id` that `review escalation fix` answers,
/// raised in `cell` of a `family` run. The minted row is filed in its cell.
pub(super) enum Source<'a> {
    Advisory(&'a Finding),
    Escalation {
        id: &'a str,
        cell: &'a Cell,
        family: Family,
    },
}

impl Source<'_> {
    fn verb(&self) -> &'static str {
        match self {
            Self::Advisory(_) => VERB,
            Self::Escalation { .. } => super::escalation::FIX,
        }
    }

    fn family(&self) -> Family {
        match self {
            Self::Advisory(advisory) => advisory.family,
            Self::Escalation { family, .. } => *family,
        }
    }

    fn cell_id(&self) -> &str {
        match self {
            Self::Advisory(advisory) => &advisory.cell,
            Self::Escalation { cell, .. } => &cell.id,
        }
    }

    /// The fields a row left out takes from its source.
    fn defaults(&self) -> Vec<(&'static str, JsonValue)> {
        match self {
            Self::Advisory(advisory) => vec![
                ("lens", json!(advisory.lens)),
                ("file", json!(advisory.file)),
                ("line", advisory.line.map_or(JsonValue::Null, |l| json!(l))),
                ("symbol", json!(advisory.symbol)),
                ("summary", json!(advisory.summary)),
                (
                    "target",
                    advisory
                        .text("target")
                        .map_or(JsonValue::Null, |t| json!(t)),
                ),
            ],
            Self::Escalation { cell, .. } => vec![(
                "lens",
                cell.concerns.first().map_or(JsonValue::Null, |c| json!(c)),
            )],
        }
    }
}

/// The single object `src` holds, refused under `verb` when it holds more or
/// none; `what` names the object in the refusal.
pub(super) fn one_object(src: &str, verb: &str, what: &str) -> Result<Map<String, JsonValue>> {
    let rows = crate::items::parse_ndjson_objects(&read_ndjson_source(src)?)?;
    let mut rows = rows.into_iter();
    let (Some((_, row)), None) = (rows.next(), rows.next()) else {
        return Err(invalid(format!(
            "{verb}: --ndjson must hold exactly one {what} object"
        )));
    };
    Ok(row)
}

/// The row as given, defaulted from its source, validated through the field
/// catalogue against the source's cell and routed by its edit target under
/// `run`'s catalogue and depth. The fields that need the store under the lock
/// come later. `slug` is the store's flow, which decides whether the
/// record-target rules apply.
pub(super) fn replacement_row(
    root: &Path,
    slug: Option<&str>,
    store: &Store,
    source: &Source<'_>,
    run: &Run,
    kind: Kind,
    mut row: Map<String, JsonValue>,
) -> Result<Map<String, JsonValue>> {
    let verb = source.verb();
    let family = source.family();
    let mut reasons = Vec::new();
    match row.get("kind").and_then(JsonValue::as_str) {
        None => {
            row.insert("kind".into(), json!(kind.as_str()));
        }
        Some(given) if given == kind.as_str() => {}
        Some(given) => reasons.push(format!(
            "`kind` is {given:?}; --convert asks for {}",
            kind.as_str()
        )),
    }
    if row.contains_key("same_as") {
        reasons.push(match source {
            Source::Advisory(advisory) => format!(
                "`same_as` cannot be supplied; the replacement is linked to {} through `related`",
                advisory.id
            ),
            Source::Escalation { .. } => {
                "`same_as` cannot be supplied; the finding is verified on its own".to_string()
            }
        });
    }
    for (key, value) in source.defaults() {
        let empty = value.is_null() || value.as_str().is_some_and(str::is_empty);
        if !empty && !row.contains_key(key) {
            row.insert(key.into(), value);
        }
    }
    let cell = match source {
        Source::Advisory(advisory) => store.cells.iter().find(|c| c.id == advisory.cell),
        Source::Escalation { cell, .. } => Some(*cell),
    };
    reasons.extend(add::field_refusals(root, &row, family, cell));
    if reasons.is_empty() {
        reasons.extend(add::record_refusals(slug, &row, kind, family));
    }
    if reasons.is_empty() {
        reasons.extend(add::text_refusals(root, &row, kind, family));
    }
    if !reasons.is_empty() {
        return Err(match source {
            Source::Advisory(advisory) => {
                let refused = json!({"id": advisory.id, "reasons": reasons});
                invalid(format!(
                    "{verb}: the replacement for {} was refused; nothing was written:\n{refused}",
                    advisory.id
                ))
            }
            Source::Escalation { id, .. } => {
                let refused = json!({"id": id, "reasons": reasons});
                invalid(format!(
                    "{verb}: the finding for escalation {id} was refused; nothing was written:\n{refused}"
                ))
            }
        });
    }

    let globs = run_catalogue(root, run)?.routing().compile()?;
    let route = add::route_of(&row, kind, run, &globs);
    row.insert("route".into(), json!(route.as_str()));
    add::encode_values(&mut row);
    Ok(row)
}

/// Stamps the bookkeeping `review add` computes: the hosting `run`, the
/// source's cell as provenance, the anchor, and `related` naming an advisory
/// source first, then the row's other anchor candidates.
pub(super) fn finish_row(
    mut row: Map<String, JsonValue>,
    source: &Source<'_>,
    run: &str,
    pool: &[Finding],
    today: &str,
) -> JsonValue {
    let family = source.family();
    let site = Site {
        family,
        file: str_of(&row, "file").unwrap_or_default(),
        symbol: str_of(&row, "symbol").unwrap_or_default(),
        line: add::line_of(&row),
    };
    let anchor = matching::anchor(&site);
    let mut related = match source {
        Source::Advisory(advisory) => vec![advisory.id.clone()],
        Source::Escalation { .. } => Vec::new(),
    };
    for candidate in matching::candidates(pool, &site) {
        if !related.contains(&candidate.id) {
            related.push(candidate.id.clone());
        }
    }
    row.insert("run".into(), json!(run));
    row.insert("cell".into(), json!(source.cell_id()));
    row.insert("seen_in".into(), json!([run]));
    row.insert("family".into(), json!(family.as_str()));
    row.insert("anchor".into(), json!(anchor));
    if !related.is_empty() {
        row.insert("related".into(), json!(related));
    }
    row.insert("status".into(), json!(FindingStatus::Unverified.as_str()));
    row.insert("first_seen".into(), json!(today));
    if let Source::Advisory(advisory) = source {
        row.insert("converted_from".into(), json!(advisory.id));
    }
    JsonValue::Object(row)
}

/// The `orchestrator` verdict a minted row carries, cited at its file and line.
pub(super) fn orchestrator_verdict(
    finding: &str,
    run: &str,
    row: &JsonValue,
    rationale: String,
) -> Verdict {
    let file = row["file"].as_str().unwrap_or_default();
    let citation = match row.get("line").and_then(JsonValue::as_u64) {
        Some(line) => format!("{file}:{line}"),
        None => file.to_string(),
    };
    Verdict {
        finding: finding.to_string(),
        run: run.to_string(),
        by: "orchestrator".to_string(),
        seat: None,
        verdict: "confirmed".to_string(),
        severity: String::new(),
        citation,
        rationale,
        rest: toml::map::Map::new(),
    }
}

/// The `{id, kind, severity, route, status}` a minted row is reported as.
pub(super) fn minted_entry(id: &str, row: &JsonValue) -> JsonValue {
    json!({
        "id": id,
        "kind": row["kind"],
        "severity": row.get("severity").cloned().unwrap_or(JsonValue::Null),
        "route": row["route"],
        "status": row["status"],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reopen_order_names_exactly_the_reopenable_statuses() {
        let mut ordered: Vec<&str> = REOPENABLE_ORDER.iter().map(|s| s.as_str()).collect();
        let mut owned: Vec<&str> = FindingStatus::ALL
            .iter()
            .filter(|s| s.is_reopenable())
            .map(|s| s.as_str())
            .collect();
        ordered.sort_unstable();
        owned.sort_unstable();
        assert_eq!(ordered, owned);
    }
}
