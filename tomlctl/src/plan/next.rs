//! `plan next`: where a run stands, so a resumed orchestrator need not rebuild
//! it from several reads. It prints what to settle before the pick, the
//! milestone to work and the step inside it, by the first step rule that holds.
//! It names no reference: the implement engine maps each step to its own.
//! An open checkpoint is named apart from what to settle, since milestones run
//! inside it. An unapproved plan gets `plan stage`'s `stage` and `next` and no
//! milestone.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use jiff::Timestamp;
use serde_json::{Value as JsonValue, json};
use toml::value::Datetime;

use super::checkpoint::{implement_step, last_reproduce};
use super::critique::{Versions, is_saved};
use super::gate::list::{gate_sets, latest_gate};
use super::gate::verdict::{self, Standing};
use super::origin::{Origin, added_rows, latest_added};
use super::probes::premises_to_run;
use super::schema::{GateOutcome, GateRound, GateScope, PlanStore, RunOutcome, RunState};
use super::schema_look::LookAnswer;
use super::stage::{self, BEFORE_PREFIX, VISUAL_PREFIX};
use super::store;
use super::surface_round::SurfacePaths;
use crate::cli::{PlanNextArgs, ReadIntegrityArgs};
use crate::io::repo_or_cwd_root;
use crate::output::print_json_line;
use crate::review::reproduce_state;
use crate::tasks::milestones::{DONE, UNSTAMPED};
use crate::tasks::schema::{Status, Store, TaskRow};
use crate::tasks::surfaces::Surface;
use crate::time::instant;

const SCHEDULED: &str = "scheduled";

pub(super) fn run(args: PlanNextArgs) -> Result<()> {
    let PlanNextArgs { target, integrity } = args;
    let slug = target.slug.as_str();
    let standing = stage::standing(slug, &integrity)?;
    let mut out = json!({
        "stage": standing["stage"],
        "next": standing["next"],
        "settle": [],
        "checkpoint": null,
        "milestone": null,
        "step": null,
        "round": null,
        "beside": [],
        "surfaces": [],
    });
    let plan = store::load(
        &store::resolve(slug)?,
        &ReadIntegrityArgs {
            verify_integrity: integrity.verify_integrity,
            strict_read: false,
        },
    )?;
    if plan.approvals.is_empty() {
        return print_json_line(&out);
    }
    let tasks = store::load_tasks(slug, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let schedule = crate::tasks::milestones::schedule(&tasks, &stage::elaborating(&plan))?;
    let reviews = Reviews {
        root: &root,
        slug,
        integrity: ReadIntegrityArgs {
            verify_integrity: integrity.verify_integrity,
            strict_read: false,
        },
    };

    // A committed milestone whose findings reconcile has not moved yet is the
    // tail of the last milestone pass, so it comes before the next pick.
    let mut milestone: Option<String> = None;
    for state in schedule.milestones.iter().filter(|m| m.state == DONE) {
        if reviews.unreconciled(&tasks, &state.id) {
            milestone = Some(state.id.clone());
            break;
        }
    }
    let milestone = milestone.or(schedule.pick.clone()).or_else(|| {
        schedule
            .milestones
            .iter()
            .find(|m| m.state == UNSTAMPED)
            .map(|m| m.id.clone())
    });

    out["checkpoint"] = json!(open_checkpoint(&plan));
    out["settle"] = JsonValue::Array(settle(
        &plan,
        &tasks,
        &schedule.milestones,
        milestone.as_deref(),
    ));
    if let Some(id) = milestone {
        if let Some((step, round)) = step(&plan, &tasks, &reviews, &id)? {
            out["step"] = json!(step);
            out["round"] = json!(round);
            if matches!(step, "reproduce" | "settle")
                && duplicates_owed(
                    &plan,
                    &tasks,
                    &id,
                    gate_sets(&tasks, &plan.requests, &id, &root)?.holds_a_command(),
                )
            {
                out["beside"] = json!(["duplicates"]);
            }
        }
        out["surfaces"] = json!(versions_saved(&root, slug, &plan, &tasks, &id)?);
        out["milestone"] = json!(id);
    }
    print_json_line(&out)
}

/// For each surface of `milestone` with a version saved, which one landed, which
/// other the user may pick and which round judged the landed one last.
fn versions_saved(
    root: &Path,
    slug: &str,
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
) -> Result<Vec<JsonValue>> {
    let mut saved = Vec::new();
    for surface in tasks
        .milestone(milestone)
        .into_iter()
        .flat_map(|spec| &spec.surfaces)
    {
        let paths = SurfacePaths {
            slug,
            milestone,
            surface: &surface.id,
        };
        let Some(versions) = Versions::now(root, &paths, Some(plan))? else {
            continue;
        };
        let Versions {
            landed,
            other,
            judged,
        } = versions;
        if is_saved(root, &paths, landed) {
            saved.push(json!({
                "surface": surface.id,
                "landed": landed.to_string(),
                "other_version": other.map(|other| other.to_string()),
                "judged": judged.map(|(round, _)| round.to_string()),
            }));
        }
    }
    Ok(saved)
}

/// The oldest open checkpoint, with the session that started it.
fn open_checkpoint(plan: &PlanStore) -> Option<JsonValue> {
    store::open_runs(plan).into_iter().find_map(|run| {
        let milestone = run.step.strip_prefix(stage::CHECKPOINT_PREFIX)?;
        Some(json!({
            "milestone": milestone,
            "step": run.step,
            "session": run.session,
        }))
    })
}

/// Open runs, unstamped rows of milestones other than `picked`, parked rows,
/// unapplied requests and failed rows, in that order, each naming its ids.
/// A milestone-scoped run, such as an elaboration in another session, holds up
/// nothing and is never listed.
fn settle(
    plan: &PlanStore,
    tasks: &Store,
    milestones: &[crate::tasks::milestones::MilestoneState],
    picked: Option<&str>,
) -> Vec<JsonValue> {
    let mut entries: Vec<JsonValue> = store::open_runs(plan)
        .into_iter()
        .filter(|run| !stage::is_milestone_scoped(&run.step))
        .map(|run| {
            json!({
                "kind": "open-run",
                "ids": [run.run_id],
                "step": run.step,
                "session": run.session,
            })
        })
        .collect();
    for state in milestones
        .iter()
        .filter(|m| m.state == UNSTAMPED && Some(m.id.as_str()) != picked)
    {
        let ids: Vec<u32> = tasks
            .items
            .iter()
            .filter(|row| row.milestone == state.id && !row.has_commit())
            .map(|row| row.id)
            .collect();
        entries.push(json!({ "kind": "unstamped", "milestone": state.id, "ids": ids }));
    }
    let with_status = |status: Status| -> Vec<u32> {
        tasks
            .items
            .iter()
            .filter(|row| row.status == status)
            .map(|row| row.id)
            .collect()
    };
    let parked = with_status(Status::Parked);
    if !parked.is_empty() {
        entries.push(json!({ "kind": "parked", "ids": parked }));
    }
    let requests: Vec<&str> = plan
        .requests
        .iter()
        .filter(|request| !request.applied)
        .map(|request| request.id.as_str())
        .collect();
    if !requests.is_empty() {
        entries.push(json!({ "kind": "request", "ids": requests }));
    }
    let failed = with_status(Status::Failed);
    if !failed.is_empty() {
        entries.push(json!({ "kind": "failed", "ids": failed }));
    }
    entries
}

/// The step inside `milestone` and its round, by the first rule that holds;
/// `None` once the milestone is past every rule.
fn step(
    plan: &PlanStore,
    tasks: &Store,
    reviews: &Reviews<'_>,
    milestone: &str,
) -> Result<Option<(&'static str, Option<u32>)>> {
    let rows: Vec<&TaskRow> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .collect();
    let refs: BTreeSet<&str> = rows.iter().map(|row| row.r#ref.as_str()).collect();
    let pending = |row: &&&TaskRow| row.status == Status::Pending;

    if !premises_to_run(tasks, milestone, reviews.root).is_empty() {
        return Ok(Some(("premises", None)));
    }
    let surfaces: &[Surface] = tasks
        .milestone(milestone)
        .map_or(&[], |spec| &spec.surfaces);
    if rows.iter().any(|row| pending(&row)) {
        let uncaptured =
            surfaces.iter().any(|surface| surface.replaces) && !before_settled(plan, milestone);
        let step = if uncaptured { "before" } else { "launch" };
        return Ok(Some((step, None)));
    }
    if rows
        .iter()
        .any(|row| !matches!(row.status, Status::Done | Status::InProgress))
    {
        return Ok(Some(("drain", None)));
    }
    // Only `in-progress` rows are left unfinished: a live run drains them, and
    // with none open the pre-flight sets them back to `pending` to relaunch.
    if rows.iter().any(|row| row.status == Status::InProgress) {
        let implement = implement_step(milestone);
        let live = store::open_runs(plan)
            .into_iter()
            .any(|run| run.step == implement);
        return Ok(Some((if live { "drain" } else { "launch" }, None)));
    }

    let mut states = BTreeMap::new();
    for (store_rel, fixed) in tasks.fixed_findings(milestone) {
        if let Some(state) = reviews.reproduce(store_rel, milestone, fixed)? {
            states.insert(store_rel, state);
        }
    }
    if states.values().any(|(max_round, _)| *max_round == 0) {
        return Ok(Some(("reproduce", None)));
    }
    // The drain reruns the reproduce check after a reproduce or gate fix round,
    // or the duplicate check's fix rows, before any settle or gate. A gate run
    // since then means the check found no unit left and the engine went on.
    let fix_round = latest_added(tasks, &refs, milestone, |origin| {
        matches!(
            origin,
            Origin::Reproduce(_) | Origin::Gate(_) | Origin::Duplicates
        )
    });
    if !states.is_empty()
        && let Some(fixed_at) = fix_round
        && last_reproduce(plan, milestone).is_none_or(|at| at <= fixed_at)
        && !gated_since(plan, milestone, fixed_at)
    {
        return Ok(Some(("reproduce", None)));
    }
    let unaddressed = states.iter().any(|(store_rel, (_, standing))| {
        standing
            .iter()
            .any(|finding| !addressed(tasks, &refs, milestone, store_rel, finding))
    });
    if unaddressed {
        return Ok(Some(("settle", None)));
    }

    let waived = plan
        .visual_accepts
        .iter()
        .any(|accept| accept.milestone == milestone);
    let visual_fixed = latest_added(tasks, &refs, milestone, |origin| {
        matches!(origin, Origin::Visual(_))
    });
    // A visual fix round is re-captured before any gate: the one full gate
    // runs after the captured states pass.
    if let Some(fixed_at) = visual_fixed
        && !waived
        && !visual_ok_since(plan, milestone, fixed_at)
    {
        return Ok(Some(("visual", None)));
    }

    let sets = gate_sets(tasks, &plan.requests, milestone, reviews.root)?;
    let gated = sets.holds_a_command();
    let latest = latest_gate(plan, milestone);
    let standing = verdict::standing(plan, tasks, milestone, reviews.root)?;
    if gated {
        let no_full = !plan
            .gate_rounds
            .iter()
            .any(|run| run.milestone == milestone && run.scope == GateScope::Full);
        // A standing that owes a run, not a fix round, goes on to the gate
        // step: a held command or a narrow pass that does not close the
        // round is settled by a run, never by fixing code.
        let gate = no_full
            || standing.owes_a_run()
            || latest.is_some_and(|run| {
                added_after(tasks, &refs, &run.at)
                    || (run.outcome != GateOutcome::Pass
                        && next_round_rows(tasks, &refs, milestone, run.round))
            });
        if gate {
            let step = if duplicates_owed(plan, tasks, milestone, gated) {
                "duplicates"
            } else {
                "gate"
            };
            return Ok(Some((step, None)));
        }
        if let Standing::Failed {
            round,
            routed_base_only: false,
        } = standing
        {
            return Ok(Some(("gate-fix", Some(round))));
        }
    }

    let passed = !gated || standing.stands();
    let ui = tasks
        .milestone(milestone)
        .is_some_and(|spec| !spec.ui_states.is_empty());
    // After a visual fix round, the pass that cleared it stands unless a row
    // was added since it started.
    let recaptured = visual_fixed.is_some()
        && latest_added(tasks, &refs, milestone, |_| true)
            .is_some_and(|added| visual_ok_since(plan, milestone, added));
    if ui && passed && !waived && !recaptured && !visual_passed(plan, milestone, latest) {
        return Ok(Some(("visual", None)));
    }
    if !surfaces.is_empty()
        && passed
        && let Some(step) = look_step(plan, tasks, &refs, milestone, latest)
    {
        return Ok(Some((step, None)));
    }
    if rows.iter().any(|row| !row.has_commit()) {
        return Ok(Some(("commit", None)));
    }
    if reviews.unreconciled(tasks, milestone) {
        return Ok(Some(("reconcile", None)));
    }
    Ok(None)
}

/// Whether a row minted from a reproduce round of the milestone fixes `finding`.
fn addressed(
    tasks: &Store,
    refs: &BTreeSet<&str>,
    milestone: &str,
    store_rel: &str,
    finding: &str,
) -> bool {
    let minted: BTreeSet<&str> = added_rows(tasks, refs)
        .filter(|change| {
            matches!(
                Origin::read(&change.reason, milestone),
                Origin::Reproduce(_)
            )
        })
        .map(|change| change.r#ref.as_str())
        .collect();
    tasks.finding_links.iter().any(|link| {
        minted.contains(link.r#ref.as_str())
            && link.store == store_rel
            && link.fixes.iter().any(|f| f == finding)
    })
}

fn added_after(tasks: &Store, refs: &BTreeSet<&str>, at: &Datetime) -> bool {
    instant(at).is_some_and(|ran| added_rows(tasks, refs).any(|change| change.written_after(ran)))
}

fn next_round_rows(tasks: &Store, refs: &BTreeSet<&str>, milestone: &str, round: u32) -> bool {
    let next = Origin::Gate(Some(round.saturating_add(1)));
    added_rows(tasks, refs).any(|change| Origin::read(&change.reason, milestone) == next)
}

/// A `visual:<milestone>` run that finished `ok` after the latest gate run.
/// A pass whose inspectors failed a state finishes its run `failed`, so it is
/// never one; the fix rows it mints are read by the visual fix round rule.
fn visual_passed(plan: &PlanStore, milestone: &str, latest: Option<&GateRound>) -> bool {
    let step = format!("{VISUAL_PREFIX}{milestone}");
    let gated_at = latest.and_then(|run| instant(&run.at));
    plan.runs.iter().any(|run| {
        run.step == step
            && run.state() == RunState::Finished
            && run.outcome == Some(RunOutcome::Ok)
            && gated_at.is_none_or(|gated| instant(&run.started).is_some_and(|at| at > gated))
    })
}

/// A `visual:<milestone>` run that finished `ok` and started after `since`.
fn visual_ok_since(plan: &PlanStore, milestone: &str, since: Timestamp) -> bool {
    let step = format!("{VISUAL_PREFIX}{milestone}");
    plan.runs.iter().any(|run| {
        run.step == step
            && run.state() == RunState::Finished
            && run.outcome == Some(RunOutcome::Ok)
            && instant(&run.started).is_some_and(|at| at > since)
    })
}

/// A `before:<milestone>` run that finished `ok` or was skipped. A failed or
/// abandoned one left the replaced screens uncaptured.
fn before_settled(plan: &PlanStore, milestone: &str) -> bool {
    let step = format!("{BEFORE_PREFIX}{milestone}");
    plan.runs.iter().any(|run| {
        run.step == step
            && match run.state() {
                RunState::Skipped => true,
                RunState::Finished => run.outcome == Some(RunOutcome::Ok),
                _ => false,
            }
    })
}

/// What a milestone with surfaces still owes the user's look once its gate
/// stands passed; `None` when the commit follows.
fn look_step(
    plan: &PlanStore,
    tasks: &Store,
    refs: &BTreeSet<&str>,
    milestone: &str,
    latest: Option<&GateRound>,
) -> Option<&'static str> {
    let Some(look) = plan
        .looks
        .iter()
        .rev()
        .find(|look| look.milestone == milestone)
    else {
        return Some("look");
    };
    let looked = instant(&look.at);
    if look.answer == LookAnswer::Land {
        let gated = latest.and_then(|run| instant(&run.at));
        // The rows are read too because a milestone with no gate has no run to
        // show that one was added since.
        let stale = looked <= gated || added_after(tasks, refs, &look.at);
        return stale.then_some("look");
    }
    // Stamps hold whole seconds, so a row minted at once can share the look's.
    let minted = latest_added(tasks, refs, milestone, |origin| {
        matches!(origin, Origin::Look(_))
    });
    if minted.is_none() || minted < looked {
        return Some("change");
    }
    // Where every surface landed, went back or gave way to the version the user
    // took in its place, they have already chosen.
    look.asks_change().then_some("look")
}

/// Whether the duplicate check is still owed: the milestone has gate commands,
/// no recorded gate run and several tasks, and its check has not settled.
fn duplicates_owed(plan: &PlanStore, tasks: &Store, milestone: &str, gated: bool) -> bool {
    let refs = tasks.milestone_refs(milestone);
    gated
        && !plan
            .gate_rounds
            .iter()
            .any(|run| run.milestone == milestone)
        && several_tasks(tasks, &refs, milestone)
        && !duplicates_settled(plan, milestone)
}

/// Whether `refs` names more than one row, those that repair the milestone's
/// work left out.
fn several_tasks(tasks: &Store, refs: &BTreeSet<&str>, milestone: &str) -> bool {
    let minted: BTreeSet<&str> = added_rows(tasks, refs)
        .filter(|change| Origin::read(&change.reason, milestone).is_repair())
        .map(|change| change.r#ref.as_str())
        .collect();
    refs.len() - minted.len() > 1
}

/// A `duplicates:<milestone>` run that finished, with any outcome, or was
/// skipped. The check runs once, so rows added since never void it; an
/// abandoned run never compared anything.
fn duplicates_settled(plan: &PlanStore, milestone: &str) -> bool {
    let step = format!("{}{milestone}", stage::DUPLICATES_PREFIX);
    plan.runs.iter().any(|run| {
        run.step == step && matches!(run.state(), RunState::Finished | RunState::Skipped)
    })
}

fn gated_since(plan: &PlanStore, milestone: &str, since: Timestamp) -> bool {
    plan.gate_rounds
        .iter()
        .any(|run| run.milestone == milestone && instant(&run.at).is_some_and(|at| at > since))
}

/// The review stores a milestone's finding links name, read only when present.
struct Reviews<'a> {
    root: &'a Path,
    slug: &'a str,
    integrity: ReadIntegrityArgs,
}

impl Reviews<'_> {
    /// The milestone's highest reproduce round, `0` with none, and the defects
    /// among `fixed` whose latest verdict is not `gone`; `None` when `fixed`
    /// holds no defect. A finding the store does not hold counts as a defect,
    /// so the reproduce check is still owed and reports the stale link.
    fn reproduce<'f>(
        &self,
        store_rel: &str,
        milestone: &str,
        mut fixed: Vec<&'f str>,
    ) -> Result<Option<(u32, Vec<&'f str>)>> {
        let path = self.root.join(store_rel);
        if !path.is_file() {
            return Ok(None);
        }
        let state = reproduce_state(&path, self.slug, milestone, &self.integrity)?;
        fixed.retain(|id| state.covered.get(*id) != Some(&false));
        if fixed.is_empty() {
            return Ok(None);
        }
        fixed.retain(|id| !state.gone.contains(*id));
        Ok(Some((state.max_round, fixed)))
    }

    /// Whether a finding the milestone's rows fix or settle is still scheduled
    /// into this flow on one of those rows, which `review reconcile` moves once
    /// the row is committed. A store or finding that cannot be read holds
    /// nothing, so one stale link cannot stop every later answer.
    fn unreconciled(&self, tasks: &Store, milestone: &str) -> bool {
        let refs = tasks.milestone_refs(milestone);
        tasks
            .finding_links
            .iter()
            .filter(|link| refs.contains(link.r#ref.as_str()))
            .filter(|link| self.root.join(&link.store).is_file())
            .any(|link| {
                link.fixes.iter().chain(&link.settles).any(|id| {
                    crate::review::facade::finding(self.root, &link.store, id).is_ok_and(|f| {
                        f["status"].as_str() == Some(SCHEDULED)
                            && f["apply_flow"].as_str() == Some(self.slug)
                            && f["apply_task"]
                                .as_str()
                                .is_some_and(|task| refs.contains(task))
                    })
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GATE: &str = "make check";
    const SMOKE: &str = "make smoke";
    const INSTALL: &str = "make install";

    /// Milestone A gated by `gates`, `external` of them marked external, with
    /// its done row 1 and, when `fix`, a fix row minted from round 0's
    /// failure; milestone B follows with one pending row.
    fn tasks(gates: &[&str], external: &[&str], fix: bool) -> Store {
        let list = |names: &[&str]| {
            names
                .iter()
                .map(|name| format!("{name:?}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut text = format!(
            r#"
schema_version = 8

[[milestones]]
id = "A"
rationale = "first"
gates = [{}]
external_gates = [{}]

[[milestones]]
id = "B"
rationale = "second"
gates = []

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]

[[items]]
id = 3
ref = "three"
title = "Three"
effort = "S"
status = "pending"
milestone = "B"
files = ["src/three.rs"]
"#,
            list(gates),
            list(external)
        );
        if fix {
            text.push_str(
                r#"
[[items]]
id = 2
ref = "fix"
title = "Fix"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]

[[changes]]
at = 2026-11-06T12:30:00Z
ref = "fix"
field = "*"
old = ""
new = "fix"
actor = "orchestrator"
reason = "gate A round 1: the suite failed"
"#,
            );
        }
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::tasks::schema::from_toml(&doc).expect("fixture is a task store")
    }

    /// One run of milestone A recorded `outcome`, each row `(command,
    /// outcome)`, a `not_run` row of `held` marked held by judgement.
    fn run(
        round: u32,
        scope: &str,
        at: &str,
        outcome: &str,
        rows: &[(&str, &str)],
        held: &[&str],
    ) -> String {
        let mut text = format!(
            "\n[[gate_round]]\nmilestone = \"A\"\nround = {round}\nseq = 1\nat = {at}\n\
             scope = \"{scope}\"\noutcome = \"{outcome}\"\n"
        );
        for (command, outcome) in rows {
            text.push_str(&format!(
                "\n[[gate_round.commands]]\ncommand = {command:?}\noutcome = \"{outcome}\"\n"
            ));
        }
        for command in held {
            text.push_str(&format!(
                "\n[[gate_round.commands]]\ncommand = {command:?}\noutcome = \"not_run\"\n\
                 held = \"judgement\"\n"
            ));
        }
        text
    }

    fn plan(runs: &[String]) -> PlanStore {
        let doc: toml::Value = toml::from_str(&format!("schema_version = 10\n{}", runs.concat()))
            .expect("fixture parses");
        crate::plan::schema::from_toml(&doc).expect("fixture is a plan store")
    }

    fn next(plan: &PlanStore, tasks: &Store, root: &Path) -> Option<(&'static str, Option<u32>)> {
        let reviews = Reviews {
            root,
            slug: "flow",
            integrity: ReadIntegrityArgs::unverified(),
        };
        step(plan, tasks, &reviews, "A").expect("the step reads")
    }

    const FIRST: &str = "2026-11-06T12:00:00Z";
    const SECOND: &str = "2026-11-06T13:00:00Z";

    #[test]
    fn plan_next_routes_an_owing_run_to_gate() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, SMOKE], &[], false);
        let held = plan(&[run(0, "full", FIRST, "pass", &[(GATE, "pass")], &[SMOKE])]);
        assert!(!verdict::gate_passed(&held, &tasks, "A", root.path()).unwrap());
        assert_eq!(next(&held, &tasks, root.path()), Some(("gate", None)));

        let failed = plan(&[run(0, "full", FIRST, "fail", &[(GATE, "fail")], &[SMOKE])]);
        assert_eq!(
            next(&failed, &tasks, root.path()),
            Some(("gate-fix", Some(0))),
            "a run that failed goes to a fix round"
        );
    }

    #[test]
    fn a_merged_external_pass_lets_the_full_gate_stand() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, INSTALL], &[INSTALL], false);
        let full = plan(&[run(0, "full", FIRST, "pass", &[(GATE, "pass")], &[])]);
        assert!(!verdict::gate_passed(&full, &tasks, "A", root.path()).unwrap());
        assert_eq!(next(&full, &tasks, root.path()), Some(("gate", None)));

        let merged = plan(&[run(
            0,
            "full",
            FIRST,
            "pass",
            &[(GATE, "pass"), (INSTALL, "pass")],
            &[],
        )]);
        assert!(verdict::gate_passed(&merged, &tasks, "A", root.path()).unwrap());
        assert_eq!(next(&merged, &tasks, root.path()), Some(("commit", None)));
    }

    #[test]
    fn a_judgement_hold_stays_owed_after_a_narrow_close() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, SMOKE], &[], true);
        let full = run(0, "full", FIRST, "fail", &[(GATE, "fail")], &[SMOKE]);
        let narrow = run(1, "narrow", SECOND, "pass", &[(GATE, "pass")], &[]);
        let closed = plan(&[full.clone(), narrow]);
        assert!(matches!(
            verdict::standing(&closed, &tasks, "A", root.path()).unwrap(),
            Standing::Owes { .. }
        ));
        assert_eq!(next(&closed, &tasks, root.path()), Some(("gate", None)));

        let settled = plan(&[
            full,
            run(
                1,
                "narrow",
                SECOND,
                "pass",
                &[(GATE, "pass"), (SMOKE, "pass")],
                &[],
            ),
        ]);
        assert_eq!(next(&settled, &tasks, root.path()), Some(("commit", None)));
    }
}
