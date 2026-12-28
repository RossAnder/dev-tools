//! Flow-aware subcommand cluster. Each subcommand owns a leaf module; this
//! file and `flow/dispatch.rs` hold only wiring, so edits to two subcommands
//! never land in the same file.

pub(crate) mod active;
mod doctor;
pub(crate) mod init;
mod list;
mod resolve;
pub(crate) mod schema;
pub(crate) mod tracking;

mod dispatch;

pub(crate) use dispatch::dispatch;
pub(crate) use init::validate_slug;
pub(crate) use list::list_all;
pub(crate) use schema::FlowProjection;
