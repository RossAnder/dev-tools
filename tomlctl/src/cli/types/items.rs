//! The `items` verb group: generic readers over any array-of-tables.

use clap::Subcommand;
use std::path::PathBuf;

use super::tasks::ids_help;
use super::{ItemIds, QueryArgs, ReadIntegrityArgs};

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum ItemsOp {
    /// List items as a JSON array. Optional filters combine via AND. With
    /// `--count`, print `{"count": <n>}` instead of the item array.
    ///
    /// `--count`, `--count-by`, `--group-by`, `--pluck` and
    /// `--count-distinct` are mutually exclusive at the CLI layer via an
    /// `ArgGroup`, so a mismatched pair surfaces as a clap error at parse
    /// time (e.g. `--count-distinct x --pluck y`) rather than silently
    /// collapsing to a single shape. `--ndjson` is a separate encoding
    /// flag, so it stays out of the group.
    #[command(group(clap::ArgGroup::new("shape").multiple(false).args(["count", "count_by", "group_by", "pluck", "count_distinct"])))]
    List {
        file: PathBuf,
        #[arg(long)]
        status: Option<String>,
        #[arg(long)]
        category: Option<String>,
        #[arg(
            long = "newer-than",
            help = "Include items whose first_flagged is strictly after this ISO date (YYYY-MM-DD)"
        )]
        newer_than: Option<String>,
        #[arg(long = "file", help = "Exact match on the item's `file` field")]
        file_filter: Option<String>,
        #[arg(
            long,
            help = "Print `{\"count\": N}` of matching items instead of the array"
        )]
        count: bool,
        /// Target array-of-tables name. Defaults to `items`. Use e.g.
        /// `--array attempt` to list another array of records.
        #[arg(long, default_value = "items")]
        array: String,

        // The full predicate/projection/shaping surface lives on
        // `QueryArgs` so the `next_help_heading = "Query options"`
        // setting can be applied there (clap forbids it inside a Subcommand
        // variant field). All repeatable flags AND-combine with the legacy
        // shortcut flags above.
        #[command(flatten)]
        query: QueryArgs,

        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },

    /// Get items by their `id` field: one id prints the item, several
    /// (comma- or space-separated) print an array in the order given. An
    /// unknown id fails the whole call.
    #[command(mut_args(ids_help("Item ids to print, comma- or space-separated")))]
    Get {
        file: PathBuf,
        #[command(flatten)]
        ids: ItemIds,
        /// Target array-of-tables name. See `List --array`.
        #[arg(long, default_value = "items")]
        array: String,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },
}
