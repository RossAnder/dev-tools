//! The `plan` store: a flow's decisions, contracts, approvals, runs and
//! handovers in `.claude/flows/<slug>/plan.toml`, written only through the
//! `tomlctl plan` verbs.

mod approve;
pub(crate) mod authored;
mod change_size;
pub(crate) mod check;
mod checkpoint;
pub(crate) mod claims;
mod close;
mod commit_paths;
mod critique;
mod critique_score;
mod drift;
mod drop;
mod duplicates;
mod emit;
mod gate;
mod holders;
mod lane;
mod milestone;
mod next;
mod note_sources;
mod open;
mod origin;
mod page;
pub(crate) mod probes;
pub(crate) mod progress;
mod records;
mod request;
mod run_duplicates;
mod run_look;
mod run_note;
mod run_notes;
mod run_report;
mod run_visual;
mod schedule;
mod stage;
mod surface;
mod surface_brief;
mod surface_round;
pub(crate) mod target;
mod task_check;
mod view;
pub(crate) mod worktree;

pub(crate) mod dispatch;
pub(crate) mod schema;
pub(crate) mod schema_duplicates;
pub(crate) mod schema_look;
pub(crate) mod schema_request;
pub(crate) mod store;

pub(crate) use commit_paths::COMMIT_KINDS;
pub(crate) use duplicates::DUPLICATES_ROLES;
pub(crate) use gate::verdict::gate_passed;
pub(crate) use page::PAGE_KINDS;
pub(crate) use records::FINISH_OUTCOMES;
pub(crate) use view::VIEW_ROLES;

// `review apply` writes a finding's edit to a decision, contract or milestone
// through the verbs' own write paths, with `expect` checked inside the lock.
pub(crate) use milestone::{
    MilestoneEdit, apply_review_edit as apply_milestone_edit,
    validate_review_edit as validate_milestone_edit,
};
pub(crate) use records::{
    RecordEdit, apply_review_edit as apply_record_edit,
    validate_review_edit as validate_record_edit,
};

/// The milestone the oldest open `implement:<id>` run is executing, `""` with
/// no such run.
pub(crate) fn running_milestone(plan: &schema::PlanStore) -> String {
    store::open_runs(plan)
        .into_iter()
        .find_map(|run| run.step.strip_prefix(stage::IMPLEMENT_PREFIX))
        .unwrap_or_default()
        .to_string()
}
