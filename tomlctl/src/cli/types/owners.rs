//! The `owners` verb group.

use clap::Subcommand;

use super::{ReadIntegrityArgs, WriteIntegrityArgs};

/// `owners` subcommand cluster. Every op resolves `.claude/owners.toml` under
/// the repo root and emits JSON; a write never touches any other file.
#[derive(Subcommand)]
pub(crate) enum OwnersOp {
    /// Record which file or directory owns a concern and print `{ok, path,
    /// added, replaced}`. A concern already recorded takes the new owner,
    /// paths and source and keeps its id.
    Add {
        #[arg(
            long,
            value_name = "JSON",
            required_unless_present = "ndjson",
            conflicts_with = "ndjson",
            help = "One row as a JSON object: `concern`, `owner`, and optionally `paths` (globs) and `source` (default `manual`); pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file)"
        )]
        json: Option<String>,
        #[arg(
            long = "ndjson",
            value_name = "SRC",
            help = "One row per line, all applied in one write: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
        )]
        ndjson: Option<String>,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },

    /// Take entries out, all or none, and print `{ok, path, removed}`.
    Remove {
        #[arg(
            value_name = "ID,...",
            required = true,
            num_args = 1..,
            value_delimiter = ',',
            help = "Entry (O<n>) ids, comma- or space-separated"
        )]
        ids: Vec<String>,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },

    /// Print `{path, owners}`, every entry or those bearing on given paths.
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
