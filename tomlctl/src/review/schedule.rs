//! `review schedule` — open defect and cleanup findings into fix tasks in a
//! flow's `tasks.toml`, each finding then marked `scheduled` with its task.
//!
//! Selection runs over both the code and perf families. Findings
//! whose edited paths overlap share one task, up to `--max-findings` a task;
//! a larger overlap group is split into tasks that need one another wherever
//! they hold the same file. A finding blocked on evidence
//! with no proposal yet gets a settle task instead, whose work is a proposal
//! note; every other blocked finding is refused. Rows are minted through
//! `tasks add-many`'s own parse and append, under the task store's lock, and
//! linked back through `[[finding_links]]`. The task store is written before
//! the review store, so a rerun after a crash between the two finds the
//! uncommitted task already linked to a still-open finding and marks the
//! finding without minting again. A prose fix whose text names another chosen
//! finding's executable path needs that finding's task, so a doc fix lands
//! after the code it describes.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use anyhow::Result;
use clap::Args;
use globset::{GlobBuilder, GlobMatcher};
use serde_json::{Map, Value as JsonValue, json};
use toml::Value as TomlValue;

use super::catalogue::{FileKind, run_catalogue};
use super::fields::{self, BlockedOn, Family, FindingStatus, Kind, RoutingGlobs};
use super::invalid;
use super::select::{self, Selection};
use super::store::{self, Finding, Row, Store, Target};
use crate::cli::{
    ItemIds, ReadIntegrityArgs, ReviewStore, WriteIntegrityArgs, ids_help, ids_optional_under,
};
use crate::convert::distinct;
use crate::io::repo_or_cwd_root;
use crate::output::print_json_compact;
use crate::plan::claims::{FlowPaths, owns_folded};
use crate::tasks::precedent::{Use, entry};
use crate::tasks::schema::{Status, TaskRow};

#[derive(Args)]
#[command(
    mut_args(ids_help("Finding ids, comma- or space-separated")),
    mut_args(ids_optional_under("all"))
)]
pub(crate) struct ReviewScheduleArgs {
    #[command(flatten)]
    pub(crate) ids: ItemIds,
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[arg(
        long = "all",
        conflicts_with_all = ["ids", "id"],
        help = "Every open code or perf defect and cleanup, less blocked findings, test removals and plausible cleanup"
    )]
    pub(crate) all: bool,
    #[arg(
        long = "flow",
        value_name = "SLUG",
        required_unless_present = "dry_run",
        help = "The flow whose tasks.toml receives the fix tasks"
    )]
    pub(crate) flow: Option<String>,
    #[arg(
        long = "milestone",
        value_name = "ID",
        required_unless_present = "dry_run",
        help = "The milestone every minted task joins"
    )]
    pub(crate) milestone: Option<String>,
    #[arg(
        long = "settle-milestone",
        value_name = "ID",
        help = "The milestone a settle task joins; without it an evidence-blocked finding is refused"
    )]
    pub(crate) settle_milestone: Option<String>,
    #[arg(
        long = "max-findings",
        value_name = "N",
        default_value_t = DEFAULT_MAX_FINDINGS,
        help = "The most findings one fix task holds; findings that overlap past it are split into tasks ordered by `needs`. 0 lifts the cap"
    )]
    pub(crate) max_findings: usize,
    #[arg(
        long = "dry-run",
        help = "Report what would be scheduled, held and refused, and write nothing. --flow and --milestone may be left out before the flow exists; an evidence-blocked finding is then listed under `settle` without --settle-milestone"
    )]
    pub(crate) dry_run: bool,
    #[arg(
        long = "constraint",
        value_name = "GLOB=RULE",
        help = "Append RULE to the constraints of each minted task holding a file GLOB matches; repeatable. Split at the first `=`"
    )]
    pub(crate) constraint: Vec<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

impl super::Verb for ReviewScheduleArgs {
    fn run(self) -> Result<()> {
        let rules = self
            .constraint
            .iter()
            .map(|value| ScopedRule::parse(value))
            .collect::<Result<Vec<_>>>()?;
        let ids = self.ids.into_ids();
        run(
            &super::store_target(&self.store)?,
            &self.store,
            Request {
                ids: &ids,
                all: self.all,
                flow: self.flow.as_deref().unwrap_or_default(),
                milestone: self.milestone.as_deref().unwrap_or_default(),
                settle_milestone: self.settle_milestone.as_deref(),
                max_findings: self.max_findings,
                dry_run: self.dry_run,
                rules: &rules,
            },
            &self.integrity,
        )
    }
}

const VERB: &str = "review schedule";

const ANCHOR_CHECK: &str = "tomlctl review anchor";
const REPRODUCE_CHECK: &str = "tomlctl review reproduce-status";
const GONE_FLAG: &str = "--gone";

fn anchor_check(finding: &str, store_flag: &str) -> String {
    format!("{ANCHOR_CHECK} {finding} {store_flag}")
}

fn gone_check(finding: &str, store_flag: &str) -> String {
    format!("{} {GONE_FLAG}", anchor_check(finding, store_flag))
}

fn reproduce_check(flow: &str, milestone: &str, store_flag: &str) -> String {
    format!("{REPRODUCE_CHECK} --flow {flow} --milestone {milestone} {store_flag} --expect gone")
}

fn opens_with(command: &str, opening: &str) -> bool {
    let mut words = command.split_whitespace();
    opening
        .split_whitespace()
        .all(|word| words.next() == Some(word))
}

/// Whether `command` asks if a finding's anchor holds, or with `--gone` if
/// its removed text is gone.
pub(crate) fn is_anchor_check(command: &str) -> bool {
    opens_with(command, ANCHOR_CHECK)
}

/// Whether `check` is the anchor check `holds` with `--gone` added, so that
/// one passes only while the other fails.
pub(crate) fn is_gone_check_of(check: &str, holds: &str) -> bool {
    is_anchor_check(holds)
        && check
            .split_whitespace()
            .eq(holds.split_whitespace().chain([GONE_FLAG]))
}

/// Whether `command` is the milestone-wide reproduce check, whose verdicts are
/// recorded only after every task of the milestone has returned.
pub(crate) fn is_reproduce_status(command: &str) -> bool {
    opens_with(command, REPRODUCE_CHECK)
}

/// A `--constraint` value: a rule a minted task carries when one of its
/// files matches the glob, `*` staying within a path segment.
pub(crate) struct ScopedRule {
    matcher: GlobMatcher,
    rule: String,
}

impl ScopedRule {
    fn parse(value: &str) -> Result<Self> {
        let refuse = |why: &str| {
            invalid(format!(
                "{VERB}: --constraint {value:?} {why}; pass it as '<glob>=<rule>'"
            ))
        };
        let Some((glob, rule)) = value.split_once('=') else {
            return Err(refuse("has no `=`"));
        };
        let glob = glob.trim().trim_start_matches("./");
        if glob.is_empty() {
            return Err(refuse("has an empty glob"));
        }
        if rule.trim().is_empty() {
            return Err(refuse("has an empty rule"));
        }
        let matcher = GlobBuilder::new(glob)
            .literal_separator(true)
            .build()
            .map_err(|e| invalid(format!("{VERB}: --constraint {value:?}: {e}")))?
            .compile_matcher();
        Ok(Self {
            matcher,
            rule: rule.to_string(),
        })
    }
}

/// Appends, after the constraints already built, each rule whose glob
/// matches one of `files`, once.
fn append_scoped(rules: &[ScopedRule], files: &[&str], constraints: &mut Vec<String>) {
    for scoped in rules {
        let matches = files.iter().any(|path| {
            scoped
                .matcher
                .is_match(path.trim().trim_start_matches("./"))
        });
        if matches && !constraints.contains(&scoped.rule) {
            constraints.push(scoped.rule.clone());
        }
    }
}

/// One reproduce unit is one task's defects, so this is also the most a
/// single verifier judges at once.
const DEFAULT_MAX_FINDINGS: usize = 10;

pub(crate) struct Request<'a> {
    pub(crate) ids: &'a [String],
    pub(crate) all: bool,
    pub(crate) flow: &'a str,
    pub(crate) milestone: &'a str,
    pub(crate) settle_milestone: Option<&'a str>,
    /// The most findings one fix task holds; 0 for no cap.
    pub(crate) max_findings: usize,
    /// Report what a run would schedule and write nothing. `flow` may then
    /// be empty, and the rows are composed against an empty task store.
    pub(crate) dry_run: bool,
    /// `--constraint` rules for the rows this call mints; linked rows keep
    /// their spec.
    pub(crate) rules: &'a [ScopedRule],
}

/// One task's worth of findings, as indexes into the review store's findings.
struct Group<'a> {
    findings: Vec<usize>,
    files: Vec<&'a str>,
}

/// A finding placed on a task: minted by this call, or found already linked.
struct Placed {
    finding: String,
    task: u32,
    r#ref: String,
    action: &'static str,
    settle: bool,
}

#[derive(Default)]
struct TaskOutcome {
    placed: Vec<Placed>,
    dropped_deps: Vec<JsonValue>,
    ordered: Vec<JsonValue>,
}

/// A prose-target finding whose text names another chosen finding's
/// executable path, in another group: `doc`'s task should need `code`'s.
struct Interaction {
    doc: usize,
    code: usize,
    names: String,
}

pub(crate) fn run(
    target: &Target,
    store_args: &ReviewStore,
    request: Request<'_>,
    integrity: &WriteIntegrityArgs,
) -> Result<()> {
    let unbound = request.dry_run && request.flow.is_empty();
    let tasks_path = if unbound {
        None
    } else {
        Some(crate::tasks::resolve_store_path(Some(request.flow), None)?)
    };
    if tasks_path
        .as_deref()
        .is_some_and(|path| !crate::tasks::has_plan_store(path))
    {
        return Err(invalid(format!(
            "{VERB}: flow {} has no plan store (.claude/flows/{}/plan.toml); fix tasks are \
             scheduled only into a flow that has one",
            request.flow, request.flow
        )));
    }
    let root = repo_or_cwd_root()?;
    let stored = store::load(&target.path, &store::read_args(integrity))?;
    let store_rel = target.rel();
    let store_flag = match (&store_args.slug, &store_args.scope) {
        (Some(slug), _) => format!("--slug {slug}"),
        (None, Some(scope)) => format!("--scope {scope}"),
        (None, None) => return Err(invalid(format!("{VERB}: no review store named"))),
    };

    let (
        Selection {
            chosen,
            held,
            refused,
            projected,
        },
        settle,
    ) = selection(&stored, &root, &request)?;
    if !request.dry_run
        && !request.all
        && chosen.is_empty()
        && settle.is_empty()
        && !refused.is_empty()
    {
        return Err(invalid(super::refused_rows(
            &format!("{VERB}: every finding was refused; nothing was written:"),
            &refused,
        )));
    }
    let groups = fold(&stored, &chosen, request.max_findings);
    let (interactions, ordering_skipped) = interactions(&stored, &root, &chosen, &groups);
    let compose = Compose {
        interactions: &interactions,
        root: &root,
        stored: &stored,
        projected: &projected,
        store_rel: &store_rel,
        store_flag: &store_flag,
        flow: if unbound { "<flow>" } else { request.flow },
        milestone: request.milestone,
        settle_milestone: request.settle_milestone.unwrap_or_default(),
        rules: request.rules,
    };

    let mut outcome = TaskOutcome::default();
    if !groups.is_empty() || !settle.is_empty() {
        let tasks_read = ReadIntegrityArgs {
            verify_integrity: integrity.verify_integrity,
            strict_read: false,
        };
        let current = match &tasks_path {
            Some(path) => crate::tasks::load_store(path, &tasks_read)?,
            None => crate::tasks::Store::default(),
        };
        let (rows, linked) = compose.plan(&current, &groups, &settle);
        let Some(tasks_path) = tasks_path.as_deref().filter(|_| !request.dry_run) else {
            return print_json_compact(&preview(
                request.flow,
                &store_rel,
                &rows,
                &linked,
                current.next_id(),
                (held, refused),
                &ordering_skipped,
            ));
        };
        outcome = if rows.is_empty() {
            linked
        } else {
            crate::tasks::mutate_store(tasks_path, integrity, |tasks| {
                let (rows, mut outcome) = compose.plan(tasks, &groups, &settle);
                if rows.is_empty() {
                    return Ok(outcome);
                }
                let first = tasks.next_id();
                let ndjson: Vec<String> = rows.iter().map(|r| r.row.to_string()).collect();
                let minted = tasks.add_many_locked(&(ndjson.join("\n") + "\n"))?;
                for (at, (row, added)) in rows.iter().zip(&minted).enumerate() {
                    if added.id != first + at as u32 {
                        return Err(invalid(format!(
                            "{VERB}: task {} was minted where {} was expected",
                            added.id,
                            first + at as u32
                        )));
                    }
                    for finding in &row.findings {
                        outcome.placed.push(Placed {
                            finding: finding.clone(),
                            task: added.id,
                            r#ref: added.r#ref.clone(),
                            action: "minted",
                            settle: row.settle,
                        });
                    }
                }
                Ok(outcome)
            })?
        };
    }

    let mut stale = Vec::new();
    if request.dry_run {
        return print_json_compact(&preview(
            request.flow,
            &store_rel,
            &[],
            &outcome,
            0,
            (held, refused),
            &ordering_skipped,
        ));
    }
    if !outcome.placed.is_empty() {
        stale = store::mutate(&target.path, integrity, |store| {
            Ok(mark_scheduled(store, &outcome.placed, request.flow))
        })?;
    }

    let placed = |settle: bool| -> Vec<JsonValue> {
        outcome
            .placed
            .iter()
            .filter(|p| p.settle == settle)
            .map(|p| json!({"finding": p.finding, "task": p.task, "ref": p.r#ref, "action": p.action}))
            .collect()
    };
    print_json_compact(&json!({
        "ok": true,
        "flow": request.flow,
        "review_store": store_rel,
        "scheduled": placed(false),
        "settle": placed(true),
        "held": held,
        "refused": refused,
        "dropped_deps": outcome.dropped_deps,
        "ordered": outcome.ordered,
        "ordering_skipped": ordering_skipped,
        "skipped_stale": stale,
    }))
}

/// The report of a dry run: each row a real run would mint, once under
/// `tasks` with the id it would take from `first`, and each finding with its
/// task, beside the findings already linked.
fn preview(
    flow: &str,
    store_rel: &str,
    rows: &[NewRow],
    linked: &TaskOutcome,
    first: u32,
    (held, refused): (Vec<JsonValue>, Vec<JsonValue>),
    ordering_skipped: &[JsonValue],
) -> JsonValue {
    let placed = |settle: bool| -> Vec<JsonValue> {
        let linked = linked.placed.iter().filter(|p| p.settle == settle).map(
            |p| json!({"finding": p.finding, "task": p.task, "ref": p.r#ref, "action": p.action}),
        );
        let minted = rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.settle == settle)
            .flat_map(|(at, row)| {
                row.findings.iter().map(move |finding| {
                    json!({"finding": finding, "task": first + at as u32, "action": "would-mint"})
                })
            });
        linked.chain(minted).collect()
    };
    let tasks: Vec<JsonValue> = rows
        .iter()
        .enumerate()
        .map(|(at, row)| {
            json!({
                "task": first + at as u32,
                "kind": if row.settle { "settle" } else { "fix" },
                "title": row.row["title"],
                "executor": row.row["spec"]["executor"],
                "files": row.row["files"],
                "needs": row.row["needs"],
                "constraints": row.row["spec"]["constraints"],
                "findings": row.findings,
            })
        })
        .collect();
    json!({
        "ok": true,
        "dry_run": true,
        "flow": flow,
        "review_store": store_rel,
        "tasks": tasks,
        "scheduled": placed(false),
        "settle": placed(true),
        "held": held,
        "refused": refused,
        "dropped_deps": linked.dropped_deps,
        "ordered": linked.ordered,
        "ordering_skipped": ordering_skipped,
    })
}

/// The hand-off selection run once per family a fix task can take, merged
/// in store order (`--all`) or the order the ids were given, with the indexes
/// of the findings that get a settle task. Every other blocked finding is
/// refused, under `--all` too, where selection passes over it.
fn selection(
    stored: &Store,
    root: &Path,
    request: &Request<'_>,
) -> Result<(Selection, Vec<usize>)> {
    let family_of = |id: &str| {
        stored
            .findings
            .iter()
            .find(|f| f.id == id.trim())
            .map(|f| f.family)
    };
    let (perf_ids, code_ids): (Vec<String>, Vec<String>) = request
        .ids
        .iter()
        .cloned()
        .partition(|id| family_of(id) == Some(Family::Perf));
    let code = Selection::new(VERB, stored, root, Family::Code, request.all, &code_ids)?;
    let perf = Selection::new(VERB, stored, root, Family::Perf, request.all, &perf_ids)?;

    let mut chosen: Vec<usize> = code.chosen.into_iter().chain(perf.chosen).collect();
    if request.all {
        chosen.sort_unstable();
    } else {
        let order = |index: &usize| {
            let id = &stored.findings[*index].id;
            request.ids.iter().position(|given| given.trim() == id)
        };
        chosen.sort_by_key(order);
    }
    let held = code.held.into_iter().chain(perf.held).collect();
    let mut settle = Vec::new();
    let mut refused = Vec::new();
    let mut route = |index: usize, block: BlockedOn, refused: &mut Vec<JsonValue>| {
        let f = &stored.findings[index];
        let settles = request.settle_milestone.is_some() || request.dry_run;
        match settle_refusal(f, block, settles) {
            None => settle.push(index),
            Some(reason) => refused.push(json!({"finding": f.id, "reason": reason})),
        }
    };
    for entry in code.refused.into_iter().chain(perf.refused) {
        let block = entry["finding"].as_str().and_then(|id| {
            let index = stored.findings.iter().position(|f| f.id == id)?;
            Some((index, blocked(&stored.findings[index])?))
        });
        match block {
            Some((index, block)) => route(index, block, &mut refused),
            None => refused.push(entry),
        }
    }
    if request.all {
        for (index, f) in stored.findings.iter().enumerate() {
            if let Some(block) = blocked(f) {
                route(index, block, &mut refused);
            }
        }
    }
    let selection = Selection {
        chosen,
        held,
        refused,
        projected: code.projected,
    };
    Ok((selection, settle))
}

/// What an open code or perf defect or cleanup is blocked on, if anything.
fn blocked(f: &Finding) -> Option<BlockedOn> {
    let candidate = f.status() == FindingStatus::Open
        && matches!(f.family, Family::Code | Family::Perf)
        && matches!(f.kind, Kind::Defect | Kind::Cleanup);
    candidate.then(|| fields::blocked_on(f)).flatten()
}

/// Why a finding blocked on `block` gets no settle task, or `None` when it
/// gets one: only an evidence block, once, and only into a settle milestone.
fn settle_refusal(f: &Finding, block: BlockedOn, settle_milestone: bool) -> Option<String> {
    match block {
        BlockedOn::Evidence => {
            let proposal = f.text("proposal").unwrap_or_default().trim();
            if !proposal.is_empty() {
                Some(format!(
                    "blocked on evidence; its proposal {proposal} is already made, and a \
                     finding has one settle round"
                ))
            } else if !settle_milestone {
                Some(
                    "blocked on evidence; pass --settle-milestone to schedule its settle task"
                        .into(),
                )
            } else {
                None
            }
        }
        BlockedOn::Measurement | BlockedOn::Alternatives => Some(format!(
            "blocked on {}; it waits for trials",
            block.as_str()
        )),
        BlockedOn::Decision | BlockedOn::Design => Some(
            select::refusal(f, f.family)
                .unwrap_or_else(|| format!("blocked on {}", block.as_str())),
        ),
    }
}

/// Chosen findings joined into groups wherever their edited paths overlap,
/// transitively, each group ordered by its first finding's place in `chosen`,
/// and a group of more than `cap` findings then split by [`split`].
fn fold<'a>(stored: &'a Store, chosen: &[usize], cap: usize) -> Vec<Group<'a>> {
    let mut groups: Vec<Group> = Vec::new();
    for &index in chosen {
        let files = stored.findings[index].edited_paths();
        let touching: Vec<usize> = groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.files.iter().any(|p| files.contains(p)))
            .map(|(at, _)| at)
            .collect();
        let Some(&into) = touching.first() else {
            groups.push(Group {
                findings: vec![index],
                files,
            });
            continue;
        };
        for &other in touching.iter().skip(1).rev() {
            let merged = groups.remove(other);
            let group = &mut groups[into];
            group.findings.extend(merged.findings);
            for path in merged.files {
                if !group.files.contains(&path) {
                    group.files.push(path);
                }
            }
        }
        groups[into].take(index, files);
    }
    for group in &mut groups {
        group
            .findings
            .sort_by_key(|i| chosen.iter().position(|c| c == i));
    }
    groups
        .into_iter()
        .flat_map(|group| split(stored, group, cap))
        .collect()
}

impl<'a> Group<'a> {
    fn take(&mut self, finding: usize, files: Vec<&'a str>) {
        self.findings.push(finding);
        for path in files {
            if !self.files.contains(&path) {
                self.files.push(path);
            }
        }
    }
}

/// A group of more than `cap` findings as pieces of at most `cap` each; any
/// other group, or any group under a `cap` of 0, as it stands. The findings
/// are taken by edit target, targets in the order the group first names
/// them, so one file's findings share a piece where they fit. Pieces can
/// still share a file, and [`Compose::chain`] orders those that do.
fn split<'a>(stored: &'a Store, group: Group<'a>, cap: usize) -> Vec<Group<'a>> {
    if cap == 0 || group.findings.len() <= cap {
        return vec![group];
    }
    let target = |index: usize| stored.findings[index].edited_paths().first().copied();
    let mut targets: Vec<Option<&str>> = Vec::new();
    for &index in &group.findings {
        let target = target(index);
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    let mut findings = group.findings;
    findings.sort_by_key(|&index| targets.iter().position(|t| *t == target(index)));
    findings
        .chunks(cap)
        .map(|chunk| {
            let mut piece = Group {
                findings: Vec::new(),
                files: Vec::new(),
            };
            for &index in chunk {
                piece.take(index, stored.findings[index].edited_paths());
            }
            piece
        })
        .collect()
}

/// The fields of a prose fix that say what its edit describes. Evidence,
/// citations and a bare symbol are left out: they name code the finding read,
/// not code its edit restates.
const NAMING_FIELDS: &[&str] = &["edit", "old", "fix", "fix_sketch", "failure_scenario"];

/// Each chosen prose-target finding whose text names, in full or by a
/// basename unique among the chosen executable paths, an executable path
/// another group's finding edits; with each run whose catalogue could not be
/// loaded, whose findings are left unordered. Catalogues load once per run,
/// and only when at least two groups exist.
fn interactions(
    stored: &Store,
    root: &Path,
    chosen: &[usize],
    groups: &[Group],
) -> (Vec<Interaction>, Vec<JsonValue>) {
    if groups.len() < 2 {
        return (Vec::new(), Vec::new());
    }
    let mut globs: HashMap<&str, Option<RoutingGlobs>> = HashMap::new();
    let mut skipped = Vec::new();
    for &index in chosen {
        let run = stored.findings[index].run.as_str();
        if globs.contains_key(run) {
            continue;
        }
        let loaded = stored
            .runs
            .iter()
            .find(|r| r.id == run)
            .ok_or_else(|| anyhow::anyhow!("no run {run} in this store"))
            .and_then(|r| run_catalogue(root, r))
            .and_then(|catalogue| catalogue.routing().compile());
        match loaded {
            Ok(compiled) => {
                globs.insert(run, Some(compiled));
            }
            Err(e) => {
                skipped.push(json!({"run": run, "reason": e.to_string()}));
                globs.insert(run, None);
            }
        }
    }
    let globs_of = |index: usize| {
        globs
            .get(stored.findings[index].run.as_str())
            .and_then(Option::as_ref)
    };
    let group_of: HashMap<usize, usize> = groups
        .iter()
        .enumerate()
        .flat_map(|(at, g)| g.findings.iter().map(move |&i| (i, at)))
        .collect();
    let executable: HashMap<usize, Vec<&str>> = chosen
        .iter()
        .filter_map(|&index| {
            let globs = globs_of(index)?;
            let paths = stored.findings[index]
                .edited_paths()
                .into_iter()
                .filter(|p| globs.kind(p) == FileKind::Code)
                .collect();
            Some((index, paths))
        })
        .collect();
    let mut by_basename: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for &path in executable.values().flatten() {
        by_basename.entry(basename(path)).or_default().insert(path);
    }

    let mut found = Vec::new();
    for &doc in chosen {
        let Some(globs) = globs_of(doc) else {
            continue;
        };
        let f = &stored.findings[doc];
        let Some(&target) = f.edited_paths().first() else {
            continue;
        };
        if globs.kind(target) == FileKind::Code {
            continue;
        }
        let mut text: Vec<&str> = NAMING_FIELDS.iter().filter_map(|k| f.text(k)).collect();
        text.push(&f.summary);
        for &code in chosen {
            if group_of.get(&code) == group_of.get(&doc) {
                continue;
            }
            let Some(paths) = executable.get(&code) else {
                continue;
            };
            let names = paths.iter().find_map(|&path| {
                if text.iter().any(|t| mentions(t, path)) {
                    return Some(path.to_string());
                }
                let base = basename(path);
                let unique = by_basename.get(base).is_some_and(|all| all.len() == 1);
                (unique && base != path && text.iter().any(|t| mentions(t, base)))
                    .then(|| base.to_string())
            });
            if let Some(names) = names {
                found.push(Interaction { doc, code, names });
            }
        }
    }
    (found, skipped)
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Whether `text` holds `name` as a whole path: not glued to a longer path or
/// identifier on either side.
fn mentions(text: &str, name: &str) -> bool {
    let glued_before = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '\\');
    let glued_after = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(glued_before) && !after.is_some_and(glued_after)
    })
}

/// Whether `target` is reachable from `from` over `needs`.
fn reaches(needs: &HashMap<u32, Vec<u32>>, from: u32, target: u32) -> bool {
    let mut seen = BTreeSet::new();
    let mut stack = vec![from];
    while let Some(task) = stack.pop() {
        if task == target {
            return true;
        }
        if seen.insert(task) {
            stack.extend(needs.get(&task).into_iter().flatten().copied());
        }
    }
    false
}

struct Compose<'a> {
    interactions: &'a [Interaction],
    root: &'a Path,
    stored: &'a Store,
    projected: &'a [Row],
    store_rel: &'a str,
    store_flag: &'a str,
    flow: &'a str,
    milestone: &'a str,
    settle_milestone: &'a str,
    rules: &'a [ScopedRule],
}

/// A row to mint and the findings it fixes, or settles when `settle`.
struct NewRow {
    row: JsonValue,
    findings: Vec<String>,
    settle: bool,
}

impl Compose<'_> {
    /// The rows still to mint against `tasks`, fix rows before settle rows,
    /// and the findings already linked to a live task there. Ids are
    /// predicted from `next_id`, which is what `add-many` mints from.
    fn plan(
        &self,
        tasks: &crate::tasks::Store,
        groups: &[Group],
        settle: &[usize],
    ) -> (Vec<NewRow>, TaskOutcome) {
        let mut outcome = TaskOutcome::default();
        let mut task_of: HashMap<String, u32> = HashMap::new();
        let mut pending: Vec<Vec<usize>> = Vec::new();
        for group in groups {
            let mut unlinked = Vec::new();
            for &index in &group.findings {
                let id = &self.stored.findings[index].id;
                match live_task(tasks, self.store_rel, id, false) {
                    Some(row) => {
                        task_of.insert(id.clone(), row.id);
                        outcome.placed.push(Placed {
                            finding: id.clone(),
                            task: row.id,
                            r#ref: row.r#ref.clone(),
                            action: "linked",
                            settle: false,
                        });
                    }
                    None => unlinked.push(index),
                }
            }
            if !unlinked.is_empty() {
                pending.push(unlinked);
            }
        }
        let first = tasks.next_id();
        for (at, findings) in pending.iter().enumerate() {
            for &index in findings {
                task_of.insert(self.stored.findings[index].id.clone(), first + at as u32);
            }
        }
        let mut needs: Vec<Vec<u32>> = pending
            .iter()
            .enumerate()
            .map(|(at, findings)| {
                let own = first + at as u32;
                let mut needs: Vec<u32> = Vec::new();
                for &index in findings {
                    let f = &self.stored.findings[index];
                    for dep in &f.depends_on {
                        let task = task_of
                            .get(dep)
                            .copied()
                            .or_else(|| live_task(tasks, self.store_rel, dep, false).map(|r| r.id));
                        match task {
                            Some(task) if task == own => {}
                            Some(task) => {
                                if !needs.contains(&task) {
                                    needs.push(task);
                                }
                            }
                            None => outcome
                                .dropped_deps
                                .push(json!({"finding": f.id, "depends_on": dep})),
                        }
                    }
                }
                needs
            })
            .collect();
        let upstream = self.order(&pending, first, &task_of, &mut needs, &mut outcome);
        self.chain(&pending, first, &mut needs);
        let mut rows = pending
            .iter()
            .zip(needs)
            .zip(upstream)
            .map(|((findings, needs), upstream)| self.row(findings, needs, &upstream))
            .collect::<Vec<NewRow>>();
        for &index in settle {
            let f = &self.stored.findings[index];
            match live_task(tasks, self.store_rel, &f.id, true) {
                Some(row) => outcome.placed.push(Placed {
                    finding: f.id.clone(),
                    task: row.id,
                    r#ref: row.r#ref.clone(),
                    action: "linked",
                    settle: true,
                }),
                None => rows.push(self.settle_row(index)),
            }
        }
        (rows, outcome)
    }

    /// Adds to `needs` an edge from the later to the earlier of each two
    /// pending rows that hold the same file, unless `needs` already orders
    /// the pair either way. Only the pieces of one split group share a file.
    fn chain(&self, pending: &[Vec<usize>], first: u32, needs: &mut [Vec<u32>]) {
        let files: Vec<Vec<&str>> = pending
            .iter()
            .map(|findings| {
                let mut files = Vec::new();
                for &index in findings {
                    files.extend(self.stored.findings[index].edited_paths());
                }
                files
            })
            .collect();
        for later in 1..pending.len() {
            for earlier in (0..later).rev() {
                if !files[later].iter().any(|p| files[earlier].contains(p)) {
                    continue;
                }
                let (from, to) = (first + later as u32, first + earlier as u32);
                let graph: HashMap<u32, Vec<u32>> = needs
                    .iter()
                    .enumerate()
                    .map(|(i, n)| (first + i as u32, n.clone()))
                    .collect();
                if !reaches(&graph, from, to) && !reaches(&graph, to, from) {
                    needs[later].push(to);
                }
            }
        }
    }

    /// Adds to `needs` each interaction's edge from a pending row's doc fix
    /// to the code fix's task, once per pair of tasks, and returns per row the
    /// upstream tasks and code findings it must check its edit against. An
    /// edge that would close a cycle is dropped and reported instead.
    fn order(
        &self,
        pending: &[Vec<usize>],
        first: u32,
        task_of: &HashMap<String, u32>,
        needs: &mut [Vec<u32>],
        outcome: &mut TaskOutcome,
    ) -> Vec<Vec<(u32, usize)>> {
        let mut upstream: Vec<Vec<(u32, usize)>> = vec![Vec::new(); pending.len()];
        for edge in self.interactions {
            let Some(at) = pending.iter().position(|row| row.contains(&edge.doc)) else {
                continue;
            };
            let own = first + at as u32;
            let doc = &self.stored.findings[edge.doc];
            let code = &self.stored.findings[edge.code];
            let Some(&task) = task_of.get(&code.id) else {
                continue;
            };
            if task == own || needs[at].contains(&task) {
                continue;
            }
            let graph: HashMap<u32, Vec<u32>> = needs
                .iter()
                .enumerate()
                .map(|(i, n)| (first + i as u32, n.clone()))
                .collect();
            if reaches(&graph, task, own) {
                outcome.dropped_deps.push(json!({
                    "finding": doc.id,
                    "interacts_with": code.id,
                    "skipped": "cycle",
                }));
                continue;
            }
            needs[at].push(task);
            upstream[at].push((task, edge.code));
            outcome.ordered.push(json!({
                "task": own,
                "needs": task,
                "finding": doc.id,
                "names": edge.names,
            }));
        }
        upstream
    }

    /// A settle task: one deep worker writes a note that proposes the
    /// missing evidence or refutes the finding.
    fn settle_row(&self, index: usize) -> NewRow {
        let f = &self.stored.findings[index];
        let note = format!(
            "{}notes/settle/{}.md",
            FlowPaths::new(self.flow).docs_dir,
            f.id
        );
        let missing = match f.text("blocked_missing").unwrap_or_default().trim() {
            "" => f.summary.trim(),
            missing => missing,
        };
        let description = description(&self.projected[index]);
        let mut detail = format!("{}: {}\n", f.id, f.summary.trim());
        if !description.is_empty() {
            detail.push_str(&description);
            detail.push('\n');
        }
        detail.push_str(&format!(
            "Blocked on evidence: {missing}\n\nWrite {note}. Its first line opens `Proposal:` \
             with the evidence and the fix it supports, or `Refuted:` with why the finding \
             does not hold."
        ));
        let mut constraints = vec!["Touch no file outside this task's files.".to_string()];
        append_scoped(self.rules, &[note.as_str()], &mut constraints);
        let mut row = Map::new();
        row.insert(
            "title".into(),
            json!(format!("Settle {}: {}", f.id, f.summary.trim())),
        );
        row.insert("effort".into(), json!("M"));
        row.insert("files".into(), json!([note]));
        row.insert("file_notes".into(), json!({ note.clone(): "(new)" }));
        row.insert("needs".into(), json!([]));
        row.insert("milestone".into(), json!(self.settle_milestone));
        row.insert(
            "action".into(),
            json!(format!(
                "{}: find the missing evidence and write a proposal note",
                f.id
            )),
        );
        row.insert("detail".into(), json!(detail));
        row.insert(
            "spec".into(),
            json!({
                "outcome": format!(
                    "{note} opens `Proposal:` or `Refuted:` and answers what {} is missing: {missing}",
                    f.id
                ),
                "constraints": constraints,
                "accept": [{
                    "behaviour": format!("the settle note for {} opens with a proposal or a refutation", f.id),
                    "check": format!("head -n 1 {note} | grep -Eq '^(Proposal|Refuted):'"),
                    "kind": "forward",
                    "writes_build": false,
                }],
                "executor": "deep",
                "precedent": ["none found: this task writes a proposal and changes no code"],
            }),
        );
        row.insert(
            "reason".into(),
            json!(format!("apply {}: {}", self.store_rel, f.id)),
        );
        row.insert("review_store".into(), json!(self.store_rel));
        row.insert("settles".into(), json!([f.id]));
        NewRow {
            row: JsonValue::Object(row),
            findings: vec![f.id.clone()],
            settle: true,
        }
    }

    fn row(&self, findings: &[usize], needs: Vec<u32>, upstream: &[(u32, usize)]) -> NewRow {
        let found: Vec<&Finding> = findings.iter().map(|&i| &self.stored.findings[i]).collect();
        let ids: Vec<String> = found.iter().map(|f| f.id.clone()).collect();
        let files = distinct(found.iter().flat_map(|f| f.edited_paths()));
        let mut file_notes = Map::new();
        for f in &found {
            for path in f.list("fix_files").map(str::trim) {
                if !path.is_empty() && !self.root.join(path).exists() {
                    file_notes.insert(path.to_string(), json!("(new)"));
                }
            }
        }
        let title = match found.len() {
            1 => found[0].summary.trim().to_string(),
            n => format!("{} (and {} more)", found[0].summary.trim(), n - 1),
        };
        let effort = if found.iter().any(|f| f.text("effort") == Some("medium")) {
            "M"
        } else {
            "S"
        };
        let action: Vec<String> = found
            .iter()
            .map(|f| format!("{}: {}", f.id, f.summary.trim()))
            .collect();
        let detail: Vec<String> = findings
            .iter()
            .map(|&i| {
                let f = &self.stored.findings[i];
                let mut block = format!("{}:\n{}", f.id, description(&self.projected[i]));
                let sketch = f.text("fix_sketch").unwrap_or_default().trim();
                if !sketch.is_empty() {
                    block.push_str(&format!("\nFix sketch: {sketch}"));
                }
                block
            })
            .collect();
        let (precedent, extended) = precedent(&found, &files);
        let behaviour = if extended.is_empty() {
            "Change no behaviour the finding does not name.".to_string()
        } else {
            format!(
                "Change no behaviour the finding does not name, except that {} may be improved \
                 for all its users; name in your note what they will see changed.",
                extended.join(", ")
            )
        };
        let mut constraints = vec![
            "Touch no file outside this task's files.".to_string(),
            behaviour,
        ];
        for f in &found {
            let answer = f.text("decision_answer").unwrap_or_default().trim();
            if answer.is_empty() {
                continue;
            }
            constraints.push(if found.len() == 1 {
                format!("Decision: {answer}")
            } else {
                format!("Decision on {}: {answer}", f.id)
            });
        }
        for &(task, index) in upstream {
            let code = &self.stored.findings[index];
            let at = match code.symbol.trim() {
                "" => code.file.trim().to_string(),
                symbol => format!("{}::{symbol}", code.file.trim()),
            };
            constraints.push(format!(
                "Task {task} changes {at}; once it is done, check this edit against that code \
                 and return failed if the finding no longer holds."
            ));
        }
        append_scoped(self.rules, &files, &mut constraints);
        let outcome: Vec<String> = found.iter().map(|f| outcome(f)).collect();
        let premises: Vec<JsonValue> = found
            .iter()
            .map(|f| {
                json!({
                    "claim": format!("{}'s anchor holds", f.id),
                    "check": anchor_check(&f.id, self.store_flag),
                    "at": "base",
                })
            })
            .collect();
        let mut accept: Vec<JsonValue> = Vec::new();
        for entry in found.iter().map(|f| self.accept(f)) {
            if !accept.contains(&entry) {
                accept.push(entry);
            }
        }
        let lite = files.len() <= 2
            && found.iter().all(|f| {
                f.kind == Kind::Cleanup || matches!(f.text("effort"), Some("trivial" | "small"))
            });
        let mut row = Map::new();
        row.insert("title".into(), json!(title));
        row.insert("effort".into(), json!(effort));
        row.insert("files".into(), json!(files));
        if !file_notes.is_empty() {
            row.insert("file_notes".into(), JsonValue::Object(file_notes));
        }
        row.insert("needs".into(), json!(needs));
        row.insert("milestone".into(), json!(self.milestone));
        row.insert("action".into(), json!(action.join("\n")));
        row.insert("detail".into(), json!(detail.join("\n\n")));
        let mut spec = json!({
            "outcome": outcome.join("\n"),
            "constraints": constraints,
            "premises": premises,
            "accept": accept,
            "executor": if lite { "lite" } else { "deep" },
        });
        if !precedent.is_empty() {
            spec["precedent"] = json!(precedent);
        }
        row.insert("spec".into(), spec);
        row.insert(
            "reason".into(),
            json!(format!("apply {}: {}", self.store_rel, ids.join(", "))),
        );
        row.insert("review_store".into(), json!(self.store_rel));
        row.insert("fixes".into(), json!(ids));
        NewRow {
            row: JsonValue::Object(row),
            findings: ids,
            settle: false,
        }
    }

    /// A `remove` cleanup with `old` is checked by its anchor being gone,
    /// which the worker runs. Every other finding gives its row the one
    /// milestone-wide reproduce check, the same string on every row, which the
    /// gate runs and which reads the milestone's defects alone.
    fn accept(&self, f: &Finding) -> JsonValue {
        let removes = f.kind == Kind::Cleanup
            && f.text("direction") == Some("remove")
            && !f.text("old").unwrap_or_default().trim().is_empty();
        if removes {
            json!({
                "behaviour": format!("{}'s removed text is gone from its edit target", f.id),
                "check": gone_check(&f.id, self.store_flag),
                "kind": "forward",
                "writes_build": false,
            })
        } else {
            json!({
                "behaviour": "every defect this milestone fixes no longer reproduces",
                "check": reproduce_check(self.flow, self.milestone, self.store_flag),
                "kind": "forward",
                "run_by": "gate",
                "writes_build": false,
            })
        }
    }
}

/// The `precedent` entries the findings' `owner`s give a row holding `files`,
/// `extend` for an owner among them and `call` for any other, and the owners
/// the row extends. Neither list repeats an entry.
fn precedent<'f>(found: &[&'f Finding], files: &[&str]) -> (Vec<String>, Vec<&'f str>) {
    let mut entries: Vec<String> = Vec::new();
    let mut extended: Vec<&str> = Vec::new();
    for &f in found {
        let owner = f.text("owner").unwrap_or_default().trim();
        if owner.is_empty() {
            continue;
        }
        let held = files.iter().any(|file| owns_folded(file, owner));
        if held && !extended.contains(&owner) {
            extended.push(owner);
        }
        let usage = if held { Use::Extend } else { Use::Call };
        let concern = f.text("owner_concern").unwrap_or_default().trim();
        let entry = entry(usage, owner, concern);
        if !entries.contains(&entry) {
            entries.push(entry);
        }
    }
    (entries, extended)
}

/// `fix` or `edit` (with `old`, `target_file` and `instances`), then
/// `failure_scenario`, one per line.
fn description(projected: &Row) -> String {
    let get = |key: &str| {
        projected
            .get(key)
            .and_then(JsonValue::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
    };
    let mut lines = Vec::new();
    if let Some(fix) = get("fix") {
        lines.push(format!("Fix: {fix}"));
    }
    if let Some(edit) = get("edit") {
        match get("direction") {
            Some(direction) => lines.push(format!("Edit ({direction}): {edit}")),
            None => lines.push(format!("Edit: {edit}")),
        }
    }
    if let Some(old) = get("old") {
        lines.push(format!("Old text: {old}"));
    }
    if let Some(target) = get("target_file") {
        lines.push(format!("Target file: {target}"));
    }
    if let Some(instances) = projected.get("instances").and_then(JsonValue::as_array) {
        let sites: Vec<&str> = instances.iter().filter_map(JsonValue::as_str).collect();
        if !sites.is_empty() {
            lines.push(format!("Instances: {}", sites.join(", ")));
        }
    }
    if let Some(scenario) = get("failure_scenario") {
        lines.push(format!("Failure scenario: {scenario}"));
    }
    lines.join("\n")
}

fn outcome(f: &Finding) -> String {
    match f.kind {
        Kind::Defect => {
            let scenario = f.text("failure_scenario").unwrap_or_default().trim();
            let scenario = if scenario.is_empty() {
                f.summary.trim()
            } else {
                scenario
            };
            format!("{}: the failure no longer happens: {scenario}", f.id)
        }
        _ => format!("{}: the change is made: {}", f.id, f.summary.trim()),
    }
}

/// The task already fixing `finding` of `review_store`, or settling it when
/// `settle`, that has not yet landed: a live row with no `commit`, not
/// deferred. A link to a committed row is an earlier round for a finding
/// since reopened, so it does not count.
fn live_task<'t>(
    tasks: &'t crate::tasks::Store,
    review_store: &str,
    finding: &str,
    settle: bool,
) -> Option<&'t TaskRow> {
    let refs: BTreeSet<&str> = tasks
        .finding_links
        .iter()
        .filter(|l| {
            let ids = if settle { &l.settles } else { &l.fixes };
            l.store == review_store && ids.iter().any(|id| id == finding)
        })
        .map(|l| l.r#ref.as_str())
        .collect();
    tasks.items.iter().find(|row| {
        refs.contains(row.r#ref.as_str()) && !row.has_commit() && row.status != Status::Deferred
    })
}

/// Marks each placed finding `scheduled` with its flow and task ref while it
/// is still `open`; one that moved meanwhile is returned as stale.
fn mark_scheduled(store: &mut Store, placed: &[Placed], flow: &str) -> Vec<JsonValue> {
    let mut stale = Vec::new();
    for p in placed {
        let Some(f) = store.findings.iter_mut().find(|f| f.id == p.finding) else {
            stale.push(json!({"finding": p.finding, "reason": "no longer in this store"}));
            continue;
        };
        if f.status() != FindingStatus::Open {
            stale.push(json!({"finding": p.finding, "status": f.status().as_str()}));
            continue;
        }
        f.set_status(FindingStatus::Scheduled, &[]);
        f.rest
            .insert("apply_flow".into(), TomlValue::String(flow.to_string()));
        f.rest
            .insert("apply_task".into(), TomlValue::String(p.r#ref.clone()));
        f.rest
            .insert("apply_task_id".into(), TomlValue::Integer(p.task.into()));
    }
    stale
}

#[cfg(test)]
mod tests {
    use super::*;

    const STORE: &str = r#"
schema_version = 3

[[findings]]
id = "F1"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 1
symbol = "a::count"
summary = "the count is off by one"
severity = "major"
failure_scenario = "a two-row input returns one row"
fix = "count from zero"
status = "open"

[[findings]]
id = "F2"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "cleanup"
lens = "dry"
route = "checker"
file = "src/b.rs"
line = 1
symbol = "b::unused"
summary = "nothing calls it"
direction = "remove"
edit = "delete it"
old = "fn unused() {}"
status = "open"
"#;

    #[test]
    fn minted_checks_are_recognised() {
        let doc: TomlValue = toml::from_str(STORE).expect("fixture parses");
        let stored = store::from_toml(&doc).expect("fixture is a review store");
        let projected = vec![Row::new(); stored.findings.len()];
        let compose = Compose {
            interactions: &[],
            root: Path::new("."),
            stored: &stored,
            projected: &projected,
            store_rel: ".claude/review/t.toml",
            store_flag: "--scope t",
            flow: "f",
            milestone: "A",
            settle_milestone: "",
            rules: &[],
        };
        let minted = |finding: usize| {
            let row = compose.row(&[finding], Vec::new(), &[]).row;
            let check = |list: &str| {
                row["spec"][list][0]["check"]
                    .as_str()
                    .expect("a minted check")
                    .to_string()
            };
            (check("premises"), check("accept"))
        };

        let (premise, accept) = minted(0);
        assert!(is_anchor_check(&premise), "{premise}");
        assert!(is_reproduce_status(&accept), "{accept}");
        assert!(!is_anchor_check(&accept), "{accept}");
        assert!(!is_gone_check_of(&accept, &premise), "{accept}");

        let (other, gone) = minted(1);
        assert!(is_anchor_check(&other), "{other}");
        assert!(is_gone_check_of(&gone, &other), "{gone}");
        assert!(
            is_gone_check_of(&gone.replace(' ', "  "), &other),
            "spacing does not count"
        );
        assert!(!is_gone_check_of(&gone, &premise), "another finding's");
        assert!(!is_gone_check_of(&other, &other), "no flag");
        assert!(!is_reproduce_status(&gone), "{gone}");
    }
}
