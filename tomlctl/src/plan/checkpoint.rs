//! `plan checkpoint`: the facts an offer of a checkpoint between milestones
//! rests on. It reads the flow's stores, the backlog, the inputs store and git,
//! writes nothing, and makes no recommendation: whether the facts are reason
//! enough to offer one is the orchestrator's judgement.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use super::claims::{FlowPaths, overlaps};
use super::gate::verdict::{Standing, run_standing};
use super::lane::written_within;
use super::origin::{Origin, add_entries};
use super::schema::{Attempt, GateRound, PlanStore, Run, RunOutcome, RunState};
use super::stage::{
    self, CHECKPOINT_PREFIX, DIRECTION_STEP, ELABORATE_PREFIX, IMPLEMENT_PREFIX, REPRODUCE_PREFIX,
};
use super::store;
use super::surface_round::{self, Round};
use crate::backlog::schema::{self as backlog, ARRAY_BACKLOG};
use crate::backlog::touches;
use crate::cli::{PlanCheckpointArgs, ReadIntegrityArgs};
use crate::convert::{distinct, toml_to_json};
use crate::errors::{ErrorKind, tagged_err};
use crate::git_stdin::{git_at, git_output};
use crate::inputs;
use crate::io::{items_array, repo_or_cwd_root};
use crate::output::print_json_line;
use crate::review::{Family, bounds, load_review_store, resolve_review_store};
use crate::tasks::milestones::{self, MilestoneState};
use crate::tasks::schema::{
    Change, ELABORATION_DROPPED, MILESTONE_FIELD, MILESTONE_REF_PREFIX, MilestoneSpec, Status,
    Store, TaskRow, milestone_ref,
};
use crate::time::instant;

const DONE: &str = "done";
const EMPTY: &str = "empty";
/// The states of a milestone whose tasks are still to be elaborated.
const UNELABORATED: [&str; 2] = ["deferred", "elaborating"];
/// The `support` words of the milestones a checkpoint's own pass adds. They
/// get no checkpoint of their own.
const PASS_SUPPORT: [&str; 3] = ["settle", "apply", CLEANUP_SUPPORT];
/// The `support` word of a cleanup milestone.
pub(super) const CLEANUP_SUPPORT: &str = "cleanup";
/// The task fields that say what a task is to do. Its files, needs and title
/// also move in a mechanical widening, so they do not count as respecifying it.
const SPEC_PREFIX: &str = "spec.";
const SPEC_FIELDS: [&str; 2] = ["action", "detail"];
/// The milestone fields that say what it is for. Its gates, its `after` and
/// its elaboration are the engine's own bookkeeping.
const GOAL_FIELDS: [&str; 3] = ["goal", "serves", "support"];
const ATTEMPT_FAILED: &str = "failed";
const ATTEMPT_PARKED: &str = "parked";

pub(super) fn run(args: PlanCheckpointArgs) -> Result<()> {
    let PlanCheckpointArgs { target, integrity } = args;
    let slug = target.slug.as_str();
    let lenient = ReadIntegrityArgs {
        verify_integrity: integrity.verify_integrity,
        strict_read: false,
    };
    let plan = store::load(&store::resolve(slug)?, &lenient)?;
    let tasks = store::load_tasks(slug, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let schedule = milestones::schedule(&tasks, &stage::elaborating(&plan))?;
    let direct = milestones::upstream(&tasks)?;
    let upstream = all_upstream(&direct);
    let states = &schedule.milestones;

    let unreviewed = unreviewed(slug, &root, &tasks, states, &lenient)?;
    let next = schedule.pick.as_deref().or_else(|| {
        states
            .iter()
            .find(|m| UNELABORATED.contains(&m.state) && m.on.is_empty())
            .map(|m| m.id.as_str())
    });
    let next_builds_on: Vec<&str> = unreviewed
        .iter()
        .copied()
        .filter(|id| next.is_some_and(|next| upstream[next].contains(*id)))
        .collect();
    let unfinished: Vec<&MilestoneState> = states.iter().filter(|m| !m.is_finished()).collect();
    let base_for: BTreeMap<&str, Vec<&str>> = unreviewed
        .iter()
        .map(|id| {
            let downstream = unfinished
                .iter()
                .map(|m| m.id.as_str())
                .filter(|later| upstream[*later].contains(*id))
                .collect();
            (*id, downstream)
        })
        .collect();
    let rough: Vec<JsonValue> = unreviewed
        .iter()
        .map(|id| rough(slug, &plan, &tasks, id, &root))
        .collect::<Result<_>>()?;
    let remaining: Vec<JsonValue> = unfinished
        .iter()
        .filter_map(|m| Some((m, tasks.milestone(&m.id)?)))
        .map(|(m, spec)| {
            json!({
                "id": m.id,
                "state": m.state,
                "goal": spec.rationale,
                "serves": spec.serves,
                "support": spec.support,
            })
        })
        .collect();
    let milestone = newest_ordinary(&root, &tasks, states)?;
    let backlog = backlog::read_store(&lenient)?;

    print_json_line(&json!({
        "milestone": milestone,
        "answered": milestone.and_then(|id| answered(&plan, id)),
        "unreviewed": unreviewed,
        "next": next,
        "next_builds_on": next_builds_on,
        "base_for": base_for,
        "rough": rough,
        "raised": raised(slug, &root, &plan, &backlog)?,
        "remaining": remaining,
        "direction": direction(slug, &plan, &tasks, states, &backlog),
    }))
}

/// `direct` followed to its end, so a milestone reached only through another's
/// `after` counts as upstream too.
fn all_upstream(direct: &BTreeMap<String, BTreeSet<String>>) -> BTreeMap<&str, BTreeSet<&str>> {
    direct
        .keys()
        .map(|id| {
            let mut reached: BTreeSet<&str> = BTreeSet::new();
            let mut left: Vec<&str> = vec![id];
            while let Some(at) = left.pop() {
                for up in direct.get(at).into_iter().flatten() {
                    if reached.insert(up) {
                        left.push(up);
                    }
                }
            }
            (id.as_str(), reached)
        })
        .collect()
}

/// The done milestones holding a commit no finished code review covers.
fn unreviewed<'a>(
    slug: &str,
    root: &Path,
    tasks: &Store,
    states: &'a [MilestoneState],
    integrity: &ReadIntegrityArgs,
) -> Result<Vec<&'a str>> {
    let review = resolve_review_store(Some(slug), None)?;
    let covered = if review.path.is_file() {
        let stamps = bounds::flow_stamps(slug)?;
        let store = load_review_store(&review.path, integrity)?;
        bounds::coverage(root, &store, Family::Code, &stamps)?.covered
    } else {
        BTreeSet::new()
    };
    Ok(states
        .iter()
        .filter(|m| m.state == DONE)
        .map(|m| m.id.as_str())
        .filter(|id| stamps_of(tasks, id).any(|stamp| !covered.contains(stamp)))
        .collect())
}

/// The commit stamps of the milestone's rows, one per stamped row.
pub(super) fn stamps_of<'a>(tasks: &'a Store, milestone: &str) -> impl Iterator<Item = &'a str> {
    tasks
        .items
        .iter()
        .filter(move |row| row.milestone == milestone)
        .map(|row| row.commit.trim())
        .filter(|stamp| !stamp.is_empty())
}

/// The run step that launches the milestone's tasks.
pub(super) fn implement_step(milestone: &str) -> String {
    format!("{IMPLEMENT_PREFIX}{milestone}")
}

/// The milestone's latest implement run that was not skipped.
pub(super) fn latest_implement_run<'a>(plan: &'a PlanStore, milestone: &str) -> Option<&'a Run> {
    let step = implement_step(milestone);
    plan.runs
        .iter()
        .rfind(|run| run.step == step && run.state() != RunState::Skipped)
}

/// [`latest_implement_run`], refused when there is none or it records no task
/// ids, for a caller that reads what the run dispatched.
pub(super) fn dispatching_run<'a>(plan: &'a PlanStore, milestone: &str) -> Result<&'a Run> {
    let step = implement_step(milestone);
    let run = latest_implement_run(plan, milestone).ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            None,
            format!("no `{step}` run is recorded in the flow's plan.toml"),
        )
    })?;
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
    Ok(run)
}

/// When the milestone was first launched. With `task`, only the runs that
/// recorded it count, and those that recorded no tasks, which are taken to
/// have launched them all.
pub(super) fn first_launch(
    plan: &PlanStore,
    milestone: &str,
    task: Option<u32>,
) -> Option<Timestamp> {
    let step = implement_step(milestone);
    plan.runs
        .iter()
        .filter(|run| run.step == step && run.state() != RunState::Skipped)
        .filter(|run| task.is_none_or(|id| run.tasks.is_empty() || run.tasks.contains(&id)))
        .filter_map(|run| instant(&run.started))
        .min()
}

/// The latest start of a `reproduce:<milestone>` run that finished, with any
/// outcome; an abandoned run never checked anything.
pub(super) fn last_reproduce(plan: &PlanStore, milestone: &str) -> Option<Timestamp> {
    finished_reproduces(plan, milestone)
        .filter_map(|run| instant(&run.started))
        .max()
}

/// [`last_reproduce`] over the runs that finished `ok`: one that finished any
/// other way may have left a unit unchecked.
pub(super) fn last_ok_reproduce(plan: &PlanStore, milestone: &str) -> Option<Timestamp> {
    finished_reproduces(plan, milestone)
        .filter(|run| run.outcome == Some(RunOutcome::Ok))
        .filter_map(|run| instant(&run.started))
        .max()
}

fn finished_reproduces<'a>(plan: &'a PlanStore, milestone: &str) -> impl Iterator<Item = &'a Run> {
    let step = format!("{REPRODUCE_PREFIX}{milestone}");
    plan.runs
        .iter()
        .filter(move |run| run.step == step && run.state() == RunState::Finished)
}

/// The done milestone, not one a checkpoint's pass added, whose commit is the
/// newest in history. Milestones are not always run in store order, so git
/// decides; store order settles only two commits git cannot order.
fn newest_ordinary<'a>(
    root: &Path,
    tasks: &Store,
    states: &'a [MilestoneState],
) -> Result<Option<&'a str>> {
    let mut newest: Option<(&'a str, &str)> = None;
    for state in states.iter().filter(|m| m.state == DONE) {
        if tasks.milestone(&state.id).is_some_and(added_by_a_pass) {
            continue;
        }
        for stamp in stamps_of(tasks, &state.id).collect::<BTreeSet<_>>() {
            let older = match newest {
                Some((_, held)) if held != stamp => {
                    is_ancestor(root, stamp, held)? && !is_ancestor(root, held, stamp)?
                }
                _ => false,
            };
            if !older {
                newest = Some((&state.id, stamp));
            }
        }
    }
    Ok(newest.map(|(id, _)| id))
}

/// A stamp that names no commit, as after a rebase, is no ancestor of any.
fn is_ancestor(root: &Path, ancestor: &str, descendant: &str) -> Result<bool> {
    let out = git_output(
        git_at(root).args(["merge-base", "--is-ancestor", ancestor, descendant]),
        "git merge-base",
    )?;
    Ok(out.status.success())
}

/// The state of the milestone's newest checkpoint run, `None` when it has none
/// or the newest was abandoned.
fn answered(plan: &PlanStore, milestone: &str) -> Option<&'static str> {
    let step = format!("{CHECKPOINT_PREFIX}{milestone}");
    plan.runs
        .iter()
        .rfind(|run| run.step == step)
        .map(super::schema::Run::state)
        .filter(|state| *state != RunState::Abandoned)
        .map(RunState::as_str)
}

/// How the milestone's run went, as the gate, attempt and audit records hold it.
fn rough(
    slug: &str,
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<JsonValue> {
    let attempted = |status: &str| -> BTreeSet<u32> {
        plan.attempts
            .iter()
            .filter(|attempt| attempt.milestone == milestone && attempt.status == status)
            .map(|attempt| attempt.task)
            .collect()
    };
    let mut facts = json!({
        "milestone": milestone,
        "failed_gate_rounds": failed_gate_rounds(plan, tasks, milestone, root)?,
        "visual_fix_rounds": visual_fix_rounds(tasks, milestone),
        "failed": attempted(ATTEMPT_FAILED),
        "parked": attempted(ATTEMPT_PARKED),
        "respecified": respecified(plan, tasks, milestone),
    });
    if let Some(spec) = tasks
        .milestone(milestone)
        .filter(|spec| !spec.surfaces.is_empty())
    {
        facts["surface_rounds"] = json!(surface_rounds(slug, spec, root)?);
    }
    Ok(facts)
}

/// The rounds the critic's notes show for the milestone's surfaces, each
/// counted once however often it was read. The directions are drawn while
/// planning, so their round says nothing of how the run went.
fn surface_rounds(slug: &str, spec: &MilestoneSpec, root: &Path) -> Result<usize> {
    let dir = FlowPaths::new(slug).run_notes_dir;
    let folder = root.join(&dir);
    if !folder.is_dir() {
        return Ok(0);
    }
    let unread = |e: std::io::Error| {
        tagged_err(
            ErrorKind::Io,
            Some(folder.clone()),
            format!("reading {dir}: {e}"),
        )
    };
    let mut read = BTreeSet::new();
    for entry in std::fs::read_dir(&folder).map_err(unread)? {
        let name = entry.map_err(unread)?.file_name();
        if let Some((surface, round)) = name
            .to_str()
            .and_then(|name| round_read(slug, spec, &format!("{dir}{name}")))
            .filter(|(_, round)| *round != Round::Directions)
        {
            read.insert((surface, round.to_string()));
        }
    }
    Ok(read.len())
}

/// The surface and round the critic's note at `path` is on, `None` for any
/// other file. A round's own name may hold a `-`, as a surface's id may, so a
/// reading of the name counts only when it leads back to `path`.
fn round_read<'a>(slug: &str, spec: &'a MilestoneSpec, path: &str) -> Option<(&'a str, Round)> {
    let (rest, reading) = path.strip_suffix(".md")?.rsplit_once('-')?;
    let reading: u32 = reading.parse().ok()?;
    rest.rmatch_indices('-').take(2).find_map(|(at, _)| {
        let round = Round::parse(&rest[at + 1..])?;
        let surface = spec.surfaces.iter().find(|surface| {
            let paths = surface_round::SurfacePaths {
                slug,
                milestone: &spec.id,
                surface: &surface.id,
            };
            paths.note(round, reading) == path
        })?;
        Some((surface.id.as_str(), round))
    })
}

/// The rounds whose last gate run stands [`Standing::Failed`], so a rerun
/// that passed within its round leaves no failure, and a run that owes only
/// held commands is none.
fn failed_gate_rounds(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<usize> {
    let mut last: BTreeMap<u32, &GateRound> = BTreeMap::new();
    for run in plan
        .gate_rounds
        .iter()
        .filter(|run| run.milestone == milestone)
    {
        let held = last.entry(run.round).or_insert(run);
        if run.seq > held.seq {
            *held = run;
        }
    }
    let mut failed = 0;
    for run in last.values() {
        if matches!(
            run_standing(plan, tasks, run, root)?,
            Standing::Failed { .. }
        ) {
            failed += 1;
        }
    }
    Ok(failed)
}

/// The distinct rounds the fix rows of the milestone's visual pass were minted
/// in, those of rows since removed among them.
fn visual_fix_rounds(tasks: &Store, milestone: &str) -> usize {
    add_entries(tasks)
        .filter_map(|change| match Origin::read(&change.reason, milestone) {
            Origin::Visual(round) => round,
            _ => None,
        })
        .collect::<BTreeSet<_>>()
        .len()
}

/// The milestone's rows whose spec changed after a run first launched them.
fn respecified(plan: &PlanStore, tasks: &Store, milestone: &str) -> Vec<u32> {
    tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .filter(|row| {
            first_launch(plan, milestone, Some(row.id)).is_some_and(|launch| {
                tasks.changes.iter().any(|change| {
                    change.r#ref == row.r#ref
                        && changes_spec(change)
                        && change.written_after(launch)
                })
            })
        })
        .map(|row| row.id)
        .collect()
}

/// Whether the entry changed what its row is to do.
fn changes_spec(change: &Change) -> bool {
    change.field.starts_with(SPEC_PREFIX) || SPEC_FIELDS.contains(&change.field.as_str())
}

/// When the latest finished run of a step `wanted` picks finished.
fn last_finish(plan: &PlanStore, wanted: impl Fn(&str) -> bool) -> Option<Timestamp> {
    plan.runs
        .iter()
        .filter(|run| wanted(&run.step) && run.state() == RunState::Finished)
        .filter_map(|run| run.finished.as_ref().and_then(instant))
        .max()
}

/// When the user last agreed the direction of the work left, and what happened
/// since that touches it. Whether any of it bears on that work is the reader's
/// judgement.
fn direction(
    slug: &str,
    plan: &PlanStore,
    tasks: &Store,
    states: &[MilestoneState],
    backlog: &TomlValue,
) -> JsonValue {
    let Some(agreed) = last_finish(plan, |step| step == DIRECTION_STEP) else {
        return json!({
            "agreed": null,
            "changed": [],
            "elsewhere": { "departures": 0, "items": 0 },
        });
    };
    let left = WorkLeft::of(plan, tasks, states);

    let (departures, departures_elsewhere): (Vec<&Attempt>, Vec<&Attempt>) = plan
        .attempts
        .iter()
        .filter(|attempt| !attempt.deviations.is_empty() && ran_after(plan, attempt, agreed))
        .partition(|attempt| left.follows(tasks, attempt));
    let (items, items_elsewhere): (Vec<&TomlValue>, Vec<&TomlValue>) =
        live_items(backlog, slug, Some(agreed))
            .partition(|item| left.ground_unknown || left.files().any(|file| touches(item, file)));

    let mut changed: Vec<JsonValue> = departures
        .iter()
        .map(|attempt| {
            let what: Vec<&str> = attempt.deviations.iter().map(|d| d.what.as_str()).collect();
            json!({
                "kind": "departure",
                "milestone": attempt.milestone,
                "task": attempt.task,
                "what": what,
            })
        })
        .collect();
    changed.extend(items.iter().map(|item| {
        json!({
            "kind": "item",
            "id": item.get(backlog::FIELD_ID).map(toml_to_json),
            "summary": item.get(backlog::FIELD_SUMMARY).map(toml_to_json),
        })
    }));
    changed.extend(
        left.milestones
            .iter()
            .filter_map(|spec| goal_change(plan, tasks, spec, agreed)),
    );
    changed.extend(
        states
            .iter()
            .filter_map(|state| work_gone(plan, tasks, state, agreed)),
    );
    changed.extend(row_changes(plan, tasks, &left.milestones, agreed));
    // The first approval opens the plan; only a later one stamps a changed brief.
    let approved = plan
        .approvals
        .iter()
        .skip(1)
        .filter_map(|approval| instant(&approval.at))
        .max()
        .filter(|at| *at > agreed && !left.milestones.is_empty());
    changed.extend(approved.map(|at| json!({ "kind": "brief", "at": at.to_string() })));

    json!({
        "agreed": agreed.to_string(),
        "changed": changed,
        "elsewhere": {
            "departures": departures_elsewhere.len(),
            "items": items_elsewhere.len(),
        },
    })
}

fn added_by_a_pass(spec: &MilestoneSpec) -> bool {
    PASS_SUPPORT.contains(&spec.support.trim())
}

/// The milestones no work has begun on, neither their tasks nor an elaboration,
/// and their rows. Those a checkpoint's own pass added are left out.
struct WorkLeft<'a> {
    milestones: Vec<&'a MilestoneSpec>,
    rows: Vec<&'a TaskRow>,
    /// One of the milestones holds no row yet, so nothing can be said not to
    /// touch the work left.
    ground_unknown: bool,
}

impl<'a> WorkLeft<'a> {
    /// Read off the rows, since the schedule gives `held` to a milestone with
    /// work under way as well as to one not started.
    fn of(plan: &PlanStore, tasks: &'a Store, states: &[MilestoneState]) -> Self {
        let elaborating = stage::elaborating(plan);
        let begun: BTreeSet<&str> = tasks
            .items
            .iter()
            .filter(|row| !matches!(row.status, Status::Pending | Status::Deferred))
            .map(|row| row.milestone.as_str())
            .collect();
        let milestones: Vec<&MilestoneSpec> = states
            .iter()
            .filter(|state| !state.is_finished() && !elaborating.contains(&state.id))
            .filter(|state| !begun.contains(state.id.as_str()))
            .filter_map(|state| tasks.milestone(&state.id))
            .filter(|spec| !added_by_a_pass(spec))
            .collect();
        let rows: Vec<&TaskRow> = tasks
            .items
            .iter()
            .filter(|row| milestones.iter().any(|spec| spec.id == row.milestone))
            .collect();
        let ground_unknown = milestones
            .iter()
            .any(|spec| !rows.iter().any(|row| row.milestone == spec.id));
        Self {
            milestones,
            rows,
            ground_unknown,
        }
    }

    fn files(&self) -> impl Iterator<Item = &'a String> {
        self.rows.iter().flat_map(|row| &row.files)
    }

    /// Whether a row left needs the attempt's task or shares a file with it, or
    /// may yet. The files the attempt touched count beside its row's, which may
    /// have been removed since.
    fn follows(&self, tasks: &Store, attempt: &Attempt) -> bool {
        let own = tasks.find(attempt.task).map(|row| &row.files);
        self.ground_unknown
            || self
                .rows
                .iter()
                .any(|row| row.needs.contains(&attempt.task))
            || own
                .into_iter()
                .flatten()
                .chain(&attempt.files_touched)
                .any(|own| self.files().any(|file| overlaps(own, file)))
    }
}

/// Whether the run that recorded the attempt finished after `since`; the
/// attempt holds no time of its own.
fn ran_after(plan: &PlanStore, attempt: &Attempt, since: Timestamp) -> bool {
    !attempt.run_id.is_empty()
        && plan
            .runs
            .iter()
            .filter(|run| run.run_id == attempt.run_id)
            .filter_map(|run| run.finished.as_ref().and_then(instant))
            .any(|at| at > since)
}

/// Whether the entry changes the direction agreed at `since`, as `milestone`
/// sees it: it was written later, and not while the milestone was being
/// elaborated, which carries that direction out.
fn departs(plan: &PlanStore, milestone: &str, change: &Change, since: Timestamp) -> bool {
    let step = format!("{ELABORATE_PREFIX}{milestone}");
    change.written_after(since)
        && !plan
            .runs
            .iter()
            // A skipped run never opened, and an abandoned one's finish is when
            // it was given up, not when its work stopped.
            .filter(|run| {
                run.step == step && matches!(run.state(), RunState::Finished | RunState::Open)
            })
            .any(|run| written_within(change.at.as_ref(), run))
}

fn goal_change(
    plan: &PlanStore,
    tasks: &Store,
    spec: &MilestoneSpec,
    since: Timestamp,
) -> Option<JsonValue> {
    let key = milestone_ref(&spec.id);
    let counts = |change: &&Change| change.r#ref == key && departs(plan, &spec.id, change, since);
    let added = add_entries(tasks).any(|change| counts(&change));
    let fields = distinct(
        tasks
            .changes
            .iter()
            .filter(counts)
            .map(|change| change.field.as_str())
            .filter(|field| !added && GOAL_FIELDS.contains(field)),
    );
    let how = if added { "added" } else { "changed" };
    (added || !fields.is_empty()).then(|| goal_entry(spec, how, &fields))
}

fn goal_entry(spec: &MilestoneSpec, how: &str, fields: &[&str]) -> JsonValue {
    json!({
        "kind": "goal",
        "milestone": spec.id,
        "how": how,
        "fields": fields,
    })
}

/// The entry of a milestone whose work is gone since the direction was agreed:
/// it was dropped, or its last row was taken out. One added since is no change.
fn work_gone(
    plan: &PlanStore,
    tasks: &Store,
    state: &MilestoneState,
    since: Timestamp,
) -> Option<JsonValue> {
    let spec = tasks.milestone(&state.id)?;
    let key = milestone_ref(&spec.id);
    let added = add_entries(tasks).any(|c| c.r#ref == key && c.written_after(since));
    if added || added_by_a_pass(spec) {
        return None;
    }
    let how = if tasks.finished_by_drop(spec) {
        tasks
            .changes
            .iter()
            .any(|c| {
                c.r#ref == key
                    && c.field == "elaboration"
                    && c.new == ELABORATION_DROPPED
                    && departs(plan, &spec.id, c, since)
            })
            .then_some("dropped")
    } else {
        // No row is in an empty milestone, so each entry is a row taken out.
        (state.state == EMPTY && !row_changes(plan, tasks, &[spec], since).is_empty())
            .then_some("emptied")
    };
    how.map(|how| goal_entry(spec, how, &[]))
}

/// What became of each row since the direction was agreed, as `milestones` see
/// it. A row added and taken out again since is no change.
fn row_changes(
    plan: &PlanStore,
    tasks: &Store,
    milestones: &[&MilestoneSpec],
    since: Timestamp,
) -> Vec<JsonValue> {
    let refs = distinct(
        tasks
            .changes
            .iter()
            .filter(|change| change.written_after(since))
            .map(|change| change.r#ref.as_str())
            .filter(|r#ref| !r#ref.starts_with(MILESTONE_REF_PREFIX)),
    );
    let mut found = Vec::new();
    for r#ref in refs {
        let entries: Vec<&Change> = tasks
            .changes
            .iter()
            .filter(|change| change.r#ref == r#ref && change.written_after(since))
            .collect();
        let added: Vec<&Change> = add_entries(tasks)
            .filter(|change| change.r#ref == r#ref && change.written_after(since))
            .collect();
        let row = tasks.find_ref(r#ref);
        let now = row.map(|row| row.milestone.as_str());
        let moves = || entries.iter().filter(|c| c.field == MILESTONE_FIELD);
        let before = match added.is_empty() {
            true => moves().next().map(|first| first.old.as_str()).or(now),
            false => None,
        };
        for spec in milestones {
            let id = spec.id.as_str();
            let counts = |change: &Change| departs(plan, id, change, since);
            let is_here = now == Some(id);
            let was_here = before == Some(id);
            let respecs = entries.iter().filter(|c| changes_spec(c) && counts(c));
            let fields = distinct(respecs.map(|c| c.field.as_str()));
            let how = if is_here && before.is_none() && added.iter().any(|c| counts(c)) {
                "added"
            } else if is_here && !was_here && moves().any(|c| c.new == id && counts(c)) {
                "moved"
            } else if was_here && !is_here && moves().any(|c| c.old == id && counts(c)) {
                "removed"
            } else if is_here && !fields.is_empty() {
                "changed"
            } else {
                continue;
            };
            found.push(json!({
                "kind": "row",
                "milestone": id,
                "task": row.map(|row| row.id),
                "ref": r#ref,
                "how": how,
                "fields": fields,
            }));
        }
    }
    found
}

/// What the flow raised: its live backlog items since the last finished
/// checkpoint, and every question still waiting on the user, however old.
fn raised(slug: &str, root: &Path, plan: &PlanStore, backlog: &TomlValue) -> Result<JsonValue> {
    let since = last_finish(plan, |step| step.starts_with(CHECKPOINT_PREFIX));
    let items: Vec<JsonValue> = live_items(backlog, slug, since)
        .map(|row| {
            let field = |name: &str| row.get(name).map(toml_to_json);
            json!({
                "id": field(backlog::FIELD_ID),
                "summary": field(backlog::FIELD_SUMMARY),
                "kind": field(backlog::FIELD_KIND),
                "need": field(backlog::FIELD_NEED),
                "tags": field(backlog::FIELD_TAGS).unwrap_or_else(|| json!([])),
            })
        })
        .collect();

    let decisions: Vec<JsonValue> = plan
        .decisions
        .iter()
        .filter(|decision| decision.is_unanswered())
        .map(|decision| json!({ "id": decision.id, "decision": decision.decision }))
        .collect();

    let pending = inputs::list(
        root,
        &inputs::Filter {
            pending: true,
            kinds: vec![inputs::KIND_QUESTION.to_string()],
            flow: Some(slug.to_string()),
            ..inputs::Filter::default()
        },
    )?;
    let questions: Vec<JsonValue> = pending["inputs"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| json!({ "id": row["id"], "prompt": row["prompt"] }))
        .collect();

    Ok(json!({ "items": items, "decisions": decisions, "questions": questions }))
}

/// The flow's live backlog items, only those minted since `since` when given.
fn live_items<'a>(
    backlog: &'a TomlValue,
    slug: &str,
    since: Option<Timestamp>,
) -> impl Iterator<Item = &'a TomlValue> {
    items_array(backlog, ARRAY_BACKLOG)
        .iter()
        .filter(move |row| {
            let text = |field: &str| row.get(field).and_then(TomlValue::as_str);
            text(backlog::FIELD_FLOW) == Some(slug)
                && text(backlog::FIELD_STATUS).is_some_and(backlog::is_live)
                && since.is_none_or(|since| minted_since(row, since))
        })
}

/// Whether the row was minted at or after `since`. A row dated only to the day
/// counts when it is the day of `since`, and one with no readable date always
/// counts, so nothing raised is left out on a guess.
fn minted_since(row: &TomlValue, since: Timestamp) -> bool {
    let Some(created) = row.get(backlog::FIELD_CREATED) else {
        return true;
    };
    let text = match created {
        TomlValue::Datetime(at) => at.to_string(),
        TomlValue::String(text) => text.clone(),
        _ => return true,
    };
    if let Ok(at) = text.parse::<Timestamp>() {
        return at >= since;
    }
    text.parse::<Date>().map_or(true, |day| {
        day >= since.to_zoned_datetime(TimeZone::UTC).date()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_elaboration_that_ran_takes_an_entry_out_of_the_direction() {
        let at = |text: &str| text.parse().expect("a datetime parses");
        let change = Change {
            at: Some(at("2026-11-06T15:00:00Z")),
            r#ref: "row".to_string(),
            field: "detail".to_string(),
            old: String::new(),
            new: String::new(),
            actor: String::new(),
            reason: String::new(),
        };
        let since = instant(&at("2026-11-06T13:00:00Z")).expect("an instant");
        let mut plan = PlanStore::default();
        plan.runs.push(Run {
            step: format!("{ELABORATE_PREFIX}C"),
            workflow: String::new(),
            args_hash: String::new(),
            run_id: String::new(),
            session: String::new(),
            started: at("2026-11-06T14:00:00Z"),
            finished: Some(at("2026-11-06T16:00:00Z")),
            skip_reason: String::new(),
            outcome: Some(RunOutcome::Ok),
            reason: String::new(),
            tasks: Vec::new(),
            store_digest: BTreeMap::new(),
            digest_at: None,
        });
        assert!(!departs(&plan, "C", &change, since));
        assert!(departs(&plan, "B", &change, since));

        plan.runs[0].outcome = Some(RunOutcome::Abandoned);
        assert!(departs(&plan, "C", &change, since));

        plan.runs[0].finished = None;
        plan.runs[0].outcome = None;
        plan.runs[0].skip_reason = "nothing to detail".to_string();
        assert!(departs(&plan, "C", &change, since));
    }

    #[test]
    fn a_held_run_is_not_a_failed_round() {
        let root = tempfile::tempdir().unwrap();
        let tasks: TomlValue = toml::from_str(
            r#"
schema_version = 8

[[milestones]]
id = "A"
rationale = "first"
gates = ["make check", "make smoke"]

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]
"#,
        )
        .expect("fixture parses");
        let tasks = crate::tasks::schema::from_toml(&tasks).expect("a task store");
        let plan: TomlValue = toml::from_str(
            r#"
schema_version = 10

[[gate_round]]
milestone = "A"
round = 0
seq = 1
at = 2026-11-06T12:00:00Z
outcome = "fail"

[[gate_round.commands]]
command = "make check"
outcome = "fail"

[[gate_round]]
milestone = "A"
round = 1
seq = 1
at = 2026-11-06T13:00:00Z
outcome = "pass"

[[gate_round.commands]]
command = "make check"
outcome = "pass"

[[gate_round.commands]]
command = "make smoke"
outcome = "not_run"
held = "judgement"
"#,
        )
        .expect("fixture parses");
        let plan = super::super::schema::from_toml(&plan).expect("a plan store");
        assert_eq!(
            failed_gate_rounds(&plan, &tasks, "A", root.path()).unwrap(),
            1,
            "round 0 failed; round 1 owes only its held command"
        );
    }
}
