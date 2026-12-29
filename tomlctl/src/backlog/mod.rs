//! `tomlctl backlog` — the repo-scoped capture log over `.claude/backlog.toml`.
//!
//! Leaf layout is one module per verb plus four shared substrates
//! (`schema`, `fields`, `normalise`, `ids`), with `dispatch` fanning
//! `BacklogOp` out to them, so parallel tasks each own one file. `convert`
//! turns old-format rows into current ones, and only `schema`'s read and write
//! seams and the facade's read call it.
//!
//! The store's array is named `backlog`, never `items`, so no generic
//! `items` writer reaches it past those seams.

mod add;
mod add_many;
mod check;
mod cluster;
mod compact;
mod convert;
mod edit;
mod evidence;
mod evidence_ops;
mod fields;
pub(crate) mod focus;
mod ids;
mod next;
mod normalise;
mod query;
pub(crate) mod reconcile;
mod relate;
pub(crate) mod schema;
mod seen;
mod target;
pub(crate) mod triage;

pub(crate) use evidence_ops::ignored_set;
pub(crate) use query::touches;

// `pub(crate)` because the caller is `cli::dispatch::run`, which is not a
// descendant of this module and so cannot see the private leaves above.
pub(crate) mod dispatch;
