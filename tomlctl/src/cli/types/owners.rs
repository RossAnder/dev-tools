//! The `owners` verb group.

use clap::Subcommand;

use super::shared::{ids_help, json_payload, ndjson_source};
use super::{ItemIds, ReadIntegrityArgs, WriteIntegrityArgs};

/// `owners` subcommand cluster. Every op resolves `.claude/owners.toml` under
/// the repo root and emits JSON; a write never touches any other file.
#[derive(Subcommand)]
pub(crate) enum OwnersOp {
    /// Record which file or directory owns a concern and print `{ok, path,
    /// added, replaced}`. A concern already recorded takes the new owner,
    /// paths and source and keeps its id, and keeps its symbol when the row
    /// gives none and the owner is unchanged.
    Add {
        #[arg(
            long,
            value_name = "JSON",
            required_unless_present = "ndjson",
            conflicts_with = "ndjson",
            help = json_payload!("One row as a JSON object: `concern`, `owner`, and optionally `symbol` (the function, type or heading in the owner's file), `paths` (globs) and `source` (default `manual`)")
        )]
        json: Option<String>,
        #[arg(
            long = "ndjson",
            value_name = "SRC",
            help = ndjson_source!("One row per line, all applied in one write")
        )]
        ndjson: Option<String>,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },

    /// Take entries out, all or none, and print `{ok, path, removed}`.
    #[command(mut_args(ids_help("Entry (O<n>) ids, comma- or space-separated")))]
    Remove {
        #[command(flatten)]
        ids: ItemIds,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },

    /// Print `{path, owners}`, every entry or those bearing on given paths.
    /// `stale` marks one whose file or symbol is gone.
    List {
        #[arg(
            long = "touching",
            value_name = "PATH",
            help = "Keep the entries whose owner is, holds or lies inside this repo-relative path, or with a `paths` glob touching it (repeatable; any may match)"
        )]
        touching: Vec<String>,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },
}
