//! `tomlctl tasks` — the per-flow task DAG over `.claude/flows/<slug>/tasks.toml`.
//!
//! Leaf layout is one module per verb plus the shared substrates (`schema`,
//! `surfaces`, `precedent`, `slug`, `graph`, `store`, `markdown`, `finding`),
//! with `dispatch` fanning `TasksOp` out to them, so parallel tasks each own
//! one file.
//!
//! The store's array is named `items` so the existing `[[items]]` machinery and
//! `QueryArgs` apply unchanged. Only `needs` and `coupling` edges are stored:
//! file overlap and milestone closures are computed on every read, never
//! persisted.

mod add;
mod closure;
mod edges;
mod graph;
mod list;
mod ready;
mod remove;
mod show;
mod snapshot;
mod store;
mod update;

// `pub(crate)` because the caller is `cli::dispatch::run`, which is not a
// descendant of this module and so cannot see the private leaves above.
pub(crate) mod dispatch;

// `plan check`, `plan view` and `plan target` scan plan prose with the same
// fence tracker, so the three agree on which lines a fence holds.
pub(crate) mod markdown;

// `plan check` runs the same engine and reports the same finding shape, and the
// plan verbs read rows and derive refs off the task store's own types.
pub(crate) mod backlog_refs;
pub(crate) mod check;
pub(crate) mod finding;
pub(crate) mod schema;

// `plan emit schedule` prints the milestone pick and `plan check` reads each
// milestone's upstream set, both off the store's own rows.
pub(crate) mod milestones;
pub(crate) mod slug;

// `plan check` and the library facade read a spec's `precedent` entries.
pub(crate) mod precedent;

// `plan surface` writes and prints a milestone's surfaces in this shape.
pub(crate) mod surfaces;

// `backlog reconcile` joins a flow's links to its row statuses and writes
// adopted links back through the same locked pipeline the verbs use.
#[cfg(test)]
pub(crate) use schema::Effort;
pub(crate) use schema::{BacklogLink, Status, Store};
// `plan milestone drop` takes its rows out through the one module that removes
// them, inside its own locked write.
pub(crate) use remove::{plan_records_naming, retire_milestone};
pub(crate) use snapshot::snapshot;
pub(crate) use store::{
    has_plan_store, load as load_store, mutate as mutate_store, resolve_store_path,
};

// `review apply` writes a finding's edit to a task row or spec through the
// update verb's own patch path, with `expect` checked inside the store's lock.
pub(crate) use update::{
    REVIEW_ROW_FIELDS, REVIEW_SPEC_FIELDS, REVIEW_SPEC_LISTS, ReviewEdit, ReviewEditOutcome, Slot,
    apply_review_edit, review_current, review_stored_form, unwritten_outcome, validate_review_edit,
    written_only,
};
