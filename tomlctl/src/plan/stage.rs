//! `plan stage`: where a plan stands, computed from what exists on disk and
//! never stored. No verb gates on the result.

use std::collections::BTreeSet;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::check::{self, CLASS_BRIEF_CHANGED};
use super::schema::{PlanStore, Run};
use super::store::{self, PlanReviewState, Unsettled};
use crate::cli::{PlanStageArgs, ReadIntegrityArgs};
use crate::flow::tracking::{self, Mode};
use crate::io::{relativise, repo_or_cwd_root};
use crate::output::print_json_line;
use crate::tasks::finding::{ERROR, Finding};
use crate::tasks::schema::{Status, Store};
use crate::tasks::{load_store, resolve_store_path};

const TASKS_UPDATE: &str = "tasks update --ndjson";
const TASKS_ADD_MANY: &str = "tasks add-many";
const TASKS_CHECK: &str = "tasks check";
const PLAN_CHECK: &str = "plan check";
const PLAN_CONTRACT: &str = "plan contract";
const PLAN_DECIDE: &str = "plan decide";
const HANDOVER_SET: &str = "plan handover set --ndjson <rows with the handover id and the missing \
                            or corrected keys>";
const MILESTONE_UPDATE: &str = "plan milestone update --defer --reason <why>";
const SERVES_UPDATE: &str = "plan milestone update --serves <ids>";
const FIX_AND_REPROBE: &str = "tasks update --ndjson, then plan probes --emit";
const PROBES_EMIT: &str = "plan probes --emit";
const PLAN_REVIEW: &str = "the /plan Review step, or plan run skip --step review --reason <why>";
const AMEND_APPROVAL: &str = "plan approve --amend --review <outcome>";

pub(super) const ELABORATE_PREFIX: &str = "elaborate:";
const COLD_READ_PREFIX: &str = "cold-read:";
/// The drawing of the directions of a milestone's surfaces,
/// `directions:<milestone>`.
const DIRECTIONS_PREFIX: &str = "directions:";
/// A launch of a milestone's workers, `implement:<milestone>`.
pub(super) const IMPLEMENT_PREFIX: &str = "implement:";
/// The check that a milestone's findings are gone, `reproduce:<milestone>`.
pub(super) const REPRODUCE_PREFIX: &str = "reproduce:";
/// The inspection of a milestone's captured states, `visual:<milestone>`.
pub(super) const VISUAL_PREFIX: &str = "visual:";
/// The capture of the screens a milestone replaces, `before:<milestone>`.
pub(super) const BEFORE_PREFIX: &str = "before:";
pub(super) const CHECKPOINT_PREFIX: &str = "checkpoint:";
/// The survey of one folder for copies, `survey:<folder>`.
pub(super) const SURVEY_PREFIX: &str = "survey:";
/// A milestone's duplicate check, `duplicates:<milestone>`.
pub(super) const DUPLICATES_PREFIX: &str = "duplicates:";
/// The user's say on the work left in the flow, started and finished together
/// once they have given it.
pub(super) const DIRECTION_STEP: &str = "direction";

/// The order `prove` works through its blockers. Probes come last because any
/// spec edit unprobes the entry it changes, so an earlier probe run is wasted.
const PROVE_ORDER: [&str; 11] = [
    TASKS_CHECK,
    TASKS_ADD_MANY,
    TASKS_UPDATE,
    PLAN_CONTRACT,
    PLAN_DECIDE,
    HANDOVER_SET,
    MILESTONE_UPDATE,
    SERVES_UPDATE,
    PLAN_CHECK,
    FIX_AND_REPROBE,
    PROBES_EMIT,
];

pub(super) fn run(args: PlanStageArgs) -> Result<()> {
    print_json_line(&standing(&args.target.slug, &args.integrity)?)
}

/// The object `plan stage` prints; `plan next` reads its `stage` and `next`.
pub(super) fn standing(slug: &str, integrity: &ReadIntegrityArgs) -> Result<JsonValue> {
    let plan_path = store::resolve(slug)?;
    let plan = store::load(&plan_path, integrity)?;
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, integrity)?;
    let findings = check::findings(slug, integrity)?;
    let review = store::plan_review_state(store::flow_dir(&plan_path))?;
    let review_blockers = review_blockers(&review, &plan, &tasks);
    let root = repo_or_cwd_root()?;
    let brief = relativise(&root, &store::authored_dir(slug)?.join(store::BRIEF_FILE));
    let local = tracking::mode(&root) == Mode::Local;

    let open_runs = store::open_runs(&plan);
    // After approval a milestone-scoped run is another session's elaboration, a
    // checkpoint milestones run inside or a survey beside them; it is listed but
    // never blocks or steers `next`.
    let approved = !plan.approvals.is_empty();
    let blocking_runs: Vec<&Run> = open_runs
        .iter()
        .copied()
        .filter(|run| !(approved && is_milestone_scoped(&run.step)))
        .collect();
    let report = with_open_runs(
        assess(&plan, &tasks, &findings, &review_blockers, &brief, local),
        &blocking_runs,
    );
    let open_steps: Vec<&str> = open_runs.iter().map(|run| run.step.as_str()).collect();
    Ok(json!({
        "stage": report.stage,
        "next": report.next,
        "blockers": report.blockers,
        "open_runs": open_steps,
        "review_delta": review.delta,
    }))
}

/// Whether the step is work on one milestone or folder that holds up no
/// milestone, after approval.
pub(super) fn is_milestone_scoped(step: &str) -> bool {
    [
        ELABORATE_PREFIX,
        COLD_READ_PREFIX,
        DIRECTIONS_PREFIX,
        CHECKPOINT_PREFIX,
        SURVEY_PREFIX,
    ]
    .iter()
    .any(|prefix| step.starts_with(prefix))
}

/// The milestones an open `elaborate:<id>` run holds.
pub(super) fn elaborating(plan: &PlanStore) -> BTreeSet<String> {
    store::open_runs(plan)
        .into_iter()
        .filter_map(|run| run.step.strip_prefix(ELABORATE_PREFIX))
        .map(str::to_string)
        .collect()
}

struct Report {
    stage: &'static str,
    next: String,
    blockers: Vec<String>,
}

fn report(stage: &'static str, next: &str, blockers: Vec<String>) -> Report {
    Report {
        stage,
        next: next.to_string(),
        blockers,
    }
}

/// `next` asks about an open run ahead of the stage's own hint rather than launching
/// a second copy. Several steps clear one at a time, the oldest row first.
fn with_open_runs(mut report: Report, open_runs: &[&Run]) -> Report {
    if let Some(oldest) = open_runs.first() {
        report.next = store::relaunch_or_abandon(&oldest.step);
    }
    report.blockers.splice(
        0..0,
        open_runs
            .iter()
            .map(|run| format!("open run: step {}, started {}", run.step, run.started)),
    );
    report
}

/// One line per class. `findings` arrives sorted by class from `check::findings`.
fn summarise(findings: &[&Finding]) -> Vec<String> {
    findings
        .chunk_by(|a, b| a.class == b.class)
        .map(|group| {
            let first = group[0];
            format!("{} ({}): {}", first.class, group.len(), first.detail)
        })
        .collect()
}

/// The verb that clears a class at the `prove` stage. A class this table does
/// not know falls back to `plan check`, which at least names what it found.
fn remedy(class: &str) -> &'static str {
    match class {
        "dag/cycle"
        | "dag/dangling-ref"
        | "dag/duplicate-number"
        | "dag/unbuildable"
        | "milestone/invalid-cut" => TASKS_CHECK,
        "plan/spec-orphan" => TASKS_ADD_MANY,
        "plan/spec-no-outcome"
        | "plan/spec-no-accept"
        | "plan/accept-no-check"
        | "plan/accept-owner-invalid"
        | "plan/accept-cover-unknown"
        | "plan/means-required-no-reason"
        | "plan/design-anchor-dead"
        | "plan/premise-task-unknown"
        | "plan/task-no-files"
        | "backlog/unknown-id" => TASKS_UPDATE,
        "plan/contract-no-check" | "plan/contract-task-unknown" => PLAN_CONTRACT,
        "plan/decision-bind-unknown" => PLAN_DECIDE,
        "plan/handover-task-unknown" | "plan/handover-incomplete" => HANDOVER_SET,
        "plan/deferred-no-reason" => MILESTONE_UPDATE,
        "plan/serves-unknown" => SERVES_UPDATE,
        "plan/probe-unhealthy" => FIX_AND_REPROBE,
        "plan/probe-absent" => PROBES_EMIT,
        _ => PLAN_CHECK,
    }
}

/// `unanswered` is a blocker with no finding class, because `plan decide` clears it
/// whether or not `plan check` reports anything.
fn prove_next(blocking: &[&Finding], unanswered: bool) -> &'static str {
    PROVE_ORDER
        .into_iter()
        .find(|next| {
            (unanswered && *next == PLAN_DECIDE)
                || blocking.iter().any(|f| remedy(f.class) == *next)
        })
        .unwrap_or(PLAN_CHECK)
}

fn assess(
    plan: &PlanStore,
    tasks: &Store,
    findings: &[Finding],
    review_blockers: &[String],
    brief_rel: &str,
    local: bool,
) -> Report {
    let of = |classes: &'static [&'static str]| move |f: &&Finding| classes.contains(&f.class);

    if let Some(approval) = plan.approvals.last() {
        let all = |status: Status| tasks.items.iter().all(|row| row.status == status);
        let (stage, next) = if !tasks.items.is_empty() && all(Status::Done) {
            ("done", "none")
        } else if all(Status::Pending) {
            ("approved", "none")
        } else {
            ("running", "plan drift")
        };
        let brief: Vec<&Finding> = findings
            .iter()
            .filter(of(&["plan/brief-missing", CLASS_BRIEF_CHANGED]))
            .collect();
        // Only the approved bytes clear a deleted brief: `plan open` writes nothing on
        // an approved plan, and `--amend` refuses `plan/brief-missing`.
        return match brief.first().map(|f| f.class) {
            // In local mode the approval commit never held the brief, so no
            // restore can bring it back.
            Some("plan/brief-missing") if local => {
                let mut blockers = summarise(&brief);
                blockers.push(format!(
                    "{brief_rel} is unrecoverable: the flow's files are local, so approval \
                     commit {} never held it",
                    approval.commit
                ));
                report(stage, "none", blockers)
            }
            Some("plan/brief-missing") => report(
                stage,
                &format!("git restore --source {} -- {brief_rel}", approval.commit),
                summarise(&brief),
            ),
            Some(_) => amend_report(stage, plan, findings, &brief),
            None => report(stage, next, Vec::new()),
        };
    }

    let brief: Vec<&Finding> = findings
        .iter()
        .filter(of(&["plan/brief-missing", "plan/brief-section-empty"]))
        .collect();
    if !brief.is_empty() {
        let missing = findings.iter().any(|f| f.class == "plan/brief-missing");
        let next = if missing {
            "plan open".to_string()
        } else {
            format!("edit {brief_rel}")
        };
        return report("open", &next, summarise(&brief));
    }

    if tasks.items.is_empty() || tasks.milestones.is_empty() {
        let mut blockers = Vec::new();
        if tasks.milestones.is_empty() {
            blockers.push("no milestones".to_string());
        }
        if tasks.items.is_empty() {
            blockers.push("no tasks".to_string());
        }
        let next = if tasks.milestones.is_empty() {
            "plan milestone add"
        } else {
            TASKS_ADD_MANY
        };
        return report("design", next, blockers);
    }

    let unspecced: Vec<&Finding> = findings.iter().filter(of(&["plan/task-no-spec"])).collect();
    if !unspecced.is_empty() {
        return report("write", TASKS_UPDATE, summarise(&unspecced));
    }

    let proving: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.severity == ERROR || f.class == "plan/probe-absent")
        .collect();
    let undecided = undecided(plan);
    if !proving.is_empty() || !undecided.is_empty() {
        let next = prove_next(&proving, !undecided.is_empty());
        let mut blockers = summarise(&proving);
        blockers.extend(undecided);
        return report("prove", next, blockers);
    }

    if !review_blockers.is_empty() {
        return report("review", PLAN_REVIEW, review_blockers.to_vec());
    }

    report("ready", "plan approve", Vec::new())
}

/// A changed brief asks for `--amend`, unless `plan approve` would refuse it: an
/// unanswered decision, a silent one-way door or any other check error clears first.
fn amend_report(
    stage: &'static str,
    plan: &PlanStore,
    findings: &[Finding],
    brief: &[&Finding],
) -> Report {
    let refusing: Vec<&Finding> = findings
        .iter()
        .filter(|f| f.severity == ERROR && f.class != CLASS_BRIEF_CHANGED)
        .collect();
    let undecided = undecided(plan);
    let mut blockers = summarise(brief);
    if refusing.is_empty() && undecided.is_empty() {
        return report(stage, AMEND_APPROVAL, blockers);
    }
    let next = prove_next(&refusing, !undecided.is_empty());
    blockers.extend(summarise(&refusing));
    blockers.extend(undecided);
    report(stage, next, blockers)
}

/// The decision states `plan approve` refuses, each answered through `plan decide`.
fn undecided(plan: &PlanStore) -> Vec<String> {
    store::unanswered_decisions(plan)
        .into_iter()
        .chain(store::silent_one_way_decisions(plan))
        .collect()
}

/// What keeps review unsettled, empty when it is settled. `plan approve --review ran`'s
/// own rule decides, so the two cannot disagree; only with no finished plan-family run
/// does a `[[run]]` for the review step carrying a skip reason settle it, since a review
/// run after the skip is the one approval reports.
fn review_blockers(state: &PlanReviewState, plan: &PlanStore, tasks: &Store) -> Vec<String> {
    let mut blockers = Vec::new();
    let mut user = 0;
    for reason in state.unsettled(tasks) {
        match reason {
            Unsettled::NoFinishedRun if store::skipped_reviews(plan).next().is_some() => {
                return Vec::new();
            }
            Unsettled::NoFinishedRun => {
                return vec!["no finished plan review run and no recorded skip".to_string()];
            }
            Unsettled::OpenUserOwned(ids) => user = ids.len(),
            other => blockers.push(other.to_string()),
        }
    }
    if user > 0 {
        blockers.push(format!(
            "{user} open user-tier or question-tier findings to accept, veto or answer"
        ));
    }
    blockers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finding(class: &'static str, detail: &str) -> Finding {
        Finding {
            class,
            severity: ERROR,
            ids: Vec::new(),
            detail: detail.to_string(),
        }
    }

    fn next_for(classes: &[&'static str]) -> &'static str {
        let findings: Vec<Finding> = classes.iter().map(|class| finding(class, "")).collect();
        let blocking: Vec<&Finding> = findings.iter().collect();
        prove_next(&blocking, false)
    }

    #[test]
    fn every_class_the_stores_raise_as_an_error_has_its_own_remedy() {
        for (class, next) in [
            ("dag/cycle", TASKS_CHECK),
            ("dag/dangling-ref", TASKS_CHECK),
            ("dag/duplicate-number", TASKS_CHECK),
            ("dag/unbuildable", TASKS_CHECK),
            ("milestone/invalid-cut", TASKS_CHECK),
            ("plan/spec-orphan", TASKS_ADD_MANY),
            ("plan/spec-no-outcome", TASKS_UPDATE),
            ("plan/spec-no-accept", TASKS_UPDATE),
            ("plan/accept-no-check", TASKS_UPDATE),
            ("plan/accept-owner-invalid", TASKS_UPDATE),
            ("plan/accept-cover-unknown", TASKS_UPDATE),
            ("plan/means-required-no-reason", TASKS_UPDATE),
            ("plan/design-anchor-dead", TASKS_UPDATE),
            ("plan/premise-task-unknown", TASKS_UPDATE),
            ("plan/task-no-files", TASKS_UPDATE),
            ("backlog/unknown-id", TASKS_UPDATE),
            ("plan/contract-no-check", PLAN_CONTRACT),
            ("plan/contract-task-unknown", PLAN_CONTRACT),
            ("plan/decision-bind-unknown", PLAN_DECIDE),
            ("plan/handover-task-unknown", HANDOVER_SET),
            ("plan/handover-incomplete", HANDOVER_SET),
            ("plan/deferred-no-reason", MILESTONE_UPDATE),
            ("plan/serves-unknown", SERVES_UPDATE),
            ("plan/probe-unhealthy", FIX_AND_REPROBE),
            ("plan/probe-absent", PROBES_EMIT),
        ] {
            assert_eq!(next_for(&[class]), next, "{class}");
        }
    }

    #[test]
    fn an_unknown_class_falls_back_to_plan_check() {
        assert_eq!(next_for(&["plan/something-new"]), PLAN_CHECK);
    }

    #[test]
    fn a_probe_run_waits_for_every_other_blocker() {
        assert_eq!(
            next_for(&["plan/probe-absent", "plan/spec-no-outcome"]),
            TASKS_UPDATE
        );
        assert_eq!(
            next_for(&["plan/probe-absent", "plan/probe-unhealthy"]),
            FIX_AND_REPROBE
        );
        assert_eq!(
            next_for(&["plan/probe-unhealthy", "plan/something-new"]),
            PLAN_CHECK
        );
        assert_eq!(
            next_for(&["plan/spec-no-outcome", "dag/cycle"]),
            TASKS_CHECK
        );
    }

    #[test]
    fn an_unanswered_decision_ranks_with_plan_decide_in_the_prove_order() {
        assert_eq!(prove_next(&[], true), PLAN_DECIDE);

        let probe = finding("plan/probe-absent", "");
        assert_eq!(prove_next(&[&probe], true), PLAN_DECIDE);

        let cycle = finding("dag/cycle", "");
        assert_eq!(prove_next(&[&cycle], true), TASKS_CHECK);
    }

    #[test]
    fn blockers_are_one_line_per_class_with_a_count_and_the_first_detail() {
        let findings = [
            finding("plan/accept-no-check", "first"),
            finding("plan/accept-no-check", "second"),
            finding("plan/probe-absent", "third"),
        ];
        let blocking: Vec<&Finding> = findings.iter().collect();
        assert_eq!(
            summarise(&blocking),
            [
                "plan/accept-no-check (2): first",
                "plan/probe-absent (1): third"
            ]
        );
    }
}
