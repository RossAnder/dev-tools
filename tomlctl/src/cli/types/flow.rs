//! The `flow` verb group: the registry, resolution, doctor and tracking
//! subcommands.

use clap::{Subcommand, ValueEnum};
use std::path::PathBuf;

use super::{ReadIntegrityArgs, WriteIntegrityArgs};

/// Flow subcommand cluster. Each leaf op maps onto a dedicated
/// `flow/<leaf>.rs` module.
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum FlowOp {
    /// Manage `.claude/active-flow.toml` registry.
    Active {
        #[command(subcommand)]
        op: ActiveOp,
    },
    /// Resolve the flow a command binds: an explicit slug, a scope-glob
    /// match, the registry, then a branch match.
    Resolve {
        /// Resolve to this flow slug, complete or not.
        #[arg(
            long = "flow",
            help = "Resolve to this flow slug verbatim, complete or not"
        )]
        flow: Option<String>,
        /// Paths tested against each candidate flow's `scope` globs. Repeatable.
        #[arg(
            long = "path",
            value_name = "PATH",
            help = "Caller path tested against each flow's scope globs (repeatable)"
        )]
        path: Vec<PathBuf>,
        /// Matched against each registry entry's binding, then against each
        /// flow's `context.toml` `branch`.
        #[arg(
            long = "branch",
            help = "Registry binding hint, then the branch-match filter"
        )]
        branch: Option<String>,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },
    /// Run invariant checks across flows.
    Doctor {
        /// When set, scope checks to a single flow slug; otherwise every flow
        /// under `.claude/flows/` is checked.
        #[arg(long = "slug")]
        slug: Option<String>,
        /// Auto-repair sidecar mismatches, prune stale active-flow entries,
        /// and rewrite an absolute `binding.worktree` at or under the main
        /// worktree to its relative spelling.
        #[arg(long = "fix")]
        fix: bool,
        /// Accepted no-op: `flow doctor` always emits JSON on stdout.
        #[arg(long = "json")]
        _json: bool,
        /// Preview `--fix` actions without writing.
        #[arg(long = "dry-run")]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
    /// List all flows.
    List {
        /// Filter by `context.toml`'s `status` field (exact-string match).
        #[arg(long = "status")]
        status: Option<String>,
        /// Filter by `context.toml`'s `branch` field (exact-string match).
        #[arg(long = "branch")]
        branch: Option<String>,
        /// Cross-reference with `.claude/active-flow.toml` and only emit slugs
        /// present in the registry.
        #[arg(long = "active-only")]
        active_only: bool,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },
    /// Print or set whether this clone keeps its flow stores in git.
    ///
    /// The mode lives in the clone's git config as `tomlctl.flowStores`.
    /// `--set local` also writes a marked block into the common git dir's
    /// `info/exclude` and lists the store paths the index still tracks;
    /// `--set tracked` removes that block.
    Tracking {
        /// Record the mode for this clone.
        #[arg(long = "set", value_enum, value_name = "MODE")]
        set: Option<TrackingSet>,
        /// With `--set local`: `git rm --cached` every still-tracked store
        /// path, keeping the working copies. Commits nothing.
        #[arg(long = "untrack", requires = "set")]
        untrack: bool,
    },
}

/// The modes `flow tracking --set` records.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum TrackingSet {
    Tracked,
    Local,
}

#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum ActiveOp {
    /// List entries in the active-flow registry.
    List {
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },
    /// Add (or update) a flow in the active-flow registry.
    Add {
        /// Slug to upsert in the registry.
        #[arg(long = "slug")]
        slug: String,
        /// Branch to record on the entry's `[active.binding]` table.
        #[arg(long = "branch")]
        branch: Option<String>,
        /// Worktree recorded on the binding, stored relative to the main
        /// worktree. A relative value is read as relative to it.
        #[arg(long = "worktree")]
        worktree: Option<PathBuf>,
        /// Scope-glob pattern (repeatable) recorded on the binding.
        #[arg(long = "scope")]
        scope: Vec<String>,
        /// Preview the upsert without writing.
        #[arg(long = "dry-run")]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
    /// Remove a flow from the active-flow registry.
    Remove {
        /// Slug to remove.
        #[arg(long = "slug")]
        slug: String,
        /// Preview the removal without writing.
        #[arg(long = "dry-run")]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
    /// Update a flow's last-touched timestamp in the registry.
    Touch {
        /// Slug whose `last_used` should be refreshed.
        #[arg(long = "slug")]
        slug: String,
        /// Preview the touch without writing.
        #[arg(long = "dry-run")]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
}
