//! `plan emit lane-check`: whether the latest `implement:<id>` run stayed in
//! its lane. A worker may edit only the files of a started row and may write
//! only `status` and `agent` on its own task row, and nothing enforces either,
//! so this compares the working tree and the task store against what the run
//! was licensed to touch.
//!
//! The store side reads two sources. The `[[changes]]` trail names each field
//! an audited verb wrote inside the run's window. The run's `store_digest`
//! catches a write the trail cannot show, section by section, with every
//! dispatched row's `status` and `agent` left out of it. `plan emit
//! launch-args` takes the digest before the Workflow starts and prints when,
//! as `digest_at`, which opens the window; a run whose digest `plan run start`
//! took itself has no `digest_at`, and its window opens at `started`.
//! `--preflight` reads no run and checks the tree against the started rows.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use jiff::Timestamp;
use serde_json::{Value as JsonValue, json};
use sha2::{Digest, Sha256};
use toml::Value as TomlValue;
use toml::value::Datetime;

use super::claims::{self, Claims, FlowPaths};
use super::emit::{WORKER_AGENTS, load_milestone_store};
use super::schema::{Run, RunState};
use super::schema_request::{Request, Ruling};
use super::store;
use super::worktree;
use crate::cli::{PlanEmitLaneCheckArgs, ReadIntegrityArgs};
use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::hex_lower;
use crate::io::repo_or_cwd_root;
use crate::output::print_json_line;
use crate::tasks::schema::{
    Change, ELABORATION_DEFERRED, MILESTONE_REF_PREFIX, Status, Store, normal_path, to_toml,
};
use crate::tasks::{load_store, resolve_store_path};

const STEP_PREFIX: &str = "implement:";
const ELABORATE_PREFIX: &str = "elaborate:";
const REVIEW_STEP: &str = "review";
const REVIEW_STORE: &str = "review-v2.toml";
const PLAN_FAMILY: &str = "plan";
const SIDECAR_SUFFIX: &str = ".sha256";
const DIGEST_HEX_LEN: usize = 16;

/// The store's top-level keys, grouped into the sections a digest names. A key
/// in no group, other than `last_updated`, which every write restamps, falls to
/// `rest`.
const SECTIONS: [(&str, &[&str]); 4] = [
    ("rows", &["items"]),
    ("specs", &["specs"]),
    ("milestones", &["checkpoints", "milestones"]),
    ("changes", &["changes"]),
];
const REST: &str = "rest";
const UNSTAMPED_KEY: &str = "last_updated";
const CHECKPOINT_FIELD: &str = "checkpoint";

/// The store's digest by section, for a run of `step` dispatching `tasks` that
/// started at `started`, with the `digest_at` to record when [`window_open`]
/// moves the window past `started`. Empty unless `step` is an `implement:` step
/// and the flow's task store reads, so a run it cannot cover is never refused.
pub(super) fn run_store_digest(
    slug: &str,
    step: &str,
    tasks: &[u32],
    started: &Datetime,
) -> (BTreeMap<String, String>, Option<Datetime>) {
    if !step.starts_with(STEP_PREFIX) {
        return (BTreeMap::new(), None);
    }
    let read = || -> Result<Store> {
        let path = resolve_store_path(Some(slug), None)?;
        load_store(
            &path,
            &ReadIntegrityArgs {
                verify_integrity: false,
                strict_read: false,
            },
        )
    };
    let Ok(store) = read() else {
        return (BTreeMap::new(), None);
    };
    match window_open(&store, started) {
        Ok(open) if open != *started => (store_digest(&store, tasks, &open), Some(open)),
        _ => (store_digest(&store, tasks, started), None),
    }
}

/// The records of every milestone that was deferred when a window opening at
/// `started` opened, which a second session may elaborate while the run is
/// open. Read from the store and its trail alone, so the digest taken at the
/// open and the one taken at the check agree on the set.
struct Deferred {
    milestones: BTreeSet<String>,
    refs: BTreeSet<String>,
}

impl Deferred {
    /// A milestone's state at the open is the `old` of its first `elaboration`
    /// trail row inside the window; one added inside the window was not there;
    /// one with neither row in the window is in the state it holds now. A
    /// removed row's ref belongs to the milestone its last `checkpoint` trail
    /// row left it in, since no live row carries it.
    fn at_open(store: &Store, started: &Datetime) -> Self {
        let since = instant(started);
        let mut in_window: Vec<&Change> = store
            .changes
            .iter()
            .filter(|change| written_since(change.at.as_ref(), since))
            .collect();
        in_window.sort_by_key(|change| change.at.as_ref().and_then(instant));
        let milestones: BTreeSet<String> = store
            .milestones
            .iter()
            .filter(|spec| {
                let key = milestone_ref(&spec.id);
                let first = in_window.iter().find(|change| {
                    change.r#ref == key && (change.field == "elaboration" || change.field == "*")
                });
                match first {
                    Some(change) if change.field == "elaboration" => {
                        change.old == ELABORATION_DEFERRED
                    }
                    Some(_) => false,
                    None => spec.is_deferred(),
                }
            })
            .map(|spec| spec.id.clone())
            .collect();
        let mut refs: BTreeSet<String> = store
            .items
            .iter()
            .filter(|row| milestones.contains(&row.checkpoint))
            .map(|row| row.r#ref.clone())
            .collect();
        let live: BTreeSet<&str> = store.items.iter().map(|row| row.r#ref.as_str()).collect();
        let mut removed_from: BTreeMap<&str, &str> = BTreeMap::new();
        for change in &store.changes {
            if change.field == CHECKPOINT_FIELD && !live.contains(change.r#ref.as_str()) {
                let held = match change.new.is_empty() {
                    true => &change.old,
                    false => &change.new,
                };
                removed_from.insert(&change.r#ref, held);
            }
        }
        refs.extend(
            removed_from
                .into_iter()
                .filter(|(_, milestone)| milestones.contains(*milestone))
                .map(|(r#ref, _)| r#ref.to_string()),
        );
        Self { milestones, refs }
    }

    fn owns(&self, change: &Change) -> bool {
        self.refs.contains(&change.r#ref)
            || change
                .r#ref
                .strip_prefix(MILESTONE_REF_PREFIX)
                .is_some_and(|id| self.milestones.contains(id))
    }

    fn drop_from(&self, store: &mut Store) {
        store
            .items
            .retain(|row| !self.milestones.contains(&row.checkpoint));
        for r#ref in &self.refs {
            store.drop_ref_entries(r#ref);
        }
        store
            .checkpoints
            .retain(|entry| !self.milestones.contains(&entry.id));
        store
            .milestones
            .retain(|entry| !self.milestones.contains(&entry.id));
        store.changes.retain(|change| !self.owns(change));
    }
}

fn milestone_ref(id: &str) -> String {
    format!("{MILESTONE_REF_PREFIX}{id}")
}

/// Each section of `store` hashed with the dispatched rows' `status` and
/// `agent` blanked, the records of a milestone deferred at the open left out,
/// and only the trail rows written before `started`, which are the ones that
/// existed when the digest was taken.
pub(crate) fn store_digest(
    store: &Store,
    dispatched: &[u32],
    started: &Datetime,
) -> BTreeMap<String, String> {
    let mut projected = store.clone();
    projected.last_updated = None;
    Deferred::at_open(store, started).drop_from(&mut projected);
    for row in &mut projected.items {
        if dispatched.contains(&row.id) {
            row.status = Status::Pending;
            row.agent = String::new();
        }
    }
    let since = instant(started);
    projected
        .changes
        .retain(|change| !written_since(change.at.as_ref(), since));
    let TomlValue::Table(root) = to_toml(&projected) else {
        unreachable!("the task store serialises to a table");
    };
    let mut grouped: BTreeMap<&str, Vec<(&str, &TomlValue)>> = BTreeMap::new();
    for (key, value) in &root {
        if key == UNSTAMPED_KEY {
            continue;
        }
        let section = SECTIONS
            .iter()
            .find(|(_, keys)| keys.contains(&key.as_str()))
            .map_or(REST, |(name, _)| name);
        grouped.entry(section).or_default().push((key, value));
    }
    SECTIONS
        .iter()
        .map(|(name, _)| *name)
        .chain([REST])
        .map(|name| {
            let entries = grouped.remove(name).unwrap_or_default();
            let bytes = serde_json::to_vec(&entries).unwrap_or_default();
            let mut hex = hex_lower(&Sha256::digest(&bytes));
            hex.truncate(DIGEST_HEX_LEN);
            (name.to_string(), hex)
        })
        .collect()
}

/// `store_digest` as one shell token, `<section>:<hex>` pairs joined by commas
/// in section order, the form `plan run start --store-digest` reads back.
pub(super) fn encode_digest(digest: &BTreeMap<String, String>) -> String {
    digest
        .iter()
        .map(|(section, hex)| format!("{section}:{hex}"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Reads an [`encode_digest`] token, refusing any that does not name every
/// section exactly once with a lowercase hex digest of the stored length.
pub(super) fn decode_digest(token: &str) -> Result<BTreeMap<String, String>> {
    let expected: BTreeSet<&str> = SECTIONS
        .iter()
        .map(|(name, _)| *name)
        .chain([REST])
        .collect();
    let refuse = |why: String| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "`--store-digest {token}`: {why}; pass the `store_digest` `plan emit launch-args` printed"
            ),
        )
    };
    let mut digest = BTreeMap::new();
    for pair in token.split(',') {
        let Some((section, hex)) = pair.split_once(':') else {
            return Err(refuse(format!("`{pair}` is not `<section>:<hex>`")));
        };
        if !expected.contains(section) {
            return Err(refuse(format!("`{section}` is not a digest section")));
        }
        let is_hex = hex.len() == DIGEST_HEX_LEN
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !is_hex {
            return Err(refuse(format!(
                "`{section}` is not {DIGEST_HEX_LEN} lowercase hex digits"
            )));
        }
        if digest
            .insert(section.to_string(), hex.to_string())
            .is_some()
        {
            return Err(refuse(format!("`{section}` is named twice")));
        }
    }
    if digest.len() != expected.len() {
        let missing: Vec<&str> = expected
            .iter()
            .filter(|section| !digest.contains_key(**section))
            .copied()
            .collect();
        return Err(refuse(format!("missing {}", missing.join(", "))));
    }
    Ok(digest)
}

/// When a digest of `store` taken at `now` opens its window: `now`, or the
/// second after the newest trail row when that row carries `now`'s second or a
/// later one. Stamps are whole seconds, so such a row was written before the
/// digest yet would read as written during the run; a write later in that
/// second falls before the window and changes the `changes` digest instead.
pub(super) fn window_open(store: &Store, now: &Datetime) -> Result<Datetime> {
    let newest = store
        .changes
        .iter()
        .filter_map(|change| change.at.as_ref().and_then(instant))
        .max();
    match (newest, instant(now)) {
        (Some(newest), Some(taken)) if newest >= taken => {
            let text = Timestamp::from_second(newest.as_second() + 1)?.to_string();
            Ok(text.parse()?)
        }
        _ => Ok(*now),
    }
}

/// Where the run's window opens: when its digest was taken.
fn window_start(run: &Run) -> &Datetime {
    run.digest_at.as_ref().unwrap_or(&run.started)
}

fn instant(at: &Datetime) -> Option<Timestamp> {
    at.to_string().parse().ok()
}

/// A trail row with no readable time is counted as written before the run, so
/// it sits in the digest rather than escaping both checks.
fn written_since(at: Option<&Datetime>, since: Option<Timestamp>) -> bool {
    match (at.and_then(instant), since) {
        (Some(at), Some(since)) => at >= since,
        _ => false,
    }
}

fn written_within(at: Option<&Datetime>, run: &Run) -> bool {
    let since = instant(window_start(run));
    if !written_since(at, since) {
        return false;
    }
    match (
        run.finished.as_ref().and_then(instant),
        at.and_then(instant),
    ) {
        (Some(end), Some(at)) => at <= end,
        _ => true,
    }
}

pub(super) fn lane_check(args: PlanEmitLaneCheckArgs) -> Result<()> {
    let PlanEmitLaneCheckArgs {
        target,
        milestone,
        preflight,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    let tasks = load_milestone_store(slug, &milestone, integrity.verify_integrity)?;
    let plan = store::load(
        &store::resolve(slug)?,
        &ReadIntegrityArgs {
            verify_integrity: integrity.verify_integrity,
            strict_read: false,
        },
    )?;
    let root = repo_or_cwd_root()?;
    let sessions = plan_sessions(&plan.runs, &root, slug);

    if preflight {
        let lane = lane_paths(&tasks, &[], &plan.requests);
        let open = sessions.iter().any(Session::is_open);
        let tree = tree_lane(&root, &tasks, &lane, slug, open)?;
        return print_json_line(&json!({
            "ok": true,
            "out_of_lane": tree.out_of_lane,
            "other_flows": tree.other_flows,
            "elaborating": tree.elaborating,
            "clean": tree.out_of_lane.is_empty(),
        }));
    }

    let step = format!("{STEP_PREFIX}{milestone}");
    let Some(run) = plan
        .runs
        .iter()
        .rfind(|run| run.step == step && run.state() != RunState::Skipped)
    else {
        return Err(tagged_err(
            ErrorKind::NotFound,
            None,
            format!("no `{step}` run is recorded in the flow's plan.toml"),
        ));
    };
    if run.tasks.is_empty() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "the latest `{step}` run records no task ids, so nothing says what it \
                 dispatched: it was started without `plan run start --tasks`"
            ),
        ));
    }

    let lane = lane_paths(&tasks, &run.tasks, &plan.requests);
    let overlapping = match instant(&run.started) {
        Some(start) => {
            let end = run.finished.as_ref().and_then(instant);
            sessions.iter().any(|session| session.overlaps(start, end))
        }
        None => false,
    };
    let TreeLane {
        out_of_lane,
        other_flows,
        elaborating,
    } = tree_lane(&root, &tasks, &lane, slug, overlapping)?;
    let mut store_writes = trail_writes(&tasks, run);
    let digest = if run.store_digest.is_empty() {
        "unrecorded"
    } else {
        let now = store_digest(&tasks, &run.tasks, window_start(run));
        let changed: Vec<&String> = run
            .store_digest
            .iter()
            .filter(|(section, hex)| now.get(*section) != Some(*hex))
            .map(|(section, _)| section)
            .collect();
        for section in &changed {
            store_writes.push(json!({ "source": "digest", "section": section }));
        }
        if changed.is_empty() {
            "matched"
        } else {
            "changed"
        }
    };
    let clean = out_of_lane.is_empty() && store_writes.is_empty() && digest == "matched";
    print_json_line(&json!({
        "clean": clean,
        "run_id": run.run_id,
        "out_of_lane": out_of_lane,
        "other_flows": other_flows,
        "elaborating": elaborating,
        "store_writes": store_writes,
        "digest": digest,
    }))
}

/// A plan session of the flow: an `elaborate:<id>` or `review` run of
/// `plan.toml`, or a plan-family run of the flow's review store. Each may
/// write the flow's brief, design and notes beside an implement run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Session {
    started: Timestamp,
    finished: Option<Timestamp>,
}

impl Session {
    fn is_open(&self) -> bool {
        self.finished.is_none()
    }

    /// Whether the session started before a window from `start` to `end`
    /// (`None` while it is open) closed, and did not finish before it opened.
    fn overlaps(&self, start: Timestamp, end: Option<Timestamp>) -> bool {
        end.is_none_or(|end| self.started <= end)
            && self.finished.is_none_or(|finished| finished >= start)
    }
}

/// The flow's plan sessions. A skipped row never ran and is left out, and so
/// is a row whose times do not read. An unreadable review store holds none,
/// which leaves a flow-doc edit out of lane rather than excused.
fn plan_sessions(runs: &[Run], root: &std::path::Path, slug: &str) -> Vec<Session> {
    let mut sessions: Vec<Session> = runs
        .iter()
        .filter(|run| run.step.starts_with(ELABORATE_PREFIX) || run.step == REVIEW_STEP)
        .filter(|run| run.state() != RunState::Skipped)
        .filter_map(|run| {
            Some(Session {
                started: instant(&run.started)?,
                finished: match &run.finished {
                    Some(at) => Some(instant(at)?),
                    None => None,
                },
            })
        })
        .collect();
    let review = root.join(FlowPaths::new(slug).store_dir).join(REVIEW_STORE);
    let doc = std::fs::read_to_string(review)
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok());
    let rows = doc
        .as_ref()
        .and_then(|doc| doc.get("runs"))
        .and_then(TomlValue::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    let text = |row: &TomlValue, key: &str| -> String {
        row.get(key)
            .and_then(TomlValue::as_str)
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    sessions.extend(
        rows.iter()
            .filter(|row| text(row, "family") == PLAN_FAMILY)
            .filter_map(|row| {
                let finished = text(row, "finished");
                Some(Session {
                    started: text(row, "started").parse().ok()?,
                    finished: match finished.is_empty() {
                        true => None,
                        false => Some(finished.parse().ok()?),
                    },
                })
            }),
    );
    sessions
}

/// The working tree measured against a lane.
struct TreeLane {
    out_of_lane: Vec<JsonValue>,
    other_flows: Vec<String>,
    elaborating: Vec<String>,
}

/// Uncommitted paths outside `lane`, each with the rows whose `files` own it,
/// any row of the store counting. The backlog store, the inputs store the
/// question loop writes during a run, and every review store a finding link
/// names are exempt with their sidecars. The flow's store directory and run
/// notes are never read; a path under its docs directory goes to
/// `elaborating` when `plan_session` is set and no row owns it.
///
/// `other_flows` holds the paths under another flow's directories that no
/// row owns: that flow's own records, written by its own session.
fn tree_lane(
    root: &std::path::Path,
    tasks: &Store,
    lane: &Claims,
    slug: &str,
    plan_session: bool,
) -> Result<TreeLane> {
    let flow = FlowPaths::new(slug);
    let uncommitted =
        worktree::uncommitted(root, &[flow.store_dir.clone(), flow.run_notes_dir.clone()])?;
    let exempt = Claims::new(
        Vec::<(u32, String)>::new(),
        flow.exempt_stores
            .iter()
            .cloned()
            .chain(tasks.finding_links.iter().flat_map(|link| {
                let store = normal_path(&link.store);
                [format!("{store}{SIDECAR_SUFFIX}"), store]
            })),
    );
    let every_row = Claims::new(
        tasks
            .items
            .iter()
            .flat_map(|row| row.files.iter().map(|file| (row.id, file.clone()))),
        Vec::<String>::new(),
    );
    let mut tree = TreeLane {
        out_of_lane: Vec::new(),
        other_flows: Vec::new(),
        elaborating: Vec::new(),
    };
    for path in uncommitted
        .iter()
        .filter(|path| !lane.holds(path) && !exempt.holds(path))
    {
        let holders = every_row.holders(path);
        if holders.is_empty() && other_flow_path(path, slug) {
            tree.other_flows.push(path.clone());
        } else if holders.is_empty() && plan_session && claims::owns(&flow.docs_dir, path) {
            tree.elaborating.push(path.clone());
        } else {
            tree.out_of_lane
                .push(json!({ "path": path, "rows": holders }));
        }
    }
    Ok(tree)
}

/// A path inside `.claude/flows/<x>/` or `docs/flows/<x>/` for a flow `x` other
/// than `slug`.
fn other_flow_path(path: &str, slug: &str) -> bool {
    let normal = normal_path(path);
    let Some(rest) = [".claude/flows/", "docs/flows/"]
        .into_iter()
        .find_map(|prefix| normal.strip_prefix(prefix))
    else {
        return false;
    };
    rest.split_once('/')
        .is_some_and(|(flow, inner)| !flow.is_empty() && flow != slug && !inner.is_empty())
}

/// The lane: the files of every `dispatched` row and of every started row not
/// yet committed, whose edits are the flow's own unfinished work, plus each
/// path and each writes target granted on one of those rows' unapplied
/// requests, since the drain has not yet written the grant into the row's
/// `files`.
fn lane_paths(tasks: &Store, dispatched: &[u32], requests: &[Request]) -> Claims {
    let rows: BTreeSet<u32> = tasks
        .items
        .iter()
        .filter(|row| {
            dispatched.contains(&row.id)
                || (WORKER_AGENTS.contains(&row.agent.as_str()) && row.commit.trim().is_empty())
        })
        .map(|row| row.id)
        .collect();
    let files = tasks
        .items
        .iter()
        .filter(|row| rows.contains(&row.id))
        .flat_map(|row| row.files.iter().map(|file| (row.id, file.clone())));
    let grants = requests
        .iter()
        .filter(|request| !request.applied && rows.contains(&request.task))
        .flat_map(|request| {
            request
                .paths
                .iter()
                .filter(|item| item.ruling == Ruling::Granted)
                .map(|item| (request.task, item.path.clone()))
        });
    let writes = requests
        .iter()
        .filter(|request| !request.applied && rows.contains(&request.task))
        .flat_map(|request| {
            request
                .writes
                .iter()
                .filter(|item| item.ruling == Ruling::Granted)
                .map(|item| (request.task, item.path.clone()))
        });
    Claims::new(files.chain(grants).chain(writes), Vec::<String>::new())
}

/// Every trail row written while the run was open. The orchestrator writes none
/// then, and `status` and `agent` leave no trail row, so each one is a write
/// beyond a worker's licence. A row on the records of a milestone deferred at
/// the open is an elaboration's, not a worker's, and is left out.
fn trail_writes(tasks: &Store, run: &Run) -> Vec<JsonValue> {
    let deferred = Deferred::at_open(tasks, window_start(run));
    tasks
        .changes
        .iter()
        .filter(|change| written_within(change.at.as_ref(), run) && !deferred.owns(change))
        .map(|change| {
            let task = tasks
                .items
                .iter()
                .find(|row| row.r#ref == change.r#ref)
                .map(|row| row.id);
            json!({
                "source": "trail",
                "ref": change.r#ref,
                "task": task,
                "field": change.field,
                "old": change.old,
                "new": change.new,
                "actor": change.actor,
                "at": change.at.map(|at| at.to_string()).unwrap_or_default(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::schema_request::{PathItem, RequestStatus, RuledBy, WriteItem};
    use super::*;
    use crate::tasks::schema::{
        BacklogLink, Checkpoint, ELABORATION_ELABORATED, ELABORATION_UPFRONT, Effort, FileNote,
        MilestoneSpec, TaskRow, TaskSpec,
    };

    fn at(text: &str) -> Datetime {
        text.parse().expect("a TOML datetime")
    }

    fn row(id: u32, status: Status, agent: &str) -> TaskRow {
        TaskRow {
            id,
            r#ref: format!("task-{id}"),
            title: format!("Task {id}"),
            effort: Effort::S,
            status,
            checkpoint: "A".to_string(),
            phase: String::new(),
            phase_depth: 0,
            heading_depth: 4,
            files: vec![format!("src/{id}.rs")],
            needs: Vec::new(),
            coupling: Vec::new(),
            deps_note: String::new(),
            action: String::new(),
            detail: String::new(),
            acceptance: String::new(),
            agent: agent.to_string(),
            commit: String::new(),
        }
    }

    fn store() -> Store {
        Store {
            items: vec![row(1, Status::Pending, ""), row(2, Status::Pending, "")],
            specs: vec![TaskSpec {
                r#ref: "task-1".to_string(),
                outcome: "One".to_string(),
                constraints: Vec::new(),
                accept: Vec::new(),
                premises: Vec::new(),
                means: Vec::new(),
                design: Vec::new(),
                precedent: Vec::new(),
                executor: "lite".to_string(),
            }],
            ..Store::default()
        }
    }

    #[test]
    fn window_open_steps_past_a_trail_row_of_the_same_second() {
        let now = at("2026-11-11T15:23:04Z");
        let mut tasks = store();
        assert_eq!(window_open(&tasks, &now).unwrap(), now);
        tasks.changes.push(change("2026-11-11T15:23:03Z", "detail"));
        assert_eq!(window_open(&tasks, &now).unwrap(), now);
        tasks.changes.push(change("2026-11-11T15:23:04Z", "detail"));
        let open = window_open(&tasks, &now).unwrap();
        assert_eq!(open, at("2026-11-11T15:23:05Z"));

        let run = Run {
            step: "implement:A".to_string(),
            workflow: String::new(),
            args_hash: String::new(),
            run_id: "wf_1".to_string(),
            session: String::new(),
            started: at("2026-11-11T15:23:09Z"),
            finished: None,
            skip_reason: String::new(),
            outcome: None,
            reason: String::new(),
            tasks: vec![1],
            store_digest: BTreeMap::new(),
            digest_at: Some(open),
            transcript_dirs: Vec::new(),
        };
        assert!(trail_writes(&tasks, &run).is_empty());
        let taken = store_digest(&tasks, &[1], &open);
        tasks.changes.push(change("2026-11-11T15:23:04Z", "files"));
        assert_ne!(
            store_digest(&tasks, &[1], &open)["changes"],
            taken["changes"]
        );
    }

    fn change(when: &str, field: &str) -> Change {
        Change {
            at: Some(at(when)),
            r#ref: "task-1".to_string(),
            field: field.to_string(),
            old: "a".to_string(),
            new: "b".to_string(),
            actor: "orchestrator".to_string(),
            reason: "r".to_string(),
        }
    }

    const STARTED: &str = "2026-11-11T12:00:00Z";

    fn changed(before: &Store, after: &Store) -> Vec<String> {
        let started = at(STARTED);
        let old = store_digest(before, &[1], &started);
        let new = store_digest(after, &[1], &started);
        old.keys()
            .filter(|section| old.get(*section) != new.get(*section))
            .cloned()
            .collect()
    }

    #[test]
    fn the_digest_names_every_section() {
        let digest = store_digest(&store(), &[1], &at(STARTED));
        assert_eq!(
            digest.keys().collect::<Vec<_>>(),
            ["changes", "milestones", "rest", "rows", "specs"]
        );
        assert!(digest.values().all(|hex| hex.len() == DIGEST_HEX_LEN));
    }

    #[test]
    fn status_and_agent_on_a_dispatched_row_leave_the_digest_alone() {
        let before = store();
        let mut after = store();
        after.items[0].status = Status::Done;
        after.items[0].agent = "plan-worker-lite".to_string();
        after.last_updated = Some(at("2026-11-11T13:00:00Z"));
        assert!(changed(&before, &after).is_empty());
    }

    #[test]
    fn status_on_a_row_the_run_did_not_dispatch_changes_the_rows_section() {
        let before = store();
        let mut after = store();
        after.items[1].status = Status::Done;
        assert_eq!(changed(&before, &after), ["rows"]);
    }

    #[test]
    fn any_other_field_on_a_dispatched_row_changes_the_rows_section() {
        let before = store();
        let mut after = store();
        after.items[0].files.push("src/extra.rs".to_string());
        assert_eq!(changed(&before, &after), ["rows"]);
    }

    #[test]
    fn a_spec_or_milestone_write_names_its_own_section() {
        let before = store();
        let mut after = store();
        after.specs[0].constraints.push("new".to_string());
        assert_eq!(changed(&before, &after), ["specs"]);

        let mut after = store();
        after.checkpoints.push(crate::tasks::schema::Checkpoint {
            id: "B".to_string(),
            rationale: String::new(),
        });
        assert_eq!(changed(&before, &after), ["milestones"]);
    }

    #[test]
    fn trail_rows_after_the_start_stay_out_of_the_digest_and_earlier_ones_count() {
        let mut before = store();
        before.changes.push(change("2026-11-11T11:00:00Z", "files"));
        let mut after = before.clone();
        after.changes.push(change("2026-11-11T12:30:00Z", "files"));
        assert!(changed(&before, &after).is_empty());

        let mut rewritten = before.clone();
        rewritten.changes[0].new = "c".to_string();
        assert_eq!(changed(&before, &rewritten), ["changes"]);
    }

    #[test]
    fn the_trail_window_runs_from_the_start_to_the_finish() {
        let mut tasks = store();
        tasks.changes = vec![
            change("2026-11-11T11:59:59Z", "before"),
            change("2026-11-11T12:00:00Z", "at-start"),
            change("2026-11-11T12:10:00Z", "during"),
            change("2026-11-11T12:20:01Z", "after"),
        ];
        let mut run = Run {
            step: "implement:A".to_string(),
            workflow: String::new(),
            args_hash: String::new(),
            run_id: "wf_1".to_string(),
            session: String::new(),
            started: at(STARTED),
            finished: Some(at("2026-11-11T12:20:00Z")),
            skip_reason: String::new(),
            outcome: None,
            reason: String::new(),
            tasks: vec![1],
            store_digest: BTreeMap::new(),
            digest_at: None,
            transcript_dirs: Vec::new(),
        };
        let fields = |run: &Run| -> Vec<String> {
            trail_writes(&tasks, run)
                .iter()
                .map(|w| w["field"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(fields(&run), ["at-start", "during"]);
        assert_eq!(trail_writes(&tasks, &run)[0]["task"], json!(1));

        run.digest_at = Some(at("2026-11-11T11:59:00Z"));
        assert_eq!(fields(&run), ["before", "at-start", "during"]);

        run.digest_at = None;
        run.finished = None;
        assert_eq!(fields(&run), ["at-start", "during", "after"]);
    }

    fn milestone(id: &str, elaboration: &str) -> MilestoneSpec {
        MilestoneSpec {
            id: id.to_string(),
            gates: Vec::new(),
            elaboration: elaboration.to_string(),
            defer_reason: String::new(),
            gate_probes: Vec::new(),
            after: Vec::new(),
            ui_states: Vec::new(),
            ui_controls: Vec::new(),
            external_gates: Vec::new(),
            baseline_gates: Vec::new(),
            baseline_proofs: Vec::new(),
            ui: None,
            gate_reruns: Vec::new(),
            gate_locks: Vec::new(),
            base_links: Vec::new(),
            base_copies: Vec::new(),
            base_overlays: Vec::new(),
            base_cleanup: String::new(),
        }
    }

    fn trail(when: &str, r#ref: &str, field: &str, old: &str, new: &str) -> Change {
        Change {
            at: Some(at(when)),
            r#ref: r#ref.to_string(),
            field: field.to_string(),
            old: old.to_string(),
            new: new.to_string(),
            actor: "orchestrator".to_string(),
            reason: "r".to_string(),
        }
    }

    fn spec(r#ref: &str, outcome: &str) -> TaskSpec {
        TaskSpec {
            r#ref: r#ref.to_string(),
            outcome: outcome.to_string(),
            constraints: Vec::new(),
            accept: Vec::new(),
            premises: Vec::new(),
            means: Vec::new(),
            design: Vec::new(),
            precedent: Vec::new(),
            executor: "lite".to_string(),
        }
    }

    /// Milestone A runs rows 1 and 2; milestone B is deferred with row 3.
    fn flow_with_deferred() -> Store {
        let mut tasks = store();
        let mut deferred = row(3, Status::Pending, "");
        deferred.checkpoint = "B".to_string();
        tasks.items.push(deferred);
        tasks.specs.push(spec("task-3", "Three"));
        tasks.checkpoints = vec![
            Checkpoint {
                id: "A".to_string(),
                rationale: String::new(),
            },
            Checkpoint {
                id: "B".to_string(),
                rationale: String::new(),
            },
        ];
        tasks.milestones = vec![
            milestone("A", ELABORATION_UPFRONT),
            milestone("B", ELABORATION_DEFERRED),
        ];
        tasks.audit = true;
        tasks
            .changes
            .push(trail("2026-11-11T11:00:00Z", "milestone:B", "*", "", "B"));
        tasks
    }

    fn elaborate_b(tasks: &mut Store) {
        let mut added = row(4, Status::Pending, "");
        added.checkpoint = "B".to_string();
        tasks.items.push(added);
        tasks.specs.push(spec("task-4", "Four"));
        tasks.file_notes.push(FileNote {
            r#ref: "task-4".to_string(),
            file: "src/4.rs".to_string(),
            note: "new".to_string(),
        });
        tasks.backlog_links.push(BacklogLink {
            r#ref: "task-4".to_string(),
            closes: vec!["B-00000000".to_string()],
            refs: Vec::new(),
        });
        tasks
            .changes
            .push(trail("2026-11-11T12:05:00Z", "task-4", "*", "", "Task 4"));
        tasks.specs[1].outcome = "Three, elaborated".to_string();
        tasks.changes.push(trail(
            "2026-11-11T12:06:00Z",
            "task-3",
            "outcome",
            "Three",
            "Three, elaborated",
        ));
        tasks.milestones[1].elaboration = ELABORATION_ELABORATED.to_string();
        tasks.changes.push(trail(
            "2026-11-11T12:07:00Z",
            "milestone:B",
            "elaboration",
            ELABORATION_DEFERRED,
            ELABORATION_ELABORATED,
        ));
    }

    fn run_from(started: &str) -> Run {
        Run {
            step: "implement:A".to_string(),
            workflow: String::new(),
            args_hash: String::new(),
            run_id: "wf_1".to_string(),
            session: String::new(),
            started: at(started),
            finished: None,
            skip_reason: String::new(),
            outcome: None,
            reason: String::new(),
            tasks: vec![1],
            store_digest: BTreeMap::new(),
            digest_at: None,
            transcript_dirs: Vec::new(),
        }
    }

    #[test]
    fn elaborating_a_milestone_deferred_at_the_open_is_no_lane_write() {
        let before = flow_with_deferred();
        let mut after = before.clone();
        elaborate_b(&mut after);
        assert!(changed(&before, &after).is_empty());
        assert!(trail_writes(&after, &run_from(STARTED)).is_empty());
    }

    #[test]
    fn removing_a_row_of_a_milestone_deferred_at_the_open_is_no_lane_write() {
        let mut before = flow_with_deferred();
        before
            .changes
            .push(trail("2026-11-11T11:00:00Z", "task-3", "*", "", "Task 3"));
        let mut after = before.clone();
        after.items.retain(|row| row.id != 3);
        after.drop_ref_entries("task-3");
        after
            .changes
            .push(trail("2026-11-11T12:05:00Z", "task-3", "*", "Task 3", ""));
        after.changes.push(trail(
            "2026-11-11T12:05:00Z",
            "task-3",
            "checkpoint",
            "B",
            "",
        ));
        assert!(changed(&before, &after).is_empty());
        assert!(trail_writes(&after, &run_from(STARTED)).is_empty());
    }

    #[test]
    fn removing_a_row_of_the_running_milestone_is_still_reported() {
        let before = flow_with_deferred();
        let mut after = before.clone();
        after.items.retain(|row| row.id != 2);
        after
            .changes
            .push(trail("2026-11-11T12:05:00Z", "task-2", "*", "Task 2", ""));
        after.changes.push(trail(
            "2026-11-11T12:05:00Z",
            "task-2",
            "checkpoint",
            "A",
            "",
        ));
        assert_eq!(trail_writes(&after, &run_from(STARTED)).len(), 2);
    }

    #[test]
    fn a_write_on_the_running_milestone_is_still_reported_beside_an_elaboration() {
        let before = flow_with_deferred();
        let mut after = before.clone();
        elaborate_b(&mut after);
        after.items[0].files.push("src/extra.rs".to_string());
        after
            .changes
            .push(trail("2026-11-11T12:08:00Z", "task-1", "files", "a", "b"));
        assert_eq!(changed(&before, &after), ["rows"]);
        let writes = trail_writes(&after, &run_from(STARTED));
        assert_eq!(writes.len(), 1);
        assert_eq!(writes[0]["ref"], json!("task-1"));
    }

    #[test]
    fn a_milestone_deferred_inside_the_window_is_digested_as_before() {
        let mut before = flow_with_deferred();
        before.milestones[1].elaboration = ELABORATION_UPFRONT.to_string();
        let mut after = before.clone();
        after.milestones[1].elaboration = ELABORATION_DEFERRED.to_string();
        after.changes.push(trail(
            "2026-11-11T12:05:00Z",
            "milestone:B",
            "elaboration",
            ELABORATION_UPFRONT,
            ELABORATION_DEFERRED,
        ));
        after.items[2].files.push("src/extra.rs".to_string());
        assert_eq!(changed(&before, &after), ["milestones", "rows"]);
        assert_eq!(trail_writes(&after, &run_from(STARTED)).len(), 1);
    }

    #[test]
    fn a_digest_token_round_trips() {
        let digest = store_digest(&store(), &[1], &at(STARTED));
        let token = encode_digest(&digest);
        assert!(!token.contains(char::is_whitespace), "{token}");
        assert_eq!(decode_digest(&token).expect("decodes"), digest);
    }

    #[test]
    fn a_malformed_digest_token_is_refused() {
        let token = encode_digest(&store_digest(&store(), &[1], &at(STARTED)));
        let dropped = token.split(',').skip(1).collect::<Vec<_>>().join(",");
        let cases = [
            ("", "is not `<section>:<hex>`"),
            (&dropped as &str, "missing changes"),
            (&format!("{token},rows:0123456789abcdef"), "named twice"),
            (
                &format!("{dropped},plans:0123456789abcdef"),
                "not a digest section",
            ),
            (&token.replacen(':', ":X", 1), "lowercase hex"),
            (&token.to_uppercase(), "not a digest section"),
        ];
        for (input, expected) in cases {
            let message = decode_digest(input).expect_err(input).to_string();
            assert!(message.contains(expected), "{input}: {message}");
        }
    }

    #[test]
    fn a_digest_is_taken_only_for_an_implement_step() {
        let (digest, digest_at) = run_store_digest("no-such-flow", "review", &[1], &at(STARTED));
        assert!(digest.is_empty());
        assert!(digest_at.is_none());
    }

    fn granted_request(task: u32, ruling: Ruling, applied: bool) -> Request {
        Request {
            id: "Q1".to_string(),
            run_id: "wf_1".to_string(),
            milestone: "A".to_string(),
            task,
            at: at(STARTED),
            status: RequestStatus::Ruled,
            ruled_at: Some(at(STARTED)),
            applied,
            paths: vec![PathItem {
                path: "./docs/extra.md".to_string(),
                why: "needed".to_string(),
                ruling,
                by: RuledBy::Tomlctl,
                reason: String::new(),
            }],
            changes: Vec::new(),
            writes: Vec::new(),
        }
    }

    #[test]
    fn a_granted_unapplied_request_path_is_in_lane() {
        let run = run_from(STARTED);
        let tasks = store();
        let lane = lane_paths(
            &tasks,
            &run.tasks,
            &[granted_request(1, Ruling::Granted, false)],
        );
        assert!(lane.holds("docs/extra.md"), "{lane:?}");
    }

    fn writes_request(task: u32, ruling: Ruling, applied: bool) -> Request {
        let mut request = granted_request(task, Ruling::Denied, applied);
        request.paths.clear();
        request.writes = vec![WriteItem {
            path: "./.claude/extra.toml".to_string(),
            from: "staged/extra.toml".to_string(),
            ruling,
            by: RuledBy::Tomlctl,
            reason: String::new(),
        }];
        request
    }

    #[test]
    fn a_granted_unapplied_request_write_is_in_lane() {
        let tasks = store();
        let lane = lane_paths(&tasks, &[1], &[writes_request(1, Ruling::Granted, false)]);
        assert!(lane.holds(".claude/extra.toml"), "{lane:?}");
    }

    #[test]
    fn a_denied_or_applied_request_write_is_out_of_lane() {
        let tasks = store();
        for request in [
            writes_request(1, Ruling::Denied, false),
            writes_request(1, Ruling::Granted, true),
        ] {
            let lane = lane_paths(&tasks, &[1], &[request]);
            assert!(!lane.holds(".claude/extra.toml"), "{lane:?}");
        }
    }

    #[test]
    fn a_denied_or_applied_or_foreign_grant_leaves_the_path_out_of_lane() {
        let run = run_from(STARTED);
        let tasks = store();
        for request in [
            granted_request(1, Ruling::Denied, false),
            granted_request(1, Ruling::Granted, true),
            granted_request(2, Ruling::Granted, false),
        ] {
            let lane = lane_paths(&tasks, &run.tasks, &[request]);
            assert!(!lane.holds("docs/extra.md"), "{lane:?}");
            assert!(lane.holds("src/1.rs"), "{lane:?}");
        }
    }

    #[test]
    fn a_started_uncommitted_row_is_in_the_preflight_lane() {
        let mut tasks = store();
        tasks.items[1].agent = "plan-worker-deep".to_string();
        let lane = lane_paths(&tasks, &[], &[]);
        assert!(lane.holds("src/2.rs"), "{lane:?}");
        assert!(!lane.holds("src/1.rs"), "{lane:?}");
        tasks.items[1].commit = "abc1234".to_string();
        assert!(!lane_paths(&tasks, &[], &[]).holds("src/2.rs"));
    }

    fn session(started: &str, finished: Option<&str>) -> Session {
        Session {
            started: started.parse().unwrap(),
            finished: finished.map(|at| at.parse().unwrap()),
        }
    }

    #[test]
    fn a_session_overlaps_only_a_window_it_shares() {
        let start: Timestamp = "2026-11-11T12:00:00Z".parse().unwrap();
        let end: Timestamp = "2026-11-11T13:00:00Z".parse().unwrap();
        let before = session("2026-11-11T10:00:00Z", Some("2026-11-11T11:00:00Z"));
        let across = session("2026-11-11T11:00:00Z", Some("2026-11-11T12:30:00Z"));
        let open = session("2026-11-11T11:00:00Z", None);
        let after = session("2026-11-11T14:00:00Z", None);
        assert!(!before.overlaps(start, Some(end)));
        assert!(across.overlaps(start, Some(end)));
        assert!(open.overlaps(start, Some(end)));
        assert!(!after.overlaps(start, Some(end)));
        assert!(after.overlaps(start, None));
        assert!(open.is_open() && !across.is_open());
    }

    #[test]
    fn only_a_path_inside_another_flows_directory_is_another_flows() {
        for path in [
            ".claude/flows/other/plan.toml",
            "docs/flows/other/notes/run/1.md",
            ".\\docs\\flows\\other\\brief.md",
        ] {
            assert!(other_flow_path(path, "mine"), "{path}");
        }
        for path in [
            ".claude/flows/mine/plan.toml",
            "docs/flows/mine/brief.md",
            ".claude/flows/other",
            ".claude/flows//x.toml",
            ".claude/backlog.toml",
            "src/flows/other/a.rs",
        ] {
            assert!(!other_flow_path(path, "mine"), "{path}");
        }
    }
}
