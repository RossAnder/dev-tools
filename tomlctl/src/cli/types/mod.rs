//! Clap derive types — the `Cli` root, `Cmd` subcommand enum, the
//! per-variant argument bundles (`ReadIntegrityArgs`, `WriteIntegrityArgs`,
//! `QueryArgs`), and the legacy shortcut adapter (`LegacyShortcuts`). The
//! clap surface lives here and the dispatch logic in the sibling
//! `dispatch` module; every type is `pub(crate)` so that module can match
//! on it.
//!
//! The root types and metadata consts live in this file; each verb group's
//! enums live in a child module, and every child item is re-exported here so
//! `crate::cli::types::X` names the type wherever it is defined.

use clap::{Args, Parser, ValueEnum};

mod backlog;
mod capture;
mod cmd;
mod design;
mod flow;
mod inputs;
mod items;
mod owners;
mod plan;
mod review;
mod shared;
mod tasks;

pub(crate) use backlog::*;
pub(crate) use capture::*;
pub(crate) use cmd::*;
pub(crate) use design::*;
pub(crate) use flow::*;
pub(crate) use inputs::*;
pub(crate) use items::*;
pub(crate) use owners::*;
pub(crate) use plan::*;
pub(crate) use review::*;
pub(crate) use shared::*;
pub(crate) use tasks::*;

/// Capabilities advertised by `tomlctl capabilities`. Each entry is
/// stable across patch versions within a minor release — removing an entry
/// is a breaking change. Add new entries for new user-facing flags;
/// don't version-qualify (the `version` field is the release marker). The
/// downstream flow-command templates call `tomlctl capabilities` at boot
/// and feature-gate on this list without having to parse `--help` prose.
pub(crate) const FEATURES: &[&str] = &[
    "count_distinct",
    "raw",
    "lines",
    "capabilities",
    "error_format_json",
    "strict_read",
    "dry_run",
    "agent_context", // capabilities .commands flag schema
    // Flow / json subcommand cluster.
    "flow_resolve",
    "flow_active",
    "flow_doctor",
    "flow_list",
    "json_ops",
    // Repo-scoped capture log: the `backlog` subcommand cluster.
    "backlog_capture", // the `add` verb
    "backlog_add_many",
    "backlog_check",
    "backlog_cluster",
    "backlog_compact",
    "backlog_evidence",
    "backlog_list",
    "backlog_show",
    "backlog_relate",
    "backlog_triage",
    "backlog_triage_expect", // `triage --expect-status`
    "backlog_reconcile",
    // Per-flow task DAG store: the `tasks` subcommand cluster.
    "tasks_add",
    "tasks_add_many",
    "tasks_update",
    "tasks_remove",
    "tasks_show",
    "tasks_list",
    "tasks_edges",
    "tasks_ready",
    "tasks_closure",
    "tasks_check",
    "tasks_snapshot",
    // Hook-written agent lifecycle records: the `agents` subcommand cluster.
    "agents_record",
    "agents_list",
    // Repo-scoped input store: the `inputs` subcommand cluster.
    "inputs",
    // Regex sweep over tracked files and the ledger verbs built on it.
    "sweep",
    "output_options", // the root's global output flags
    // Write ergonomics.
    "auto_last_updated", // CLI writes stamp an existing `last_updated`
    "multi_id",          // `tasks update`/`tasks show`/`backlog show` take id lists
    // Output shaping.
    "path_wildcard",
    "rows_header",
    "global_where",
    "array_predicates",
    "max_chars",
    "omit",
    "template_width",
    "list_limited",
    // Field flags and schema-aware writes.
    "field_flags",
    "multi_set",
    "context_updated_stamp",
    "id_high_water",
    // Task and backlog conveniences.
    "show_absent",
    "update_ref",
    "backlog_check_batch",
    // Vocabulary recovery: clap suggestions and hidden aliases.
    "suggestions",
    // The review store: the `review` subcommand cluster.
    "review_store",
    "review_survey",
    "review_cells",
    "review_add",
    "review_verdict",
    "review_resolve",
    "review_digest",
    "review_triage",
    "review_stats",
    "review_catalogue",
    "review_schema",
    "review_apply",
    "review_targets",
    "review_plan_outcomes",
    "review_run_list",
    // Agent ergonomics: prose payloads, batch writes, consistent reads.
    "regex_unicode",
    "template_escapes",
    "text_view",
    "relaxed_refusals",
    "items_get_multi",
    "list_grep",
    "reconcile_counts",
    "toml_records",
    "tasks_update_batch",
    "backlog_triage_batch",
    "backlog_get",
    "backlog_edit",
    "backlog_next",
    "backlog_focus",
    "backlog_tier",
    "backlog_datetime_stamps",
    "owned_store_guard",
    // The plan store: the `plan` subcommand cluster.
    "plan_store",
    // The execution engine's task and plan surface.
    "task_status_parked",
    "tasks_ready_milestone",
    "premise_probes_scoped",
    "premise_probe_record",
    "plan_drift_uncommitted",
    "plan_view_writes_build",
    // Review run bounds, run read-back, rule-outs and duplicate links.
    "review_run_head",
    "review_run_show",
    "review_ruled_out",
    "review_same_as_link",
    // Native apply of review findings through a flow's task store.
    "tasks_finding_links",
    "review_schedule",
    "review_reconcile",
    "review_anchor",
    "review_reproduce",
    "review_stats_apply",
    // Findings blocked on what they lack, and the verbs that answer a block.
    "review_blocked_on",
    "review_settle",
    "review_triage_answer",
    // Fix files on findings, author-addressed plan findings, digest arrays
    // on request, the add dry run and checker reproductions.
    "review_fix_files",
    "review_addressed",
    "review_digest_with",
    "review_add_dry_run",
    "review_reproduce_checker",
    // Accept-check owners, the milestone reproduce check, gate probes, the
    // engine's emit verbs and the worker command audit.
    "accept_run_by",
    "reproduce_status_milestone",
    "gate_probes",
    "plan_emit",
    "agents_audit",
    "plan_emit_lane_check",
    "plan_emit_commit_paths",
    "effect_mark",
    "plan_run_gate_blocks",
    "milestone_schedule",
    // Plan records in the snapshot, run records, authored files, agent usage
    // and single-finding reads.
    "snapshot_plan_records",
    "plan_run_records",
    "plan_run_visual",
    "plan_close",
    "authored_files",
    "agent_usage",
    "review_finding_read",
    // Decision classes on plan decisions, the milestone UI states and controls,
    // and the plan-ledger inputs.
    "decision_class",
    "ui_look",
    "inputs_plan_ledger",
    "plan_request",
    "generated_config",
    // Review cell proposals, the plan ceiling, escalations and yield stats.
    "review_propose_kinds",
    "review_plan_ceiling",
    "review_escalations",
    "review_stats_yield",
    // Milestone A harness gates, handovers, run-note sources and plan digests.
    "gate_base_rerun",
    "gate_accept",
    "gate_list_after_round",
    "worker_build_check",
    "baseline_gates",
    "launch_args_builds",
    "handover_blocks",
    "drift_affected_decisions",
    "run_note_sources",
    "review_plan_digest",
    // `plan decide --new` and its `updated` list.
    "plan_decide_new",
    // `review schedule --max-findings` and the dry run's `tasks` rows.
    "review_schedule_tasks",
    // Folder entries, gate-block refusals, run verbs, query fallbacks, review
    // verbs and the one-call feature check.
    "path_folder_entries",
    "lane_check_preflight",
    "gate_blocks_strict",
    "plan_records_new",
    "handover_reopen",
    "run_report_include",
    "tasks_show_auto_with",
    "header_fallback",
    "tasks_update_echo",
    "tasks_update_dry_run",
    "review_same_as_advisory",
    "review_schedule_constraint",
    "tasks_show_ref",
    "capabilities_require",
    // Gate runs, the base tree, apply picks, request writes, tracked-store
    // reports, commit notes and the next-step printout.
    "gate_metadata",
    "gate_narrow",
    "gate_reap",
    "gate_base",
    "review_apply_digest_refresh",
    "review_converted_from",
    "review_apply_picks",
    "plan_request_writes",
    "report_tracked_stores",
    "plan_emit_commit_notes",
    "plan_next",
    // The gates config, the runner module and the verbs built on it: log
    // extraction, the list runner, base-tree overlays, gate proofs, the
    // per-task check, the latest-holder view line and declared-config grants.
    "gates_config",
    "gate_runner",
    "gate_extract",
    "gate_run_list",
    "gate_base_overlay",
    "plan_gate_proofs",
    "plan_task_check",
    "plan_view_latest_holder",
    "plan_request_declared_configs",
    "flow_tracking",
    "commit_paths_stage",
    "audit_ref",
    "drift_stale_stamps",
    "milestone_before",
    "gate_resume",
    "gate_progress",
    "transient_scope",
    "rerun_budget",
    "dotnet_proofs",
    "wrapper_runners",
    "narrow_owned",
    "closing_run",
    "task_expected_s",
    "plan_progress",
    "plan_drain",
    "review_flow_bounds",
    "report_kept_transcripts",
    // Backlog rows in the new shape, steering reads and the flow checkpoint.
    "backlog_rows",
    "backlog_seen",
    "backlog_directions",
    "backlog_touching",
    "milestone_serves",
    "milestone_drop",
    "review_unreviewed",
    "plan_checkpoint",
    // Gate standing, handover edits in review, state descriptions, relative
    // transcript paths and the audit's read paths.
    "gate_standing",
    "handover_review_edits",
    "ui_describe",
    "relative_transcripts",
    "audit_read_paths",
    // 0.35.0: the PreToolUse guard and the audit's barred-prefix searches.
    "agents_guard",
    // The project's owner record: the `owners` subcommand cluster.
    "owners",
    // Owner-carrying findings and task notes, the missing-precedent warning,
    // the flow-bound review keys, the test line measure and launch conflicts.
    "finding_owner",
    "plan_spec_no_precedent",
    "review_flow_at",
    "review_flow_base",
    "survey_test_lines",
    "launch_conflicts",
    "tasks_owner_notes",
    // `plan next` naming the duplicate check owed before a milestone's gate.
    "plan_next_duplicates",
    // Judging a UI capture directory: the `capture` subcommand cluster.
    "capture_check",
    // The project's `.claude/design.toml`: the `design` subcommand cluster.
    "design_home",
    // A milestone's `[[milestones.surfaces]]` and the spec key `surface`, which
    // a binary without this feature drops at its next write.
    "plan_surfaces",
    // `plan run look` and the run note's `new_patterns`, which a binary without
    // this feature reads as a malformed block.
    "plan_run_look",
    // `plan critique open`, `read` and `score`.
    "plan_critique",
    // The `surfaces` key of `plan next` and the look answer `other-version`.
    "other_version",
    // `plan page`: the local pages the user looks at.
    "plan_page",
    // `plan run duplicates` and `plan duplicates`.
    "plan_duplicates",
    // A run note's `[[provides]]` and `[[reuse]]`, which a binary without this
    // feature reads as a malformed block.
    "run_note_reuse",
    // The use word of a `precedent` entry, its check classes, and the entry
    // `review schedule` fills from a finding's owner.
    "precedent_use",
    // The worker view's `What you can use` section.
    "plan_view_usable",
    // The `beside` key of `plan next`.
    "plan_next_beside",
    // The `symbol` key of an owner and the `owns` key of a note's `[[provides]]`.
    "owner_symbol",
    "run_note_owns",
    // The worker view's `Planned beside this task`.
    "plan_view_planned",
    // The `accept` and `check` keys of a `plan request` change item.
    "request_accept_check",
    // The precedent warnings on rows added after approval.
    "minted_precedent",
    // The `own` key of a duplicate and the `size` key of `plan duplicates`.
    "duplicates_own",
    "milestone_size",
    // The `direction` key of `plan checkpoint`.
    "checkpoint_direction",
    // The `direction.left` key of `plan checkpoint`.
    "checkpoint_work_left",
    // `review recheck-targets --milestone` and the run's `recheck_milestone`.
    "recheck_milestone",
    // The brief's Request section.
    "brief_request",
    // `plan next` and the launch args reading a premise verdict's `tree`.
    "premises_standing",
    // The reproduce units and `reproduce-status --milestone` covering defects alone.
    "reproduce_defects_only",
    // An open `directions:<milestone>` run holding up nothing after approval.
    "directions_run",
    // The `not_blind` key of `plan critique read` and `score`, and the `version`
    // key of `open`.
    "critique_not_blind",
];

/// User-facing top-level subcommand names, as they appear in
/// `tomlctl --help`. Enumerated statically rather than clap-reflected
/// because clap's command introspection is brittle (name-mangled enum
/// variants, re-derives on every build). Keep this list in sync with the
/// `Cmd` enum by hand — adding a new subcommand means one edit here and
/// one integration assertion in `tests/integration.rs`.
pub(crate) const SUBCOMMANDS: &[&str] = &[
    "parse",
    "get",
    "set",
    "set-json",
    "validate",
    "items",
    "blocks",
    "capabilities",
    "flow",
    "json",
    "backlog",
    "tasks",
    "agents",
    "inputs",
    "owners",
    "sweep",
    "review",
    "plan",
    "gate",
    "capture",
    "design",
];

#[derive(Parser)]
#[command(
    name = "tomlctl",
    version,
    about = "Read and write TOML files used by Claude Code flows and ledgers"
)]
pub(crate) struct Cli {
    /// Stderr error rendering format. `text` (default) emits the plain
    /// `tomlctl: <anyhow chain>` line. `json` emits a single
    /// compact JSON envelope (`{"error":{"kind":...,"message":...,"file":...,"arg":...}}`)
    /// so downstream agents can branch on `kind` without regexing prose. Exit
    /// code stays 1 regardless; this flag only affects stderr shape. `global`
    /// so the flag can appear either before or after the subcommand name.
    #[arg(
        long = "error-format",
        value_enum,
        default_value_t = ErrorFormat::Text,
        global = true,
        help = "Stderr error format on failure (text|json)"
    )]
    pub(crate) error_format: ErrorFormat,

    #[command(flatten)]
    pub(crate) output: OutputArgs,

    #[command(subcommand)]
    pub(crate) cmd: Cmd,
}

/// The output-shaping flags every command accepts, before or after the
/// subcommand. Ids and types must equal any same-named per-command flag:
/// clap merges a same-id local into the global but panics on a different id
/// sharing the long name. Conflicts are checked by `output::configure`.
#[derive(Args, Clone, Default)]
#[command(next_help_heading = "Output options")]
pub(crate) struct OutputArgs {
    #[arg(
        long = "select",
        value_name = "P1,P2,...",
        global = true,
        help = "Keep only these dotted paths — of each row on a row report, of the object otherwise"
    )]
    pub(crate) select: Option<String>,

    #[arg(
        long = "limit",
        value_name = "N",
        global = true,
        help = "Keep at most N rows of a row report"
    )]
    pub(crate) limit: Option<usize>,

    #[arg(
        long = "lines",
        global = true,
        help = "Compact NDJSON: a header line, then one row per line; one compact line for a single object"
    )]
    pub(crate) lines: bool,

    #[arg(
        long = "get",
        value_name = "PATH",
        global = true,
        help = "Print the bare value at PATH — one line per row on a row report",
        long_help = "Print the bare value at PATH — one line per row on a row report; a row lacking PATH prints an empty line. A string containing newlines prints them verbatim, so one row can span several lines; use --lines or --select for line-safe output"
    )]
    pub(crate) get: Option<String>,

    #[arg(
        long = "template",
        value_name = "T",
        global = true,
        help = "One text line per row (or one for a single report); `{path}` placeholders, `{{`/`}}` for literal braces, `\\n` `\\t` `\\\\` escapes",
        long_help = "One text line per row (or one for a single report); `{path}` placeholders, `{{`/`}}` for literal braces, and the escapes `\\n` (newline), `\\t` (tab) and `\\\\` (backslash) in the template text. A string value containing newlines prints them verbatim, so one row can span several lines; use --lines or --select for line-safe output"
    )]
    pub(crate) template: Option<String>,

    #[arg(
        short = 'q',
        long = "quiet",
        global = true,
        help = "Print nothing on success; the exit code carries the result"
    )]
    pub(crate) quiet: bool,

    #[arg(
        long = "rows",
        value_name = "PATH",
        global = true,
        help = "Treat the array at PATH of a single-object report as its rows; the rest is the header"
    )]
    pub(crate) rows: Option<String>,

    #[arg(
        long = "header",
        global = true,
        help = "Shape a row report's header (the report minus its rows) as one object"
    )]
    pub(crate) header: bool,

    #[arg(
        long = "max-chars",
        value_name = "N",
        global = true,
        help = "Cut every string value longer than N characters, marking how many were cut"
    )]
    pub(crate) max_chars: Option<usize>,

    #[arg(
        long = "omit",
        value_name = "P1,P2,...",
        global = true,
        help = "Drop these dotted paths — from each row and the header on a row report, from the object otherwise"
    )]
    pub(crate) omit: Option<String>,

    #[arg(
        long = "text-view",
        global = true,
        help = "Print each object as `key: value` lines, multi-line text indented; a row report as its header block, then one block per row",
        long_help = "Print each object as `key: value` lines: strings bare, a string containing newlines as `key:` and its lines indented two spaces, an array of scalars comma-joined, a nested object as dotted keys, an array of objects as compact JSON; null keys are skipped. A row report prints its header block, then one block per row, separated by blank lines. Not combinable with --get, --template, --lines or -q"
    )]
    pub(crate) text_view: bool,

    #[command(flatten)]
    pub(crate) filters: GlobalWhereArgs,
}

/// The `--where*` row filters as globals. Each field's id and type equal the
/// matching `QueryArgs` field, so on the list verbs clap merges the two into
/// one argument and the engine reads it through `QueryArgs`. A repeatable
/// global keeps only the values given after the subcommand when both sides
/// carry some, which `cli::run` refuses by counting argv tokens.
#[derive(Args, Clone, Default)]
#[command(next_help_heading = "Output options")]
pub(crate) struct GlobalWhereArgs {
    #[arg(
        long = "where",
        value_name = "KEY=VAL",
        global = true,
        help = "Filter rows: field equals value (repeatable)"
    )]
    pub(crate) where_eq: Vec<String>,
    #[arg(
        long = "where-not",
        value_name = "KEY=VAL",
        global = true,
        help = "Filter rows: field does not equal value (repeatable)"
    )]
    pub(crate) where_not: Vec<String>,
    #[arg(
        long = "where-in",
        value_name = "KEY=V1,V2,...",
        global = true,
        help = "Filter rows: field in comma-separated set (repeatable)"
    )]
    pub(crate) where_in: Vec<String>,
    #[arg(
        long = "where-has",
        value_name = "KEY",
        global = true,
        help = "Filter rows: field is present and non-empty (repeatable)"
    )]
    pub(crate) where_has: Vec<String>,
    #[arg(
        long = "where-missing",
        value_name = "KEY",
        global = true,
        help = "Filter rows: field is absent or empty (repeatable)"
    )]
    pub(crate) where_missing: Vec<String>,
    #[arg(
        long = "where-gt",
        value_name = "KEY=VAL",
        global = true,
        help = "Filter rows: field > value (repeatable)"
    )]
    pub(crate) where_gt: Vec<String>,
    #[arg(
        long = "where-gte",
        value_name = "KEY=VAL",
        global = true,
        help = "Filter rows: field >= value (repeatable)"
    )]
    pub(crate) where_gte: Vec<String>,
    #[arg(
        long = "where-lt",
        value_name = "KEY=VAL",
        global = true,
        help = "Filter rows: field < value (repeatable)"
    )]
    pub(crate) where_lt: Vec<String>,
    #[arg(
        long = "where-lte",
        value_name = "KEY=VAL",
        global = true,
        help = "Filter rows: field <= value (repeatable)"
    )]
    pub(crate) where_lte: Vec<String>,
    #[arg(
        long = "where-contains",
        value_name = "KEY=SUB",
        global = true,
        help = "Filter rows: field string contains SUB (repeatable)"
    )]
    pub(crate) where_contains: Vec<String>,
    #[arg(
        long = "where-prefix",
        value_name = "KEY=S",
        global = true,
        help = "Filter rows: field string starts with S (repeatable)"
    )]
    pub(crate) where_prefix: Vec<String>,
    #[arg(
        long = "where-suffix",
        value_name = "KEY=S",
        global = true,
        help = "Filter rows: field string ends with S (repeatable)"
    )]
    pub(crate) where_suffix: Vec<String>,
    #[arg(
        long = "where-regex",
        value_name = "KEY=PAT",
        global = true,
        help = "Filter rows: field string matches regex PAT (repeatable)"
    )]
    pub(crate) where_regex: Vec<String>,
}

impl GlobalWhereArgs {
    pub(crate) fn to_filters(&self) -> crate::output::WhereFilters {
        crate::output::WhereFilters {
            where_eq: self.where_eq.clone(),
            where_not: self.where_not.clone(),
            where_in: self.where_in.clone(),
            where_has: self.where_has.clone(),
            where_missing: self.where_missing.clone(),
            where_gt: self.where_gt.clone(),
            where_gte: self.where_gte.clone(),
            where_lt: self.where_lt.clone(),
            where_lte: self.where_lte.clone(),
            where_contains: self.where_contains.clone(),
            where_prefix: self.where_prefix.clone(),
            where_suffix: self.where_suffix.clone(),
            where_regex: self.where_regex.clone(),
        }
    }
}

/// Stderr-format selector surfaced via `--error-format`. `pub(crate)` so
/// the library root's `run` can match on the variant when reporting an error.
#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum ErrorFormat {
    /// Default — the plain `tomlctl: <anyhow chain>` line.
    Text,
    /// Single compact JSON line with `error.kind` taxonomy.
    Json,
}
