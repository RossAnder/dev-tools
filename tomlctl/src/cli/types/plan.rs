//! The `plan` verb group over a flow's `plan.toml`, `docs/flows/<slug>/brief.md`
//! and task store.
//!
//! Companion rules that span flags (`--defer` needs `--reason`, `--for worker`
//! needs `--task`, a skip needs `--reason`) and the vocabularies of `--for`,
//! `--review` and `--outcome` are left to the verbs, so a breach is a
//! `kind=validation` refusal through `--error-format` rather than clap usage
//! prose.

use std::path::PathBuf;

use clap::{Args, Subcommand};

use super::{ReadIntegrityArgs, WriteIntegrityArgs};

/// `plan` subcommand cluster.
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum PlanOp {
    /// Write the `docs/flows/<slug>/brief.md` skeleton, bootstrap the flow and
    /// hold its binding in `plan.toml`, leaving the draft out of the active-flow
    /// registry.
    Open(PlanOpenArgs),

    /// Add or update decisions, minting ids under the lock.
    Decide(PlanDecideArgs),

    /// Add or update cross-task contracts, minting ids under the lock.
    Contract(PlanContractArgs),

    /// Add or update handovers, or mark one done.
    Handover {
        #[command(subcommand)]
        op: PlanHandoverOp,
    },

    /// Post, rule, list or mark applied a worker's mid-run request for files
    /// or a spec correction.
    Request {
        #[command(subcommand)]
        op: PlanRequestOp,
    },

    /// Record a step's run starting, finishing or being skipped.
    Run {
        #[command(subcommand)]
        op: PlanRunOp,
    },

    /// Add or update a milestone: its `[[milestones]]` row in the task store,
    /// written in one lock.
    Milestone {
        #[command(subcommand)]
        op: PlanMilestoneOp,
    },

    /// Write, list or take out a milestone's surfaces, the screens, panels or
    /// pages it builds or reshapes.
    Surface {
        #[command(subcommand)]
        op: PlanSurfaceOp,
    },

    /// Lay out a surface's round for a critic, make one verdict of the notes it
    /// wrote, or score a critic against the stored test pairs.
    Critique {
        #[command(subcommand)]
        op: PlanCritiqueOp,
    },

    /// Write the page the user looks at, one HTML file with its pictures inside
    /// it, and print its path: a milestone's drawn directions beside today's
    /// screens, or its finished surfaces beside what they replace.
    Page(PlanPageArgs),

    /// Run the task store's checks plus the plan classes. Exits 1 on any error.
    Check(PlanCheckArgs),

    /// Print the plan through a projection; nothing is written to disk.
    View(PlanViewArgs),

    /// Run one task's own checks: the files forms of its milestone's gates
    /// over its files, its worker checks and the accept checks it narrows,
    /// recorded under the flow's run directory. Writes no flow store.
    TaskCheck(PlanTaskCheckArgs),

    /// Print the acceptance probe script, or record its captured results.
    Probes(PlanProbesArgs),

    /// Compute the plan's stage, next verb and blockers from its artefacts.
    Stage(PlanStageArgs),

    /// Where a run stands: what to settle, the milestone next and the step
    /// inside it reached, or the stage and next verb of an unapproved plan.
    Next(PlanNextArgs),

    /// The facts a checkpoint between milestones rests on: what no review has
    /// covered, what builds on it, how it ran, what it raised and what is
    /// left. Writes nothing and recommends nothing.
    Checkpoint(PlanCheckpointArgs),

    /// What each milestone's duplicate check found, what became of it, what it
    /// cost and what later reviews found, and the folders that hold enough
    /// copies for a larger cleanup. Writes nothing.
    Duplicates(PlanDuplicatesArgs),

    /// Print the running milestone's progress feed, computed fresh, and
    /// rewrite `.implement-runs/<slug>/progress.json` with it.
    Progress(PlanProgressArgs),

    /// Request, clear or read the drain request a running milestone's workers
    /// read as their last act.
    Drain(PlanDrainArgs),

    /// The approval screen's data, one object with an array per item.
    Gate(PlanGateArgs),

    /// Check the preconditions, then stamp the approval and activate the flow.
    Approve(PlanApproveArgs),

    /// Mark a flow whose milestones are all done and committed, or empty,
    /// `complete` and drop it from the registry, warning about its open review
    /// findings and backlog claims without blocking.
    Close(PlanCloseArgs),

    /// Files changed since approval, minus this plan's commits, per affected
    /// task. Warns and exits 0.
    Drift(PlanDriftArgs),

    /// Print what the execution engine passes on, built from the stores; each
    /// leaf prints one JSON object and writes nothing.
    Emit {
        #[command(subcommand)]
        op: PlanEmitOp,
    },
}

/// `plan emit` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanEmitOp {
    /// The milestone Workflow's launch args, with the rows left out and why and
    /// the `after:` checks to read before launch.
    LaunchArgs(PlanEmitLaunchArgs),
    /// The milestone gate's command list: its gates, then the accept checks a
    /// gate runs, with each check left out and why.
    GateList(PlanEmitGateListArgs),
    /// The reproduce check's launch args, one per review store the
    /// milestone's finding links name.
    ReproduceUnits(PlanEmitReproduceUnitsArgs),
    /// Whether the latest run of a milestone stayed in its lane: uncommitted
    /// paths no started row holds, and task-store writes beyond a worker's
    /// own `status` and `agent`.
    LaneCheck(PlanEmitLaneCheckArgs),
    /// The paths one of the drain's two commits stages: the changed files a
    /// milestone's rows name, or the flow's stores and run notes.
    CommitPaths(PlanEmitCommitPathsArgs),
    /// What each row of a milestone recorded for its commit message: the
    /// newest attempt's summary and the checks it did not run.
    CommitNotes(PlanEmitCommitNotesArgs),
    /// Print each milestone's state and the milestone /implement runs next
    Schedule(PlanEmitScheduleArgs),
    /// The one object a critic is given for a reading of a surface's round, or
    /// of a test pair with `--pair`.
    SurfaceArgs(PlanEmitSurfaceArgs),
}

/// `plan handover` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanHandoverOp {
    /// Add or update steps only a person can perform once a task lands,
    /// minting ids under the lock.
    Set(PlanHandoverSetArgs),
    /// Mark a handover done.
    Done(PlanHandoverDoneArgs),
    /// Reopen a handover marked done, recording why in its note.
    Reopen(PlanHandoverReopenArgs),
}

/// `plan request` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanRequestOp {
    /// Post a running task's one request of its run: files it needs and
    /// corrections to its spec. Rules what a command can settle at once and
    /// leaves the rest open for `plan request rule`.
    Add(PlanRequestAddArgs),
    /// Rule a request's open items, all or nothing.
    Rule(PlanRequestRuleArgs),
    /// Every request, one row each, newest last.
    List(PlanRequestListArgs),
    /// Mark ruled requests applied once their grants are in the task store.
    Applied(PlanRequestAppliedArgs),
}

/// `plan run` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanRunOp {
    /// Record a step's run at launch.
    Start(PlanRunStartArgs),
    /// Close the newest unfinished run of a step.
    Finish(PlanRunFinishArgs),
    /// Close every unfinished run of a step, for a session that died.
    Abandon(PlanRunAbandonArgs),
    /// Record a step not run, and why.
    Skip(PlanRunSkipArgs),
    /// Read the run note of every task the milestone's latest run dispatched
    /// into one attempt each, printing one row per task.
    Notes(PlanRunNotesArgs),
    /// Record one run of a milestone's gate from one row per command, keeping
    /// the tail of each non-pass command's log under the flow directory.
    Gate(PlanRunGateArgs),
    /// Append one report of what this invocation left for a person, from one
    /// row per entry.
    Report(PlanRunReportArgs),
    /// Record the user's acceptance of a failed visual round: the states and
    /// look criteria waived and the backlog item that follows it up.
    Visual(PlanRunVisualArgs),
    /// Record what the user said of a milestone's finished surfaces, one row
    /// for each time they looked.
    Look(PlanRunLookArgs),
    /// Store what became of every duplicate a check or a survey named, from
    /// its note's block and one outcome per duplicate.
    Duplicates(PlanRunDuplicatesArgs),
}

/// `plan milestone` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanMilestoneOp {
    /// Add a milestone.
    Add(PlanMilestoneAddArgs),
    /// Change a milestone; on an audited store this needs `--reason`.
    Update(PlanMilestoneUpdateArgs),
    /// Drop a milestone no longer wanted: remove its rows, none of which a
    /// worker may have held, and keep the milestone as a finished record.
    Drop(PlanMilestoneDropArgs),
}

/// `plan surface` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanSurfaceOp {
    /// Add surfaces, or replace each one already stored whole, all or nothing.
    /// Refused on a milestone holding capture states; on an audited store this
    /// needs `--reason`.
    Set(PlanSurfaceSetArgs),
    /// Every surface, one row each with its milestone, in the shape `set`
    /// reads. A key that holds nothing is left out.
    List(PlanSurfaceListArgs),
    /// Take surfaces out of a milestone, all or nothing.
    Remove(PlanSurfaceRemoveArgs),
}

/// `plan critique` leaves.
#[derive(Subcommand)]
pub(crate) enum PlanCritiqueOp {
    /// Copy a round's candidates under neutral letters, once in each order, and
    /// print the `plan emit surface-args` flags of each reading. Refused for a
    /// round the surface does not have yet, or one already read.
    Open(PlanCritiqueRoundArgs),
    /// Join the critic's notes on a round: what blocks, what is refused as a
    /// blocker, which build to keep and what to do next. Saved as the round's
    /// critique.json, unless a note cannot be read.
    Read(PlanCritiqueReadArgs),
    /// Count how often a critic's notes on the test pairs agree with the stored
    /// answers. No flow is read and nothing is written.
    Score(PlanCritiqueScoreArgs),
}

/// The flow a verb works on.
#[derive(Args, Clone)]
pub(crate) struct PlanTarget {
    #[arg(long = "slug", value_name = "SLUG", help = "Flow whose plan is used")]
    pub(crate) slug: String,
}

#[derive(Args)]
pub(crate) struct PlanOpenArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "from",
        value_name = "ID,...",
        value_delimiter = ',',
        help = "Backlog items whose summary, problem, proposal, value, what would settle them \
                and evidence seed the brief"
    )]
    pub(crate) from: Vec<String>,
    #[arg(
        long = "branch",
        value_name = "BRANCH",
        help = "Branch held in `[binding]` until approval"
    )]
    pub(crate) branch: Option<String>,
    #[arg(
        long = "scope",
        value_name = "GLOB",
        help = "Scope glob held in `[binding]` until approval (repeatable; the flags given replace the held list, not append)"
    )]
    pub(crate) scope: Vec<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanDecideArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "Decisions, one JSON object per line; a row with `id` updates: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: String,
    #[arg(
        long = "new",
        help = "Every row creates a decision: a row carrying `id` refuses the batch rather than updating that decision"
    )]
    pub(crate) new: bool,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanContractArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "Contracts, one JSON object per line; a row with `id` updates: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: String,
    #[arg(
        long = "new",
        help = "Every row creates a contract: a row carrying `id` refuses the batch rather than updating that contract"
    )]
    pub(crate) new: bool,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanHandoverSetArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "Handovers, one JSON object per line; a row with `id` updates: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: String,
    #[arg(
        long = "new",
        help = "Every row creates a handover: a row carrying `id` refuses the batch rather than updating that handover"
    )]
    pub(crate) new: bool,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanHandoverDoneArgs {
    #[arg(value_name = "ID")]
    pub(crate) id: String,
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanHandoverReopenArgs {
    #[arg(value_name = "ID")]
    pub(crate) id: String,
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "why",
        value_name = "TEXT",
        help = "Why the step is not done after all; the handover's note becomes `reopened: <why>`"
    )]
    pub(crate) why: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRequestAddArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "task",
        value_name = "N",
        help = "The requesting task, dispatched by the milestone's open run"
    )]
    pub(crate) task: u32,
    #[arg(
        long = "json",
        value_name = "SRC",
        help = "{\"paths\":[{\"path\",\"why\"}],\"changes\":[{\"field\",\"what\",\"evidence\"}]}; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file)"
    )]
    pub(crate) json: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRequestRuleArgs {
    #[arg(value_name = "ID")]
    pub(crate) id: String,
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "One {\"item\",\"ruling\",\"reason\"} row per item, ruling granted|denied|needs-user: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRequestListArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRequestAppliedArgs {
    #[arg(value_name = "ID", required = true, value_delimiter = ',')]
    pub(crate) ids: Vec<String>,
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunStartArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "step",
        value_name = "STEP",
        help = "The flow step being run; `review` is the one value read elsewhere, matched exactly by plan stage and plan gate"
    )]
    pub(crate) step: String,
    #[arg(
        long = "workflow",
        value_name = "WORKFLOW",
        help = "The saved Workflow launched; a one-agent step has none"
    )]
    pub(crate) workflow: Option<String>,
    #[arg(
        long = "args-hash",
        value_name = "HASH",
        help = "Digest of the Workflow's arguments"
    )]
    pub(crate) args_hash: Option<String>,
    #[arg(
        long = "run-id",
        value_name = "ID",
        help = "The run id from the Workflow's result; a one-agent step has none"
    )]
    pub(crate) run_id: Option<String>,
    #[arg(
        long = "session",
        value_name = "ID",
        help = "The session launching the step, from CLAUDE_CODE_SESSION_ID"
    )]
    pub(crate) session: Option<String>,
    #[arg(
        long = "tasks",
        value_name = "N1,N2",
        value_delimiter = ',',
        help = "The task ids the launch dispatched, stored on the run row"
    )]
    pub(crate) tasks: Vec<u32>,
    #[arg(
        long = "store-digest",
        value_name = "DIGEST",
        requires = "digest_at",
        help = "The `store_digest` plan emit launch-args printed, stored on an implement: run in place of one taken now"
    )]
    pub(crate) store_digest: Option<String>,
    #[arg(
        long = "digest-at",
        value_name = "TIMESTAMP",
        requires = "store_digest",
        help = "The `digest_at` plan emit launch-args printed beside `--store-digest`; the lane check's window opens there"
    )]
    pub(crate) digest_at: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunFinishArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "step", value_name = "STEP", help = "The flow step that ran")]
    pub(crate) step: String,
    #[arg(
        long = "run-id",
        value_name = "ID",
        help = "The Workflow's run id, when learned after launch"
    )]
    pub(crate) run_id: Option<String>,
    #[arg(
        long = "outcome",
        value_name = "OUTCOME",
        default_value = "ok",
        help = "ok|errors|stopped|failed"
    )]
    pub(crate) outcome: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunAbandonArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "step",
        value_name = "STEP",
        help = "The flow step whose open runs are dead"
    )]
    pub(crate) step: String,
    #[arg(long = "reason", value_name = "TEXT", help = "Why they were abandoned")]
    pub(crate) reason: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunSkipArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "step",
        value_name = "STEP",
        help = "The flow step not run; `review` is the one value read elsewhere, matched exactly by plan stage and plan gate"
    )]
    pub(crate) step: String,
    #[arg(long = "reason", value_name = "TEXT", help = "Why it was not run")]
    pub(crate) reason: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunNotesArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose latest `implement:<id>` run's notes are read"
    )]
    pub(crate) milestone: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
#[command(group(clap::ArgGroup::new("gate_rows").required(true).multiple(false).args(["ndjson", "blocks", "accept"])))]
pub(crate) struct PlanRunGateArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose gate ran"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "round",
        value_name = "N",
        help = "0 for the milestone's first gate run, the fix round's number after that"
    )]
    pub(crate) round: u32,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "One row per command: command, outcome, exit, duration_s, summary, failed_ids, log; `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: Option<String>,
    #[arg(
        long = "blocks",
        value_name = "SRC",
        help = "The verification agent's returned text, its pass lines and blocks parsed into the rows --ndjson takes; `-` for stdin, otherwise a file path"
    )]
    pub(crate) blocks: Option<String>,
    #[arg(
        long = "rerun",
        help = "Merge into the round's latest recorded run, replacing the commands named, rather than record a new run"
    )]
    pub(crate) rerun: bool,
    #[arg(
        long = "narrow",
        conflicts_with_all = ["base", "accept"],
        help = "Record a fix round's narrow run, checked against exactly `plan emit gate-list --narrow <round - 1>`; a narrow run passes the gate only when the closing-run rule lets it stand"
    )]
    pub(crate) narrow: bool,
    #[arg(
        long = "base",
        conflicts_with = "rerun",
        help = "The rows or blocks are the milestone base's rerun results, mapped to the round's failing commands by order"
    )]
    pub(crate) base: bool,
    #[arg(
        long = "accept",
        conflicts_with_all = ["rerun", "base"],
        help = "Record the user's acceptance of a gate still failing after the last round; takes --json"
    )]
    pub(crate) accept: bool,
    #[arg(
        long = "json",
        value_name = "SRC",
        requires = "accept",
        help = "The acceptance payload; `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) json: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunReportArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone the invocation ran"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "why",
        value_name = "TEXT",
        help = "Why the invocation stopped where it did"
    )]
    pub(crate) why: String,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "One row per entry: kind, task, text, ref, path, needs_person, an audit row naming `ref` or `text`; `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file); absent, the report has no entries"
    )]
    pub(crate) ndjson: Option<String>,
    #[arg(
        long = "include",
        value_name = "KIND,...",
        value_delimiter = ',',
        value_parser = ["audit", "handovers", "ignored"],
        help = "Entries built from the stores: audit (the transcripts' audited commands), handovers (the undone handovers), ignored (the paths the commit lists' ignore rules hide)"
    )]
    pub(crate) include: Vec<String>,
    #[arg(
        long = "transcripts",
        value_name = "DIR",
        requires = "include",
        help = "A directory of `agent-*.jsonl` transcripts for `--include audit`; repeatable; absent, the directory each unskipped implement: run of the milestone kept in `.implement-runs/<slug>/transcripts-<run_id>.txt`"
    )]
    pub(crate) transcripts: Vec<std::path::PathBuf>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

/// `--accept` sits in a required group, so a later mode joins the group.
#[derive(Args)]
#[command(group(clap::ArgGroup::new("visual_mode").required(true).args(["accept"])))]
pub(crate) struct PlanRunVisualArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose visual pass failed"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "round",
        value_name = "N",
        help = "The visual round accepted; a second call for the same round replaces its record"
    )]
    pub(crate) round: u32,
    #[arg(
        long = "accept",
        help = "Record the user's acceptance of the failed round"
    )]
    pub(crate) accept: bool,
    #[arg(
        long = "json",
        value_name = "SRC",
        help = "{\"why\",\"states\":[..],\"looks\":[{\"task\",\"accept\"}],\"defects\":[{\"state\",\"class\",\"location\",\"detail\",\"note\"}],\"backlog\"}; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file)"
    )]
    pub(crate) json: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunLookArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose finished surfaces the user looked at"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "json",
        value_name = "SRC",
        help = "{\"answer\",\"why\",\"backlog\",\"surfaces\":[{\"id\",\"answer\",\"word\",\"blockers\":[..],\"departures\":[..],\"new_patterns\":[..]}]}; pass `-` to read from stdin or `@<path>` to read a file (a `.toml` path is a record file)"
    )]
    pub(crate) json: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanRunDuplicatesArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone that was checked, or beside which the survey ran"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "source",
        value_name = "SOURCE",
        help = "What looked for the copies: `check` for the milestone's duplicate check, `survey` for a survey of one folder"
    )]
    pub(crate) source: String,
    #[arg(
        long = "folder",
        value_name = "PATH",
        help = "The repo-relative folder surveyed; required with `--source survey`, refused with `check`"
    )]
    pub(crate) folder: Option<String>,
    #[arg(
        long = "note",
        value_name = "PATH",
        help = "The repo-relative note holding the `toml duplicates` block, under `docs/flows/<slug>/`"
    )]
    pub(crate) note: String,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "One row per duplicate: n (its place in the note, from 1), outcome (fixed|deferred|dropped|left), tasks, item, why; `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file); not needed when the block is empty"
    )]
    pub(crate) ndjson: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanMilestoneAddArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "id", value_name = "ID", help = "The milestone's id")]
    pub(crate) id: String,
    #[arg(
        long = "goal",
        value_name = "TEXT",
        help = "What the milestone delivers"
    )]
    pub(crate) goal: String,
    #[arg(
        long = "gate",
        value_name = "CMD",
        help = "Command that must pass at the milestone's drain (repeatable)"
    )]
    pub(crate) gate: Vec<String>,
    #[arg(
        long = "external-gate",
        value_name = "CMD",
        help = "A gate whose effect reaches outside the working tree, such as a deploy or an \
                install: stored after the --gate commands and marked external (repeatable)"
    )]
    pub(crate) external_gate: Vec<String>,
    #[arg(
        long = "gate-probe",
        value_name = "GATE :: PROBE",
        help = "A cheap command that fails where <GATE>, one of the milestone's gates, cannot pass \
                here; split at the first ` :: ` (repeatable)"
    )]
    pub(crate) gate_probe: Vec<String>,
    #[arg(
        long = "gate-rerun",
        value_name = "GATE :: TEMPLATE",
        help = "The command that reruns only the failed tests of <GATE>, one of the milestone's \
                gates, with {ids}, {ids_regex} or {ids_each:<flag>} for the failed ids; split at \
                the first ` :: `, one per gate (repeatable)"
    )]
    pub(crate) gate_rerun: Vec<String>,
    #[arg(
        long = "gate-lock",
        value_name = "GATE :: PATH",
        help = "A repo-relative lock file <GATE>, one of the milestone's gates, takes, which a \
                gate reap may remove; split at the first ` :: ` (repeatable)"
    )]
    pub(crate) gate_lock: Vec<String>,
    #[arg(
        long = "base-link",
        value_name = "PATH",
        help = "A repo-relative directory, such as node_modules, the base tree links from the \
                main tree instead of installing (repeatable)"
    )]
    pub(crate) base_link: Vec<String>,
    #[arg(
        long = "base-copy",
        value_name = "PATH",
        help = "A repo-relative untracked or ignored file, such as .env, the base tree copies \
                from the main tree (repeatable)"
    )]
    pub(crate) base_copy: Vec<String>,
    #[arg(
        long = "base-overlay",
        value_name = "PATH",
        help = "A repo-relative directory whose git-ignored files the base tree takes from the \
                main tree, for a folder that also holds tracked files (repeatable)"
    )]
    pub(crate) base_overlay: Vec<String>,
    #[arg(
        long = "base-cleanup",
        value_name = "CMD",
        help = "The command run after a base rerun to clean up what it left behind"
    )]
    pub(crate) base_cleanup: Option<String>,
    #[arg(
        long = "baseline-gate",
        value_name = "CMD",
        help = "A gate command proved by running it on the unchanged tree before approval (repeatable)"
    )]
    pub(crate) baseline_gate: Vec<String>,
    #[arg(
        long = "ui",
        value_name = "yes|no",
        help = "The milestone's UI call: yes if it adds or reshapes a UI surface, no if not"
    )]
    pub(crate) ui: Option<String>,
    #[arg(
        long = "ui-state",
        value_name = "NAME",
        help = "A capture state the milestone's visual pass judges (repeatable)"
    )]
    pub(crate) ui_state: Vec<String>,
    #[arg(
        long = "ui-control",
        value_name = "NAME",
        help = "A planted-defect state the inspector must fail (repeatable)"
    )]
    pub(crate) ui_control: Vec<String>,
    #[arg(
        long = "ui-describe",
        value_name = "NAME :: TEXT",
        help = "What the ui state or control <NAME> shows, with its route and fixture; split at \
                the first ` :: `, a later one for the same name replacing it (repeatable)"
    )]
    pub(crate) ui_describe: Vec<String>,
    #[arg(
        long = "after",
        value_name = "ID",
        help = "A milestone stored earlier that this one must run after; repeat for several"
    )]
    pub(crate) after: Vec<String>,
    #[arg(
        long = "before",
        value_name = "ID",
        help = "A stored milestone not yet committed that this one must run before: the new rows \
                are stored just ahead of it and its after list gains the new id"
    )]
    pub(crate) before: Option<String>,
    #[arg(
        long = "serves",
        value_name = "IDS",
        help = "The brief's success criteria it works towards, comma-separated, such as S1,S3"
    )]
    pub(crate) serves: Option<String>,
    #[arg(
        long = "support",
        value_name = "TEXT",
        help = "What kind of support work it is, in one line, when it serves no criterion directly"
    )]
    pub(crate) support: Option<String>,
    #[arg(
        long = "defer",
        help = "Elaborate the milestone's tasks just before it runs; takes --reason"
    )]
    pub(crate) defer: bool,
    #[arg(
        long = "reason",
        value_name = "TEXT",
        help = "Why it is deferred, and why it was added on an audited store, which requires it"
    )]
    pub(crate) reason: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanMilestoneUpdateArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "id", value_name = "ID", help = "The milestone's id")]
    pub(crate) id: String,
    #[arg(
        long = "goal",
        value_name = "TEXT",
        help = "What the milestone delivers"
    )]
    pub(crate) goal: Option<String>,
    #[arg(
        long = "gate",
        value_name = "CMD",
        help = "Command that must pass at the milestone's drain (repeatable; the flags given replace the whole gate list, unlike add)"
    )]
    pub(crate) gate: Vec<String>,
    #[arg(
        long = "external-gate",
        value_name = "CMD",
        help = "A gate whose effect reaches outside the working tree, marked external \
                (repeatable; with --gate, the flags given replace the whole gate list and the \
                whole mark list)"
    )]
    pub(crate) external_gate: Vec<String>,
    #[arg(
        long = "clear-gate",
        help = "Empty the gate list and its external marks; refused with --gate or \
                --external-gate"
    )]
    pub(crate) clear_gate: bool,
    #[arg(
        long = "gate-probe",
        value_name = "GATE :: PROBE",
        help = "A cheap command that fails where <GATE>, one of the milestone's gates, cannot pass \
                here; split at the first ` :: ` (repeatable; the flags given replace the whole \
                probe list, keeping the verdict of a probe given unchanged)"
    )]
    pub(crate) gate_probe: Vec<String>,
    #[arg(
        long = "gate-rerun",
        value_name = "GATE :: TEMPLATE",
        help = "The command that reruns only the failed tests of <GATE>, one of the milestone's \
                gates, with {ids}, {ids_regex} or {ids_each:<flag>} for the failed ids; split at \
                the first ` :: `, one per gate (repeatable; the flags given replace the whole \
                list)"
    )]
    pub(crate) gate_rerun: Vec<String>,
    #[arg(
        long = "gate-lock",
        value_name = "GATE :: PATH",
        help = "A repo-relative lock file <GATE>, one of the milestone's gates, takes, which a \
                gate reap may remove; split at the first ` :: ` (repeatable; the flags given \
                replace the whole list)"
    )]
    pub(crate) gate_lock: Vec<String>,
    #[arg(
        long = "base-link",
        value_name = "PATH",
        help = "A repo-relative directory, such as node_modules, the base tree links from the \
                main tree instead of installing (repeatable; the flags given replace the whole \
                list)"
    )]
    pub(crate) base_link: Vec<String>,
    #[arg(
        long = "base-copy",
        value_name = "PATH",
        help = "A repo-relative untracked or ignored file, such as .env, the base tree copies \
                from the main tree (repeatable; the flags given replace the whole list)"
    )]
    pub(crate) base_copy: Vec<String>,
    #[arg(
        long = "base-overlay",
        value_name = "PATH",
        help = "A repo-relative directory whose git-ignored files the base tree takes from the \
                main tree, for a folder that also holds tracked files (repeatable; the flags \
                given replace the whole list)"
    )]
    pub(crate) base_overlay: Vec<String>,
    #[arg(
        long = "base-cleanup",
        value_name = "CMD",
        help = "The command run after a base rerun to clean up what it left behind; an empty \
                value clears it"
    )]
    pub(crate) base_cleanup: Option<String>,
    #[arg(
        long = "baseline-gate",
        value_name = "CMD",
        help = "A gate command proved by running it on the unchanged tree before approval (repeatable; the flags given replace the whole list)"
    )]
    pub(crate) baseline_gate: Vec<String>,
    #[arg(
        long = "baseline-proof",
        value_name = "GATE :: VERDICT",
        help = "The recorded verdict of a baseline gate's proof run on the unchanged tree; split at the first ` :: `, upserted by gate (repeatable; other gates' proofs are kept)"
    )]
    pub(crate) baseline_proof: Vec<String>,
    #[arg(
        long = "ui",
        value_name = "yes|no",
        help = "The milestone's UI call: yes if it adds or reshapes a UI surface, no if not"
    )]
    pub(crate) ui: Option<String>,
    #[arg(
        long = "ui-state",
        value_name = "NAME",
        help = "A capture state the milestone's visual pass judges (repeatable; the flags given \
                replace the whole list and drop the ui description of each name left in \
                neither list)"
    )]
    pub(crate) ui_state: Vec<String>,
    #[arg(
        long = "ui-control",
        value_name = "NAME",
        help = "A planted-defect state the inspector must fail (repeatable; the flags given \
                replace the whole list and drop the ui description of each name left in \
                neither list)"
    )]
    pub(crate) ui_control: Vec<String>,
    #[arg(
        long = "ui-describe",
        value_name = "NAME :: TEXT",
        help = "What the ui state or control <NAME> shows, with its route and fixture; split at \
                the first ` :: `, replacing only that name's stored description and applied \
                after a replaced list's pruning (repeatable)"
    )]
    pub(crate) ui_describe: Vec<String>,
    #[arg(
        long = "clear-ui",
        help = "Empty the ui-state and ui-control lists and every ui description; refused \
                with --ui-state, --ui-control or --ui-describe"
    )]
    pub(crate) clear_ui: bool,
    #[arg(
        long = "after",
        value_name = "ID",
        help = "A milestone stored earlier that this one must run after; repeat for several (the flags given replace the whole list)"
    )]
    pub(crate) after: Vec<String>,
    #[arg(
        long = "clear-after",
        help = "Empty the after list; refused with --after"
    )]
    pub(crate) clear_after: bool,
    #[arg(
        long = "serves",
        value_name = "IDS",
        help = "The brief's success criteria it works towards, comma-separated, such as S1,S3; \
                replaces the whole list, and an empty value clears it"
    )]
    pub(crate) serves: Option<String>,
    #[arg(
        long = "support",
        value_name = "TEXT",
        help = "What kind of support work it is, in one line, when it serves no criterion \
                directly; an empty value clears it"
    )]
    pub(crate) support: Option<String>,
    #[arg(
        long = "defer",
        help = "Elaborate the milestone's tasks just before it runs; takes --reason"
    )]
    pub(crate) defer: bool,
    #[arg(
        long = "elaborated",
        help = "Record that a deferred milestone's tasks are now elaborated; takes --reason"
    )]
    pub(crate) elaborated: bool,
    #[arg(
        long = "reason",
        value_name = "TEXT",
        help = "Why it is deferred or elaborated, and why it changed on an audited store"
    )]
    pub(crate) reason: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanMilestoneDropArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "id", value_name = "ID", help = "The milestone to drop")]
    pub(crate) id: String,
    #[arg(
        long = "reason",
        value_name = "TEXT",
        help = "Why it is no longer wanted, kept on the milestone"
    )]
    pub(crate) reason: String,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanSurfaceSetArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "ndjson",
        value_name = "SRC",
        help = "Surfaces, one JSON object per line, each with its `milestone` and `id`: `-` for stdin, otherwise a file path (a leading `@` is accepted; a `.toml` path is a record file)"
    )]
    pub(crate) ndjson: String,
    #[arg(
        long = "reason",
        value_name = "TEXT",
        help = "Why the surfaces change; required on an audited store"
    )]
    pub(crate) reason: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanSurfaceListArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "List only this milestone's surfaces"
    )]
    pub(crate) milestone: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanSurfaceRemoveArgs {
    #[arg(value_name = "ID", required = true, value_delimiter = ',')]
    pub(crate) ids: Vec<String>,
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone holding the surfaces"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "reason",
        value_name = "TEXT",
        help = "Why the surfaces go; required on an audited store"
    )]
    pub(crate) reason: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanCritiqueRoundArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone holding the surface"
    )]
    pub(crate) milestone: String,
    #[arg(long = "surface", value_name = "ID", help = "The surface judged")]
    pub(crate) surface: String,
    #[arg(
        long = "round",
        value_name = "ROUND",
        help = "The round: directions|1|2|after-<n>|change-<n>"
    )]
    pub(crate) round: String,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanCritiqueReadArgs {
    #[command(flatten)]
    pub(crate) round: PlanCritiqueRoundArgs,
    #[arg(
        long = "partial",
        help = "Take the readings that can be read and name the others under `unread`"
    )]
    pub(crate) partial: bool,
}

#[derive(Args)]
pub(crate) struct PlanCritiqueScoreArgs {
    #[arg(
        long = "pairs",
        value_name = "DIR",
        help = "The folder holding the test pairs and answers.toml"
    )]
    pub(crate) pairs: PathBuf,
    #[arg(
        long = "notes",
        value_name = "DIR",
        help = "The folder the critic's notes on them went under, `--out` of `plan emit surface-args`"
    )]
    pub(crate) notes: PathBuf,
}

#[derive(Args)]
pub(crate) struct PlanPageArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose surfaces are shown"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "kind",
        value_name = "KIND",
        help = "The page: directions|finished"
    )]
    pub(crate) kind: String,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanCheckArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "Report only findings on this milestone's rows, its upstream milestones' rows, and findings naming no task"
    )]
    pub(crate) milestone: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanViewArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "for", value_name = "ROLE", help = "human|digest|worker")]
    pub(crate) for_role: String,
    #[arg(
        long = "task",
        value_name = "ID",
        help = "The task a worker projection is for"
    )]
    pub(crate) task: Option<u32>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanTaskCheckArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "task", value_name = "ID", help = "The task whose checks run")]
    pub(crate) task: u32,
    #[arg(
        long = "list",
        help = "Print the checks the call would run and run none"
    )]
    pub(crate) list: bool,
    #[arg(
        long = "lock-wait-s",
        value_name = "SECONDS",
        default_value_t = 240,
        help = "Seconds a check may wait for the build lock before it is recorded not run"
    )]
    pub(crate) lock_wait_s: u64,
    #[arg(
        long = "budget-s",
        value_name = "SECONDS",
        default_value_t = 570,
        help = "Seconds from the call's start past which no check runs; one still running is stopped and recorded not run"
    )]
    pub(crate) budget_s: u64,
    #[arg(
        long = "shell",
        value_name = "PATH",
        help = "The shell every check runs under [default: bash from PATH]"
    )]
    pub(crate) shell: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
#[command(group(clap::ArgGroup::new("probes_mode").required(true).multiple(false).args(["emit", "record"])))]
pub(crate) struct PlanProbesArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(long = "emit", help = "Print the probe script")]
    pub(crate) emit: bool,
    #[arg(
        long = "record",
        value_name = "PATH",
        help = "Store the verdicts from the script's captured stdout"
    )]
    pub(crate) record: Option<PathBuf>,
    #[arg(
        long = "premises",
        help = "Work on each pending task's premises instead of its accept rows: `base` ones, \
                and `after:<id>` ones once task <id> is done. With --record, store each \
                premise's verdict: holds, fails or broken"
    )]
    pub(crate) premises: bool,
    #[arg(
        long = "gates",
        conflicts_with_all = ["premises", "task"],
        help = "Work on each milestone's stored gate probes instead of task rows. With --record, \
                store each probe's verdict: holds, fails or broken"
    )]
    pub(crate) gates: bool,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "Cover only this milestone's pending rows, in either mode"
    )]
    pub(crate) milestone: Option<String>,
    #[arg(
        long = "task",
        value_name = "N1,N2",
        value_delimiter = ',',
        help = "Cover only these tasks' pending rows, in either mode"
    )]
    pub(crate) task: Vec<u32>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanStageArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanNextArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanCheckpointArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanDuplicatesArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "Only this milestone's figures [default: every milestone]; the folders are the whole flow's either way"
    )]
    pub(crate) milestone: Option<String>,
    #[arg(
        long = "for",
        value_name = "ROLE",
        default_value = "human",
        help = "human|digest: plain lines, or the same facts as JSON"
    )]
    pub(crate) for_role: String,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanProgressArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanDrainArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "request",
        conflicts_with = "clear",
        help = "Write the drain request, so each worker returns `drain: true` and the milestone Workflow starts nothing new"
    )]
    pub(crate) request: bool,
    #[arg(long = "clear", help = "Remove the drain request")]
    pub(crate) clear: bool,
    #[arg(
        long = "by",
        value_name = "WHO",
        help = "Who asked for the drain, with `--request` [default: orchestrator]"
    )]
    pub(crate) by: Option<String>,
}

#[derive(Args)]
pub(crate) struct PlanGateArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanApproveArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "review",
        value_name = "OUTCOME",
        help = "ran|skipped-low-risk|skipped-flag"
    )]
    pub(crate) review: String,
    #[arg(
        long = "reason",
        value_name = "TEXT",
        help = "Why review was skipped; both skips need it"
    )]
    pub(crate) reason: Option<String>,
    #[arg(
        long = "amend",
        help = "Append a new approval after a user-agreed change to intent"
    )]
    pub(crate) amend: bool,
    #[arg(
        long = "waive-review-delta",
        value_name = "WHY",
        help = "Approve despite plan edits made after the review's re-check, recording why they need no review"
    )]
    pub(crate) waive_review_delta: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanCloseArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: WriteIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitLaunchArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose rows are launched"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "max-compile-parallel",
        value_name = "N",
        help = "Running tasks whose files hold a `.rs` path or a Cargo.toml, at least 1; \
                absent, they are not capped"
    )]
    pub(crate) max_compile_parallel: Option<u32>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitLaneCheckArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose latest `implement:<id>` run is checked; under --preflight, the milestone the store is loaded for"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "preflight",
        help = "Check the tree before a run: the lane is every started, uncommitted row and its unapplied grants, and no run is read"
    )]
    pub(crate) preflight: bool,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitCommitPathsArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose commit is staged"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "for",
        value_name = "COMMIT",
        help = "work|flow: the milestone's work commit or its flow-store commit"
    )]
    pub(crate) for_commit: String,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitCommitNotesArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose rows' attempts are listed"
    )]
    pub(crate) milestone: String,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitScheduleArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

/// A test pair belongs to no flow, so `--slug` is not [`PlanTarget`]'s here.
#[derive(Args)]
pub(crate) struct PlanEmitSurfaceArgs {
    #[arg(
        long = "slug",
        value_name = "SLUG",
        required_unless_present = "pair",
        conflicts_with = "pair",
        help = "Flow whose surface is judged"
    )]
    pub(crate) slug: Option<String>,
    #[arg(
        long = "milestone",
        value_name = "ID",
        required_unless_present = "pair",
        conflicts_with = "pair",
        help = "The milestone holding the surface"
    )]
    pub(crate) milestone: Option<String>,
    #[arg(
        long = "surface",
        value_name = "ID",
        required_unless_present = "pair",
        conflicts_with = "pair",
        help = "The surface judged"
    )]
    pub(crate) surface: Option<String>,
    #[arg(
        long = "round",
        value_name = "ROUND",
        required_unless_present = "pair",
        conflicts_with = "pair",
        help = "The round judged: directions|1|2|after-<n>|change-<n>"
    )]
    pub(crate) round: Option<String>,
    #[arg(
        long = "reading",
        value_name = "K",
        value_parser = clap::value_parser!(u32).range(1..),
        help = "Which reading of the round, from 1; a test pair has two"
    )]
    pub(crate) reading: u32,
    #[arg(
        long = "pair",
        value_name = "DIR",
        requires = "out",
        help = "Judge the test pair in this folder, which stands under a `pairs/` folder, instead of a surface; no flow is read"
    )]
    pub(crate) pair: Option<PathBuf>,
    #[arg(
        long = "out",
        value_name = "DIR",
        requires = "pair",
        help = "The folder the note on a test pair goes under"
    )]
    pub(crate) out: Option<PathBuf>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitGateListArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose gate commands are listed"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "after-round",
        value_name = "N",
        help = "Narrow the list to the failing commands of round N when the milestone's files changed only in whitespace since it ran"
    )]
    pub(crate) after_round: Option<u32>,
    #[arg(
        long = "narrow",
        value_name = "N",
        conflicts_with = "after_round",
        help = "The fix round's narrow list after round N failed: each failed command's rerun with its failed ids, then the gate-owned accept checks of the rows minted from that failure"
    )]
    pub(crate) narrow: Option<u32>,
    #[arg(
        long = "run-dir",
        value_name = "DIR",
        help = "Also write the list as a run directory for `gate run-list`: list.toml and one <id>.sh per command, in a new or empty directory inside the repository"
    )]
    pub(crate) run_dir: Option<PathBuf>,
    #[arg(
        long = "timeout-s",
        value_name = "N",
        requires = "run_dir",
        value_parser = clap::value_parser!(u64).range(1..),
        help = "The budget, in seconds, of a run-directory command whose gate sets none [default: 900]"
    )]
    pub(crate) timeout_s: Option<u64>,
    #[arg(
        long = "hold",
        value_name = "COMMAND",
        requires = "run_dir",
        help = "Move a listed command, matched byte for byte, into `held`; repeatable"
    )]
    pub(crate) hold: Vec<String>,
    #[arg(
        long = "held",
        requires = "run_dir",
        conflicts_with = "base",
        help = "Write the held rows, not the commands, to the run directory"
    )]
    pub(crate) held: bool,
    #[arg(
        long = "base",
        requires_all = ["run_dir", "narrow"],
        help = "Write the base rerun's list for round N of `--narrow`: one entry per failing command, a skip entry for one not rerun at base, then the milestone's cleanup command"
    )]
    pub(crate) base: bool,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanEmitReproduceUnitsArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "milestone",
        value_name = "ID",
        help = "The milestone whose fixed findings are checked"
    )]
    pub(crate) milestone: String,
    #[arg(
        long = "since-launch",
        help = "Keep a unit only when one of its findings is not yet `gone` in this milestone, \
                or its files share a path with a row any `implement:<id>` run has dispatched \
                since the latest finished `reproduce:<id>` run started"
    )]
    pub(crate) since_launch: bool,
    #[arg(
        long = "relaunch",
        value_name = "N",
        help = "The Nth relaunch of a round cut short; takes --round and --task, and gives the \
                run directory its own `-r<N>` suffix"
    )]
    pub(crate) relaunch: Option<u32>,
    #[arg(
        long = "round",
        value_name = "R",
        help = "The round being relaunched; only with --relaunch"
    )]
    pub(crate) round: Option<u32>,
    #[arg(
        long = "task",
        value_name = "REF1,REF2",
        value_delimiter = ',',
        help = "The refs of the units relaunched; only with --relaunch"
    )]
    pub(crate) task: Vec<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
pub(crate) struct PlanDriftArgs {
    #[command(flatten)]
    pub(crate) target: PlanTarget,
    #[arg(
        long = "uncommitted",
        help = "Also report the working tree's modified and untracked paths"
    )]
    pub(crate) uncommitted: bool,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}
