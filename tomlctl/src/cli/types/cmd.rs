//! The `Cmd` subcommand enum, the small verb groups without a module of
//! their own (`json`, `integrity`, `blocks`, `agents`), and the legacy
//! shortcut adapter.

use clap::Subcommand;
use std::path::PathBuf;

use crate::convert::ScalarType;
use crate::sweep::{DEFAULT_MAX_FILE_BYTES, DEFAULT_MAX_HITS};

use super::{
    BacklogOp, FlowOp, InputsOp, ItemsOp, PlanOp, RawStoreArg, ReadIntegrityArgs, ReviewOp,
    StampArgs, TasksOp, WriteIntegrityArgs,
};

// The CLI subcommand enums carry a lot of `Vec<String>` / nested-struct
// fields by design — that's how clap's derive surface encodes a rich flag
// set. Clippy's `large_enum_variant` lint would have us `Box<…>` every
// heavy variant; doing that wouldn't improve clarity and would bloat the
// dispatch match arms. The CLI enums are constructed once per invocation
// and never collected into a Vec, so the size-asymmetry concern doesn't
// bite here.
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum Cmd {
    /// Parse a TOML file and print the whole document as JSON.
    // `read` is the name agents reach for first; the alias stays out of help.
    #[command(alias = "read")]
    Parse {
        file: PathBuf,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },

    /// Print the value at a dotted key path as JSON (or the whole doc if path is omitted).
    Get {
        file: PathBuf,
        /// Dotted path, e.g. "tasks.total" or "artifacts.optimise_findings". Omit to dump whole file.
        path: Option<String>,
        /// Bare-scalar output. On a scalar target (string / integer /
        /// float / bool / date), emit the value unquoted — strings print
        /// literally, numbers bare, booleans as `true` / `false`. On a
        /// table or array target, error with a load-bearing message tests
        /// assert byte-for-byte. The motivation is parity with `items list
        /// --count --raw`: agents consuming `tomlctl get <file>
        /// tasks.total` into a bash `read -r N` loop want the bare integer,
        /// not a JSON-quoted string.
        #[arg(
            long = "raw",
            help = "Emit bare scalar (no JSON quoting). Errors on table/array target."
        )]
        raw: bool,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },

    /// Set scalars at dotted key paths in one write: the positional pair
    /// and every `--set PATH=VALUE`. Types are inferred; `--type` forces
    /// the positional pair's type only.
    Set {
        file: PathBuf,
        // `required_unless_present` alone: pairing it with `required = true`
        // panics clap's debug asserts.
        #[arg(required_unless_present = "set", requires = "value")]
        path: Option<String>,
        #[arg(required_unless_present = "set", requires = "path")]
        value: Option<String>,
        #[arg(long = "type", value_enum, requires = "path")]
        ty: Option<ScalarType>,
        /// Set another scalar in the same write: PATH=VALUE (repeatable).
        #[arg(long = "set", value_name = "PATH=VALUE")]
        set: Vec<String>,
        /// Preview the operation without writing. Emits a `would_change`
        /// summary on stdout and leaves the file + sidecar byte-identical.
        #[arg(
            long = "dry-run",
            help = "Preview the operation without writing. Emits a would_change summary; no file or sidecar touch."
        )]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
        #[command(flatten)]
        stamp: StampArgs,
        #[command(flatten)]
        raw_store: RawStoreArg,
    },

    /// Set a JSON-encoded value (array, object, or scalar) at a dotted key path.
    SetJson {
        file: PathBuf,
        path: String,
        #[arg(
            long,
            help = "JSON-encoded value; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file)"
        )]
        json: String,
        /// Preview the operation without writing. Emits a `would_change`
        /// summary on stdout and leaves the file + sidecar byte-identical.
        #[arg(
            long = "dry-run",
            help = "Preview the operation without writing. Emits a would_change summary; no file or sidecar touch."
        )]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
        #[command(flatten)]
        stamp: StampArgs,
        #[command(flatten)]
        raw_store: RawStoreArg,
    },

    /// Parse-check only. Exit 0 on valid TOML, non-zero otherwise.
    Validate {
        file: PathBuf,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },

    /// Operations on `[[items]]` arrays-of-tables (ledger schema).
    Items {
        #[command(subcommand)]
        op: ItemsOp,
    },

    /// Verify byte-identical shared blocks across multiple markdown files.
    /// Deliberately does NOT take `--allow-outside` / `--verify-integrity`
    /// / `--no-write-integrity` / `--strict-integrity` — `blocks verify` scans
    /// markdown (no TOML + sidecar pair) and never writes, so those flags
    /// have no semantic hook here. Passing one errors at the clap layer.
    Blocks {
        #[command(subcommand)]
        op: BlocksOp,
    },

    /// Append one or more records to an arbitrary array-of-tables. Thin
    /// discoverable wrapper over `items apply --array <name> --ops [...]`:
    /// `--json` and the field flags build a single object; `--ndjson`
    /// appends one per line (from stdin with `-` or from a file path).
    /// Primary use: append to `[[rollback_events]]` logs from
    /// `/review-apply` / `/optimise-apply` without constructing the
    /// `items apply` op-framing JSON.
    ArrayAppend {
        file: PathBuf,
        #[arg(help = "Array-of-tables name (e.g. rollback_events)")]
        array: String,
        #[arg(
            long,
            conflicts_with = "ndjson",
            help = "JSON object for a single record; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file). Field flags merge over it."
        )]
        json: Option<String>,
        #[arg(
            long = "ndjson",
            conflicts_with_all = ["json", "set", "set_json", "set_file"],
            help = "NDJSON source: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
        )]
        ndjson: Option<String>,
        #[command(flatten)]
        fields: crate::fields::FieldArgs,
        /// Preview the operation without writing. Emits a `would_change`
        /// summary on stdout and leaves the file + sidecar byte-identical.
        #[arg(
            long = "dry-run",
            help = "Preview the operation without writing. Emits a would_change summary; no file or sidecar touch."
        )]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
        #[command(flatten)]
        stamp: StampArgs,
        #[command(flatten)]
        raw_store: RawStoreArg,
    },

    /// Emit a JSON description of this binary's capabilities. Downstream
    /// flow-command templates call this at boot and feature-gate on the
    /// returned `features` / `subcommands` lists without parsing `--help`
    /// prose. Pure metadata — no file arg, no integrity flags, no stdin.
    /// Output shape:
    ///
    /// ```json
    /// {"version":"0.2.0","features":[...],"subcommands":[...]}
    /// ```
    ///
    /// The `version` field is wired to `env!("CARGO_PKG_VERSION")` so the
    /// Cargo.toml version is the single source of truth; bumping the
    /// manifest automatically updates this output on the next rebuild.
    Capabilities {
        #[arg(
            long = "require",
            value_name = "NAME,...",
            value_delimiter = ',',
            help = "Check that every NAME is an advertised feature or subcommand: all present prints {\"ok\":true}; any missing exits 1 naming each one"
        )]
        require: Vec<String>,
    },

    /// Sidecar-maintenance operations. Carved out as its own subcommand
    /// group so bootstrap / recovery primitives live next to the read-side
    /// `--verify-integrity` flag they support, rather than competing for
    /// real estate under `items` or `set`.
    Integrity {
        #[command(subcommand)]
        op: IntegrityOp,
    },

    /// Flow-aware operations: resolve the active flow, manage the
    /// `.claude/active-flow.toml` registry, bootstrap flow artifacts, and
    /// run invariant checks.
    Flow {
        #[command(subcommand)]
        op: FlowOp,
    },

    /// JSON-document read/write operations on a dotted path. Sibling of the
    /// TOML-side `get` / `set` / `set-json` triple, scoped to JSON files
    /// (e.g. `.claude/settings.json`).
    Json {
        #[command(subcommand)]
        op: JsonOp,
    },

    /// Repo-scoped capture log over `.claude/backlog.toml` — record a
    /// tangential discovery, ask whether one is already known, and triage
    /// what accumulates.
    Backlog {
        #[command(subcommand)]
        op: BacklogOp,
    },

    /// Per-flow task DAG over `.claude/flows/<slug>/tasks.toml` — import a
    /// plan's `## Tasks` section, add and update rows, query them with the
    /// shared `--where` surface, and compute ready-sets, Kahn batches and
    /// checkpoint closures from the stored `needs` / `coupling` edges.
    Tasks {
        #[command(subcommand)]
        op: TasksOp,
    },

    /// Agent lifecycle records over `.claude/flows/<slug>/agents.toml`,
    /// written by harness hooks as subagents start, idle and stop.
    Agents {
        #[command(subcommand)]
        op: AgentsOp,
    },

    /// The user-input store `.claude/inputs.toml` — captures, change requests
    /// and notes filed against the ledgers, agent questions and their answers.
    Inputs {
        #[command(subcommand)]
        op: InputsOp,
    },

    /// The v2 review store over `.claude/flows/<slug>/review-v2.toml` or
    /// `.claude/review-v2/<scope>.toml` — runs, coverage cells, findings and
    /// verdicts — plus the lens catalogue and the bridge to the v1 ledgers.
    Review {
        #[command(subcommand)]
        op: ReviewOp,
    },

    /// The v2 plan over `.claude/flows/<slug>/plan.toml`,
    /// `docs/flows/<slug>/brief.md` and the task store — decisions, contracts, approvals, runs and handovers, the
    /// checks over them, and the projections agents read.
    Plan {
        #[command(subcommand)]
        op: PlanOp,
    },

    /// The machinery a gate run stands on, for any caller, with no slug and
    /// no flow store: the launcher each gate command runs under, the reaper
    /// that ends what it started, and the base tree a base rerun checks out.
    Gate {
        #[command(subcommand)]
        op: GateOp,
    },

    /// Regex hits over the repo's tracked files, as sorted `file:line`
    /// sites. Files come from `git ls-files` at the repo root (a tagged
    /// error outside a git tree); `.claude/**` and `docs/plans/**` are
    /// excluded by default because ledgers and plans quote patterns
    /// verbatim. `(?i)`, `\d`, `\w`, `\s` and `\b` compile, but `\p{..}`
    /// classes do not and a Unicode `\w` repeat above about 20 exceeds the
    /// compile-size limit; `(?-u:\b)` is the fast form. Output carries `hits`, `files_scanned`,
    /// `skipped` counts, `truncated` and `coverage_complete`.
    Sweep {
        /// Pattern to search for; repeatable. Each hit records the index of
        /// the first pattern that matched its line.
        #[arg(short = 'e', long = "pattern", required = true, value_name = "REGEX")]
        pattern: Vec<String>,
        /// Files larger than this are skipped and counted under
        /// `skipped.oversize`.
        #[arg(long, default_value_t = DEFAULT_MAX_FILE_BYTES, value_name = "BYTES")]
        max_file_bytes: u64,
        /// Stop after this many distinct `file:line` sites and set
        /// `truncated: true` rather than erroring.
        #[arg(long, default_value_t = DEFAULT_MAX_HITS, value_name = "N")]
        max_hits: usize,
        /// Extra glob to exclude, on top of the defaults; repeatable.
        #[arg(long, value_name = "GLOB")]
        exclude: Vec<String>,
    },
}

/// `gate` subcommand cluster, dispatched by `crate::gate::dispatch`.
#[derive(Subcommand)]
pub(crate) enum GateOp {
    /// Run one gate command inside a named Windows job (a new session
    /// elsewhere), enforce its timeout, and write its `.pid` and `.exit`
    /// files in the run directory.
    Run(GateRunArgs),
    /// Run every command of a run directory's `list.toml` in tier order
    /// through the `gate run` launcher, with its retries, narrow reruns and
    /// fixes, write the logs, ids, `blocks.txt` and `result.json`, and print
    /// one compact result.
    RunList(GateRunListArgs),
    /// End every gate command of a run directory still running, with all it
    /// started, and remove each declared lock whose holder is dead.
    Reap(GateReapArgs),
    /// Print a gate log's summary, failed ids, flaky-marker count and tail
    /// as text lines, and write its failed ids to `<log>.ids` and its passed
    /// ids to `<log>.passed`, one per line in byte order.
    Extract(GateExtractArgs),
    /// Print a rerun template filled with the ids of an ids file; exits 1
    /// when the ids cannot fill it.
    Rerun(GateRerunArgs),
    /// The base tree: a detached worktree a base rerun checks out, with the
    /// main tree's dependency directories linked in rather than installed.
    Base {
        #[command(subcommand)]
        op: GateBaseOp,
    },
}

#[derive(clap::Args)]
pub(crate) struct GateRunArgs {
    /// The gate's run directory, made when absent; a relative path is taken
    /// from the repo root.
    #[arg(long = "run-dir", value_name = "DIR")]
    pub(crate) run_dir: PathBuf,
    /// The command's id, such as `c3`: letters, digits, `-` and `_`. It
    /// names the `<id>.pid` and `<id>.exit` files.
    #[arg(long = "id", value_name = "ID")]
    pub(crate) id: String,
    /// Seconds the command may run before its job or session is ended and
    /// the run exits 124.
    #[arg(long = "timeout-s", value_name = "SECONDS", value_parser = clap::value_parser!(u64).range(1..))]
    pub(crate) timeout_s: u64,
    /// The command and its arguments, after `--`.
    #[arg(last = true, required = true, value_name = "COMMAND")]
    pub(crate) command: Vec<std::ffi::OsString>,
}

#[derive(clap::Args)]
pub(crate) struct GateRunListArgs {
    /// The run directory holding `list.toml` and one `<id>.sh` per command;
    /// a relative path is taken from the repo root.
    #[arg(long = "run-dir", value_name = "DIR")]
    pub(crate) run_dir: PathBuf,
    /// The shell each script runs under; without it, `bash` from PATH, never
    /// the WSL launcher on Windows.
    #[arg(long = "shell", value_name = "PATH")]
    pub(crate) shell: Option<PathBuf>,
    /// The working directory every script runs in, such as a base tree; a
    /// relative path is taken from the repo root.
    #[arg(long = "cwd", value_name = "DIR")]
    pub(crate) cwd: Option<PathBuf>,
    /// Seconds a command may wait for the build lock before it is recorded
    /// not run with reason `lock`.
    #[arg(long = "lock-wait-s", value_name = "SECONDS")]
    pub(crate) lock_wait_s: Option<u64>,
    /// Seconds from the call's start past which no command runs; one cut
    /// short is recorded not run with reason `budget`.
    #[arg(long = "budget-s", value_name = "SECONDS")]
    pub(crate) budget_s: Option<u64>,
    /// A stopped or timed-out run's directory: each command that passed
    /// there on this same tree, with the same command, runner and fix, is
    /// credited rather than run. A relative path is taken from the repo root.
    #[arg(long = "resume", value_name = "DIR")]
    pub(crate) resume: Option<PathBuf>,
}

#[derive(clap::Args)]
pub(crate) struct GateReapArgs {
    /// The run directory whose `<id>.pid` files name what to end; a relative
    /// path is taken from the repo root.
    #[arg(long = "run-dir", value_name = "DIR")]
    pub(crate) run_dir: PathBuf,
    /// A lock file the gate's tools may leave behind, removed when the pid it
    /// holds names no running process; repeatable.
    #[arg(long = "lock", value_name = "PATH")]
    pub(crate) lock: Vec<PathBuf>,
    /// Milliseconds a POSIX session gets between `SIGTERM` and `SIGKILL`,
    /// and the longest wait for an ended job or session to empty.
    #[arg(long = "grace-ms", value_name = "MS", default_value_t = 5000)]
    pub(crate) grace_ms: u64,
}

#[derive(clap::Args)]
pub(crate) struct GateExtractArgs {
    /// The gate command's log; a relative path is taken from the current
    /// directory, and a missing log is created empty.
    #[arg(long = "log", value_name = "PATH")]
    pub(crate) log: PathBuf,
    /// The runner whose format the log is read in, such as `nextest`;
    /// without it, or for one no adapter owns, every format is read.
    #[arg(long = "runner", value_name = "ID")]
    pub(crate) runner: Option<String>,
}

#[derive(clap::Args)]
pub(crate) struct GateRerunArgs {
    /// The rerun template, with `{ids}`, `{ids_regex}`, `{ids_each:<flag>}`,
    /// `{ids_methods}` or `{ids_filter:<property>}` placeholders. Neither its
    /// flag nor its field is `template`, the global output option's id.
    #[arg(long = "form", value_name = "TEMPLATE")]
    pub(crate) form: String,
    /// A file of test ids, one per line, such as the `<log>.ids` that `gate
    /// extract` writes; blank lines are skipped.
    #[arg(long = "ids-file", value_name = "PATH")]
    pub(crate) ids_file: PathBuf,
}

#[derive(Subcommand)]
pub(crate) enum GateBaseOp {
    /// Check out a detached worktree of a revision with LF line endings and
    /// long paths, link the main tree's directories into it, copy files and
    /// overlay ignored files, every path checked against the revision first.
    Add(GateBaseAddArgs),
    /// Unlink every link in a base tree, then remove the worktree and any
    /// directory left; an absent tree succeeds.
    Remove(GateBaseRemoveArgs),
}

#[derive(clap::Args)]
pub(crate) struct GateBaseAddArgs {
    /// Where the tree goes; a relative path is taken from the repo root. It
    /// must not exist yet, or be empty. Without it the tree goes under the
    /// user cache directory, and one already there is reused.
    #[arg(long = "at", value_name = "DIR", conflicts_with = "name")]
    pub(crate) at: Option<PathBuf>,
    /// The tree's name under the default root, when `--at` is not given.
    #[arg(long = "name", value_name = "NAME")]
    pub(crate) name: Option<String>,
    /// Remove a tree already at the path and create it again.
    #[arg(long = "fresh")]
    pub(crate) fresh: bool,
    /// Check every path against the revision and the main tree, print what
    /// would be made, and create nothing.
    #[arg(long = "dry-run")]
    pub(crate) dry_run: bool,
    /// The revision to check out.
    #[arg(long = "rev", value_name = "REV", default_value = "HEAD")]
    pub(crate) rev: String,
    /// A repo-relative directory of the main tree to link at the same path
    /// inside the tree (a junction on Windows, a symlink elsewhere); repeatable.
    #[arg(long = "link", value_name = "PATH")]
    pub(crate) link: Vec<String>,
    /// A repo-relative file of the main tree to copy to the same path inside
    /// the tree; repeatable.
    #[arg(long = "copy", value_name = "PATH")]
    pub(crate) copy: Vec<String>,
    /// A repo-relative directory the revision holds, whose files git ignores
    /// in the main tree are brought in: a wholly ignored directory linked, a
    /// file copied; repeatable.
    #[arg(long = "overlay", value_name = "PATH")]
    pub(crate) overlay: Vec<String>,
}

#[derive(clap::Args)]
pub(crate) struct GateBaseRemoveArgs {
    /// The tree to remove; a relative path is taken from the repo root.
    /// Without it, the tree `--name` names under the default root.
    #[arg(long = "at", value_name = "DIR", conflicts_with = "name")]
    pub(crate) at: Option<PathBuf>,
    /// The tree's name under the default root, when `--at` is not given.
    #[arg(long = "name", value_name = "NAME")]
    pub(crate) name: Option<String>,
}

/// JSON-document read/write surface — sibling of the TOML side's
/// `get` / `set` / `set-json`, scoped to JSON files (e.g.
/// `.claude/settings.json`).
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum JsonOp {
    /// Read a value at a dotted path from a JSON file.
    Get {
        file: PathBuf,
        path: String,
        #[arg(long = "raw")]
        raw: bool,
        #[arg(long = "json")]
        json: bool,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },
    /// Set a JSON-encoded value at a dotted path.
    Set {
        file: PathBuf,
        path: String,
        #[arg(long = "json", value_name = "VALUE")]
        json: String,
        #[arg(long = "dry-run")]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
    /// Remove the value at a dotted path.
    Unset {
        file: PathBuf,
        path: String,
        #[arg(long = "dry-run")]
        dry_run: bool,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
}

#[derive(Subcommand)]
pub(crate) enum IntegrityOp {
    /// Regenerate `<file>.sha256` from the file's current on-disk bytes.
    ///
    /// Bootstrap: `/plan-new` materialises `execution-record.toml` via the
    /// `Write` tool (a single-filesystem-op atomic write that bypasses
    /// tomlctl's write pipeline and therefore never produces a sidecar).
    /// The first downstream read with `--verify-integrity` then fails.
    /// Running `integrity refresh` immediately after the `Write` closes
    /// the gap so every subsequent read honours the integrity contract
    /// without a special "first-read-after-bootstrap" grace branch.
    ///
    /// Recovery: if a sidecar was accidentally deleted (git clean, stray
    /// rm) but the TOML is intact, refresh regenerates the sidecar from
    /// the existing bytes without a round-trip through `set` (which would
    /// rewrite the TOML and bump mtime for no semantic reason).
    ///
    /// Does NOT modify the TOML file itself — the caller is trusting that
    /// the current on-disk bytes are authoritative. Acquires the same
    /// exclusive lock a write path would, so it serialises correctly
    /// with concurrent writers.
    ///
    /// Refresh is a pure content-digest primitive — it hashes the raw
    /// on-disk bytes and never parses TOML. A malformed file (e.g. one
    /// truncated by a partial write) will silently receive a valid
    /// sidecar. For the recovery path, consider running `tomlctl validate
    /// <path>` before `integrity refresh` so syntactic corruption surfaces
    /// instead of being papered over.
    ///
    /// Carries the full `WriteIntegrityArgs` bundle for parity with
    /// every other write subcommand, but not every flag has a semantic
    /// hook on this sidecar-only operation:
    ///
    /// - `--allow-outside`: honoured (same containment guard as other writes).
    /// - `--verify-integrity`: when set, if a sidecar already exists, it is
    ///   verified before being overwritten. A digest mismatch propagates as
    ///   a hard error — guards against clobbering a mismatched sidecar
    ///   during recovery. No existing sidecar → silent proceed (the whole
    ///   point of the bootstrap path).
    /// - `--no-write-integrity`: structurally meaningless (refresh IS the
    ///   sidecar write); passing it errors with a directed message.
    /// - `--strict-integrity`: structurally meaningless (refresh has no
    ///   fallback path to strict-ify); silently ignored so composable
    ///   wrapper scripts that blanket-add the flag don't trip.
    Refresh {
        file: PathBuf,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },
}

#[derive(Subcommand)]
pub(crate) enum BlocksOp {
    /// Verify one or more named shared-blocks are byte-identical across files.
    ///
    /// Each `<marker-name>` is scanned for the HTML-comment pair:
    ///   `<!-- SHARED-BLOCK:<marker-name> START -->` … `<!-- SHARED-BLOCK:<marker-name> END -->`
    /// The hash is taken over the byte-content strictly between the markers
    /// (each line joined by `\n`, matching `awk '{print}' | sha256sum`).
    Verify {
        /// Files to check.
        files: Vec<PathBuf>,
        /// Block name(s) to verify. If omitted, the union of block names
        /// present in the first listed file is used.
        #[arg(long = "block")]
        block: Vec<String>,
    },
}

/// `agents` subcommand cluster. Each op resolves the flow's `agents.toml`
/// itself and emits JSON.
#[derive(Subcommand)]
pub(crate) enum AgentsOp {
    /// Record one hook payload: an agent starting, idling or stopping.
    Record {
        /// Harness that emitted the payload: claude-code|codex|manual.
        // Free-form rather than a `value_enum`, so an unknown name exits 1
        // through the `--error-format` envelope instead of clap usage prose.
        #[arg(long = "harness", value_name = "HARNESS")]
        harness: String,
        /// Hook payload JSON, or `-` for stdin.
        #[arg(value_name = "PAYLOAD", default_value = "-")]
        payload: String,
        #[command(flatten)]
        integrity: WriteIntegrityArgs,
    },

    /// Print the flow's agent records as a JSON array.
    List {
        /// Flow slug whose `agents.toml` is read.
        #[arg(long = "slug", value_name = "SLUG")]
        slug: String,
        #[command(flatten)]
        integrity: ReadIntegrityArgs,
    },

    /// Print the Bash commands a launch's agents ran that match a pattern, as
    /// `{agent, command}` rows, from the `agent-*.jsonl` transcripts directly
    /// in one directory. Writes nothing.
    Audit {
        /// The launch's transcript directory.
        #[arg(long = "transcripts", value_name = "DIR")]
        transcripts: std::path::PathBuf,
        /// Regex a command must match; repeatable. Without one: builds and suite
        /// runs, a `bun`/`node` eval of a `scripts/` file, a kill by image name
        /// (`taskkill /IM`, `pkill`, `killall`, `Stop-Process -Name`), and a git
        /// index change (`rm`, `add`, `mv`, `stage`, `restore --staged`).
        #[arg(long = "pattern", value_name = "REGEX")]
        pattern: Vec<String>,
        /// A gate command, taken literally; repeatable. A command containing
        /// it, whitespace runs collapsed, is reported too.
        #[arg(long = "gate", value_name = "COMMAND")]
        gate: Vec<String>,
    },
}

/// Legacy shortcut flags that predate the `--where-*` family on `items list`.
/// Kept on the CLI for back-compat (`--status`, `--category`, `--file`,
/// `--newer-than`) but translated into equivalent `Predicate` entries in
/// `Query::from_query_input` so the query engine only sees one predicate
/// list. Bundled into a small struct so the adapter takes
/// `(legacy, query)` rather than one positional parameter per flag.
pub(crate) struct LegacyShortcuts<'a> {
    pub(crate) status: &'a Option<String>,
    pub(crate) category: &'a Option<String>,
    pub(crate) file: &'a Option<String>,
    pub(crate) newer_than: &'a Option<String>,
    pub(crate) count: bool,
}

#[cfg(test)]
mod tests {
    use super::Cmd;
    use crate::cli::Cli;
    use clap::Parser;

    #[test]
    fn read_alias_parses_as_parse() {
        let parsed = crate::test_support::on_cli_stack(|| {
            Cli::try_parse_from(["tomlctl", "read", "f.toml"])
        });
        let Ok(cli) = parsed else {
            panic!("`tomlctl read f.toml` must parse");
        };
        assert!(matches!(cli.cmd, Cmd::Parse { ref file, .. } if file.as_os_str() == "f.toml"));
    }
}
