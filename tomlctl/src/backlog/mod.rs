//! `tomlctl backlog` — the repo-scoped capture log over `.claude/backlog.toml`.
//!
//! Leaf layout is one module per verb plus three shared substrates
//! (`schema`, `normalise`, `ids`), with `dispatch` fanning `BacklogOp` out to
//! them, so parallel tasks each own one file.
//!
//! The store's array is named `backlog`, never `items`, so no generic
//! `items` writer reaches it and the content-derived `dedup_id` every
//! backlog id is built from is never overwritten.

mod add;
mod add_many;
mod check;
mod cluster;
mod compact;
mod edit;
mod evidence;
mod evidence_ops;
pub(crate) mod focus;
mod ids;
mod next;
mod normalise;
mod query;
pub(crate) mod reconcile;
mod relate;
pub(crate) mod schema;
mod target;
pub(crate) mod triage;

// `pub(crate)` because the caller is `cli::dispatch::run`, which is not a
// descendant of this module and so cannot see the private leaves above.
pub(crate) mod dispatch;
