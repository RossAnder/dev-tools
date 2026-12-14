//! `review stats` — per-lens, per-probe and per-run rates; resolves its own
//! stores because `--all` spans every one.
//!
//! Read-only throughout: `--outcomes` joins v1 rows through `v2_ref` with
//! `sync-v1`'s mapping without writing either side. A lens's bound content
//! hashes are a column, never a grouping key. A probe cell carries no tag
//! field; its `reason` opens with `nearest <tag>:`, and a probe without one
//! groups under `untagged`. Calibration exemplars come only from user
//! dismissals, v1 wontfix reasons and audit overturns, so a verifier's own
//! refutation never teaches a finder anything. `--plan-outcomes` derives a
//! plan finding's disposition from `tier`, status, `applied` and `addressed`, so it needs
//! no status of its own. `--apply` is the native counterpart of `--outcomes`:
//! it reads a finding's apply link, its `reopen_reason`, its block and settle
//! fields and the store's reproductions, and opens no v1 ledger. `--yield`
//! credits a repeat or context-free arm only with a same-run identity cluster
//! no verified first-pass row belongs to.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::Args;
use serde_json::{Value as JsonValue, json};

use super::cells::PathSet;
use super::fields::{
    self, BlockedOn, CellStatus, Family, FindingStatus, Kind, ReproduceVerdict, Route,
};
use super::invalid;
use super::reconcile::REOPEN_PREFIX;
use super::store::{self, Cell, Finding, Store, Verdict};
use super::sync::{SYNC_REASON_PREFIX, V1Outcome, ledger_paths, linked_rows};
use super::tier::Tier;
use super::verdict::{settle, settle_refute};
use crate::cli::ReadIntegrityArgs;
use crate::convert::decode_json_text;
use crate::io::{relativise_under, repo_or_cwd_root};

#[derive(Args)]
pub(crate) struct ReviewStatsArgs {
    #[command(flatten)]
    pub(crate) store: ReviewStatsStore,
    #[arg(long = "family", value_name = "FAMILY", help = "code|perf|plan")]
    pub(crate) family: Option<String>,
    #[arg(
        long = "by",
        value_name = "AXIS",
        help = "lens|probe|run|model; `model` groups audit overturns by the verifying role's model in the run's `models`"
    )]
    pub(crate) by: Option<String>,
    #[arg(
        long = "plan-outcomes",
        help = "Per plan run of a flow: tier by disposition, user-veto rate, edit growth, re-check yield and cost"
    )]
    pub(crate) plan_outcomes: bool,
    #[arg(
        long = "outcomes",
        help = "Join exported findings to their v1 status through `v2_ref`"
    )]
    pub(crate) outcomes: bool,
    #[arg(
        long = "apply",
        help = "Natively applied findings per lens and kind (scheduled, resolved, reopened) and reproductions by verdict, from the store alone"
    )]
    pub(crate) apply: bool,
    #[arg(
        long = "escapes",
        help = "Count findings minted where an earlier run's cell sealed `covered`"
    )]
    pub(crate) escapes: bool,
    #[arg(
        long = "yield",
        help = "Per run and pooled per depth: cells, findings, verified, unique, applied and scheduled for the first-pass, repeat and context-free arms"
    )]
    pub(crate) yields: bool,
    #[arg(
        long = "calibration",
        help = "Exemplars from user dismissals, v1 wontfix reasons and audit overturns"
    )]
    pub(crate) calibration: bool,
    #[arg(
        long = "exemplars",
        value_name = "N",
        requires = "calibration",
        help = "Exemplars per area"
    )]
    pub(crate) exemplars: Option<usize>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

/// `review stats`'s store choice, which adds `--all`.
#[derive(Args, Clone)]
#[command(next_help_heading = "Store")]
#[group(required = true, multiple = false)]
pub(crate) struct ReviewStatsStore {
    #[arg(long = "slug", value_name = "SLUG", help = "Flow whose store is read")]
    pub(crate) slug: Option<String>,
    #[arg(
        long = "scope",
        value_name = "SCOPE",
        help = "Flow-less store `.claude/review-v2/<SCOPE>.toml`"
    )]
    pub(crate) scope: Option<String>,
    #[arg(long = "all", help = "Every flow store and every flow-less store")]
    pub(crate) all: bool,
}

/// Resolves its own stores, since `--all` spans every one.
impl super::Verb for ReviewStatsArgs {
    fn run(self) -> Result<()> {
        run(self)
    }
}

const PROBE_PREFIX: &str = "probe:";
const UNTAGGED: &str = "untagged";
const DEFAULT_EXEMPLARS: usize = 5;
/// Verdict authors whose call is the one an audit can overturn.
const VERIFYING: &[&str] = &["verifier", "panel", "checker"];

/// The model of a run whose `models` names none for the verifying role.
const UNKNOWN_MODEL: &str = "unknown";
/// The tier key of a plan finding that never settled open in flow mode.
const UNTIERED: &str = "none";

/// What `review stats --by` accepts, in the order [`Axis`] declares them.
pub(crate) const AXES: &[&str] = &["lens", "probe", "run", "model"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Axis {
    Lens,
    Probe,
    Run,
    Model,
}

impl Axis {
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "lens" => Some(Self::Lens),
            "probe" => Some(Self::Probe),
            "run" => Some(Self::Run),
            "model" => Some(Self::Model),
            _ => None,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Lens => "lens",
            Self::Probe => "probe",
            Self::Run => "run",
            Self::Model => "model",
        }
    }
}

/// One store as read, with the slug or scope its default v1 ledgers hang off.
struct Loaded {
    /// Repo-relative with `/`, the label every row carries under `--all`.
    label: String,
    path: PathBuf,
    slug: Option<String>,
    scope: Option<String>,
    store: Store,
}

pub(crate) fn run(args: ReviewStatsArgs) -> Result<()> {
    let axis =
        match args.by.as_deref() {
            None => None,
            Some(raw) => Some(Axis::parse(raw).ok_or_else(|| {
                invalid(format!("--by {raw:?} is not one of {}", AXES.join(", ")))
            })?),
        };
    if args.plan_outcomes && args.store.scope.is_some() {
        return Err(invalid(
            "review stats --plan-outcomes reads a flow's plan runs, so name the flow with --slug, or pass --all",
        ));
    }
    let family =
        match args.family.as_deref() {
            None => None,
            Some(raw) => Some(Family::parse(raw).ok_or_else(|| {
                invalid(format!("--family {raw:?} is not one of code, perf, plan"))
            })?),
        };
    let root = repo_or_cwd_root()?;
    let stores = load_stores(&root, &args)?;
    let view = View::new(&stores, family);

    let mut out = json!({
        "ok": true,
        "stores": stores.iter().map(|s| s.label.clone()).collect::<Vec<_>>(),
    });
    let sections = args.outcomes
        || args.apply
        || args.escapes
        || args.yields
        || args.calibration
        || args.plan_outcomes;
    if axis.is_some() || !sections {
        let axis = axis.unwrap_or(Axis::Lens);
        out["by"] = json!(axis.as_str());
        out["rows"] = JsonValue::Array(group(&view, axis));
    }
    let mut linked = None;
    if args.outcomes || args.calibration {
        linked = Some(v1_links(&root, &view)?);
    }
    if args.outcomes {
        out["outcomes"] = outcomes(&view, linked.as_deref().unwrap_or_default());
    }
    if args.apply {
        out["apply"] = apply_outcomes(&view);
    }
    if args.escapes {
        out["escapes"] = escapes(&view);
    }
    if args.yields {
        out["yield"] = yields(&view);
    }
    if args.calibration {
        let n = args.exemplars.unwrap_or(DEFAULT_EXEMPLARS);
        out["calibration"] = calibration(&view, linked.as_deref().unwrap_or_default(), n);
    }
    if args.plan_outcomes {
        out["plan_outcomes"] =
            plan_outcomes(&View::new(&stores, Some(Family::Plan)), first_approval);
    }
    crate::output::print_json_line(&out)
}

/// A store path with the slug or scope it was found under.
type Candidate = (PathBuf, Option<String>, Option<String>);

fn load_stores(root: &Path, args: &ReviewStatsArgs) -> Result<Vec<Loaded>> {
    let picked = &args.store;
    let candidates: Vec<Candidate> = if picked.all {
        all_store_paths(root)?
    } else {
        let target = store::resolve(picked.slug.as_deref(), picked.scope.as_deref())?;
        if args.integrity.strict_read {
            store::require(&target.path)?;
        }
        vec![(target.path, picked.slug.clone(), picked.scope.clone())]
    };
    let mut loaded = Vec::new();
    for (path, slug, scope) in candidates {
        // A store no run has written yet reads as empty, as `sync-v1` treats it.
        if !path.is_file() {
            continue;
        }
        let store = store::load(&path, &args.integrity)?;
        loaded.push(Loaded {
            label: relativise_under(root, &path)
                .unwrap_or_else(|| path.to_string_lossy().replace('\\', "/")),
            path,
            slug,
            scope,
            store,
        });
    }
    Ok(loaded)
}

/// `.claude/flows/*/review-v2.toml` then `.claude/review-v2/*.toml`, each in
/// name order so `--all` output is stable.
fn all_store_paths(root: &Path) -> Result<Vec<Candidate>> {
    let claude = root.join(".claude");
    let mut out = Vec::new();
    for dir in sorted_entries(&claude.join("flows"))? {
        let path = dir.join(crate::layout::REVIEW_STORE_FILE);
        let slug = dir.file_name().map(|n| n.to_string_lossy().into_owned());
        if path.is_file() && slug.as_deref().is_some_and(valid_name) {
            out.push((path, slug, None));
        }
    }
    for path in sorted_entries(&claude.join(crate::layout::REVIEW_SCOPE_DIR))? {
        let is_toml = path.extension().is_some_and(|e| e == "toml");
        let scope = path.file_stem().map(|n| n.to_string_lossy().into_owned());
        if is_toml && path.is_file() && scope.as_deref().is_some_and(valid_name) {
            out.push((path, None, scope));
        }
    }
    Ok(out)
}

/// A slug or scope the single-store resolver would also accept, so `--all`
/// never derives a v1 ledger path from a name `--slug` would refuse.
fn valid_name(name: &str) -> bool {
    crate::flow::validate_slug(name).is_ok()
}

fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut entries = std::fs::read_dir(dir)?
        .map(|e| e.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    entries.sort();
    Ok(entries)
}

/// The rows `stats` counts, filtered by `--family`, with each store's
/// verdicts indexed by finding.
struct View<'a> {
    stores: Vec<StoreView<'a>>,
}

struct StoreView<'a> {
    loaded: &'a Loaded,
    runs: Vec<&'a store::Run>,
    cells: Vec<&'a Cell>,
    /// Superseded rows were replaced by their cell's resubmission and are
    /// not output.
    findings: Vec<&'a Finding>,
    verdicts: BTreeMap<&'a str, Vec<&'a Verdict>>,
}

impl<'a> View<'a> {
    fn new(stores: &'a [Loaded], family: Option<Family>) -> Self {
        let stores = stores
            .iter()
            .map(|loaded| {
                let s = &loaded.store;
                let keep = |f: Family| family.is_none_or(|want| want == f);
                let runs: Vec<&store::Run> = s.runs.iter().filter(|r| keep(r.family)).collect();
                let run_ids: BTreeSet<&str> = runs.iter().map(|r| r.id.as_str()).collect();
                let cells = s
                    .cells
                    .iter()
                    .filter(|c| run_ids.contains(c.run.as_str()))
                    .collect();
                let findings = s
                    .findings
                    .iter()
                    .filter(|f| keep(f.family) && f.status() != FindingStatus::Superseded)
                    .collect();
                let mut verdicts: BTreeMap<&str, Vec<&Verdict>> = BTreeMap::new();
                for v in &s.verdicts {
                    verdicts.entry(v.finding.as_str()).or_default().push(v);
                }
                StoreView {
                    loaded,
                    runs,
                    cells,
                    findings,
                    verdicts,
                }
            })
            .collect();
        Self { stores }
    }
}

impl StoreView<'_> {
    fn verdicts_of(&self, finding: &str) -> &[&Verdict] {
        self.verdicts.get(finding).map_or(&[], Vec::as_slice)
    }

    fn run_key(&self, run: &str) -> String {
        format!("{}#{run}", self.loaded.label)
    }
}

/// The verifying side's decision on a finding: `Some(true)` refuted,
/// `Some(false)` standing, `None` undecided. It is settled by the rule
/// `review verdict` applies, counting only verifying authors, so the audit
/// never judges its own call.
fn verifier_call(route: Option<Route>, verdicts: &[&Verdict]) -> Option<bool> {
    deciding_verifier(route, verdicts).map(|(refuted, _)| refuted)
}

/// [`verifier_call`] with the verdict that decided it, the latest deciding
/// seat on a panel.
fn deciding_verifier<'v>(
    route: Option<Route>,
    verdicts: &[&'v Verdict],
) -> Option<(bool, &'v Verdict)> {
    let settled = settle(route, verdicts, |v| VERIFYING.contains(&v.by.as_str()))?;
    let &last = settled.deciding.last()?;
    Some((settled.verdict == "refuted", verdicts[last]))
}

/// Whether the latest audit verdict judged a decided verifying call, and that
/// verdict when it overturned the call.
fn overturn<'v>(route: Option<Route>, verdicts: &[&'v Verdict]) -> (bool, Option<&'v Verdict>) {
    let audit = verdicts
        .iter()
        .rev()
        .find(|v| v.by == "audit" && v.verdict != "unsettled")
        .copied();
    match (audit, verifier_call(route, verdicts)) {
        (Some(audit), Some(refuted)) => {
            let overturned = (audit.verdict == "refuted") != refuted;
            (true, overturned.then_some(audit))
        }
        _ => (false, None),
    }
}

/// The verifying call an audit judged: a defect's call by its outcome, a
/// cleanup only when a checker decided it, since those are the classes the
/// audit's per-class floors are read for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuditClass {
    ConfirmedDefect,
    RefutedDefect,
    CheckedCleanup,
    Other,
}

impl AuditClass {
    const ALL: [Self; 4] = [
        Self::ConfirmedDefect,
        Self::RefutedDefect,
        Self::CheckedCleanup,
        Self::Other,
    ];

    fn of(kind: Kind, refuted: bool, by: &str) -> Self {
        match kind {
            Kind::Defect if refuted => Self::RefutedDefect,
            Kind::Defect => Self::ConfirmedDefect,
            Kind::Cleanup if by == "checker" => Self::CheckedCleanup,
            _ => Self::Other,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::ConfirmedDefect => "confirmed_defect",
            Self::RefutedDefect => "refuted_defect",
            Self::CheckedCleanup => "checked_cleanup",
            Self::Other => "other",
        }
    }
}

/// Audited rows and their overturns, in total and per [`AuditClass`].
#[derive(Default)]
struct AuditTally {
    audited: usize,
    overturned: usize,
    /// `(audited, overturned)` indexed by [`AuditClass`].
    classes: [(usize, usize); AuditClass::ALL.len()],
}

impl AuditTally {
    fn add(&mut self, finding: &Finding, verdicts: &[&Verdict]) {
        let (audited, overturned) = overturn(finding.route, verdicts);
        if !audited {
            return;
        }
        let overturned = usize::from(overturned.is_some());
        self.audited += 1;
        self.overturned += overturned;
        let class = deciding_verifier(finding.route, verdicts)
            .map_or(AuditClass::Other, |(refuted, deciding)| {
                AuditClass::of(finding.kind, refuted, &deciding.by)
            });
        let slot = &mut self.classes[class as usize];
        slot.0 += 1;
        slot.1 += overturned;
    }

    /// Sets `audited`, `overturned`, `audit_overturn_rate` and
    /// `audit_classes` on `row`.
    fn write(&self, row: &mut JsonValue) {
        row["audited"] = json!(self.audited);
        row["overturned"] = json!(self.overturned);
        row["audit_overturn_rate"] = rate(self.overturned, self.audited);
        let classes: serde_json::Map<String, JsonValue> = AuditClass::ALL
            .iter()
            .map(|&class| {
                let (audited, overturned) = self.classes[class as usize];
                let entry = json!({
                    "audited": audited,
                    "overturned": overturned,
                    "rate": rate(overturned, audited),
                });
                (class.as_str().to_string(), entry)
            })
            .collect();
        row["audit_classes"] = JsonValue::Object(classes);
    }
}

fn user_dismissal(finding: &Finding) -> Option<&str> {
    if finding.status() != FindingStatus::Dismissed {
        return None;
    }
    let reason = finding.text("dismiss_reason").unwrap_or_default();
    (!reason.starts_with(SYNC_REASON_PREFIX)).then_some(reason)
}

#[derive(Default)]
struct Tally {
    runs: BTreeSet<String>,
    families: BTreeSet<&'static str>,
    hashes: BTreeSet<String>,
    probes: BTreeSet<String>,
    cells: usize,
    cell_status: BTreeMap<CellStatus, usize>,
    waived_runs: BTreeSet<String>,
    kinds: [usize; Kind::ALL.len()],
    verified: usize,
    refuted: usize,
    audit: AuditTally,
    dismissed: usize,
}

impl Tally {
    fn add_cell(&mut self, sv: &StoreView, cell: &Cell, concern: Option<&str>) {
        self.runs.insert(sv.run_key(&cell.run));
        self.cells += 1;
        *self.cell_status.entry(cell.status).or_default() += 1;
        for b in &cell.bound {
            if concern.is_none_or(|c| c == b.concern) && !b.hash.is_empty() {
                self.hashes.insert(b.hash.clone());
            }
        }
        if let Some(run) = sv.runs.iter().find(|r| r.id == cell.run) {
            self.families.insert(run.family.as_str());
        }
    }

    fn add_finding(&mut self, sv: &StoreView, finding: &Finding) {
        self.families.insert(finding.family.as_str());
        self.kinds[finding.kind as usize] += 1;
        let verdicts = sv.verdicts_of(&finding.id);
        if let Some(refuted) = verifier_call(finding.route, verdicts) {
            self.verified += 1;
            self.refuted += usize::from(refuted);
        }
        self.audit.add(finding, verdicts);
        self.dismissed += usize::from(user_dismissal(finding).is_some());
    }

    fn findings(&self) -> usize {
        self.kinds.iter().sum()
    }

    fn status(&self, status: CellStatus) -> usize {
        self.cell_status.get(&status).copied().unwrap_or(0)
    }

    fn to_json(&self, axis: Axis, key: &str) -> JsonValue {
        let findings: serde_json::Map<String, JsonValue> = Kind::ALL
            .iter()
            .map(|&kind| (kind.as_str().to_string(), json!(self.kinds[kind as usize])))
            .collect();
        let mut row = json!({
            "key": key,
            "families": self.families,
            "runs": self.runs.len(),
            "cells": self.cells,
            "findings": findings,
            "yield_per_cell": rate(self.findings(), self.cells),
            "verified": self.verified,
            "refuted": self.refuted,
            "refute_rate": rate(self.refuted, self.verified),
            "dismissed": self.dismissed,
            "dismissal_rate": rate(self.dismissed, self.findings()),
            "thin": self.status(CellStatus::Thin),
            "uncovered": self.status(CellStatus::Uncovered),
            "uncovered_rate": rate(self.status(CellStatus::Uncovered), self.cells),
        });
        self.audit.write(&mut row);
        match axis {
            Axis::Lens => {
                row["hashes"] = json!(self.hashes);
                let considered = self.runs.union(&self.waived_runs).count();
                row["waived"] = json!(self.waived_runs.len());
                row["waiver_rate"] = rate(self.waived_runs.len(), considered);
            }
            Axis::Probe => row["probes"] = json!(self.probes),
            Axis::Run | Axis::Model => {}
        }
        row
    }
}

fn rate(part: usize, whole: usize) -> JsonValue {
    if whole == 0 {
        return JsonValue::Null;
    }
    #[allow(
        clippy::cast_precision_loss,
        reason = "store row counts are far below f64's exact-integer range"
    )]
    let raw = part as f64 / whole as f64;
    json!((raw * 1000.0).round() / 1000.0)
}

fn group(view: &View, axis: Axis) -> Vec<JsonValue> {
    match axis {
        Axis::Lens => by_lens(view),
        Axis::Probe => by_probe(view),
        Axis::Run => by_run(view),
        Axis::Model => by_model(view),
    }
}

/// The `models` key naming the model a verifying author ran on; panel seats
/// are verifiers.
fn model_role(by: &str) -> &'static str {
    if by == "checker" {
        "checker"
    } else {
        "verifier"
    }
}

/// The model `run`'s `models` records for `role`, else [`UNKNOWN_MODEL`].
fn run_model(store: &Store, run: &str, role: &str) -> String {
    store
        .runs
        .iter()
        .find(|r| r.id == run)
        .and_then(|r| r.rest.get("models"))
        .and_then(toml::Value::as_table)
        .and_then(|models| models.get(role))
        .and_then(toml::Value::as_str)
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or(UNKNOWN_MODEL)
        .to_string()
}

/// Verified findings and their audit overturns per model of the verifying
/// call, read from the `models` of the run its deciding verdict was written
/// in, so the audit's own model never decides the group.
fn by_model(view: &View) -> Vec<JsonValue> {
    #[derive(Default)]
    struct ModelTally {
        roles: BTreeSet<&'static str>,
        runs: BTreeSet<String>,
        verified: usize,
        refuted: usize,
        audit: AuditTally,
    }
    let mut tallies: BTreeMap<String, ModelTally> = BTreeMap::new();
    for sv in &view.stores {
        for finding in &sv.findings {
            let verdicts = sv.verdicts_of(&finding.id);
            let Some((refuted, deciding)) = deciding_verifier(finding.route, verdicts) else {
                continue;
            };
            let run = if deciding.run.is_empty() {
                &finding.run
            } else {
                &deciding.run
            };
            let role = model_role(&deciding.by);
            let tally = tallies
                .entry(run_model(&sv.loaded.store, run, role))
                .or_default();
            tally.roles.insert(role);
            tally.runs.insert(sv.run_key(run));
            tally.verified += 1;
            tally.refuted += usize::from(refuted);
            tally.audit.add(finding, verdicts);
        }
    }
    tallies
        .iter()
        .map(|(model, t)| {
            let mut row = json!({
                "key": model,
                "roles": t.roles,
                "runs": t.runs.len(),
                "verified": t.verified,
                "refuted": t.refuted,
                "refute_rate": rate(t.refuted, t.verified),
            });
            t.audit.write(&mut row);
            row
        })
        .collect()
}

fn by_lens(view: &View) -> Vec<JsonValue> {
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    for sv in &view.stores {
        for cell in &sv.cells {
            for concern in cell
                .concerns
                .iter()
                .filter(|c| !c.starts_with(PROBE_PREFIX))
            {
                tallies
                    .entry(concern.clone())
                    .or_default()
                    .add_cell(sv, cell, Some(concern));
            }
        }
        for finding in &sv.findings {
            if !finding.lens.is_empty() && !finding.lens.starts_with(PROBE_PREFIX) {
                tallies
                    .entry(finding.lens.clone())
                    .or_default()
                    .add_finding(sv, finding);
            }
        }
        for run in &sv.runs {
            for waiver in run.waivers.iter().filter(|w| !w.concern.is_empty()) {
                tallies
                    .entry(waiver.concern.clone())
                    .or_default()
                    .waived_runs
                    .insert(sv.run_key(&run.id));
            }
        }
    }
    tallies
        .iter()
        .map(|(key, t)| t.to_json(Axis::Lens, key))
        .collect()
}

/// The concern tag a probe cell's `reason` opens with, `nearest <tag>:`. A
/// `project:` tag holds a colon of its own, so the tag ends at the first
/// colon followed by whitespace or the end of the text.
fn probe_tag(reason: &str) -> Option<&str> {
    let rest = reason.trim_start().strip_prefix("nearest ")?;
    let tag = match rest.split_once(": ") {
        Some((tag, _)) => tag,
        None => rest.trim_end().strip_suffix(':')?,
    };
    let tag = tag.trim();
    (!tag.is_empty() && !tag.contains(char::is_whitespace)).then_some(tag)
}

fn by_probe(view: &View) -> Vec<JsonValue> {
    let mut tallies: BTreeMap<String, Tally> = BTreeMap::new();
    for sv in &view.stores {
        let mut cell_tags: BTreeMap<&str, String> = BTreeMap::new();
        for cell in &sv.cells {
            let Some(probe) = cell.concerns.iter().find(|c| c.starts_with(PROBE_PREFIX)) else {
                continue;
            };
            let tag = probe_tag(&cell.reason).unwrap_or(UNTAGGED).to_string();
            let tally = tallies.entry(tag.clone()).or_default();
            tally.add_cell(sv, cell, None);
            tally.probes.insert(probe.clone());
            cell_tags.insert(cell.id.as_str(), tag);
        }
        for finding in &sv.findings {
            if let Some(tag) = cell_tags.get(finding.cell.as_str()) {
                tallies
                    .entry(tag.clone())
                    .or_default()
                    .add_finding(sv, finding);
            }
        }
    }
    tallies
        .iter()
        .map(|(key, t)| t.to_json(Axis::Probe, key))
        .collect()
}

fn by_run(view: &View) -> Vec<JsonValue> {
    let mut rows = Vec::new();
    for sv in &view.stores {
        for run in &sv.runs {
            let mut tally = Tally::default();
            tally.runs.insert(sv.run_key(&run.id));
            tally.families.insert(run.family.as_str());
            for cell in sv.cells.iter().filter(|c| c.run == run.id) {
                tally.add_cell(sv, cell, None);
            }
            for finding in sv.findings.iter().filter(|f| f.run == run.id) {
                tally.add_finding(sv, finding);
            }
            let mut row = tally.to_json(Axis::Run, &run.id);
            let waived_concerns = run.waivers.iter().filter(|w| !w.concern.is_empty()).count();
            row["store"] = json!(sv.loaded.label);
            row["command"] = json!(run.command);
            row["depth"] = json!(run.depth.as_str());
            row["started"] = json!(run.started);
            row["finished"] = json!(run.finished);
            row["waves"] = json!(store::run_waves(sv.cells.iter().copied(), &run.id));
            row["agents"] = json!(run.agents);
            row["waivers"] = json!({
                "concerns": waived_concerns,
                "files": run.waivers.len() - waived_concerns,
            });
            row["ceiling_overrides"] = ceiling_overrides(run);
            rows.push(row);
        }
    }
    rows
}

/// How many waves the user let past the run's ceiling, and by how many cells
/// in all: each entry's `planned + added - ceiling`.
fn ceiling_overrides(run: &store::Run) -> JsonValue {
    let entries: Vec<&toml::Table> = run
        .rest
        .get("ceiling_overrides")
        .and_then(toml::Value::as_array)
        .map(|list| list.iter().filter_map(toml::Value::as_table).collect())
        .unwrap_or_default();
    let int =
        |t: &toml::Table, key: &str| t.get(key).and_then(toml::Value::as_integer).unwrap_or(0);
    let over: i64 = entries
        .iter()
        .map(|e| {
            int(e, "planned")
                .saturating_add(int(e, "added"))
                .saturating_sub(int(e, "ceiling"))
        })
        .fold(0, i64::saturating_add);
    json!({ "count": entries.len(), "over": over })
}

/// A v1 row linked to a finding the view keeps.
struct Link<'a> {
    sv: usize,
    finding: &'a Finding,
    v1: String,
    v1_status: String,
    outcome: Option<V1Outcome>,
}

fn v1_links<'a>(root: &Path, view: &View<'a>) -> Result<Vec<Link<'a>>> {
    let mut links = Vec::new();
    for (index, sv) in view.stores.iter().enumerate() {
        let loaded = sv.loaded;
        let ledgers = ledger_paths(
            root,
            &loaded.store,
            loaded.slug.as_deref(),
            loaded.scope.as_deref(),
        )?;
        for row in linked_rows(root, &loaded.path, &ledgers)? {
            // A link a reopen retired no longer reports the finding's outcome;
            // `sync-v1` skips it the same way.
            let Some(finding) = sv
                .findings
                .iter()
                .find(|f| f.id == row.finding && !f.is_retired(&row.ledger, &row.v1_id))
            else {
                continue;
            };
            let status = row
                .row
                .get("status")
                .and_then(toml::Value::as_str)
                .unwrap_or_default()
                .trim();
            links.push(Link {
                sv: index,
                finding,
                v1: format!("{}#{}", row.ledger, row.v1_id),
                v1_status: if status.is_empty() { "open" } else { status }.to_string(),
                outcome: V1Outcome::from_row(&row.row),
            });
        }
    }
    Ok(links)
}

fn is_wontfix(v1_status: &str) -> bool {
    matches!(v1_status, "wontfix" | "wontapply")
}

/// Apply outcomes per (lens, kind): every v1 status the group's exported
/// findings reached, the v2 status `sync-v1` maps each to, and the wontfix
/// reasons.
fn outcomes(view: &View, links: &[Link]) -> JsonValue {
    #[derive(Default)]
    struct Group {
        exported: usize,
        linked: usize,
        v1: BTreeMap<String, usize>,
        mapped: BTreeMap<&'static str, usize>,
        wontfix_reasons: Vec<JsonValue>,
    }
    let mut groups: BTreeMap<(String, &'static str), Group> = BTreeMap::new();
    for sv in &view.stores {
        for f in &sv.findings {
            if f.rest.contains_key("exported_as") {
                groups
                    .entry((f.lens.clone(), f.kind.as_str()))
                    .or_default()
                    .exported += 1;
            }
        }
    }
    for link in links {
        let f = link.finding;
        let group = groups.entry((f.lens.clone(), f.kind.as_str())).or_default();
        group.linked += 1;
        *group.v1.entry(link.v1_status.clone()).or_default() += 1;
        let mapped = link.outcome.as_ref().map_or("open", |o| o.status);
        *group.mapped.entry(mapped).or_default() += 1;
        if let Some(outcome) = &link.outcome
            && is_wontfix(&outcome.v1_status)
        {
            group.wontfix_reasons.push(json!({
                "finding": f.id,
                "store": view.stores[link.sv].loaded.label,
                "v1": link.v1,
                "reason": outcome.resolution,
            }));
        }
    }
    let rows: Vec<JsonValue> = groups
        .into_iter()
        .map(|((lens, kind), g)| {
            json!({
                "lens": lens,
                "kind": kind,
                "exported": g.exported,
                "linked": g.linked,
                "v1": g.v1,
                "v2": g.mapped,
                "wontfix_reasons": g.wontfix_reasons,
            })
        })
        .collect();
    JsonValue::Array(rows)
}

/// Where a finding stands in an apply flow, read from its own row: held by a
/// live task, resolved with its apply link kept, or returned to `open` by
/// reconcile. A finding scheduled again after a reopen counts as scheduled.
fn apply_state(finding: &Finding) -> Option<&'static str> {
    let text = |key: &str| finding.text(key).unwrap_or_default();
    match finding.status() {
        FindingStatus::Scheduled => Some("scheduled"),
        FindingStatus::Resolved if !text("apply_flow").is_empty() => Some("resolved"),
        FindingStatus::Open if text("reopen_reason").starts_with(REOPEN_PREFIX) => Some("reopened"),
        _ => None,
    }
}

fn verdict_counts() -> BTreeMap<&'static str, usize> {
    ReproduceVerdict::VALUES.iter().map(|&v| (v, 0)).collect()
}

/// Natively applied findings per (lens, kind), and reproductions by verdict:
/// every row, and each finding's current one, its last row. Read from the
/// store alone; a reproduction of a finding the view drops is not counted.
fn apply_outcomes(view: &View) -> JsonValue {
    struct Group {
        scheduled: usize,
        resolved: usize,
        reopened: usize,
        reproductions: BTreeMap<&'static str, usize>,
    }
    type Groups = BTreeMap<(String, &'static str), Group>;
    fn group_of<'g>(groups: &'g mut Groups, f: &Finding) -> &'g mut Group {
        groups
            .entry((f.lens.clone(), f.kind.as_str()))
            .or_insert_with(|| Group {
                scheduled: 0,
                resolved: 0,
                reopened: 0,
                reproductions: verdict_counts(),
            })
    }
    let mut groups = Groups::new();
    let mut rows = verdict_counts();
    let mut current = verdict_counts();
    for sv in &view.stores {
        let kept: BTreeMap<&str, &Finding> =
            sv.findings.iter().map(|f| (f.id.as_str(), *f)).collect();
        for f in &sv.findings {
            let Some(state) = apply_state(f) else {
                continue;
            };
            let group = group_of(&mut groups, f);
            match state {
                "scheduled" => group.scheduled += 1,
                "resolved" => group.resolved += 1,
                _ => group.reopened += 1,
            }
        }
        let mut latest: BTreeMap<&str, ReproduceVerdict> = BTreeMap::new();
        for r in &sv.loaded.store.reproductions {
            if kept.contains_key(r.finding.as_str()) {
                *rows.entry(r.verdict.as_str()).or_default() += 1;
                latest.insert(r.finding.as_str(), r.verdict);
            }
        }
        for (id, verdict) in latest {
            *current.entry(verdict.as_str()).or_default() += 1;
            *group_of(&mut groups, kept[id])
                .reproductions
                .entry(verdict.as_str())
                .or_default() += 1;
        }
    }
    let outcomes: Vec<JsonValue> = groups
        .into_iter()
        .map(|((lens, kind), g)| {
            json!({
                "lens": lens,
                "kind": kind,
                "scheduled": g.scheduled,
                "resolved": g.resolved,
                "reopened": g.reopened,
                "reproductions": g.reproductions,
            })
        })
        .collect();
    let (blocked, settle) = blocked_rates(view);
    json!({
        "outcomes": outcomes,
        "reproductions": {"rows": rows, "findings": current},
        "blocked": blocked,
        "settle": settle,
    })
}

/// The `blocked_on` key of a finding whose block a verifier cleared: the
/// verdict keeps no copy of the block it answered.
const UNRECORDED_BLOCK: &str = "unrecorded";
/// The agent key of a finding whose cell names none.
const UNKNOWN_AGENT: &str = "unknown";

/// What `finding` is or was blocked on. An answered block is gone from the
/// row, so it is read from `unblocked_from` when the answer recorded it, and
/// otherwise from who answered: the user answers only decision blocks and
/// settle only evidence blocks.
fn block_of(finding: &Finding) -> Option<&'static str> {
    if let Some(block) = fields::blocked_on(finding) {
        return Some(block.as_str());
    }
    if let Some(block) = finding.text("unblocked_from").and_then(BlockedOn::parse) {
        return Some(block.as_str());
    }
    match finding.text("unblocked_by") {
        Some("user") => Some(BlockedOn::Decision.as_str()),
        Some("settle") => Some(BlockedOn::Evidence.as_str()),
        Some("verifier") => Some(UNRECORDED_BLOCK),
        _ => None,
    }
}

/// What a settle task made of `finding`: the tier it was accepted at,
/// `refuted`, or `deferred`. A settle refute keeps the evidence block, so it
/// is an evidence-blocked finding refuted by an `orchestrator` verdict.
fn settle_outcome(sv: &StoreView, finding: &Finding) -> Option<&'static str> {
    let text = |key: &str| finding.text(key).map(str::trim).unwrap_or_default();
    if text("unblocked_by") == "settle" {
        return fields::SETTLE_TIERS
            .iter()
            .copied()
            .find(|&t| t == text("settle_tier"));
    }
    match finding.status() {
        FindingStatus::Refuted
            if sv
                .verdicts_of(&finding.id)
                .iter()
                .any(|v| settle_refute(finding, &v.by, &v.verdict)) =>
        {
            Some("refuted")
        }
        FindingStatus::Open if !text("proposal").is_empty() => Some("deferred"),
        _ => None,
    }
}

fn settle_counts() -> BTreeMap<&'static str, usize> {
    fields::SETTLE_TIERS
        .iter()
        .chain(&["refuted", "deferred"])
        .map(|&k| (k, 0))
        .collect()
}

struct BlockTally {
    findings: usize,
    blocked: usize,
    blocked_on: BTreeMap<&'static str, usize>,
    verifier_unblocked: usize,
    settle: BTreeMap<&'static str, usize>,
}

impl BlockTally {
    fn new() -> Self {
        Self {
            findings: 0,
            blocked: 0,
            blocked_on: BlockedOn::VALUES
                .iter()
                .chain(&[UNRECORDED_BLOCK])
                .map(|&k| (k, 0))
                .collect(),
            verifier_unblocked: 0,
            settle: settle_counts(),
        }
    }

    fn add(&mut self, finding: &Finding, settled: Option<&'static str>) {
        self.findings += 1;
        if let Some(block) = block_of(finding) {
            self.blocked += 1;
            *self.blocked_on.entry(block).or_default() += 1;
        }
        self.verifier_unblocked += usize::from(finding.text("unblocked_by") == Some("verifier"));
        if let Some(outcome) = settled {
            *self.settle.entry(outcome).or_default() += 1;
        }
    }

    fn to_json(&self, key: &str) -> JsonValue {
        json!({
            "key": key,
            "findings": self.findings,
            "blocked": self.blocked,
            "blocked_rate": rate(self.blocked, self.findings),
            "blocked_on": self.blocked_on,
            "verifier_unblocked": self.verifier_unblocked,
            "verifier_unblock_rate": rate(self.verifier_unblocked, self.blocked),
            "settle": self.settle,
        })
    }
}

/// Findings written, blocked by `blocked_on` and unblocked by a verifier, per
/// lens and per the agent of the finding's cell; and settle outcomes across
/// the view.
fn blocked_rates(view: &View) -> (JsonValue, JsonValue) {
    let mut lenses: BTreeMap<String, BlockTally> = BTreeMap::new();
    let mut agents: BTreeMap<String, BlockTally> = BTreeMap::new();
    let mut settle = settle_counts();
    for sv in &view.stores {
        let cell_agents: BTreeMap<&str, &str> = sv
            .loaded
            .store
            .cells
            .iter()
            .map(|c| (c.id.as_str(), c.agent.trim()))
            .collect();
        for f in &sv.findings {
            let settled = settle_outcome(sv, f);
            if let Some(outcome) = settled {
                *settle.entry(outcome).or_default() += 1;
            }
            lenses
                .entry(f.lens.clone())
                .or_insert_with(BlockTally::new)
                .add(f, settled);
            let agent = cell_agents
                .get(f.cell.as_str())
                .copied()
                .filter(|a| !a.is_empty())
                .unwrap_or(UNKNOWN_AGENT);
            agents
                .entry(agent.to_string())
                .or_insert_with(BlockTally::new)
                .add(f, settled);
        }
    }
    let rows = |tallies: BTreeMap<String, BlockTally>| -> Vec<JsonValue> {
        tallies.iter().map(|(k, t)| t.to_json(k)).collect()
    };
    (
        json!({"lens": rows(lenses), "agent": rows(agents)}),
        json!(settle),
    )
}

/// Findings minted in a (file, concern) that an earlier run of the same store
/// had sealed `covered`. A finding resolved against an earlier one (any
/// `outcome`) or refuted is not an escape: the earlier run already knew it,
/// or it was never true. A plan cell's slice lists task refs, which the
/// finding's `symbol` names.
fn escapes(view: &View) -> JsonValue {
    let mut by_concern: BTreeMap<String, usize> = BTreeMap::new();
    let mut found = Vec::new();
    for sv in &view.stores {
        let order: BTreeMap<&str, usize> = sv
            .loaded
            .store
            .runs
            .iter()
            .enumerate()
            .map(|(i, r)| (r.id.as_str(), i))
            .collect();
        let covered: Vec<(&Cell, PathSet)> = sv
            .cells
            .iter()
            .filter(|c| c.sealed && c.status == CellStatus::Covered)
            .map(|c| (*c, PathSet::new(&c.slice)))
            .collect();
        for f in &sv.findings {
            if !f.outcome.is_empty() || f.status() == FindingStatus::Refuted || f.file.is_empty() {
                continue;
            }
            let Some(&minted_at) = order.get(f.run.as_str()) else {
                continue;
            };
            let earlier = covered.iter().find(|(cell, slice)| {
                order
                    .get(cell.run.as_str())
                    .is_some_and(|&at| at < minted_at)
                    && cell.concerns.contains(&f.lens)
                    && (slice.matches(&f.file) || (!f.symbol.is_empty() && slice.holds(&f.symbol)))
            });
            if let Some((cell, _)) = earlier {
                *by_concern.entry(f.lens.clone()).or_default() += 1;
                found.push(json!({
                    "store": sv.loaded.label,
                    "finding": f.id,
                    "run": f.run,
                    "kind": f.kind.as_str(),
                    "file": f.file,
                    "concern": f.lens,
                    "covered_by": { "run": cell.run, "cell": cell.id },
                }));
            }
        }
    }
    let concerns: Vec<JsonValue> = by_concern
        .into_iter()
        .map(|(concern, n)| json!({"concern": concern, "escapes": n}))
        .collect();
    json!({
        "count": found.len(),
        "by_concern": concerns,
        "findings": found,
    })
}

/// The pass a finding's cell ran as: the context-free finder, a repeat pass,
/// or the first pass, which a finding with no known cell also counts under.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arm {
    First,
    Repeat,
    Cf,
}

impl Arm {
    const ALL: [Self; 3] = [Self::First, Self::Repeat, Self::Cf];

    fn of(cell: Option<&Cell>) -> Self {
        match cell {
            Some(c) if c.agent.trim() == fields::FINDER_CF => Self::Cf,
            Some(c) if c.pass.is_some_and(|p| p >= 2) => Self::Repeat,
            _ => Self::First,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Repeat => "repeat",
            Self::Cf => "cf",
        }
    }
}

#[derive(Default, Clone, Copy)]
struct ArmTally {
    cells: usize,
    findings: usize,
    verified: usize,
    unique: usize,
    applied: usize,
    scheduled: usize,
}

#[derive(Default)]
struct YieldTally {
    arms: [ArmTally; Arm::ALL.len()],
    cross_run: [usize; Arm::ALL.len()],
}

impl YieldTally {
    fn merge(&mut self, other: &Self) {
        for (into, from) in self.arms.iter_mut().zip(&other.arms) {
            into.cells += from.cells;
            into.findings += from.findings;
            into.verified += from.verified;
            into.unique += from.unique;
            into.applied += from.applied;
            into.scheduled += from.scheduled;
        }
        for (into, from) in self.cross_run.iter_mut().zip(&other.cross_run) {
            *into += from;
        }
    }

    fn to_json(&self) -> JsonValue {
        let mut row = serde_json::Map::new();
        for arm in Arm::ALL {
            let t = &self.arms[arm as usize];
            row.insert(
                arm.as_str().to_string(),
                json!({
                    "cells": t.cells,
                    "findings": t.findings,
                    "verified": t.verified,
                    "unique": t.unique,
                    "applied": t.applied,
                    "scheduled": t.scheduled,
                }),
            );
        }
        let cross: serde_json::Map<String, JsonValue> = Arm::ALL
            .iter()
            .map(|&arm| {
                (
                    arm.as_str().to_string(),
                    json!(self.cross_run[arm as usize]),
                )
            })
            .collect();
        row.insert("cross_run".to_string(), JsonValue::Object(cross));
        JsonValue::Object(row)
    }
}

/// The ids a finding's `same_as` and `merged_into` name.
fn yield_links(finding: &Finding) -> impl Iterator<Item = &str> {
    [
        finding.same_as.as_str(),
        finding.text("merged_into").unwrap_or_default(),
    ]
    .into_iter()
    .filter(|id| !id.is_empty())
}

fn cluster_root(parent: &mut [usize], mut at: usize) -> usize {
    while parent[at] != at {
        parent[at] = parent[parent[at]];
        at = parent[at];
    }
    at
}

/// One run's arms. Clusters are the connected components of the `same_as`
/// and `merged_into` links among the run's findings; a finding linked to
/// another run's finding is counted only in `cross_run`.
fn run_yield(sv: &StoreView, run: &str) -> YieldTally {
    let store = &sv.loaded.store;
    let cell_of: BTreeMap<&str, &Cell> = store.cells.iter().map(|c| (c.id.as_str(), c)).collect();
    let run_of: BTreeMap<&str, &str> = store
        .findings
        .iter()
        .map(|f| (f.id.as_str(), f.run.as_str()))
        .collect();
    let mut tally = YieldTally::default();
    for cell in sv.cells.iter().filter(|c| c.run == run) {
        tally.arms[Arm::of(Some(cell)) as usize].cells += 1;
    }
    let mut members: Vec<(&Finding, Arm)> = Vec::new();
    for f in sv.findings.iter().filter(|f| f.run == run) {
        let arm = Arm::of(cell_of.get(f.cell.as_str()).copied());
        let cross = yield_links(f).any(|id| run_of.get(id).is_some_and(|&r| r != run));
        if cross {
            tally.cross_run[arm as usize] += 1;
        } else {
            members.push((f, arm));
        }
    }
    let index: BTreeMap<&str, usize> = members
        .iter()
        .enumerate()
        .map(|(i, (f, _))| (f.id.as_str(), i))
        .collect();
    let mut parent: Vec<usize> = (0..members.len()).collect();
    for (i, (f, _)) in members.iter().enumerate() {
        for target in yield_links(f).filter_map(|id| index.get(id).copied()) {
            let (a, b) = (
                cluster_root(&mut parent, i),
                cluster_root(&mut parent, target),
            );
            parent[a] = b;
        }
    }
    #[derive(Default)]
    struct Cluster {
        verified: [bool; Arm::ALL.len()],
        resolved: bool,
        scheduled: bool,
    }
    let mut clusters: BTreeMap<usize, Cluster> = BTreeMap::new();
    for (i, (f, arm)) in members.iter().enumerate() {
        let verified = verifier_call(f.route, sv.verdicts_of(&f.id)) == Some(false);
        let slot = &mut tally.arms[*arm as usize];
        slot.findings += 1;
        slot.verified += usize::from(verified);
        let cluster = clusters.entry(cluster_root(&mut parent, i)).or_default();
        cluster.verified[*arm as usize] |= verified;
        match apply_state(f) {
            Some("resolved") => cluster.resolved = true,
            Some("scheduled") => cluster.scheduled = true,
            _ => {}
        }
    }
    let first = Arm::First as usize;
    for cluster in clusters.values() {
        for arm in Arm::ALL {
            let at = arm as usize;
            let credited = cluster.verified[at] && (at == first || !cluster.verified[first]);
            if !credited {
                continue;
            }
            let slot = &mut tally.arms[at];
            slot.unique += 1;
            if cluster.resolved {
                slot.applied += 1;
            } else if cluster.scheduled {
                slot.scheduled += 1;
            }
        }
    }
    tally
}

/// What each arm found per run, and those runs summed per depth.
fn yields(view: &View) -> JsonValue {
    let mut runs = Vec::new();
    let mut pooled: BTreeMap<&'static str, YieldTally> = BTreeMap::new();
    for sv in &view.stores {
        for run in &sv.runs {
            let tally = run_yield(sv, &run.id);
            let mut row = tally.to_json();
            row["store"] = json!(sv.loaded.label);
            row["run"] = json!(run.id);
            row["depth"] = json!(run.depth.as_str());
            runs.push(row);
            pooled.entry(run.depth.as_str()).or_default().merge(&tally);
        }
    }
    let pooled: serde_json::Map<String, JsonValue> = pooled
        .into_iter()
        .map(|(depth, t)| (depth.to_string(), t.to_json()))
        .collect();
    json!({"runs": runs, "pooled": pooled})
}

/// A plan finding's disposition, from its frozen `tier`, its status and who
/// applied it. A dismissed `user` row, or a dismissed tiered non-advisory row
/// of a run started once the plan was approved, was put to the user and
/// refused; on a draft the author dismisses those freely, so they read as
/// `dismissed`. A row resolved with `addressed` and no tool edit was fixed by
/// the author's hand; a `question` row resolved without an edit was answered.
fn disposition(tier: &str, finding: &Finding, after_approval: bool) -> &'static str {
    let status = finding.status();
    let applied_by = finding
        .rest
        .get("applied")
        .and_then(toml::Value::as_table)
        .map(|a| {
            a.get("by")
                .and_then(toml::Value::as_str)
                .unwrap_or_default()
        });
    let parsed = Tier::parse(tier);
    match applied_by {
        Some(by) if status == FindingStatus::Resolved => match (by, parsed) {
            ("user", _) => "user-accepted",
            (_, Some(Tier::Cited)) => "applied-disclosed",
            _ => "applied",
        },
        _ if status == FindingStatus::Dismissed
            && tier != UNTIERED
            && parsed != Some(Tier::Advisory)
            && (parsed == Some(Tier::User) || after_approval) =>
        {
            "user-vetoed"
        }
        None if status == FindingStatus::Resolved
            && finding
                .rest
                .get("addressed")
                .and_then(toml::Value::as_array)
                .is_some_and(|targets| !targets.is_empty()) =>
        {
            "author-addressed"
        }
        None if status == FindingStatus::Resolved && parsed == Some(Tier::Question) => {
            "user-answered"
        }
        _ => status.as_str(),
    }
}

/// Characters of text a value holds: string lengths and scalar renderings,
/// summed through lists and tables, keys excluded.
fn text_size(value: &JsonValue) -> i64 {
    let n = match value {
        JsonValue::Null => 0,
        JsonValue::String(s) => s.chars().count(),
        JsonValue::Bool(_) | JsonValue::Number(_) => value.to_string().chars().count(),
        JsonValue::Array(items) => return items.iter().map(text_size).sum(),
        JsonValue::Object(map) => return map.values().map(text_size).sum(),
    };
    i64::try_from(n).unwrap_or(i64::MAX)
}

#[derive(Default)]
struct PlanTally {
    tiers: BTreeMap<String, BTreeMap<&'static str, usize>>,
    accepted: usize,
    vetoed: usize,
    edits: usize,
    /// Net: an edit that shortens a value subtracts.
    chars_added: i64,
    entries_added: usize,
    entries_removed: usize,
    /// `None` until a run with `rechecks` is counted.
    recheck_yield: Option<usize>,
    agents: Option<u64>,
    minutes: Option<f64>,
}

impl PlanTally {
    fn add_finding(&mut self, finding: &Finding, after_approval: bool) {
        let tier = finding
            .text("tier")
            .filter(|t| !t.is_empty())
            .unwrap_or(UNTIERED);
        let disposition = disposition(tier, finding, after_approval);
        *self
            .tiers
            .entry(tier.to_string())
            .or_default()
            .entry(disposition)
            .or_default() += 1;
        match disposition {
            "user-accepted" => self.accepted += 1,
            "user-vetoed" => self.vetoed += 1,
            _ => {}
        }
        if !matches!(
            disposition,
            "applied" | "applied-disclosed" | "user-accepted"
        ) {
            return;
        }
        let Some(applied) = finding.rest.get("applied").and_then(toml::Value::as_table) else {
            return;
        };
        let (old, new) = (
            decode_json_text(applied.get("old")),
            decode_json_text(applied.get("new")),
        );
        self.edits += 1;
        self.chars_added += text_size(&new) - text_size(&old);
        match (&old, &new) {
            (JsonValue::Array(before), JsonValue::Array(after)) => {
                self.entries_added += after.iter().filter(|e| !before.contains(e)).count();
                self.entries_removed += before.iter().filter(|e| !after.contains(e)).count();
            }
            (JsonValue::Null, after) if !after.is_null() => self.entries_added += 1,
            (before, JsonValue::Null) if !before.is_null() => self.entries_removed += 1,
            _ => {}
        }
    }

    fn add_run(&mut self, run: &store::Run, minted: usize) {
        if rechecked(run).is_some() {
            *self.recheck_yield.get_or_insert(0) += minted;
        }
        if let Some(agents) = run.agents {
            *self.agents.get_or_insert(0) += u64::from(agents);
        }
        if let Some(minutes) = run_minutes(run) {
            *self.minutes.get_or_insert(0.0) += minutes;
        }
    }

    fn merge(&mut self, other: &Self) {
        for (tier, dispositions) in &other.tiers {
            let into = self.tiers.entry(tier.clone()).or_default();
            for (disposition, n) in dispositions {
                *into.entry(disposition).or_default() += n;
            }
        }
        self.accepted += other.accepted;
        self.vetoed += other.vetoed;
        self.edits += other.edits;
        self.chars_added += other.chars_added;
        self.entries_added += other.entries_added;
        self.entries_removed += other.entries_removed;
        if let Some(n) = other.recheck_yield {
            *self.recheck_yield.get_or_insert(0) += n;
        }
        if let Some(n) = other.agents {
            *self.agents.get_or_insert(0) += n;
        }
        if let Some(n) = other.minutes {
            *self.minutes.get_or_insert(0.0) += n;
        }
    }

    fn to_json(&self) -> JsonValue {
        json!({
            "tiers": self.tiers,
            "veto_rate": rate(self.vetoed, self.accepted + self.vetoed),
            "growth": {
                "edits": self.edits,
                "chars_added": self.chars_added,
                "entries_added": self.entries_added,
                "entries_removed": self.entries_removed,
            },
            "recheck_yield": self.recheck_yield,
            "cost": {
                "agents": self.agents,
                "minutes": self.minutes.map(|m| (m * 10.0).round() / 10.0),
            },
        })
    }
}

/// The run a re-check run re-checks.
fn rechecked(run: &store::Run) -> Option<&str> {
    run.rest
        .get("rechecks")
        .and_then(toml::Value::as_str)
        .filter(|r| !r.is_empty())
}

/// Minutes from `started` to `finished`; `None` for an unfinished run or a
/// stamp that does not parse.
fn run_minutes(run: &store::Run) -> Option<f64> {
    let started: jiff::Timestamp = run.started.parse().ok()?;
    let finished: jiff::Timestamp = run.finished.parse().ok()?;
    Some(finished.duration_since(started).as_secs_f64() / 60.0)
}

/// Per plan run of a flow store, then in total: tier by disposition, the
/// user-veto rate, the growth applied edits caused, the findings a re-check
/// run minted, and cost. A flow-less store holds no flow-mode run.
/// `approval` gives a flow's first approval time, normally [`first_approval`].
fn plan_outcomes(view: &View, approval: impl Fn(&str) -> Option<jiff::Timestamp>) -> JsonValue {
    let mut runs = Vec::new();
    let mut total = PlanTally::default();
    for sv in view.stores.iter() {
        let Some(slug) = sv.loaded.slug.as_deref() else {
            continue;
        };
        let approved = approval(slug);
        for run in &sv.runs {
            let mut tally = PlanTally::default();
            let after_approval = approved.is_some_and(|at| {
                run.started
                    .parse::<jiff::Timestamp>()
                    .is_ok_and(|started| started >= at)
            });
            let minted: Vec<&&Finding> = sv.findings.iter().filter(|f| f.run == run.id).collect();
            for finding in &minted {
                tally.add_finding(finding, after_approval);
            }
            tally.add_run(run, minted.len());
            let mut row = tally.to_json();
            row["store"] = json!(sv.loaded.label);
            row["run"] = json!(run.id);
            row["rechecks"] = json!(rechecked(run));
            runs.push(row);
            total.merge(&tally);
        }
    }
    let mut total_json = total.to_json();
    total_json["runs"] = json!(runs.len());
    json!({"runs": runs, "total": total_json})
}

/// The earliest `[[approval]].at` in flow `slug`'s `plan.toml`; `None` when
/// the flow has no plan, no approval, or a plan that does not read, since a
/// stats pass never fails on a store it only consults.
fn first_approval(slug: &str) -> Option<jiff::Timestamp> {
    let path = crate::plan::store::resolve(slug).ok()?;
    if !path.is_file() {
        return None;
    }
    let integrity = crate::cli::ReadIntegrityArgs {
        verify_integrity: false,
        strict_read: false,
    };
    crate::plan::store::load(&path, &integrity)
        .ok()?
        .approvals
        .iter()
        .filter_map(|a| a.at.to_string().parse::<jiff::Timestamp>().ok())
        .min()
}

/// The text up to and including the first `.`, `!` or `?` that ends a
/// sentence, trimmed; the whole text when there is none.
fn first_sentence(text: &str) -> String {
    let text = text.trim();
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if matches!(c, '.' | '!' | '?') && chars.peek().is_none_or(|(_, next)| next.is_whitespace())
        {
            return text[..at + c.len_utf8()].to_string();
        }
    }
    text.to_string()
}

/// The reason after a `sync-v1` prefix `v1: <status>: `, when the status is
/// a wontfix.
fn synced_wontfix(reason: &str) -> Option<&str> {
    let rest = reason.strip_prefix(SYNC_REASON_PREFIX)?;
    let (status, reason) = rest.split_once(": ")?;
    is_wontfix(status).then_some(reason)
}

/// Exemplars per area (the finding's lens), each the first sentence of a
/// user `dismiss_reason`, a v1 wontfix reason or an audit verdict that
/// overturned the verifying side; identical sentences merge, most frequent
/// first.
fn calibration(view: &View, links: &[Link], n: usize) -> JsonValue {
    type Sources = BTreeSet<&'static str>;
    let mut areas: BTreeMap<String, BTreeMap<String, (usize, Sources)>> = BTreeMap::new();
    let mut add = |area: &str, source: &'static str, reason: &str| {
        let sentence = first_sentence(reason);
        if sentence.is_empty() {
            return;
        }
        let slot = areas
            .entry(area.to_string())
            .or_default()
            .entry(sentence)
            .or_default();
        slot.0 += 1;
        slot.1.insert(source);
    };

    let mut v1_seen: BTreeSet<(usize, &str)> = BTreeSet::new();
    for link in links {
        if let Some(outcome) = &link.outcome
            && is_wontfix(&outcome.v1_status)
            && v1_seen.insert((link.sv, link.finding.id.as_str()))
        {
            add(&link.finding.lens, "v1-wontfix", &outcome.resolution);
        }
    }
    for (index, sv) in view.stores.iter().enumerate() {
        for f in &sv.findings {
            if let Some(reason) = user_dismissal(f) {
                add(&f.lens, "dismissal", reason);
            }
            let synced = f
                .text("dismiss_reason")
                .filter(|_| f.status() == FindingStatus::Dismissed)
                .and_then(synced_wontfix);
            if let Some(reason) = synced
                && v1_seen.insert((index, f.id.as_str()))
            {
                add(&f.lens, "v1-wontfix", reason);
            }
            if let (_, Some(audit)) = overturn(f.route, sv.verdicts_of(&f.id)) {
                add(&f.lens, "audit", &audit.rationale);
            }
        }
    }

    let rows: Vec<JsonValue> = areas
        .into_iter()
        .map(|(area, sentences)| {
            let mut ranked: Vec<(String, (usize, Sources))> = sentences.into_iter().collect();
            ranked.sort_by(|a, b| b.1.0.cmp(&a.1.0).then_with(|| a.0.cmp(&b.0)));
            let exemplars: Vec<JsonValue> = ranked
                .into_iter()
                .take(n)
                .map(|(text, (count, sources))| {
                    json!({"text": text, "count": count, "sources": sources})
                })
                .collect();
            json!({"area": area, "exemplars": exemplars})
        })
        .collect();
    JsonValue::Array(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axes_are_exactly_the_words_axis_parses() {
        for axis in AXES {
            assert_eq!(Axis::parse(axis).map(Axis::as_str), Some(*axis));
        }
        let every = [Axis::Lens, Axis::Probe, Axis::Run, Axis::Model].map(Axis::as_str);
        assert_eq!(AXES, every.as_slice());
    }

    #[test]
    fn probe_tag_reads_the_nearest_prefix() {
        assert_eq!(
            probe_tag("nearest correctness: no lens owns the retry"),
            Some("correctness")
        );
        assert_eq!(probe_tag("  nearest project:io: why"), Some("project:io"));
        assert_eq!(probe_tag("nearest hygiene:"), Some("hygiene"));
        assert_eq!(probe_tag("nearest : empty"), None);
        assert_eq!(probe_tag("nearest two words: no"), None);
        assert_eq!(probe_tag("no lens owns this"), None);
    }

    #[test]
    fn first_sentence_stops_at_a_sentence_end() {
        assert_eq!(
            first_sentence(" Kept for ABI. Revisit later."),
            "Kept for ABI."
        );
        assert_eq!(first_sentence("see v1.2 notes! more"), "see v1.2 notes!");
        assert_eq!(first_sentence("no terminator"), "no terminator");
    }

    const PLAN_STORE: &str = r#"
schema_version = 1

[[runs]]
id = "U1"
command = "review-plan-v2"
family = "plan"
depth = "standard"
started = "2026-11-09T10:00:00Z"
finished = "2026-11-09T10:30:00Z"
models = { verifier = "opus", checker = "haiku" }
agents = 10

[[runs]]
id = "U2"
command = "review-plan-v2"
family = "plan"
depth = "quick"
started = "2026-11-09T11:00:00Z"
models = { verifier = "sonnet" }
rechecks = "U1"

[[findings]]
id = "F1"
run = "U1"
family = "plan"
kind = "defect"
lens = "feasibility"
route = "verifier"
tier = "mechanical"
status = "resolved"
applied = { by = "tool", old = '["a.rs"]', new = '["b.rs", "c.rs"]' }

[[findings]]
id = "F2"
run = "U1"
family = "plan"
kind = "cleanup"
lens = "feasibility"
route = "checker"
tier = "cited"
status = "resolved"
applied = { by = "tool", old = '"ab"', new = '"abcd"' }

[[findings]]
id = "F3"
run = "U1"
family = "plan"
kind = "defect"
lens = "intent"
route = "verifier"
tier = "user"
status = "resolved"
applied = { by = "user", old = "null", new = '"x"' }

[[findings]]
id = "F4"
run = "U1"
family = "plan"
kind = "defect"
lens = "intent"
route = "verifier"
tier = "user"
status = "dismissed"
dismiss_reason = "keep it"

[[findings]]
id = "F5"
run = "U1"
family = "plan"
kind = "advisory"
lens = "intent"
route = "none"
tier = "advisory"
status = "parked"
park_reason = "later"

[[findings]]
id = "F6"
run = "U2"
family = "plan"
kind = "defect"
lens = "feasibility"
route = "verifier"
status = "open"

[[verdicts]]
finding = "F1"
run = "U1"
by = "verifier"
verdict = "confirmed"

[[verdicts]]
finding = "F1"
run = "U2"
by = "audit"
verdict = "refuted"

[[verdicts]]
finding = "F2"
run = "U1"
by = "checker"
verdict = "confirmed"

[[verdicts]]
finding = "F2"
run = "U2"
by = "audit"
verdict = "confirmed"

[[verdicts]]
finding = "F6"
run = "U2"
by = "verifier"
verdict = "refuted"
"#;

    fn plan_loaded() -> Vec<Loaded> {
        let doc: toml::Value = toml::from_str(PLAN_STORE).expect("fixture parses");
        vec![Loaded {
            label: ".claude/flows/demo/review-v2.toml".to_string(),
            path: PathBuf::from("review-v2.toml"),
            slug: Some("demo".to_string()),
            scope: None,
            store: store::from_toml(&doc).expect("fixture loads"),
        }]
    }

    #[test]
    fn plan_outcomes_derive_dispositions_growth_and_cost() {
        let stores = plan_loaded();
        let out = plan_outcomes(&View::new(&stores, Some(Family::Plan)), |_| None);
        let first = &out["runs"][0];
        assert_eq!(
            first["tiers"],
            json!({
                "advisory": {"parked": 1},
                "cited": {"applied-disclosed": 1},
                "mechanical": {"applied": 1},
                "user": {"user-accepted": 1, "user-vetoed": 1},
            })
        );
        assert_eq!(first["veto_rate"], json!(0.5));
        assert_eq!(
            first["growth"],
            json!({"edits": 3, "chars_added": 7, "entries_added": 3, "entries_removed": 1})
        );
        assert_eq!(first["rechecks"], JsonValue::Null);
        assert_eq!(first["recheck_yield"], JsonValue::Null);
        assert_eq!(first["cost"], json!({"agents": 10, "minutes": 30.0}));
        let second = &out["runs"][1];
        assert_eq!(second["rechecks"], "U1");
        assert_eq!(second["recheck_yield"], 1);
        assert_eq!(second["tiers"], json!({"none": {"open": 1}}));
        assert_eq!(second["cost"], json!({"agents": null, "minutes": null}));
        assert_eq!(out["total"]["runs"], 2);
        assert_eq!(out["total"]["recheck_yield"], 1);
        assert_eq!(out["total"]["growth"]["edits"], 3);
    }

    #[test]
    fn overturns_group_by_the_verifying_role_model() {
        let stores = plan_loaded();
        let rows = by_model(&View::new(&stores, None));
        let keyed: BTreeMap<&str, &JsonValue> = rows
            .iter()
            .map(|r| (r["key"].as_str().unwrap(), r))
            .collect();
        assert_eq!(
            keyed.keys().copied().collect::<Vec<_>>(),
            ["haiku", "opus", "sonnet"]
        );
        assert_eq!(keyed["opus"]["audited"], 1);
        assert_eq!(keyed["opus"]["overturned"], 1);
        assert_eq!(keyed["opus"]["roles"], json!(["verifier"]));
        assert_eq!(keyed["haiku"]["audited"], 1);
        assert_eq!(keyed["haiku"]["overturned"], 0);
        assert_eq!(keyed["haiku"]["roles"], json!(["checker"]));
        assert_eq!(keyed["sonnet"]["verified"], 1);
        assert_eq!(keyed["sonnet"]["refuted"], 1);
        assert_eq!(keyed["sonnet"]["audited"], 0);
    }

    #[test]
    fn a_run_without_models_groups_as_unknown() {
        let mut stores = plan_loaded();
        for run in &mut stores[0].store.runs {
            run.rest.remove("models");
        }
        let rows = by_model(&View::new(&stores, None));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["key"], UNKNOWN_MODEL);
        assert_eq!(rows[0]["verified"], 3);
    }

    #[test]
    fn synced_wontfix_reads_only_wontfix_reasons() {
        assert_eq!(
            synced_wontfix("v1: wontfix: kept for the ABI"),
            Some("kept for the ABI")
        );
        assert_eq!(synced_wontfix("v1: wontapply: noise"), Some("noise"));
        assert_eq!(synced_wontfix("v1: verified-clean: fine"), None);
        assert_eq!(synced_wontfix("not worth it"), None);
    }
}
