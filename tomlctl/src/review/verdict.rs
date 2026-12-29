//! `review verdict` — verdicts upserted on (finding, `by`, `seat`).
//!
//! The store's verdicts carry no ids, so a replayed agent finds its own
//! verdict by key and replaces it; an identical resubmission writes nothing.
//! A finding with no `same_as` takes its status from the verdict at once;
//! one with `same_as` stays `unverified` for `review resolve`. A batch row
//! that fails a check is refused with its reasons while the rest land.
//! A verifier verdict with `unblocks` clears a blocked finding's block and
//! leaves its `fix_sketch` on the finding.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::Result;
use clap::Args;
use serde_json::{Map, Value as JsonValue, json};

use super::catalogue::run_catalogue;
use super::fields::{self, FindingStatus, Kind, Record, Route, RowContext, SWEEPER};
use super::invalid;
use super::store::{self, Finding, Store, Target, Verdict};
use crate::cli::{ReviewStore, WriteIntegrityArgs, ndjson_source};
use crate::io::{read_ndjson_source, read_prose, repo_or_cwd_root};
use crate::output::print_json_compact;

// The single-verdict flags conflict with `--ndjson`, whose rows carry their
// own. Citation and rationale are left to the verb, so a missing one is a
// `kind=validation` refusal rather than usage prose.
#[derive(Args)]
pub(crate) struct ReviewVerdictArgs {
    #[arg(
        value_name = "FINDING",
        required_unless_present = "ndjson",
        conflicts_with = "ndjson"
    )]
    pub(crate) finding: Option<String>,
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[arg(
        long = "verdict",
        value_name = "VERDICT",
        required_unless_present = "ndjson",
        conflicts_with = "ndjson",
        help = "confirmed|plausible|refuted|unsettled"
    )]
    pub(crate) verdict: Option<String>,
    #[arg(
        long = "by",
        value_name = "BY",
        required_unless_present = "ndjson",
        conflicts_with = "ndjson",
        help = "verifier|panel|checker|audit|orchestrator"
    )]
    pub(crate) by: Option<String>,
    #[arg(
        long = "seat",
        value_name = "N",
        conflicts_with = "ndjson",
        help = "Panel vote 1-3"
    )]
    pub(crate) seat: Option<u32>,
    #[arg(
        long = "severity",
        value_name = "SEVERITY",
        conflicts_with = "ndjson",
        help = "Reassessed severity: critical|major|minor"
    )]
    pub(crate) severity: Option<String>,
    #[arg(
        long = "citation",
        value_name = "CITE",
        conflicts_with = "ndjson",
        help = "`file:line` or command output backing the verdict"
    )]
    pub(crate) citation: Option<String>,
    #[arg(
        long = "rationale",
        value_name = "TEXT",
        conflicts_with_all = ["rationale_file", "ndjson"],
        help = "Why; `-` reads stdin"
    )]
    pub(crate) rationale: Option<String>,
    #[arg(
        long = "rationale-file",
        value_name = "PATH",
        conflicts_with_all = ["rationale", "ndjson"],
        help = "Read the rationale from a file"
    )]
    pub(crate) rationale_file: Option<PathBuf>,
    #[arg(
        long = "strike-same-as",
        conflicts_with = "ndjson",
        help = "Clear the finding's `same_as`, so it resolves on its own verdict"
    )]
    pub(crate) strike_same_as: bool,
    #[arg(
        long = "unblocks",
        conflicts_with = "ndjson",
        help = "A verifier's answer to a blocked finding: clear its block and give it the fix sketch"
    )]
    pub(crate) unblocks: bool,
    #[arg(
        long = "fix-sketch",
        value_name = "TEXT",
        conflicts_with_all = ["fix_sketch_file", "ndjson"],
        help = "How to fix the unblocked finding; `-` reads stdin"
    )]
    pub(crate) fix_sketch: Option<String>,
    #[arg(
        long = "fix-sketch-file",
        value_name = "PATH",
        conflicts_with_all = ["fix_sketch", "ndjson"],
        help = "Read the fix sketch from a file"
    )]
    pub(crate) fix_sketch_file: Option<PathBuf>,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = ndjson_source!("A batch of verdicts, one JSON object per line")
    )]
    pub(crate) ndjson: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

impl super::Verb for ReviewVerdictArgs {
    fn run(self) -> Result<()> {
        run(&super::store_target(&self.store)?, self)
    }
}

const VERB: &str = "review verdict";

/// One caller-supplied verdict: its NDJSON line (1 for the single form),
/// the row as given, and whether it strikes the finding's `same_as`.
struct Input {
    line: usize,
    row: Map<String, JsonValue>,
    strike_same_as: bool,
}

/// What applying a set of verdicts to a store produced.
struct Applied {
    returns: Vec<JsonValue>,
    refused: Vec<JsonValue>,
}

pub(crate) fn run(target: &Target, args: ReviewVerdictArgs) -> Result<()> {
    let batch = args.ndjson.is_some();
    let inputs = match &args.ndjson {
        Some(src) => crate::items::parse_ndjson_batch(&read_ndjson_source(src)?)?
            .into_iter()
            .map(|(line, row)| Input {
                line,
                row,
                strike_same_as: false,
            })
            .collect(),
        None => vec![single(&args)?],
    };
    let current = store::load(&target.path, &store::read_args(&args.integrity))?;
    let mechanical = mechanical_by_run(&current, &inputs)?;
    let slug = super::add::store_slug(target);
    let (applied, unchanged) = store::replay(&target.path, &args.integrity, &current, |store| {
        let applied = apply(store, &inputs, slug.as_deref(), &mechanical);
        refuse_if_nothing_landed(&applied, batch)?;
        Ok(applied)
    })?;
    print_json_compact(&json!({
        "ok": true,
        "verdicts": applied.returns,
        "refused": applied.refused,
        "unchanged": unchanged,
    }))
}

/// The single-verdict form's flags as the row a batch line would carry.
fn single(args: &ReviewVerdictArgs) -> Result<Input> {
    if args.rationale.as_deref() == Some("-") && args.fix_sketch.as_deref() == Some("-") {
        return Err(invalid(format!(
            "{VERB}: --rationale - and --fix-sketch - both read stdin, which holds one value; \
             pass one of them inline or through --rationale-file / --fix-sketch-file"
        )));
    }
    let mut row = Map::new();
    let mut put = |key: &str, value: Option<JsonValue>| {
        if let Some(value) = value {
            row.insert(key.to_string(), value);
        }
    };
    put("finding", args.finding.clone().map(JsonValue::from));
    put("verdict", args.verdict.clone().map(JsonValue::from));
    put("by", args.by.clone().map(JsonValue::from));
    put("seat", args.seat.map(JsonValue::from));
    put("severity", args.severity.clone().map(JsonValue::from));
    put("citation", args.citation.clone().map(JsonValue::from));
    let rationale = read_prose(
        VERB,
        "rationale",
        args.rationale.as_deref(),
        args.rationale_file.as_deref(),
    )?;
    put("rationale", rationale.map(JsonValue::from));
    put("unblocks", args.unblocks.then_some(JsonValue::Bool(true)));
    let sketch = read_prose(
        VERB,
        "fix-sketch",
        args.fix_sketch.as_deref(),
        args.fix_sketch_file.as_deref(),
    )?;
    put("fix_sketch", sketch.map(JsonValue::from));
    Ok(Input {
        line: 1,
        row,
        strike_same_as: args.strike_same_as,
    })
}

/// A single verdict that was refused, or a batch whose every row was, is an
/// error; a partly refused batch lands the rest.
fn refuse_if_nothing_landed(applied: &Applied, batch: bool) -> Result<()> {
    if applied.refused.is_empty() || (batch && !applied.returns.is_empty()) {
        return Ok(());
    }
    if batch {
        return Err(super::refused_batch(
            &format!("{VERB}: every verdict row was refused; nothing was written:"),
            &applied.refused,
        ));
    }
    Err(invalid(super::refused_rows(
        &format!("{VERB}: the verdict was refused:"),
        &applied.refused,
    )))
}

/// Upserts each input in order, refusing those that fail a check, and
/// returns the verdict-return object of each that landed.
fn apply(
    store: &mut Store,
    inputs: &[Input],
    slug: Option<&str>,
    mechanical: &Mechanical,
) -> Applied {
    let mut applied = Applied {
        returns: Vec::new(),
        refused: Vec::new(),
    };
    for input in inputs {
        match apply_one(store, input, slug, mechanical) {
            Ok(entry) => applied.returns.push(entry),
            Err(reasons) => {
                let finding = input.row.get("finding").cloned().unwrap_or(JsonValue::Null);
                applied.refused.push(json!({
                    "line": input.line,
                    "finding": finding,
                    "reasons": reasons,
                }));
            }
        }
    }
    applied
}

fn apply_one(
    store: &mut Store,
    input: &Input,
    slug: Option<&str>,
    mechanical: &Mechanical,
) -> std::result::Result<JsonValue, Vec<String>> {
    let row = &input.row;
    let text = |key: &str| row.get(key).and_then(JsonValue::as_str).unwrap_or_default();
    let id = text("finding");
    let index = store.findings.iter().position(|f| f.id == id);
    let family = index.map_or(fields::Family::Code, |i| store.findings[i].family);
    let no_paths = |_: &str| false;
    let ctx = RowContext {
        family,
        target_exists: &no_paths,
    };
    let mut reasons: Vec<String> = match fields::validate_row(Record::Verdict, row, &ctx) {
        Ok(()) => Vec::new(),
        Err(refusals) => refusals.iter().map(ToString::to_string).collect(),
    };
    let Some(index) = index else {
        if !id.is_empty() {
            reasons.push(format!("`finding` {id:?} is not in this store"));
        }
        return Err(reasons);
    };
    let finding = &store.findings[index];
    let (by, verdict) = (text("by"), text("verdict"));
    let seat = row
        .get("seat")
        .and_then(JsonValue::as_u64)
        .and_then(|n| u32::try_from(n).ok());

    match finding.kind {
        Kind::Advisory => reasons.push(format!(
            "{id} is advisory; advisory findings are triaged, not verified"
        )),
        _ if finding.status() == FindingStatus::Superseded => reasons.push(format!(
            "{id} is superseded by a later `review add` of cell {}",
            finding.cell
        )),
        _ => {}
    }
    match (by == "panel", seat) {
        (true, None) => reasons.push("`seat` is required for a panel verdict".to_string()),
        (false, Some(_)) => reasons.push("`seat` applies only to a panel verdict".to_string()),
        _ => {}
    }
    // A finding settles under its route's rule alone, so a verdict that rule
    // would never read is refused rather than recorded to no effect. A settle
    // refute is the exception `decide` reads on any route.
    let panel_routed = finding.route == Some(Route::Panel);
    match by {
        "panel" if !panel_routed => reasons.push(format!(
            "{id} is not routed to the panel; a panel verdict needs a panel-routed finding"
        )),
        "panel" | "audit" | "" => {}
        "orchestrator" if settle_refute(finding, by, verdict) => {}
        _ if panel_routed => reasons.push(format!(
            "{id} is routed to the panel; only panel seats and the audit give its verdict, not {by:?}"
        )),
        _ => {}
    }
    if row.contains_key("severity") && finding.kind != Kind::Defect {
        reasons.push(format!(
            "`severity` reassesses a defect; {id} is {}",
            finding.kind.as_str()
        ));
    }
    if by == "checker" {
        match verdict {
            "plausible" => {
                reasons.push("a checker returns confirmed, unsettled or refuted".to_string());
            }
            "refuted" => match checker_may_refute(store, finding, mechanical) {
                Ok(true) => {}
                Ok(false) => reasons.push(format!(
                    "a checker may refute only a row a sweeper wrote or a cleanup under a mechanical lens; {id} is a {} under lens {:?} from cell {}, which is not a {SWEEPER} cell",
                    finding.kind.as_str(),
                    finding.lens,
                    finding.cell
                )),
                Err(err) => reasons.push(format!(
                    "run {}'s catalogue, which says whether lens {:?} is mechanical, could not be read: {err}",
                    finding.run, finding.lens
                )),
            },
            _ => {}
        }
    }
    let unblocks = fields::unblocks(row);
    let mut rest = toml::map::Map::new();
    if unblocks {
        rest.insert("unblocks".into(), toml::Value::Boolean(true));
        rest.insert(
            "fix_sketch".into(),
            toml::Value::String(text("fix_sketch").to_string()),
        );
    }
    let record = Verdict {
        finding: id.to_string(),
        run: finding.run.clone(),
        by: by.to_string(),
        seat,
        verdict: verdict.to_string(),
        severity: text("severity").to_string(),
        citation: text("citation").to_string(),
        rationale: text("rationale").to_string(),
        rest,
    };
    if unblocks {
        if by != "verifier" {
            reasons.push(format!(
                "`unblocks` answers a blocked finding from the verifier, not {by:?}"
            ));
        }
        if verdict == "refuted" {
            reasons.push(
                "a refuted finding has no block to answer; `unblocks` needs a standing verdict"
                    .to_string(),
            );
        }
        // A replay finds the block it cleared already gone.
        if fields::blocked_on(finding).is_none() && !store.verdicts.contains(&record) {
            reasons.push(format!(
                "{id} is not blocked; `unblocks` answers a finding with `blocked_on`"
            ));
        }
    }
    if !reasons.is_empty() {
        return Err(reasons);
    }

    store.upsert_verdict(record);

    let reroute = verdict == "unsettled";
    let decided = decide(store, index, by, verdict);
    let finding = &mut store.findings[index];
    if input.strike_same_as {
        finding.same_as.clear();
    }
    if reroute {
        finding.route = Some(Route::Verifier);
    }
    if unblocks {
        if let Some(block) = fields::blocked_on(finding) {
            finding.rest.insert(
                "unblocked_from".into(),
                toml::Value::String(block.as_str().into()),
            );
        }
        fields::clear_block(finding, &[]);
        let sketch = toml::Value::String(text("fix_sketch").to_string());
        finding.rest.insert("fix_sketch".into(), sketch);
        finding.rest.insert(
            "unblocked_by".into(),
            toml::Value::String("verifier".into()),
        );
    }
    if !super::resolve::awaits_resolution(finding) && finding.status().decided_by_verdict() {
        finding.set_status(decided, &[]);
        if decided == FindingStatus::Open
            && let Some(slug) = slug
        {
            let mine = verdicts_of(&store.verdicts, id);
            // A target that does not parse leaves the tier absent; the verdict still lands.
            let _ = super::tier::stamp(&mut store.findings[index], slug, &mine);
        }
    }

    let mut entry = json!({"finding": id, "verdict": verdict});
    if reroute {
        entry["reroute"] = json!(Route::Verifier.as_str());
    }
    if unblocks {
        entry["unblocks"] = json!(true);
        entry["fix_sketch"] = json!(text("fix_sketch"));
    }
    Ok(entry)
}

/// Records one `orchestrator` verdict on `finding` through the checks and
/// status decision `review verdict` applies; `Err` carries the refusals.
pub(super) fn orchestrator_verdict(
    store: &mut Store,
    finding: &str,
    verdict: &str,
    citation: &str,
    rationale: &str,
    slug: Option<&str>,
) -> std::result::Result<JsonValue, Vec<String>> {
    let row = Map::from_iter([
        ("finding".to_string(), json!(finding)),
        ("by".to_string(), json!("orchestrator")),
        ("verdict".to_string(), json!(verdict)),
        ("citation".to_string(), json!(citation)),
        ("rationale".to_string(), json!(rationale)),
    ]);
    let input = Input {
        line: 1,
        row,
        strike_same_as: false,
    };
    apply_one(store, &input, slug, &Mechanical::new())
}

fn written_by_sweeper(store: &Store, cell: &str) -> bool {
    store
        .cells
        .iter()
        .any(|c| c.id == cell && c.agent == SWEEPER)
}

/// Per run id, the ids of its catalogue's mechanical lenses for the run's
/// family, or why the catalogue could not be read.
type Mechanical = BTreeMap<String, std::result::Result<Vec<String>, String>>;

/// The mechanical lenses of each run that a checker's `refuted` on a cleanup
/// row outside a sweeper cell needs; no other verdict reads a catalogue.
fn mechanical_by_run(store: &Store, inputs: &[Input]) -> Result<Mechanical> {
    let mut mechanical = Mechanical::new();
    let mut root = None;
    for input in inputs {
        let text = |key: &str| input.row.get(key).and_then(JsonValue::as_str);
        if text("by") != Some("checker") || text("verdict") != Some("refuted") {
            continue;
        }
        let Some(finding) = store
            .findings
            .iter()
            .find(|f| Some(f.id.as_str()) == text("finding"))
        else {
            continue;
        };
        if finding.kind != Kind::Cleanup
            || written_by_sweeper(store, &finding.cell)
            || mechanical.contains_key(&finding.run)
        {
            continue;
        }
        let Some(run) = store.runs.iter().find(|r| r.id == finding.run) else {
            continue;
        };
        let root = match &root {
            Some(root) => root,
            None => root.insert(repo_or_cwd_root()?),
        };
        let lenses = run_catalogue(root, run)
            .map(|catalogue| catalogue.mechanical_lenses(run.family))
            .map_err(|err| format!("{err:#}"));
        mechanical.insert(run.id.clone(), lenses);
    }
    Ok(mechanical)
}

/// Whether a checker may refute `finding`: a sweeper cell wrote it, or it is
/// a cleanup under one of its run's mechanical lenses. `Err` carries the
/// catalogue failure that left the second question unanswered.
fn checker_may_refute(
    store: &Store,
    finding: &Finding,
    mechanical: &Mechanical,
) -> std::result::Result<bool, String> {
    if written_by_sweeper(store, &finding.cell) {
        return Ok(true);
    }
    if finding.kind != Kind::Cleanup {
        return Ok(false);
    }
    match mechanical.get(&finding.run) {
        Some(Ok(lenses)) => Ok(lenses.contains(&finding.lens)),
        Some(Err(err)) => Err(err.clone()),
        None => Ok(false),
    }
}

/// Whether an `orchestrator` verdict is a settle task's refutation: the only
/// call the orchestrator makes on a finding blocked on evidence.
pub(super) fn settle_refute(finding: &Finding, by: &str, verdict: &str) -> bool {
    by == "orchestrator"
        && verdict == "refuted"
        && fields::blocked_on(finding) == Some(fields::BlockedOn::Evidence)
}

/// The status the verdict just written gives its finding. An audit verdict,
/// and a settle refute, decides at once on any route; a checker's `unsettled` leaves the finding
/// for the verifier; every other verdict decides through [`settle`].
fn decide(store: &Store, index: usize, by: &str, verdict: &str) -> FindingStatus {
    let finding = &store.findings[index];
    let settled = match (by, verdict) {
        ("audit", _) => Some(verdict),
        _ if settle_refute(finding, by, verdict) => Some(verdict),
        (_, "unsettled") => None,
        _ => {
            let mine = verdicts_of(&store.verdicts, &finding.id);
            settle(finding.route, &mine, |_| true).map(|s| s.verdict)
        }
    };
    match settled {
        Some("refuted") => FindingStatus::Refuted,
        Some(_) => FindingStatus::Open,
        None => FindingStatus::Unverified,
    }
}

/// A finding's settled call — `confirmed`, `plausible` or `refuted` — and the
/// positions, in the verdicts it was settled from, of those that made it.
pub(crate) struct Settled<'v> {
    pub(crate) verdict: &'v str,
    pub(crate) deciding: Vec<usize>,
}

/// The verdicts on `finding`, in the order they are stored.
pub(super) fn verdicts_of<'v>(verdicts: &'v [Verdict], finding: &str) -> Vec<&'v Verdict> {
    verdicts.iter().filter(|v| v.finding == finding).collect()
}

/// Settles a finding from its verdicts in store order, the one rule
/// `review verdict`, `review resolve`, `review stats`, the audit sample of
/// `review digest` and the hold of `review schedule --all` share. A panel-routed
/// finding settles on its panel seats alone, each by its latest vote, so
/// copied or repeated rows never make a second seat: two non-refuted seats
/// stand it (`confirmed` when two confirm, else `plausible`), two refuting
/// seats refute it. Any other route takes the latest non-panel verdict that
/// `counts` admits and that is not `unsettled`. `None` is undecided.
pub(crate) fn settle<'v>(
    route: Option<Route>,
    verdicts: &[&'v Verdict],
    counts: impl Fn(&Verdict) -> bool,
) -> Option<Settled<'v>> {
    if route == Some(Route::Panel) {
        let mut seats: Vec<(Option<u32>, usize)> = Vec::new();
        for (k, vote) in verdicts.iter().enumerate().filter(|(_, v)| v.by == "panel") {
            seats.retain(|(seat, _)| *seat != vote.seat);
            seats.push((vote.seat, k));
        }
        let deciding: Vec<usize> = seats.iter().map(|&(_, k)| k).collect();
        let count = |pred: &dyn Fn(&str) -> bool| {
            deciding
                .iter()
                .filter(|&&k| pred(&verdicts[k].verdict))
                .count()
        };
        let refuting = count(&|v| v == "refuted");
        let verdict = if deciding.len() - refuting >= 2 {
            if count(&|v| v == "confirmed") >= 2 {
                "confirmed"
            } else {
                "plausible"
            }
        } else if refuting >= 2 {
            "refuted"
        } else {
            return None;
        };
        return Some(Settled { verdict, deciding });
    }
    let (k, latest) = verdicts
        .iter()
        .enumerate()
        .rfind(|(_, v)| v.by != "panel" && v.verdict != "unsettled" && counts(v))?;
    Some(Settled {
        verdict: latest.verdict.as_str(),
        deciding: vec![k],
    })
}

/// Verdict authors whose call is the one an audit can overturn.
const VERIFYING: &[&str] = &["verifier", "panel", "checker"];

/// The verifying side's decision on a finding, `true` when refuted, and the
/// verdict that decided it, the latest deciding seat on a panel. It is settled
/// by [`settle`] counting only verifying authors, so the audit never judges its
/// own call. `None` is undecided.
pub(super) fn deciding_verifier<'v>(
    route: Option<Route>,
    verdicts: &[&'v Verdict],
) -> Option<(bool, &'v Verdict)> {
    let settled = settle(route, verdicts, |v| VERIFYING.contains(&v.by.as_str()))?;
    let &last = settled.deciding.last()?;
    Some((settled.verdict == "refuted", verdicts[last]))
}

/// The verifying call an audit judges: a defect's call by its outcome, a
/// cleanup only when a checker decided it, since those are the classes the
/// audit's per-class floors are read for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AuditClass {
    ConfirmedDefect,
    RefutedDefect,
    CheckedCleanup,
    Other,
}

impl AuditClass {
    pub(super) const ALL: [Self; 4] = [
        Self::ConfirmedDefect,
        Self::RefutedDefect,
        Self::CheckedCleanup,
        Self::Other,
    ];

    /// The class of a finding of `kind` from its verdicts in store order.
    pub(super) fn of(kind: Kind, route: Option<Route>, verdicts: &[&Verdict]) -> Self {
        let Some((refuted, deciding)) = deciding_verifier(route, verdicts) else {
            return Self::Other;
        };
        match kind {
            Kind::Defect if refuted => Self::RefutedDefect,
            Kind::Defect => Self::ConfirmedDefect,
            Kind::Cleanup if deciding.by == "checker" => Self::CheckedCleanup,
            _ => Self::Other,
        }
    }

    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::ConfirmedDefect => "confirmed_defect",
            Self::RefutedDefect => "refuted_defect",
            Self::CheckedCleanup => "checked_cleanup",
            Self::Other => "other",
        }
    }
}
