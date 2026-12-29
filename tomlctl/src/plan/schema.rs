//! Plan store records and their TOML conversions.
//!
//! ```toml
//! schema_version = 2
//! last_updated = 2026-11-05
//! [binding] / [id_high_water]
//! [[decision]] / [[contract]] / [[approval]] / [[run]] / [[handover]]
//! [[attempt]] / [[gate_round]] / [[report]] / [[request]] / [[visual_accept]]
//! [[gate_accept]] / [[look]] / [[duplicates]]
//! ```
//!
//! `to_toml` inserts keys in that order and `preserve_order` holds it, so a
//! write is byte-stable with no sort step. A write stamps
//! `OWN_COPY_SCHEMA_VERSION` when a duplicate carries `own`,
//! `ACCEPT_ENTRY_SCHEMA_VERSION` when a request's change item otherwise names
//! an accept entry, `OWNS_SCHEMA_VERSION` when a `provides` entry otherwise
//! carries an `owns`,
//! `DUPLICATES_SCHEMA_VERSION` when the store otherwise holds a duplicates
//! record,
//! `BUILT_SCHEMA_VERSION` when it otherwise holds an attempt with `provides`
//! or `reuse`,
//! `LOOK_SCHEMA_VERSION` when it otherwise holds a look,
//! `HELD_SCHEMA_VERSION` when it otherwise holds any shape
//! [`PlanStore::holds_held_shapes`] names,
//! `PROOF_SCHEMA_VERSION` when it otherwise holds any shape
//! [`PlanStore::holds_proof_shapes`] names,
//! `NARROW_SCHEMA_VERSION` when it otherwise holds a narrow gate run or a
//! request's `writes` item,
//! `GATE_ACCEPT_SCHEMA_VERSION` when it otherwise holds any shape
//! [`PlanStore::holds_gate_accept_shapes`] names,
//! `VISUAL_ACCEPT_SCHEMA_VERSION` when it otherwise holds a visual acceptance,
//! `REQUEST_SCHEMA_VERSION` when it otherwise holds a request,
//! `CLASS_SCHEMA_VERSION` when a decision otherwise
//! carries a `class`, `RUN_RECORDS_SCHEMA_VERSION` when the store otherwise
//! holds an attempt, gate round or report, and `BASE_SCHEMA_VERSION` else, so
//! that a binary predating those keys refuses the store rather than dropping
//! them. An attempt's `new_patterns` raises no stamp: the run note holds it,
//! and `plan run notes` reads it again. Each root key but `schema_version` is
//! omitted while empty. Free text is LF-normalised on both read and write,
//! because a lone `\r` forces `toml`'s escaped string form. Unknown keys are
//! dropped: the store is tool-owned and every write re-emits it from this shape.

use std::collections::BTreeMap;

use anyhow::{Result, anyhow};
use toml::Value as TomlValue;
use toml::map::Map;
use toml::value::Datetime;

use super::schema_duplicates::{
    DuplicateCheck, duplicate_check_from_toml, duplicate_check_to_toml,
};
use super::schema_look::{Look, look_from_toml, look_to_toml};
use super::schema_request::{Request, request_from_toml, request_to_toml};
use crate::convert::str_field;
use crate::io::LAST_UPDATED;
use crate::tasks::schema::{id_array, lf, normal_path, str_arr_value, str_array};
use crate::time::as_date as as_datetime;

/// The newest stamp this build reads.
pub(crate) const SCHEMA_VERSION: i64 = OWN_COPY_SCHEMA_VERSION;

/// The stamp of a store holding a duplicate with `own`.
pub(crate) const OWN_COPY_SCHEMA_VERSION: i64 = 16;

/// The stamp of a store holding a change item that names an accept entry and
/// no duplicate with `own`.
pub(crate) const ACCEPT_ENTRY_SCHEMA_VERSION: i64 = 15;

/// The stamp of a store holding a `provides` entry with an `owns` and no such
/// change item.
pub(crate) const OWNS_SCHEMA_VERSION: i64 = 14;

/// The stamp of a store holding a duplicates record and no `owns`.
pub(crate) const DUPLICATES_SCHEMA_VERSION: i64 = 13;

/// The stamp of a store holding an attempt with `provides` or `reuse`.
pub(crate) const BUILT_SCHEMA_VERSION: i64 = 12;

/// The stamp of a store holding a look.
pub(crate) const LOOK_SCHEMA_VERSION: i64 = 11;

/// The stamp of a store holding a gate command with a `held` or an
/// `unjudged` mark.
pub(crate) const HELD_SCHEMA_VERSION: i64 = 10;

/// The stamp of a store holding a gate round marked `pre_gate`, or a gate
/// command that is `not_run` or carries a `source`, `tier` or `base` mark.
pub(crate) const PROOF_SCHEMA_VERSION: i64 = 9;

/// The stamp of a store holding a gate run whose `scope` is `narrow`, or a
/// request carrying a `writes` item.
pub(crate) const NARROW_SCHEMA_VERSION: i64 = 8;

/// The stamp of a store holding a gate acceptance, a base rerun, a tree
/// digest, a blocking handover's keys, run-note sources or a delta waiver.
pub(crate) const GATE_ACCEPT_SCHEMA_VERSION: i64 = 7;

/// The stamp of a store holding a visual acceptance and no schema 7 shape.
pub(crate) const VISUAL_ACCEPT_SCHEMA_VERSION: i64 = 6;

/// The stamp of a store holding a request and no visual acceptance.
pub(crate) const REQUEST_SCHEMA_VERSION: i64 = 5;

/// The stamp of a store holding no request and a decision with a class.
pub(crate) const CLASS_SCHEMA_VERSION: i64 = 4;

/// The stamp of a store holding run records and no request or decision class.
pub(crate) const RUN_RECORDS_SCHEMA_VERSION: i64 = 3;

/// The stamp of a store holding no attempt, gate round, report, request or
/// decision class, and the version an unstamped store reads as.
pub(crate) const BASE_SCHEMA_VERSION: i64 = 2;

const _: () = assert!(OWN_COPY_SCHEMA_VERSION > ACCEPT_ENTRY_SCHEMA_VERSION);
const _: () = assert!(ACCEPT_ENTRY_SCHEMA_VERSION > OWNS_SCHEMA_VERSION);
const _: () = assert!(OWNS_SCHEMA_VERSION > DUPLICATES_SCHEMA_VERSION);
const _: () = assert!(DUPLICATES_SCHEMA_VERSION > BUILT_SCHEMA_VERSION);
const _: () = assert!(BUILT_SCHEMA_VERSION > LOOK_SCHEMA_VERSION);
const _: () = assert!(LOOK_SCHEMA_VERSION > HELD_SCHEMA_VERSION);
const _: () = assert!(HELD_SCHEMA_VERSION > PROOF_SCHEMA_VERSION);
const _: () = assert!(PROOF_SCHEMA_VERSION > NARROW_SCHEMA_VERSION);
const _: () = assert!(NARROW_SCHEMA_VERSION > GATE_ACCEPT_SCHEMA_VERSION);
const _: () = assert!(GATE_ACCEPT_SCHEMA_VERSION > VISUAL_ACCEPT_SCHEMA_VERSION);
const _: () = assert!(VISUAL_ACCEPT_SCHEMA_VERSION > REQUEST_SCHEMA_VERSION);
const _: () = assert!(REQUEST_SCHEMA_VERSION > CLASS_SCHEMA_VERSION);
const _: () = assert!(CLASS_SCHEMA_VERSION > RUN_RECORDS_SCHEMA_VERSION);
const _: () = assert!(RUN_RECORDS_SCHEMA_VERSION > BASE_SCHEMA_VERSION);

pub(super) type Table = Map<String, TomlValue>;

/// A closed set of string values. Bounding the read helpers on it ties a
/// parser to its own list, so the error cannot name another vocabulary's values.
pub(crate) trait Vocabulary: Sized {
    const VOCABULARY: &'static [&'static str];

    fn parse(raw: &str) -> Option<Self>;
}

macro_rules! vocabulary {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub(crate) enum $name {
            $($variant),+
        }

        impl $name {
            pub(crate) const VOCABULARY: &'static [&'static str] = &[$($text),+];

            pub(crate) const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text),+
                }
            }

            /// Case-sensitive, as the task store's vocabularies are.
            pub(crate) fn parse(raw: &str) -> Option<Self> {
                match raw {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl $crate::plan::schema::Vocabulary for $name {
            const VOCABULARY: &'static [&'static str] = $name::VOCABULARY;

            fn parse(raw: &str) -> Option<Self> {
                $name::parse(raw)
            }
        }
    };
}

pub(super) use vocabulary;

vocabulary!(Provenance {
    UserStated => "user-stated",
    UserConfirmed => "user-confirmed",
    AgentAssumed => "agent-assumed",
});

vocabulary!(Door {
    OneWay => "one-way",
    TwoWay => "two-way",
});

vocabulary!(
    /// What kind of call a decision is, so veto rates can be counted per kind.
    DecisionClass {
        Structure => "structure",
        Look => "look",
        Ux => "ux",
        Cost => "cost",
        Vocabulary => "vocabulary",
        Architecture => "architecture",
        Compromise => "compromise",
    }
);

vocabulary!(ContractKind {
    Invariant => "invariant",
    Interface => "interface",
});

vocabulary!(
    /// How the approval's plan review was settled.
    ReviewOutcome {
        Ran => "ran",
        SkippedLowRisk => "skipped-low-risk",
        SkippedFlag => "skipped-flag",
    }
);

vocabulary!(
    /// How a run closed. `plan run finish` writes all but `abandoned`, which
    /// `plan run abandon` writes. `failed` means the run returned but its step
    /// did not pass, so only `ok` counts as a pass.
    RunOutcome {
        Ok => "ok",
        Errors => "errors",
        Stopped => "stopped",
        Failed => "failed",
        Abandoned => "abandoned",
    }
);

vocabulary!(
    /// Why a handover needs a person rather than an agent.
    HandoverReason {
        Restart => "restart",
        Permissions => "permissions",
        Attended => "attended",
        Observe => "observe",
        Credentials => "credentials",
        External => "external",
    }
);

vocabulary!(
    /// Whether a run note carried its structured block, read cleanly.
    NoteBlock {
        Present => "present",
        Absent => "absent",
        Malformed => "malformed",
    }
);

vocabulary!(
    /// The result a worker reported for one check it ran.
    CheckResult {
        Pass => "pass",
        Fail => "fail",
        NotRun => "not-run",
    }
);

vocabulary!(
    /// What a worker did about one thing it needed and looked for.
    ReuseDid {
        Called => "called",
        Extended => "extended",
        Followed => "followed",
        Copied => "copied",
        New => "new",
    }
);

vocabulary!(
    /// How one gate run ended as a whole.
    GateOutcome {
        Pass => "pass",
        Fail => "fail",
        Timeout => "timeout",
    }
);

vocabulary!(
    /// What a gate run ran: the milestone's whole gate list, or a fix round's
    /// narrow list, which passes the gate only when the closing-run rule
    /// (`plan::gate::verdict::closing_run`) lets it stand.
    GateScope {
        Full => "full",
        Narrow => "narrow",
    }
);

vocabulary!(
    /// How one command of a gate run ended.
    CommandOutcome {
        Pass => "pass",
        Flaky => "flaky",
        Fail => "fail",
        Timeout => "timeout",
        NotRun => "not_run",
    }
);

vocabulary!(
    /// What a needs-human report entry is about.
    ReportKind {
        Parked => "parked",
        Failed => "failed",
        Handover => "handover",
        NoWorker => "no-worker",
        Withheld => "withheld",
        Gate => "gate",
        Audit => "audit",
        OutOfLane => "out-of-lane",
        StoreChange => "store-change",
        Reconcile => "reconcile",
        Request => "request",
    }
);

vocabulary!(
    /// What a gate acceptance records: a waived red gate, a round past the
    /// cap, or failures that predate the milestone.
    GateAcceptKind {
        Accept => "accept",
        ExtraRound => "extra-round",
        Base => "base",
    }
);

/// The record kinds whose ids are minted, each under its own number sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordKind {
    Decision,
    Contract,
    Handover,
}

impl RecordKind {
    fn prefix(self) -> &'static str {
        match self {
            Self::Decision => "D",
            Self::Contract => "C",
            Self::Handover => "H",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlanStore {
    pub(crate) schema_version: i64,
    /// Bare TOML date, absent until the first mutation stamps it.
    pub(crate) last_updated: Option<Datetime>,
    pub(crate) binding: Binding,
    /// The highest number ever assigned per id prefix. No plan verb removes a
    /// record, so the mark matters after a `--raw-store` repair deletes a row:
    /// that row's id is never minted again.
    pub(crate) id_high_water: BTreeMap<String, u64>,
    pub(crate) decisions: Vec<Decision>,
    pub(crate) contracts: Vec<Contract>,
    pub(crate) approvals: Vec<Approval>,
    pub(crate) runs: Vec<Run>,
    pub(crate) handovers: Vec<Handover>,
    pub(crate) attempts: Vec<Attempt>,
    pub(crate) gate_rounds: Vec<GateRound>,
    pub(crate) reports: Vec<Report>,
    pub(crate) requests: Vec<Request>,
    pub(crate) visual_accepts: Vec<VisualAccept>,
    pub(crate) gate_accepts: Vec<GateAccept>,
    /// In the order the user looked.
    pub(crate) looks: Vec<Look>,
    pub(crate) duplicates: Vec<DuplicateCheck>,
}

/// The branch and scope a draft holds here until approval, so that it matches
/// no flow-resolver step before then.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Binding {
    pub(crate) branch: String,
    pub(crate) scope: Vec<String>,
}

impl Binding {
    fn is_empty(&self) -> bool {
        self.branch.is_empty() && self.scope.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Decision {
    pub(crate) id: String,
    pub(crate) decision: String,
    pub(crate) why: String,
    pub(crate) provenance: Provenance,
    pub(crate) door: Door,
    /// Written only when set, so a store without one keeps its bytes and stamp.
    pub(crate) class: Option<DecisionClass>,
    /// Read through [`Bind::parse`].
    pub(crate) binds: Vec<String>,
    pub(crate) rejected: Vec<Rejected>,
    pub(crate) evidence: String,
    pub(crate) if_false: String,
    pub(crate) revisit_if: String,
    pub(crate) check: String,
    pub(crate) surfaced: bool,
    pub(crate) vetoed: bool,
}

impl Decision {
    /// A surfaced decision stays unanswered while it is still `agent-assumed`.
    pub(crate) fn is_unanswered(&self) -> bool {
        self.surfaced && self.provenance == Provenance::AgentAssumed
    }
}

/// What one `Decision::binds` entry names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Bind {
    Task(u32),
    /// Normalised through `normal_path`, the form a row's `files` compare in.
    Path(String),
}

impl Bind {
    /// An all-digit entry names a task and nothing else, so a file named `3`
    /// cannot satisfy it. `None` for an entry naming nothing: an empty one, or
    /// digits too large for a task id.
    pub(crate) fn parse(entry: &str) -> Option<Self> {
        if entry.is_empty() {
            return None;
        }
        if entry.bytes().all(|byte| byte.is_ascii_digit()) {
            return entry.parse().ok().map(Self::Task);
        }
        Some(Self::Path(normal_path(entry)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rejected {
    pub(crate) option: String,
    pub(crate) because: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Contract {
    pub(crate) id: String,
    pub(crate) kind: ContractKind,
    pub(crate) claim: String,
    pub(crate) check: String,
    pub(crate) tasks: Vec<u32>,
    pub(crate) provides: String,
    pub(crate) consumes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Approval {
    pub(crate) commit: String,
    pub(crate) at: Datetime,
    pub(crate) brief_sha256: String,
    pub(crate) by: String,
    pub(crate) review: ReviewOutcome,
    pub(crate) reason: String,
    /// Why the user approved with records changed since the last finished
    /// review left unreviewed. Omitted from the TOML while empty.
    pub(crate) delta_waiver: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) step: String,
    /// Empty on a step with no Workflow, and omitted from the TOML while empty.
    pub(crate) workflow: String,
    /// Omitted from the TOML while empty.
    pub(crate) args_hash: String,
    pub(crate) run_id: String,
    /// The launching session. Omitted from the TOML while empty.
    pub(crate) session: String,
    pub(crate) started: Datetime,
    /// `None` writes `finished = ""`: an open run keeps the key it will fill.
    pub(crate) finished: Option<Datetime>,
    /// Set when the step was not run.
    pub(crate) skip_reason: String,
    /// `None` on an open or skipped row, and on one closed before the key
    /// existed. Omitted from the TOML while `None`.
    pub(crate) outcome: Option<RunOutcome>,
    /// Why the run was abandoned. Omitted from the TOML while empty.
    pub(crate) reason: String,
    /// The task ids the launch dispatched. Omitted from the TOML while empty.
    pub(crate) tasks: Vec<u32>,
    /// The task store's digest by section when an `implement:` run started,
    /// which `plan emit lane-check` compares. Omitted from the TOML while empty.
    pub(crate) store_digest: BTreeMap<String, String>,
    /// When `store_digest` was taken, if before `started`; the lane check's
    /// window opens here instead. Omitted from the TOML while `None`.
    pub(crate) digest_at: Option<Datetime>,
}

/// Where a `[[run]]` row stands, derived from its fields and never stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RunState {
    Skipped,
    Abandoned,
    Open,
    Finished,
}

impl RunState {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Skipped => "skipped",
            Self::Abandoned => "abandoned",
            Self::Open => "open",
            Self::Finished => "finished",
        }
    }
}

impl Run {
    /// A skip reason, a finish time or an outcome each closes a row, so a
    /// hand-edited row carrying an outcome and no `finished` reads as closed
    /// everywhere. A whitespace-only skip reason skips nothing.
    pub(crate) fn state(&self) -> RunState {
        if !self.skip_reason.trim().is_empty() {
            RunState::Skipped
        } else if self.outcome == Some(RunOutcome::Abandoned) {
            RunState::Abandoned
        } else if self.finished.is_none() && self.outcome.is_none() {
            RunState::Open
        } else {
            RunState::Finished
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.state() == RunState::Open
    }

    /// Finished or still open. A skipped run never opened, and an abandoned
    /// one's finish is when it was given up, not when its work stopped.
    pub(crate) fn ran_or_is_running(&self) -> bool {
        matches!(self.state(), RunState::Finished | RunState::Open)
    }
}

/// A step after landing that only a person can perform. An absent `reason` and
/// an empty text field read without refusal, so `plan check` can report them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Handover {
    pub(crate) id: String,
    pub(crate) reason: Option<HandoverReason>,
    pub(crate) action: String,
    pub(crate) when: String,
    pub(crate) done_when: String,
    pub(crate) source_task: u32,
    pub(crate) done: bool,
    /// Task ids that may not launch until this handover is done.
    pub(crate) blocks: Vec<u32>,
    /// A read-only command the orchestrator runs, exiting 0 once the input
    /// is in place. Never holds a secret's value: the store is committed.
    pub(crate) ready_check: String,
    /// What was observed when the handover was marked done.
    pub(crate) note: String,
}

/// One worker's run note, read into the store; upserted on `(task, run_id)`.
/// `status`, `tangential.kind` and `handover.reason` are copied from the note
/// as written, so they are free strings rather than vocabularies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Attempt {
    pub(crate) task: u32,
    pub(crate) run_id: String,
    pub(crate) milestone: String,
    pub(crate) status: String,
    pub(crate) summary: String,
    pub(crate) block: NoteBlock,
    pub(crate) files_touched: Vec<String>,
    pub(crate) deviations: Vec<Deviation>,
    pub(crate) tangential: Vec<Tangential>,
    pub(crate) checks: Vec<CheckRun>,
    /// The sources the worker verified; omitted from the TOML while empty.
    pub(crate) sources: Vec<Source>,
    /// The interface parts or patterns the worker made that the project had
    /// none of; omitted from the TOML while empty.
    pub(crate) new_patterns: Vec<String>,
    /// What later work can call; omitted from the TOML while empty.
    pub(crate) provides: Vec<Provides>,
    /// What the worker looked for before writing; omitted from the TOML while
    /// empty.
    pub(crate) reuse: Vec<Reuse>,
    /// Omitted from the TOML while `None`.
    pub(crate) handover: Option<ProposedHandover>,
    /// What `plan run notes` found wrong with the note; omitted while `""`.
    pub(crate) problem: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Deviation {
    pub(crate) what: String,
    pub(crate) why: String,
    /// The suggested means departed from, `""` when none.
    pub(crate) means: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Tangential {
    pub(crate) kind: String,
    pub(crate) area: String,
    pub(crate) summary: String,
    pub(crate) why: String,
    /// What would fix it, `""` when the note gave none.
    pub(crate) proposal: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckRun {
    pub(crate) command: String,
    pub(crate) result: CheckResult,
}

/// One outside fact a worker verified, with where it came from. The note
/// parser enforces `claim` and one of `url` or `query`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Source {
    pub(crate) url: String,
    pub(crate) query: String,
    pub(crate) claim: String,
    pub(crate) how_verified: String,
    pub(crate) fetched_at: Datetime,
    /// The library, API or platform version the claim holds for, `""` when none.
    pub(crate) version: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Provides {
    /// What later work can call, or the heading of a rule.
    pub(crate) symbol: String,
    pub(crate) path: String,
    /// The note's and the store's `use`.
    pub(crate) usage: String,
    /// What an existing user of it sees differently, `""` for nothing.
    pub(crate) changed: String,
    /// The concern of an `(owns: <concern>)` file note that it answers; omitted
    /// from the TOML while `""`.
    pub(crate) owns: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Reuse {
    pub(crate) need: String,
    /// `""` when the search found nothing.
    pub(crate) found: String,
    pub(crate) did: ReuseDid,
    /// With `copied`, why the original could not be used.
    pub(crate) why: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProposedHandover {
    pub(crate) reason: String,
    pub(crate) action: String,
    pub(crate) when: String,
    pub(crate) done_when: String,
}

/// One run of a milestone's gate, keyed on `(milestone, round, seq)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GateRound {
    pub(crate) milestone: String,
    /// 0 for the first gate run, n for the run after fix round n.
    pub(crate) round: u32,
    /// 1 for the round's first gate run, one more for each later run of it.
    pub(crate) seq: u32,
    pub(crate) at: Datetime,
    /// An absent key reads as `Full`, and `Full` is never written.
    pub(crate) scope: GateScope,
    pub(crate) outcome: GateOutcome,
    pub(crate) commands: Vec<GateCommand>,
    /// Digests of the milestone's files on a failing run, so a later round
    /// can tell a whitespace-only change. Omitted from the TOML while empty.
    pub(crate) tree: Vec<TreeEntry>,
    /// Every failing command has tier `task` or `cheap`. Written only when true.
    pub(crate) pre_gate: bool,
}

/// One path's digests; both read `"deleted"` for a path that did not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TreeEntry {
    pub(crate) path: String,
    /// SHA-256 of the file's bytes.
    pub(crate) raw: String,
    /// SHA-256 of the file's bytes with every ASCII whitespace byte removed.
    pub(crate) stripped: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GateCommand {
    pub(crate) command: String,
    pub(crate) outcome: CommandOutcome,
    /// Omitted from the TOML while `None`: the agent reported no exit code.
    pub(crate) exit: Option<i64>,
    pub(crate) duration_s: u64,
    pub(crate) summary: String,
    pub(crate) failed_ids: Vec<String>,
    /// `""` when no log was kept.
    pub(crate) log: String,
    /// A rerun at the milestone's base has settled the command. Written only
    /// when true.
    pub(crate) base_checked: bool,
    /// The subset of `failed_ids` that also failed at base; omitted while empty.
    pub(crate) base_failed_ids: Vec<String>,
    /// A whole-command base rerun failed. Written only when true.
    pub(crate) base_whole_failed: bool,
    /// `accept:<task>:<n>` for a proof's row; omitted while empty.
    pub(crate) source: String,
    /// The gate list's tier for the command; omitted while empty.
    pub(crate) tier: String,
    /// `skip` when the command names only target paths new in the working
    /// tree, or its log names only repo paths new there, so it gets no base
    /// rerun; omitted while empty.
    pub(crate) base: String,
    /// [`HELD_JUDGEMENT`] on the `not_run` row of a command held out of a
    /// full run by judgement; omitted while empty.
    pub(crate) held: String,
    /// A proof's `not_run` row whose covering gate finished pass or flaky
    /// but could not judge it, so the gate's standing owes it. Written only
    /// when true.
    pub(crate) unjudged: bool,
}

/// The `held` mark of a command held out of a full run by judgement.
pub(crate) const HELD_JUDGEMENT: &str = "judgement";

/// What one orchestrator invocation left for a person; each invocation appends one,
/// and a re-record replaces the newest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) at: Datetime,
    pub(crate) milestone: String,
    pub(crate) why: String,
    pub(crate) entries: Vec<ReportEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ReportEntry {
    pub(crate) kind: ReportKind,
    /// 0 when the entry names no task.
    pub(crate) task: u32,
    pub(crate) text: String,
    /// An audited command's short ref, `<agent>:<8 hex>`, which an override
    /// row may name instead of the text. Omitted from the TOML while empty.
    pub(crate) r#ref: String,
    /// A repo-relative path the entry points at, `""` when none.
    pub(crate) path: String,
    /// False for a line that only informs. An absent key reads as true.
    pub(crate) needs_person: bool,
}

/// The user's acceptance of a failed visual round, keyed on
/// `(milestone, round)`: the states and look criteria waived and the backlog
/// item that follows the waiver up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct VisualAccept {
    pub(crate) milestone: String,
    pub(crate) round: u32,
    pub(crate) at: Datetime,
    pub(crate) why: String,
    pub(crate) states: Vec<String>,
    pub(crate) looks: Vec<WaivedLook>,
    pub(crate) defects: Vec<WaivedDefect>,
    pub(crate) backlog: String,
}

/// A `run_by = "look"` accept entry, by its 0-based index in the task's spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WaivedLook {
    pub(crate) task: u32,
    pub(crate) accept: u32,
}

/// One defect the inspector reported and the user accepted; `state` is one of
/// its record's `states`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WaivedDefect {
    pub(crate) state: String,
    pub(crate) class: String,
    pub(crate) location: String,
    pub(crate) detail: String,
    pub(crate) note: String,
}

/// The user's settling of a gate round left red, keyed on `(milestone, round)`
/// and, for `base`, on `kind` too: the commands and failed ids it waives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GateAccept {
    pub(crate) milestone: String,
    pub(crate) round: u32,
    pub(crate) at: Datetime,
    pub(crate) kind: GateAcceptKind,
    pub(crate) why: String,
    /// The follow-up backlog item; `""` on an `extra-round`.
    pub(crate) backlog: String,
    pub(crate) commands: Vec<AcceptedCommand>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AcceptedCommand {
    pub(crate) command: String,
    pub(crate) failed_ids: Vec<String>,
}

impl Default for PlanStore {
    fn default() -> Self {
        Self {
            schema_version: BASE_SCHEMA_VERSION,
            last_updated: None,
            binding: Binding::default(),
            id_high_water: BTreeMap::new(),
            decisions: Vec::new(),
            contracts: Vec::new(),
            approvals: Vec::new(),
            runs: Vec::new(),
            handovers: Vec::new(),
            attempts: Vec::new(),
            gate_rounds: Vec::new(),
            reports: Vec::new(),
            requests: Vec::new(),
            visual_accepts: Vec::new(),
            gate_accepts: Vec::new(),
            looks: Vec::new(),
            duplicates: Vec::new(),
        }
    }
}

impl PlanStore {
    /// The last attempt in store order that records `task`.
    pub(crate) fn latest_attempt(&self, task: u32) -> Option<&Attempt> {
        self.attempts.iter().rfind(|attempt| attempt.task == task)
    }

    /// The stamp a write gives this store.
    pub(crate) fn write_version(&self) -> i64 {
        if self
            .duplicates
            .iter()
            .flat_map(|check| &check.found)
            .any(|duplicate| duplicate.own.is_some())
        {
            OWN_COPY_SCHEMA_VERSION
        } else if self.holds_accept_entry_changes() {
            ACCEPT_ENTRY_SCHEMA_VERSION
        } else if self
            .attempts
            .iter()
            .flat_map(|a| &a.provides)
            .any(|p| !p.owns.is_empty())
        {
            OWNS_SCHEMA_VERSION
        } else if !self.duplicates.is_empty() {
            DUPLICATES_SCHEMA_VERSION
        } else if self
            .attempts
            .iter()
            .any(|a| !a.provides.is_empty() || !a.reuse.is_empty())
        {
            BUILT_SCHEMA_VERSION
        } else if !self.looks.is_empty() {
            LOOK_SCHEMA_VERSION
        } else if self.holds_held_shapes() {
            HELD_SCHEMA_VERSION
        } else if self.holds_proof_shapes() {
            PROOF_SCHEMA_VERSION
        } else if self.holds_schema_8_shapes() {
            NARROW_SCHEMA_VERSION
        } else if self.holds_gate_accept_shapes() {
            GATE_ACCEPT_SCHEMA_VERSION
        } else if !self.visual_accepts.is_empty() {
            VISUAL_ACCEPT_SCHEMA_VERSION
        } else if !self.requests.is_empty() {
            REQUEST_SCHEMA_VERSION
        } else if self.decisions.iter().any(|d| d.class.is_some()) {
            CLASS_SCHEMA_VERSION
        } else if self.attempts.is_empty() && self.gate_rounds.is_empty() && self.reports.is_empty()
        {
            BASE_SCHEMA_VERSION
        } else {
            RUN_RECORDS_SCHEMA_VERSION
        }
    }

    /// Whether any key a schema 9 binary would drop is written.
    pub(crate) fn holds_held_shapes(&self) -> bool {
        self.gate_rounds.iter().any(|round| {
            round
                .commands
                .iter()
                .any(|c| !c.held.is_empty() || c.unjudged)
        })
    }

    /// Whether any key or outcome a schema 8 binary would drop or refuse is written.
    pub(crate) fn holds_proof_shapes(&self) -> bool {
        self.gate_rounds.iter().any(|round| {
            round.pre_gate
                || round.commands.iter().any(|c| {
                    c.outcome == CommandOutcome::NotRun
                        || !c.source.is_empty()
                        || !c.tier.is_empty()
                        || !c.base.is_empty()
                })
        })
    }

    /// Whether any key a schema 7 binary would drop is written.
    pub(crate) fn holds_schema_8_shapes(&self) -> bool {
        self.gate_rounds
            .iter()
            .any(|round| round.scope == GateScope::Narrow)
            || self
                .requests
                .iter()
                .any(|request| !request.writes.is_empty())
    }

    /// Whether any key a schema 6 binary would drop is written: every key
    /// counts, not only `base_checked`, since each is written on its own.
    pub(crate) fn holds_gate_accept_shapes(&self) -> bool {
        !self.gate_accepts.is_empty()
            || self.approvals.iter().any(|a| !a.delta_waiver.is_empty())
            || self
                .handovers
                .iter()
                .any(|h| !h.blocks.is_empty() || !h.ready_check.is_empty() || !h.note.is_empty())
            || self.attempts.iter().any(|a| !a.sources.is_empty())
            || self.gate_rounds.iter().any(|round| {
                !round.tree.is_empty()
                    || round.commands.iter().any(|c| {
                        c.base_checked || c.base_whole_failed || !c.base_failed_ids.is_empty()
                    })
            })
    }

    /// One past the highest number `kind`'s rows carry or its prefix has ever
    /// been assigned, raising the mark so that the id outlives its row.
    pub(crate) fn mint_id(&mut self, kind: RecordKind) -> String {
        let prefix = kind.prefix();
        let ids: Vec<&str> = match kind {
            RecordKind::Decision => self.decisions.iter().map(|r| r.id.as_str()).collect(),
            RecordKind::Contract => self.contracts.iter().map(|r| r.id.as_str()).collect(),
            RecordKind::Handover => self.handovers.iter().map(|r| r.id.as_str()).collect(),
        };
        let top = ids
            .iter()
            .filter_map(|id| id.strip_prefix(prefix)?.parse::<u64>().ok())
            .max()
            .unwrap_or(0);
        let mark = self.id_high_water.get(prefix).copied().unwrap_or(0);
        let next = top.max(mark).saturating_add(1);
        self.id_high_water.insert(prefix.to_string(), next);
        format!("{prefix}{next}")
    }
}

pub(crate) fn from_toml(doc: &TomlValue) -> Result<PlanStore> {
    let root = doc
        .as_table()
        .ok_or_else(|| anyhow!("plan store root is not a table"))?;

    let schema_version = root
        .get("schema_version")
        .and_then(TomlValue::as_integer)
        .unwrap_or(BASE_SCHEMA_VERSION);
    // A newer store holds keys this shape drops, so a write from this binary
    // would lose them silently.
    if schema_version > SCHEMA_VERSION {
        return Err(anyhow!(
            "plan store schema_version {schema_version} is newer than the supported \
             {SCHEMA_VERSION} — upgrade tomlctl to read this store"
        ));
    }

    Ok(PlanStore {
        schema_version,
        last_updated: root.get(LAST_UPDATED).and_then(as_datetime),
        binding: match root.get("binding") {
            Some(value) => binding_from_toml(value)?,
            None => Binding::default(),
        },
        id_high_water: id_high_water_from_toml(root),
        decisions: records(root, "decision", decision_from_toml)?,
        contracts: records(root, "contract", contract_from_toml)?,
        approvals: records(root, "approval", approval_from_toml)?,
        runs: records(root, "run", run_from_toml)?,
        handovers: records(root, "handover", handover_from_toml)?,
        attempts: records(root, "attempt", attempt_from_toml)?,
        gate_rounds: records(root, "gate_round", gate_round_from_toml)?,
        reports: records(root, "report", report_from_toml)?,
        requests: records(root, "request", request_from_toml)?,
        visual_accepts: records(root, "visual_accept", visual_accept_from_toml)?,
        gate_accepts: records(root, "gate_accept", gate_accept_from_toml)?,
        looks: records(root, "look", look_from_toml)?,
        duplicates: records(root, "duplicates", duplicate_check_from_toml)?,
    })
}

pub(crate) fn to_toml(store: &PlanStore) -> TomlValue {
    let PlanStore {
        schema_version: _,
        last_updated,
        binding,
        id_high_water,
        decisions,
        contracts,
        approvals,
        runs,
        handovers,
        attempts,
        gate_rounds,
        reports,
        requests,
        visual_accepts,
        gate_accepts,
        looks,
        duplicates,
    } = store;

    let mut root = Table::new();
    root.insert(
        "schema_version".to_string(),
        TomlValue::Integer(store.write_version()),
    );
    if let Some(date) = last_updated {
        root.insert(LAST_UPDATED.to_string(), TomlValue::Datetime(*date));
    }
    if !binding.is_empty() {
        root.insert("binding".to_string(), binding_to_toml(binding));
    }
    if !id_high_water.is_empty() {
        root.insert(
            "id_high_water".to_string(),
            id_high_water_to_toml(id_high_water),
        );
    }
    insert_records(&mut root, "decision", decisions, decision_to_toml);
    insert_records(&mut root, "contract", contracts, contract_to_toml);
    insert_records(&mut root, "approval", approvals, approval_to_toml);
    insert_records(&mut root, "run", runs, run_to_toml);
    insert_records(&mut root, "handover", handovers, handover_to_toml);
    insert_records(&mut root, "attempt", attempts, attempt_to_toml);
    insert_records(&mut root, "gate_round", gate_rounds, gate_round_to_toml);
    insert_records(&mut root, "report", reports, report_to_toml);
    insert_records(&mut root, "request", requests, request_to_toml);
    insert_records(
        &mut root,
        "visual_accept",
        visual_accepts,
        visual_accept_to_toml,
    );
    insert_records(&mut root, "gate_accept", gate_accepts, gate_accept_to_toml);
    insert_records(&mut root, "look", looks, look_to_toml);
    insert_records(&mut root, "duplicates", duplicates, duplicate_check_to_toml);
    TomlValue::Table(root)
}

pub(super) fn records<T>(
    root: &Table,
    key: &str,
    parse: impl Fn(&Table, &str) -> Result<T>,
) -> Result<Vec<T>> {
    let Some(raw) = root.get(key) else {
        return Ok(Vec::new());
    };
    let rows = raw
        .as_array()
        .ok_or_else(|| anyhow!("`{key}` is not an array of tables"))?;
    rows.iter()
        .enumerate()
        .map(|(index, value)| {
            let context = format!("{key}[{index}]");
            let table = value
                .as_table()
                .ok_or_else(|| anyhow!("{context} is not a table"))?;
            parse(table, &context)
        })
        .collect()
}

pub(super) fn insert_records<T>(
    root: &mut Table,
    key: &str,
    rows: &[T],
    render: impl Fn(&T) -> TomlValue,
) {
    if !rows.is_empty() {
        root.insert(
            key.to_string(),
            TomlValue::Array(rows.iter().map(render).collect()),
        );
    }
}

fn binding_from_toml(value: &TomlValue) -> Result<Binding> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("`binding` is not a table"))?;
    Ok(Binding {
        branch: str_or(table, "branch"),
        scope: str_array(table, "scope"),
    })
}

fn binding_to_toml(binding: &Binding) -> TomlValue {
    let Binding { branch, scope } = binding;
    let mut table = Table::new();
    table.insert("branch".to_string(), TomlValue::String(branch.clone()));
    table.insert("scope".to_string(), str_arr_value(scope));
    TomlValue::Table(table)
}

/// A mark that is not a non-negative integer reads as absent, matching how the
/// `items` verbs read this table.
fn id_high_water_from_toml(root: &Table) -> BTreeMap<String, u64> {
    root.get("id_high_water")
        .and_then(TomlValue::as_table)
        .map(|table| {
            table
                .iter()
                .filter_map(|(prefix, mark)| {
                    let mark = u64::try_from(mark.as_integer()?).ok()?;
                    Some((prefix.clone(), mark))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn id_high_water_to_toml(marks: &BTreeMap<String, u64>) -> TomlValue {
    let mut table = Table::new();
    for (prefix, mark) in marks {
        table.insert(
            prefix.clone(),
            TomlValue::Integer(i64::try_from(*mark).unwrap_or(i64::MAX)),
        );
    }
    TomlValue::Table(table)
}

fn decision_from_toml(table: &Table, context: &str) -> Result<Decision> {
    let id = required_str(table, "id", context)?;
    let context = format!("decision {id}");
    let class: Option<DecisionClass> = match table.get("class") {
        None => None,
        Some(_) => Some(vocab(table, "class", &context)?),
    };
    Ok(Decision {
        decision: lf(&str_or(table, "decision")),
        why: lf(&str_or(table, "why")),
        provenance: vocab(table, "provenance", &context)?,
        door: vocab(table, "door", &context)?,
        class,
        binds: str_array(table, "binds"),
        rejected: rejected_from_toml(table, &context)?,
        evidence: lf(&str_or(table, "evidence")),
        if_false: lf(&str_or(table, "if_false")),
        revisit_if: lf(&str_or(table, "revisit_if")),
        check: str_or(table, "check"),
        surfaced: bool_or_false(table, "surfaced", &context)?,
        vetoed: bool_or_false(table, "vetoed", &context)?,
        id,
    })
}

fn decision_to_toml(decision: &Decision) -> TomlValue {
    let Decision {
        id,
        decision,
        why,
        provenance,
        door,
        class,
        binds,
        rejected,
        evidence,
        if_false,
        revisit_if,
        check,
        surfaced,
        vetoed,
    } = decision;
    let mut table = Table::new();
    table.insert("id".to_string(), TomlValue::String(id.clone()));
    table.insert("decision".to_string(), TomlValue::String(lf(decision)));
    table.insert("why".to_string(), TomlValue::String(lf(why)));
    table.insert(
        "provenance".to_string(),
        TomlValue::String(provenance.as_str().to_string()),
    );
    table.insert(
        "door".to_string(),
        TomlValue::String(door.as_str().to_string()),
    );
    if let Some(class) = class {
        table.insert(
            "class".to_string(),
            TomlValue::String(class.as_str().to_string()),
        );
    }
    table.insert("binds".to_string(), str_arr_value(binds));
    table.insert(
        "rejected".to_string(),
        TomlValue::Array(rejected.iter().map(rejected_to_toml).collect()),
    );
    table.insert("evidence".to_string(), TomlValue::String(lf(evidence)));
    table.insert("if_false".to_string(), TomlValue::String(lf(if_false)));
    table.insert("revisit_if".to_string(), TomlValue::String(lf(revisit_if)));
    table.insert("check".to_string(), TomlValue::String(check.clone()));
    table.insert("surfaced".to_string(), TomlValue::Boolean(*surfaced));
    table.insert("vetoed".to_string(), TomlValue::Boolean(*vetoed));
    TomlValue::Table(table)
}

fn rejected_from_toml(table: &Table, context: &str) -> Result<Vec<Rejected>> {
    let Some(raw) = table.get("rejected") else {
        return Ok(Vec::new());
    };
    let entries = raw
        .as_array()
        .ok_or_else(|| anyhow!("{context}: `rejected` is not an array"))?;
    entries
        .iter()
        .map(|entry| {
            let entry = entry.as_table().ok_or_else(|| {
                anyhow!("{context}: `rejected` holds a non-table entry `{entry}`")
            })?;
            Ok(Rejected {
                option: lf(&str_or(entry, "option")),
                because: lf(&str_or(entry, "because")),
            })
        })
        .collect()
}

fn rejected_to_toml(entry: &Rejected) -> TomlValue {
    let Rejected { option, because } = entry;
    let mut table = Table::new();
    table.insert("option".to_string(), TomlValue::String(lf(option)));
    table.insert("because".to_string(), TomlValue::String(lf(because)));
    TomlValue::Table(table)
}

fn contract_from_toml(table: &Table, context: &str) -> Result<Contract> {
    let id = required_str(table, "id", context)?;
    let context = format!("contract {id}");
    Ok(Contract {
        kind: vocab(table, "kind", &context)?,
        claim: lf(&str_or(table, "claim")),
        check: str_or(table, "check"),
        tasks: id_array(table, "tasks", &context)?,
        provides: lf(&str_or(table, "provides")),
        consumes: lf(&str_or(table, "consumes")),
        id,
    })
}

fn contract_to_toml(contract: &Contract) -> TomlValue {
    let Contract {
        id,
        kind,
        claim,
        check,
        tasks,
        provides,
        consumes,
    } = contract;
    let mut table = Table::new();
    table.insert("id".to_string(), TomlValue::String(id.clone()));
    table.insert(
        "kind".to_string(),
        TomlValue::String(kind.as_str().to_string()),
    );
    table.insert("claim".to_string(), TomlValue::String(lf(claim)));
    table.insert("check".to_string(), TomlValue::String(check.clone()));
    table.insert(
        "tasks".to_string(),
        TomlValue::Array(
            tasks
                .iter()
                .map(|id| TomlValue::Integer(i64::from(*id)))
                .collect(),
        ),
    );
    table.insert("provides".to_string(), TomlValue::String(lf(provides)));
    table.insert("consumes".to_string(), TomlValue::String(lf(consumes)));
    TomlValue::Table(table)
}

fn approval_from_toml(table: &Table, context: &str) -> Result<Approval> {
    let commit = required_str(table, "commit", context)?;
    Ok(Approval {
        at: required_datetime(table, "at", context)?,
        brief_sha256: str_or(table, "brief_sha256"),
        by: str_or(table, "by"),
        review: vocab(table, "review", context)?,
        reason: lf(&str_or(table, "reason")),
        delta_waiver: lf(&str_or(table, "delta_waiver")),
        commit,
    })
}

fn approval_to_toml(approval: &Approval) -> TomlValue {
    let Approval {
        commit,
        at,
        brief_sha256,
        by,
        review,
        reason,
        delta_waiver,
    } = approval;
    let mut table = Table::new();
    table.insert("commit".to_string(), TomlValue::String(commit.clone()));
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    table.insert(
        "brief_sha256".to_string(),
        TomlValue::String(brief_sha256.clone()),
    );
    table.insert("by".to_string(), TomlValue::String(by.clone()));
    table.insert(
        "review".to_string(),
        TomlValue::String(review.as_str().to_string()),
    );
    table.insert("reason".to_string(), TomlValue::String(lf(reason)));
    if !delta_waiver.is_empty() {
        table.insert(
            "delta_waiver".to_string(),
            TomlValue::String(lf(delta_waiver)),
        );
    }
    TomlValue::Table(table)
}

fn run_from_toml(table: &Table, context: &str) -> Result<Run> {
    Ok(Run {
        step: required_str(table, "step", context)?,
        workflow: str_or(table, "workflow"),
        args_hash: str_or(table, "args_hash"),
        run_id: str_or(table, "run_id"),
        session: str_or(table, "session"),
        started: required_datetime(table, "started", context)?,
        finished: match table.get("finished") {
            None => None,
            Some(TomlValue::String(raw)) if raw.is_empty() => None,
            Some(raw) => Some(
                as_datetime(raw)
                    .ok_or_else(|| anyhow!("{context}: `finished` is not a datetime: `{raw}`"))?,
            ),
        },
        skip_reason: lf(&str_or(table, "skip_reason")),
        outcome: match table.get("outcome") {
            None => None,
            Some(_) => Some(vocab(table, "outcome", context)?),
        },
        reason: lf(&str_or(table, "reason")),
        tasks: id_array(table, "tasks", context)?,
        store_digest: match table.get("store_digest") {
            None => BTreeMap::new(),
            Some(TomlValue::Table(digest)) => digest
                .iter()
                .map(|(section, hex)| match hex {
                    TomlValue::String(hex) => Ok((section.clone(), hex.clone())),
                    _ => Err(anyhow!(
                        "{context}: `store_digest.{section}` is not a string"
                    )),
                })
                .collect::<Result<_>>()?,
            Some(_) => return Err(anyhow!("{context}: `store_digest` is not a table")),
        },
        digest_at: match table.get("digest_at") {
            None => None,
            Some(raw) => Some(
                as_datetime(raw)
                    .ok_or_else(|| anyhow!("{context}: `digest_at` is not a datetime: `{raw}`"))?,
            ),
        },
    })
}

fn run_to_toml(run: &Run) -> TomlValue {
    let Run {
        step,
        workflow,
        args_hash,
        run_id,
        session,
        started,
        finished,
        skip_reason,
        outcome,
        reason,
        tasks,
        store_digest,
        digest_at,
    } = run;
    let mut table = Table::new();
    table.insert("step".to_string(), TomlValue::String(step.clone()));
    if !workflow.is_empty() {
        table.insert("workflow".to_string(), TomlValue::String(workflow.clone()));
    }
    if !args_hash.is_empty() {
        table.insert(
            "args_hash".to_string(),
            TomlValue::String(args_hash.clone()),
        );
    }
    table.insert("run_id".to_string(), TomlValue::String(run_id.clone()));
    if !session.is_empty() {
        table.insert("session".to_string(), TomlValue::String(session.clone()));
    }
    table.insert("started".to_string(), TomlValue::Datetime(*started));
    table.insert(
        "finished".to_string(),
        match finished {
            Some(at) => TomlValue::Datetime(*at),
            None => TomlValue::String(String::new()),
        },
    );
    table.insert(
        "skip_reason".to_string(),
        TomlValue::String(lf(skip_reason)),
    );
    if let Some(outcome) = outcome {
        table.insert(
            "outcome".to_string(),
            TomlValue::String(outcome.as_str().to_string()),
        );
    }
    if !reason.is_empty() {
        table.insert("reason".to_string(), TomlValue::String(lf(reason)));
    }
    if !tasks.is_empty() {
        table.insert(
            "tasks".to_string(),
            TomlValue::Array(
                tasks
                    .iter()
                    .map(|id| TomlValue::Integer(i64::from(*id)))
                    .collect(),
            ),
        );
    }
    if !store_digest.is_empty() {
        table.insert(
            "store_digest".to_string(),
            TomlValue::Table(
                store_digest
                    .iter()
                    .map(|(section, hex)| (section.clone(), TomlValue::String(hex.clone())))
                    .collect(),
            ),
        );
    }
    if let Some(at) = digest_at {
        table.insert("digest_at".to_string(), TomlValue::Datetime(*at));
    }
    TomlValue::Table(table)
}

fn handover_from_toml(table: &Table, context: &str) -> Result<Handover> {
    let id = required_str(table, "id", context)?;
    let context = format!("handover {id}");
    let source_task = table
        .get("source_task")
        .and_then(TomlValue::as_integer)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| anyhow!("{context} has no non-negative integer `source_task`"))?;
    Ok(Handover {
        reason: match table.get("reason") {
            None => None,
            Some(TomlValue::String(raw)) if raw.is_empty() => None,
            Some(_) => Some(vocab(table, "reason", &context)?),
        },
        action: lf(&str_or(table, "action")),
        when: lf(&str_or(table, "when")),
        done_when: lf(&str_or(table, "done_when")),
        source_task,
        done: bool_or_false(table, "done", &context)?,
        blocks: id_array(table, "blocks", &context)?,
        ready_check: str_or(table, "ready_check"),
        note: lf(&str_or(table, "note")),
        id,
    })
}

fn handover_to_toml(handover: &Handover) -> TomlValue {
    let Handover {
        id,
        reason,
        action,
        when,
        done_when,
        source_task,
        done,
        blocks,
        ready_check,
        note,
    } = handover;
    let mut table = Table::new();
    table.insert("id".to_string(), TomlValue::String(id.clone()));
    if let Some(reason) = reason {
        table.insert(
            "reason".to_string(),
            TomlValue::String(reason.as_str().to_string()),
        );
    }
    for (key, text) in [("action", action), ("when", when), ("done_when", done_when)] {
        if !text.is_empty() {
            table.insert(key.to_string(), TomlValue::String(lf(text)));
        }
    }
    table.insert(
        "source_task".to_string(),
        TomlValue::Integer(i64::from(*source_task)),
    );
    table.insert("done".to_string(), TomlValue::Boolean(*done));
    if !blocks.is_empty() {
        table.insert("blocks".to_string(), id_array_value(blocks));
    }
    if !ready_check.is_empty() {
        table.insert(
            "ready_check".to_string(),
            TomlValue::String(ready_check.clone()),
        );
    }
    if !note.is_empty() {
        table.insert("note".to_string(), TomlValue::String(lf(note)));
    }
    TomlValue::Table(table)
}

pub(super) fn id_array_value(ids: &[u32]) -> TomlValue {
    TomlValue::Array(
        ids.iter()
            .map(|id| TomlValue::Integer(i64::from(*id)))
            .collect(),
    )
}

fn attempt_from_toml(table: &Table, context: &str) -> Result<Attempt> {
    let task = required_u32(table, "task", context)?;
    let context = format!("attempt for task {task}");
    Ok(Attempt {
        task,
        run_id: str_or(table, "run_id"),
        milestone: str_or(table, "milestone"),
        status: str_or(table, "status"),
        summary: lf(&str_or(table, "summary")),
        block: vocab(table, "block", &context)?,
        files_touched: str_array(table, "files_touched"),
        deviations: nested(table, "deviations", &context, |entry, _| {
            Ok(Deviation {
                what: lf(&str_or(entry, "what")),
                why: lf(&str_or(entry, "why")),
                means: lf(&str_or(entry, "means")),
            })
        })?,
        tangential: nested(table, "tangential", &context, |entry, _| {
            Ok(Tangential {
                kind: str_or(entry, "kind"),
                area: str_or(entry, "area"),
                summary: lf(&str_or(entry, "summary")),
                why: lf(&str_or(entry, "why")),
                proposal: lf(&str_or(entry, "proposal")),
            })
        })?,
        checks: nested(table, "checks", &context, |entry, context| {
            Ok(CheckRun {
                command: str_or(entry, "command"),
                result: vocab(entry, "result", context)?,
            })
        })?,
        sources: nested(table, "sources", &context, |entry, context| {
            Ok(Source {
                url: str_or(entry, "url"),
                query: lf(&str_or(entry, "query")),
                claim: lf(&str_or(entry, "claim")),
                how_verified: lf(&str_or(entry, "how_verified")),
                fetched_at: required_datetime(entry, "fetched_at", context)?,
                version: str_or(entry, "version"),
            })
        })?,
        new_patterns: str_array(table, "new_patterns"),
        provides: nested(table, "provides", &context, |entry, _| {
            Ok(Provides {
                symbol: str_or(entry, "symbol"),
                path: str_or(entry, "path"),
                usage: lf(&str_or(entry, "use")),
                changed: lf(&str_or(entry, "changed")),
                owns: lf(&str_or(entry, "owns")),
            })
        })?,
        reuse: nested(table, "reuse", &context, |entry, context| {
            Ok(Reuse {
                need: lf(&str_or(entry, "need")),
                found: lf(&str_or(entry, "found")),
                did: vocab(entry, "did", context)?,
                why: lf(&str_or(entry, "why")),
            })
        })?,
        handover: match table.get("handover") {
            None => None,
            Some(TomlValue::Table(entry)) => Some(ProposedHandover {
                reason: str_or(entry, "reason"),
                action: lf(&str_or(entry, "action")),
                when: lf(&str_or(entry, "when")),
                done_when: lf(&str_or(entry, "done_when")),
            }),
            Some(_) => return Err(anyhow!("{context}: `handover` is not a table")),
        },
        problem: lf(&str_or(table, "problem")),
    })
}

fn attempt_to_toml(attempt: &Attempt) -> TomlValue {
    let Attempt {
        task,
        run_id,
        milestone,
        status,
        summary,
        block,
        files_touched,
        deviations,
        tangential,
        checks,
        sources,
        new_patterns,
        provides,
        reuse,
        handover,
        problem,
    } = attempt;
    let mut table = Table::new();
    table.insert("task".to_string(), TomlValue::Integer(i64::from(*task)));
    table.insert("run_id".to_string(), TomlValue::String(run_id.clone()));
    table.insert(
        "milestone".to_string(),
        TomlValue::String(milestone.clone()),
    );
    table.insert("status".to_string(), TomlValue::String(status.clone()));
    table.insert("summary".to_string(), TomlValue::String(lf(summary)));
    table.insert(
        "block".to_string(),
        TomlValue::String(block.as_str().to_string()),
    );
    table.insert("files_touched".to_string(), str_arr_value(files_touched));
    table.insert(
        "deviations".to_string(),
        TomlValue::Array(
            deviations
                .iter()
                .map(|Deviation { what, why, means }| {
                    text_table(&[("what", what), ("why", why), ("means", means)])
                })
                .collect(),
        ),
    );
    table.insert(
        "tangential".to_string(),
        TomlValue::Array(
            tangential
                .iter()
                .map(
                    |Tangential {
                         kind,
                         area,
                         summary,
                         why,
                         proposal,
                     }| {
                        let mut fields = vec![
                            ("kind", kind),
                            ("area", area),
                            ("summary", summary),
                            ("why", why),
                        ];
                        if !proposal.is_empty() {
                            fields.push(("proposal", proposal));
                        }
                        text_table(&fields)
                    },
                )
                .collect(),
        ),
    );
    table.insert(
        "checks".to_string(),
        TomlValue::Array(
            checks
                .iter()
                .map(|CheckRun { command, result }| {
                    let mut entry = Table::new();
                    entry.insert("command".to_string(), TomlValue::String(command.clone()));
                    entry.insert(
                        "result".to_string(),
                        TomlValue::String(result.as_str().to_string()),
                    );
                    TomlValue::Table(entry)
                })
                .collect(),
        ),
    );
    insert_records(&mut table, "sources", sources, source_to_toml);
    if !new_patterns.is_empty() {
        table.insert("new_patterns".to_string(), str_arr_value(new_patterns));
    }
    insert_records(&mut table, "provides", provides, |p| {
        let mut fields = vec![
            ("symbol", &p.symbol),
            ("path", &p.path),
            ("use", &p.usage),
            ("changed", &p.changed),
        ];
        if !p.owns.is_empty() {
            fields.push(("owns", &p.owns));
        }
        text_table(&fields)
    });
    insert_records(&mut table, "reuse", reuse, |r| {
        let did = r.did.as_str().to_string();
        text_table(&[
            ("need", &r.need),
            ("found", &r.found),
            ("did", &did),
            ("why", &r.why),
        ])
    });
    if !problem.is_empty() {
        table.insert("problem".to_string(), TomlValue::String(lf(problem)));
    }
    if let Some(ProposedHandover {
        reason,
        action,
        when,
        done_when,
    }) = handover
    {
        table.insert(
            "handover".to_string(),
            text_table(&[
                ("reason", reason),
                ("action", action),
                ("when", when),
                ("done_when", done_when),
            ]),
        );
    }
    TomlValue::Table(table)
}

fn source_to_toml(source: &Source) -> TomlValue {
    let Source {
        url,
        query,
        claim,
        how_verified,
        fetched_at,
        version,
    } = source;
    let mut table = Table::new();
    table.insert("url".to_string(), TomlValue::String(url.clone()));
    table.insert("query".to_string(), TomlValue::String(lf(query)));
    table.insert("claim".to_string(), TomlValue::String(lf(claim)));
    table.insert(
        "how_verified".to_string(),
        TomlValue::String(lf(how_verified)),
    );
    table.insert("fetched_at".to_string(), TomlValue::Datetime(*fetched_at));
    table.insert("version".to_string(), TomlValue::String(version.clone()));
    TomlValue::Table(table)
}

fn gate_round_from_toml(table: &Table, context: &str) -> Result<GateRound> {
    let milestone = required_str(table, "milestone", context)?;
    let round = required_u32(table, "round", context)?;
    let seq = required_u32(table, "seq", context)?;
    let context = format!("gate_round {milestone} r{round} s{seq}");
    Ok(GateRound {
        at: required_datetime(table, "at", &context)?,
        scope: if table.contains_key("scope") {
            vocab(table, "scope", &context)?
        } else {
            GateScope::Full
        },
        outcome: vocab(table, "outcome", &context)?,
        commands: nested(table, "commands", &context, |entry, context| {
            Ok(GateCommand {
                command: str_or(entry, "command"),
                outcome: vocab(entry, "outcome", context)?,
                exit: match entry.get("exit") {
                    None => None,
                    Some(raw) => Some(
                        raw.as_integer()
                            .ok_or_else(|| anyhow!("{context}: `exit` is not an integer"))?,
                    ),
                },
                duration_s: match entry.get("duration_s") {
                    None => 0,
                    Some(raw) => raw
                        .as_integer()
                        .and_then(|n| u64::try_from(n).ok())
                        .ok_or_else(|| {
                            anyhow!("{context}: `duration_s` is not a non-negative integer")
                        })?,
                },
                summary: lf(&str_or(entry, "summary")),
                failed_ids: str_array(entry, "failed_ids"),
                log: str_or(entry, "log"),
                base_checked: bool_or_false(entry, "base_checked", context)?,
                base_failed_ids: str_array(entry, "base_failed_ids"),
                base_whole_failed: bool_or_false(entry, "base_whole_failed", context)?,
                source: str_or(entry, "source"),
                tier: str_or(entry, "tier"),
                base: str_or(entry, "base"),
                held: str_or(entry, "held"),
                unjudged: bool_or_false(entry, "unjudged", context)?,
            })
        })?,
        tree: nested(table, "tree", &context, |entry, context| {
            Ok(TreeEntry {
                path: required_str(entry, "path", context)?,
                raw: str_or(entry, "raw"),
                stripped: str_or(entry, "stripped"),
            })
        })?,
        pre_gate: bool_or_false(table, "pre_gate", &context)?,
        milestone,
        round,
        seq,
    })
}

fn gate_round_to_toml(gate_round: &GateRound) -> TomlValue {
    let GateRound {
        milestone,
        round,
        seq,
        at,
        scope,
        outcome,
        commands,
        tree,
        pre_gate,
    } = gate_round;
    let mut table = Table::new();
    table.insert(
        "milestone".to_string(),
        TomlValue::String(milestone.clone()),
    );
    table.insert("round".to_string(), TomlValue::Integer(i64::from(*round)));
    table.insert("seq".to_string(), TomlValue::Integer(i64::from(*seq)));
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    if *scope == GateScope::Narrow {
        table.insert(
            "scope".to_string(),
            TomlValue::String(scope.as_str().to_string()),
        );
    }
    table.insert(
        "outcome".to_string(),
        TomlValue::String(outcome.as_str().to_string()),
    );
    if *pre_gate {
        table.insert("pre_gate".to_string(), TomlValue::Boolean(true));
    }
    table.insert(
        "commands".to_string(),
        TomlValue::Array(commands.iter().map(gate_command_to_toml).collect()),
    );
    if !tree.is_empty() {
        table.insert(
            "tree".to_string(),
            TomlValue::Array(
                tree.iter()
                    .map(
                        |TreeEntry {
                             path,
                             raw,
                             stripped,
                         }| {
                            let mut entry = Table::new();
                            entry.insert("path".to_string(), TomlValue::String(path.clone()));
                            entry.insert("raw".to_string(), TomlValue::String(raw.clone()));
                            entry.insert(
                                "stripped".to_string(),
                                TomlValue::String(stripped.clone()),
                            );
                            TomlValue::Table(entry)
                        },
                    )
                    .collect(),
            ),
        );
    }
    TomlValue::Table(table)
}

fn gate_command_to_toml(command: &GateCommand) -> TomlValue {
    let GateCommand {
        command,
        outcome,
        exit,
        duration_s,
        summary,
        failed_ids,
        log,
        base_checked,
        base_failed_ids,
        base_whole_failed,
        source,
        tier,
        base,
        held,
        unjudged,
    } = command;
    let mut table = Table::new();
    table.insert("command".to_string(), TomlValue::String(command.clone()));
    table.insert(
        "outcome".to_string(),
        TomlValue::String(outcome.as_str().to_string()),
    );
    if let Some(exit) = exit {
        table.insert("exit".to_string(), TomlValue::Integer(*exit));
    }
    table.insert(
        "duration_s".to_string(),
        TomlValue::Integer(i64::try_from(*duration_s).unwrap_or(i64::MAX)),
    );
    table.insert("summary".to_string(), TomlValue::String(lf(summary)));
    table.insert("failed_ids".to_string(), str_arr_value(failed_ids));
    table.insert("log".to_string(), TomlValue::String(log.clone()));
    if *base_checked {
        table.insert("base_checked".to_string(), TomlValue::Boolean(true));
    }
    if !base_failed_ids.is_empty() {
        table.insert(
            "base_failed_ids".to_string(),
            str_arr_value(base_failed_ids),
        );
    }
    if *base_whole_failed {
        table.insert("base_whole_failed".to_string(), TomlValue::Boolean(true));
    }
    for (key, value) in [
        ("source", source),
        ("tier", tier),
        ("base", base),
        ("held", held),
    ] {
        if !value.is_empty() {
            table.insert(key.to_string(), TomlValue::String(value.clone()));
        }
    }
    if *unjudged {
        table.insert("unjudged".to_string(), TomlValue::Boolean(true));
    }
    TomlValue::Table(table)
}

fn report_from_toml(table: &Table, context: &str) -> Result<Report> {
    Ok(Report {
        at: required_datetime(table, "at", context)?,
        milestone: str_or(table, "milestone"),
        why: lf(&str_or(table, "why")),
        entries: nested(table, "entries", context, |entry, context| {
            Ok(ReportEntry {
                kind: vocab(entry, "kind", context)?,
                task: match entry.get("task") {
                    None => 0,
                    Some(_) => required_u32(entry, "task", context)?,
                },
                text: lf(&str_or(entry, "text")),
                r#ref: str_or(entry, "ref"),
                path: str_or(entry, "path"),
                needs_person: bool_or(entry, "needs_person", true, context)?,
            })
        })?,
    })
}

fn report_to_toml(report: &Report) -> TomlValue {
    let Report {
        at,
        milestone,
        why,
        entries,
    } = report;
    let mut table = Table::new();
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    table.insert(
        "milestone".to_string(),
        TomlValue::String(milestone.clone()),
    );
    table.insert("why".to_string(), TomlValue::String(lf(why)));
    table.insert(
        "entries".to_string(),
        TomlValue::Array(
            entries
                .iter()
                .map(
                    |ReportEntry {
                         kind,
                         task,
                         text,
                         r#ref,
                         path,
                         needs_person,
                     }| {
                        let mut entry = Table::new();
                        entry.insert(
                            "kind".to_string(),
                            TomlValue::String(kind.as_str().to_string()),
                        );
                        entry.insert("task".to_string(), TomlValue::Integer(i64::from(*task)));
                        entry.insert("text".to_string(), TomlValue::String(lf(text)));
                        if !r#ref.is_empty() {
                            entry.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
                        }
                        entry.insert("path".to_string(), TomlValue::String(path.clone()));
                        entry.insert(
                            "needs_person".to_string(),
                            TomlValue::Boolean(*needs_person),
                        );
                        TomlValue::Table(entry)
                    },
                )
                .collect(),
        ),
    );
    TomlValue::Table(table)
}

fn visual_accept_from_toml(table: &Table, context: &str) -> Result<VisualAccept> {
    let milestone = required_str(table, "milestone", context)?;
    let round = required_u32(table, "round", context)?;
    let context = format!("visual_accept {milestone} r{round}");
    Ok(VisualAccept {
        at: required_datetime(table, "at", &context)?,
        why: lf(&str_or(table, "why")),
        states: str_array(table, "states"),
        looks: nested(table, "looks", &context, |entry, context| {
            Ok(WaivedLook {
                task: required_u32(entry, "task", context)?,
                accept: required_u32(entry, "accept", context)?,
            })
        })?,
        defects: nested(table, "defects", &context, |entry, _| {
            let class = lf(&str_or(entry, "class"));
            Ok(WaivedDefect {
                state: lf(&str_or(entry, "state")),
                class,
                location: lf(&str_or(entry, "location")),
                detail: lf(&str_or(entry, "detail")),
                note: lf(&str_or(entry, "note")),
            })
        })?,
        backlog: str_or(table, "backlog"),
        milestone,
        round,
    })
}

fn visual_accept_to_toml(accept: &VisualAccept) -> TomlValue {
    let VisualAccept {
        milestone,
        round,
        at,
        why,
        states,
        looks,
        defects,
        backlog,
    } = accept;
    let mut table = Table::new();
    table.insert(
        "milestone".to_string(),
        TomlValue::String(milestone.clone()),
    );
    table.insert("round".to_string(), TomlValue::Integer(i64::from(*round)));
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    table.insert("why".to_string(), TomlValue::String(lf(why)));
    table.insert("states".to_string(), str_arr_value(states));
    table.insert(
        "looks".to_string(),
        TomlValue::Array(
            looks
                .iter()
                .map(|WaivedLook { task, accept }| {
                    let mut entry = Table::new();
                    entry.insert("task".to_string(), TomlValue::Integer(i64::from(*task)));
                    entry.insert("accept".to_string(), TomlValue::Integer(i64::from(*accept)));
                    TomlValue::Table(entry)
                })
                .collect(),
        ),
    );
    table.insert(
        "defects".to_string(),
        TomlValue::Array(
            defects
                .iter()
                .map(
                    |WaivedDefect {
                         state,
                         class,
                         location,
                         detail,
                         note,
                     }| {
                        text_table(&[
                            ("state", state),
                            ("class", class),
                            ("location", location),
                            ("detail", detail),
                            ("note", note),
                        ])
                    },
                )
                .collect(),
        ),
    );
    table.insert("backlog".to_string(), TomlValue::String(backlog.clone()));
    TomlValue::Table(table)
}

fn gate_accept_from_toml(table: &Table, context: &str) -> Result<GateAccept> {
    let milestone = required_str(table, "milestone", context)?;
    let round = required_u32(table, "round", context)?;
    let context = format!("gate_accept {milestone} r{round}");
    Ok(GateAccept {
        at: required_datetime(table, "at", &context)?,
        kind: vocab(table, "kind", &context)?,
        why: lf(&str_or(table, "why")),
        backlog: str_or(table, "backlog"),
        commands: nested(table, "commands", &context, |entry, context| {
            Ok(AcceptedCommand {
                command: required_str(entry, "command", context)?,
                failed_ids: str_array(entry, "failed_ids"),
            })
        })?,
        milestone,
        round,
    })
}

fn gate_accept_to_toml(accept: &GateAccept) -> TomlValue {
    let GateAccept {
        milestone,
        round,
        at,
        kind,
        why,
        backlog,
        commands,
    } = accept;
    let mut table = Table::new();
    table.insert(
        "milestone".to_string(),
        TomlValue::String(milestone.clone()),
    );
    table.insert("round".to_string(), TomlValue::Integer(i64::from(*round)));
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    table.insert(
        "kind".to_string(),
        TomlValue::String(kind.as_str().to_string()),
    );
    table.insert("why".to_string(), TomlValue::String(lf(why)));
    table.insert("backlog".to_string(), TomlValue::String(backlog.clone()));
    table.insert(
        "commands".to_string(),
        TomlValue::Array(
            commands
                .iter()
                .map(
                    |AcceptedCommand {
                         command,
                         failed_ids,
                     }| {
                        let mut entry = Table::new();
                        entry.insert("command".to_string(), TomlValue::String(command.clone()));
                        entry.insert("failed_ids".to_string(), str_arr_value(failed_ids));
                        TomlValue::Table(entry)
                    },
                )
                .collect(),
        ),
    );
    TomlValue::Table(table)
}

/// A table of string keys, each LF-normalised, in the order given.
fn text_table(fields: &[(&str, &String)]) -> TomlValue {
    TomlValue::Table(
        fields
            .iter()
            .map(|(key, text)| ((*key).to_string(), TomlValue::String(lf(text))))
            .collect(),
    )
}

/// A record's array of sub-tables; absent reads as empty.
pub(super) fn nested<T>(
    table: &Table,
    key: &str,
    context: &str,
    parse: impl Fn(&Table, &str) -> Result<T>,
) -> Result<Vec<T>> {
    let Some(raw) = table.get(key) else {
        return Ok(Vec::new());
    };
    let entries = raw
        .as_array()
        .ok_or_else(|| anyhow!("{context}: `{key}` is not an array"))?;
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let entry = entry
                .as_table()
                .ok_or_else(|| anyhow!("{context}: `{key}` holds a non-table entry `{entry}`"))?;
            parse(entry, &format!("{context} {key}[{index}]"))
        })
        .collect()
}

pub(super) fn required_u32(table: &Table, key: &str, context: &str) -> Result<u32> {
    table
        .get(key)
        .and_then(TomlValue::as_integer)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| anyhow!("{context}: `{key}` is missing or not a non-negative integer"))
}

pub(super) fn str_or(table: &Table, key: &str) -> String {
    str_field(table, key).to_string()
}

pub(super) fn required_str(table: &Table, key: &str, context: &str) -> Result<String> {
    let value = str_or(table, key);
    if value.is_empty() {
        return Err(anyhow!("{context}: `{key}` is missing or empty"));
    }
    Ok(value)
}

pub(super) fn required_datetime(table: &Table, key: &str, context: &str) -> Result<Datetime> {
    table
        .get(key)
        .and_then(as_datetime)
        .ok_or_else(|| anyhow!("{context}: `{key}` is missing or not a datetime"))
}

/// An absent vocabulary field is refused rather than defaulted: a store cannot
/// claim who stated a decision, or how reversible it is, without having said.
pub(super) fn vocab<T: Vocabulary>(table: &Table, key: &str, context: &str) -> Result<T> {
    let raw = table
        .get(key)
        .ok_or_else(|| anyhow!("{context}: `{key}` is missing"))?
        .as_str()
        .ok_or_else(|| anyhow!("{context}: `{key}` is not a string"))?;
    T::parse(raw).ok_or_else(|| {
        anyhow!(
            "{context}: unknown {key} `{raw}` — expected one of {}",
            T::VOCABULARY.join(", ")
        )
    })
}

/// A present non-boolean is refused: `surfaced = "true"` read as `false` would
/// slip a decision past approval's answered check.
pub(super) fn bool_or_false(table: &Table, key: &str, context: &str) -> Result<bool> {
    bool_or(table, key, false, context)
}

fn bool_or(table: &Table, key: &str, absent: bool, context: &str) -> Result<bool> {
    match table.get(key) {
        None => Ok(absent),
        Some(raw) => raw
            .as_bool()
            .ok_or_else(|| anyhow!("{context}: `{key}` is not a boolean")),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn at(raw: &str) -> Datetime {
        raw.parse().expect("the datetime parses")
    }

    pub(crate) fn fixture() -> PlanStore {
        PlanStore {
            schema_version: RUN_RECORDS_SCHEMA_VERSION,
            last_updated: Some(at("2020-01-02")),
            binding: Binding {
                branch: "main".to_string(),
                scope: vec!["src/**".to_string()],
            },
            id_high_water: BTreeMap::from([("D".to_string(), 7)]),
            decisions: vec![Decision {
                id: "D1".to_string(),
                decision: "Use the backoff helper.".to_string(),
                why: "It already exists.".to_string(),
                provenance: Provenance::AgentAssumed,
                door: Door::OneWay,
                class: None,
                binds: vec!["3".to_string(), "src/a.rs".to_string()],
                rejected: vec![Rejected {
                    option: "A new helper".to_string(),
                    because: "It duplicates the first.".to_string(),
                }],
                evidence: "Read src/a.rs.".to_string(),
                if_false: "Task 3 grows.".to_string(),
                revisit_if: "The helper goes.".to_string(),
                check: "grep -q backoff src/a.rs".to_string(),
                surfaced: true,
                vetoed: true,
            }],
            contracts: vec![Contract {
                id: "C1".to_string(),
                kind: ContractKind::Interface,
                claim: "Both sides agree on the header.".to_string(),
                check: "cargo test header".to_string(),
                tasks: vec![3, 5],
                provides: "parse".to_string(),
                consumes: "retry".to_string(),
            }],
            approvals: vec![Approval {
                commit: "abc1234".to_string(),
                at: at("2026-11-05T12:00:00Z"),
                brief_sha256: "feed".to_string(),
                by: "user".to_string(),
                review: ReviewOutcome::SkippedLowRisk,
                reason: "One-file fix.".to_string(),
                delta_waiver: String::new(),
            }],
            runs: vec![
                Run {
                    step: "investigate".to_string(),
                    workflow: "plan-investigate".to_string(),
                    args_hash: "beef".to_string(),
                    run_id: "wf_1".to_string(),
                    session: "sess_1".to_string(),
                    started: at("2026-11-05T12:00:00Z"),
                    finished: Some(at("2026-11-05T12:30:00Z")),
                    skip_reason: String::new(),
                    outcome: None,
                    reason: String::new(),
                    tasks: vec![2, 4],
                    store_digest: BTreeMap::from([
                        ("rows".to_string(), "0123456789abcdef".to_string()),
                        ("specs".to_string(), "fedcba9876543210".to_string()),
                    ]),
                    digest_at: Some(at("2026-11-05T11:59:58Z")),
                },
                Run {
                    step: "review".to_string(),
                    workflow: String::new(),
                    args_hash: String::new(),
                    run_id: String::new(),
                    session: String::new(),
                    started: at("2026-11-05T13:00:00Z"),
                    finished: None,
                    skip_reason: "Low risk.".to_string(),
                    outcome: None,
                    reason: String::new(),
                    tasks: Vec::new(),
                    store_digest: BTreeMap::new(),
                    digest_at: None,
                },
            ],
            handovers: vec![Handover {
                id: "H1".to_string(),
                reason: Some(HandoverReason::Restart),
                action: "Restart open Claude Code sessions.".to_string(),
                when: "Once the run reports done.".to_string(),
                done_when: "The new command appears in a fresh session.".to_string(),
                source_task: 3,
                done: true,
                blocks: Vec::new(),
                ready_check: String::new(),
                note: String::new(),
            }],
            attempts: vec![attempt()],
            gate_rounds: vec![gate_round()],
            reports: vec![report()],
            requests: Vec::new(),
            visual_accepts: Vec::new(),
            gate_accepts: Vec::new(),
            looks: Vec::new(),
            duplicates: Vec::new(),
        }
    }

    fn attempt() -> Attempt {
        Attempt {
            task: 7,
            run_id: "wf_4e7f630b-d4a".to_string(),
            milestone: "B".to_string(),
            status: "done".to_string(),
            summary: "The links overlay lists every row.".to_string(),
            block: NoteBlock::Present,
            files_touched: vec!["glimpse/src/nav.rs".to_string()],
            deviations: vec![Deviation {
                what: "Kept the selector overlay.".to_string(),
                why: "It already lists and dispatches rows.".to_string(),
                means: "Add a links overlay".to_string(),
            }],
            tangential: vec![Tangential {
                kind: "debt".to_string(),
                area: "glimpse/src/app.rs".to_string(),
                summary: "The key map is duplicated.".to_string(),
                why: "Two places to change.".to_string(),
                proposal: String::new(),
            }],
            checks: vec![CheckRun {
                command: "cargo clippy --manifest-path glimpse/Cargo.toml".to_string(),
                result: CheckResult::Pass,
            }],
            sources: Vec::new(),
            new_patterns: Vec::new(),
            provides: Vec::new(),
            reuse: Vec::new(),
            handover: Some(ProposedHandover {
                reason: "restart".to_string(),
                action: "Restart glimpse.".to_string(),
                when: "After the commit.".to_string(),
                done_when: "The overlay opens.".to_string(),
            }),
            problem: "the check `c` was dropped".to_string(),
        }
    }

    fn gate_round() -> GateRound {
        GateRound {
            milestone: "B".to_string(),
            round: 0,
            seq: 1,
            at: at("2026-11-12T10:00:00Z"),
            scope: GateScope::Full,
            outcome: GateOutcome::Fail,
            commands: vec![
                GateCommand {
                    command: "cargo test --manifest-path glimpse/Cargo.toml".to_string(),
                    outcome: CommandOutcome::Fail,
                    exit: Some(101),
                    duration_s: 84,
                    summary: "412 passed; 2 failed".to_string(),
                    failed_ids: vec!["view::plan::tests::sections".to_string()],
                    log: ".claude/flows/x/gates/B-r0-s1-c1.log".to_string(),
                    base_checked: false,
                    base_failed_ids: Vec::new(),
                    base_whole_failed: false,
                    source: String::new(),
                    tier: String::new(),
                    base: String::new(),
                    held: String::new(),
                    unjudged: false,
                },
                GateCommand {
                    command: "cargo fmt --check".to_string(),
                    outcome: CommandOutcome::Pass,
                    exit: None,
                    duration_s: 2,
                    summary: String::new(),
                    failed_ids: Vec::new(),
                    log: String::new(),
                    base_checked: false,
                    base_failed_ids: Vec::new(),
                    base_whole_failed: false,
                    source: String::new(),
                    tier: String::new(),
                    base: String::new(),
                    held: String::new(),
                    unjudged: false,
                },
            ],
            tree: Vec::new(),
            pre_gate: false,
        }
    }

    fn report() -> Report {
        Report {
            at: at("2026-11-12T10:30:00Z"),
            milestone: "B".to_string(),
            why: "gate failed after round 2".to_string(),
            entries: vec![
                ReportEntry {
                    kind: ReportKind::Gate,
                    task: 0,
                    text: "milestone B failed after round 2".to_string(),
                    r#ref: String::new(),
                    path: String::new(),
                    needs_person: true,
                },
                ReportEntry {
                    kind: ReportKind::OutOfLane,
                    task: 7,
                    text: "touched a sibling's file".to_string(),
                    r#ref: String::new(),
                    path: "glimpse/src/app.rs".to_string(),
                    needs_person: false,
                },
            ],
        }
    }

    /// The fixture with none of the run records, as a store predating them holds.
    fn base_fixture() -> PlanStore {
        PlanStore {
            schema_version: BASE_SCHEMA_VERSION,
            attempts: Vec::new(),
            gate_rounds: Vec::new(),
            reports: Vec::new(),
            ..fixture()
        }
    }

    fn rendered_round_trip(store: &PlanStore) -> PlanStore {
        let text = toml::to_string_pretty(&to_toml(store)).expect("renders");
        let doc: TomlValue = toml::from_str(&text).expect("the rendered text parses");
        from_toml(&doc).expect("parses")
    }

    fn record_mut<'a>(doc: &'a mut TomlValue, key: &str) -> &'a mut Table {
        doc.as_table_mut()
            .expect("root table")
            .get_mut(key)
            .expect("the array is present")
            .as_array_mut()
            .expect("an array")[0]
            .as_table_mut()
            .expect("a row table")
    }

    #[test]
    fn store_round_trips_through_toml() {
        let store = fixture();
        assert_eq!(from_toml(&to_toml(&store)).expect("parses"), store);
    }

    /// The in-memory round trip never meets the serialiser, which is what a
    /// table array nested between a decision's scalars has to survive.
    #[test]
    fn store_round_trips_through_rendered_text() {
        let store = fixture();
        let text = toml::to_string_pretty(&to_toml(&store)).expect("renders");
        let doc: TomlValue = toml::from_str(&text).expect("the rendered text parses");
        assert_eq!(from_toml(&doc).expect("parses"), store);
    }

    #[test]
    fn an_empty_store_writes_only_its_schema_version() {
        let doc = to_toml(&PlanStore::default());
        let keys: Vec<&str> = doc
            .as_table()
            .expect("root table")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["schema_version"]);
        assert_eq!(from_toml(&doc).expect("parses"), PlanStore::default());
    }

    #[test]
    fn an_absent_schema_version_reads_as_the_base() {
        let doc = TomlValue::Table(Table::new());
        assert_eq!(
            from_toml(&doc).expect("parses").schema_version,
            BASE_SCHEMA_VERSION
        );
    }

    #[test]
    fn each_run_record_array_alone_round_trips_and_raises_the_stamp() {
        let base = base_fixture();
        let alone = [
            PlanStore {
                attempts: vec![attempt()],
                ..base.clone()
            },
            PlanStore {
                gate_rounds: vec![gate_round()],
                ..base.clone()
            },
            PlanStore {
                reports: vec![report()],
                ..base
            },
        ];
        for store in alone {
            let store = PlanStore {
                schema_version: RUN_RECORDS_SCHEMA_VERSION,
                ..store
            };
            assert_eq!(
                to_toml(&store)["schema_version"].as_integer(),
                Some(RUN_RECORDS_SCHEMA_VERSION)
            );
            assert_eq!(rendered_round_trip(&store), store);
        }
    }

    #[test]
    fn all_three_run_record_arrays_round_trip_together_after_the_handovers() {
        let store = fixture();
        assert_eq!(rendered_round_trip(&store), store);
        let doc = to_toml(&store);
        let keys: Vec<&str> = doc
            .as_table()
            .expect("root table")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            &keys[keys.len() - 4..],
            ["handover", "attempt", "gate_round", "report"]
        );
        assert_eq!(
            doc["schema_version"].as_integer(),
            Some(RUN_RECORDS_SCHEMA_VERSION)
        );
    }

    #[test]
    fn an_emptied_store_returns_to_the_base_stamp_and_omits_the_arrays() {
        let mut store = fixture();
        store.attempts.clear();
        store.gate_rounds.clear();
        store.reports.clear();
        let doc = to_toml(&store);
        assert_eq!(
            doc["schema_version"].as_integer(),
            Some(BASE_SCHEMA_VERSION)
        );
        for key in ["attempt", "gate_round", "report"] {
            assert!(doc.get(key).is_none(), "{key}: {doc}");
        }
        assert_eq!(doc, to_toml(&base_fixture()));
        assert_eq!(from_toml(&doc).expect("parses"), base_fixture());
    }

    /// The stamp an older binary refuses is the one a store holding run records
    /// carries, so such a binary cannot rewrite the store without them.
    #[test]
    fn a_store_holding_run_records_is_stamped_above_the_base() {
        assert_eq!(fixture().write_version(), RUN_RECORDS_SCHEMA_VERSION);
        assert_eq!(base_fixture().write_version(), BASE_SCHEMA_VERSION);
    }

    fn classed(mut store: PlanStore) -> PlanStore {
        store.decisions[0].class = Some(DecisionClass::Compromise);
        store.schema_version = CLASS_SCHEMA_VERSION;
        store
    }

    /// A class stamps its tier whether or not run records are held, so a
    /// binary predating the key refuses the store instead of stripping it.
    #[test]
    fn a_decision_class_round_trips_and_stamps_the_class_version() {
        for store in [classed(fixture()), classed(base_fixture())] {
            assert_eq!(store.write_version(), CLASS_SCHEMA_VERSION);
            let doc = to_toml(&store);
            assert_eq!(
                doc["schema_version"].as_integer(),
                Some(CLASS_SCHEMA_VERSION)
            );
            assert_eq!(doc["decision"][0]["class"].as_str(), Some("compromise"));
            assert_eq!(rendered_round_trip(&store), store);
        }
    }

    fn visual_accept() -> VisualAccept {
        VisualAccept {
            milestone: "B".to_string(),
            round: 2,
            at: at("2026-11-12T11:00:00Z"),
            why: "The clipped badge is a known font issue.".to_string(),
            states: vec!["list-full".to_string()],
            looks: vec![WaivedLook { task: 7, accept: 1 }],
            defects: vec![WaivedDefect {
                state: "list-full".to_string(),
                class: "clipping".to_string(),
                location: "the badge".to_string(),
                detail: String::new(),
                note: "Fixed by the font update.".to_string(),
            }],
            backlog: "B-1a2b3c4d".to_string(),
        }
    }

    fn open_request() -> Request {
        Request {
            id: "Q1".to_string(),
            run_id: "wf_1".to_string(),
            milestone: "B".to_string(),
            task: 7,
            at: at("2026-11-12T10:10:00Z"),
            status: crate::plan::schema_request::RequestStatus::Open,
            ruled_at: None,
            applied: false,
            paths: Vec::new(),
            changes: Vec::new(),
            writes: Vec::new(),
        }
    }

    /// The acceptance tier is tested before the request tier, so a store
    /// holding both is still refused by a binary that predates the array.
    #[test]
    fn a_visual_acceptance_round_trips_and_stamps_its_tier_over_a_request() {
        let accepted = PlanStore {
            schema_version: VISUAL_ACCEPT_SCHEMA_VERSION,
            visual_accepts: vec![visual_accept()],
            ..fixture()
        };
        let with_request = PlanStore {
            requests: vec![open_request()],
            ..accepted.clone()
        };
        for store in [accepted, with_request] {
            assert_eq!(store.write_version(), VISUAL_ACCEPT_SCHEMA_VERSION);
            let doc = to_toml(&store);
            assert_eq!(
                doc["schema_version"].as_integer(),
                Some(VISUAL_ACCEPT_SCHEMA_VERSION)
            );
            let keys: Vec<&str> = doc
                .as_table()
                .expect("root table")
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(keys.last(), Some(&"visual_accept"), "{doc}");
            assert_eq!(rendered_round_trip(&store), store);
        }
    }

    #[test]
    fn a_store_without_a_visual_acceptance_keeps_its_stamp_and_writes_no_key() {
        for store in [fixture(), base_fixture(), classed(fixture())] {
            let doc = to_toml(&store);
            assert!(doc.get("visual_accept").is_none(), "{doc}");
            assert_eq!(
                doc["schema_version"].as_integer(),
                Some(store.schema_version)
            );
        }
        let request = PlanStore {
            requests: vec![open_request()],
            ..fixture()
        };
        assert_eq!(request.write_version(), REQUEST_SCHEMA_VERSION);
    }

    fn gate_accept(kind: GateAcceptKind) -> GateAccept {
        GateAccept {
            milestone: "B".to_string(),
            round: 2,
            at: at("2026-11-21T10:00:00Z"),
            kind,
            why: "Two browser cases flake under load.".to_string(),
            backlog: "B-1234abcd".to_string(),
            commands: vec![AcceptedCommand {
                command: "bun run test:ui".to_string(),
                failed_ids: vec!["|browser| src/a.test.ts > renders".to_string()],
            }],
        }
    }

    /// Each schema 7 shape alone over the fixture, named for the failure message.
    fn schema_7_stores() -> Vec<(&'static str, PlanStore)> {
        let mut stores = Vec::new();
        let mut store = fixture();
        store.gate_accepts = vec![
            gate_accept(GateAcceptKind::Accept),
            gate_accept(GateAcceptKind::Base),
            GateAccept {
                backlog: String::new(),
                commands: Vec::new(),
                ..gate_accept(GateAcceptKind::ExtraRound)
            },
        ];
        stores.push(("gate_accept", store));

        let mut store = fixture();
        let command = &mut store.gate_rounds[0].commands[0];
        command.base_checked = true;
        command.base_failed_ids = vec!["view::plan::tests::sections".to_string()];
        stores.push(("base_checked", store));

        let mut store = fixture();
        store.gate_rounds[0].commands[0].base_checked = true;
        store.gate_rounds[0].commands[0].base_whole_failed = true;
        stores.push(("base_whole_failed", store));

        let mut store = fixture();
        store.gate_rounds[0].tree = vec![
            TreeEntry {
                path: "src/a.rs".to_string(),
                raw: "aa".repeat(32),
                stripped: "bb".repeat(32),
            },
            TreeEntry {
                path: "src/gone.rs".to_string(),
                raw: "deleted".to_string(),
                stripped: "deleted".to_string(),
            },
        ];
        stores.push(("tree", store));

        let mut store = fixture();
        store.handovers[0].blocks = vec![6, 9];
        stores.push(("blocks", store));

        let mut store = fixture();
        store.handovers[0].ready_check = "grep -q '^API_TOKEN=' .env".to_string();
        stores.push(("ready_check", store));

        let mut store = fixture();
        store.handovers[0].note = "Verified on the dashboard.".to_string();
        stores.push(("note", store));

        let mut store = fixture();
        store.attempts[0].sources = vec![Source {
            url: "https://example.com/docs/api".to_string(),
            query: String::new(),
            claim: "The field carries the CPU time.".to_string(),
            how_verified: "Queried live; three rows returned.".to_string(),
            fetched_at: at("2026-11-20"),
            version: "v4".to_string(),
        }];
        stores.push(("sources", store));

        let mut store = fixture();
        store.approvals[0].delta_waiver = "Only a typo changed since the review.".to_string();
        stores.push(("delta_waiver", store));

        stores
            .into_iter()
            .map(|(name, store)| {
                (
                    name,
                    PlanStore {
                        schema_version: GATE_ACCEPT_SCHEMA_VERSION,
                        ..store
                    },
                )
            })
            .collect()
    }

    #[test]
    fn each_schema_7_shape_round_trips_and_stamps_its_tier() {
        for (name, store) in schema_7_stores() {
            assert_eq!(store.write_version(), GATE_ACCEPT_SCHEMA_VERSION, "{name}");
            let doc = to_toml(&store);
            assert_eq!(
                doc["schema_version"].as_integer(),
                Some(GATE_ACCEPT_SCHEMA_VERSION),
                "{name}"
            );
            assert_eq!(rendered_round_trip(&store), store, "{name}");
        }
    }

    /// The gate acceptance tier is tested before the visual one, so a store
    /// holding both is still refused by a binary that predates the new keys.
    #[test]
    fn a_gate_acceptance_is_written_last_and_outranks_a_visual_acceptance() {
        let store = PlanStore {
            schema_version: GATE_ACCEPT_SCHEMA_VERSION,
            visual_accepts: vec![visual_accept()],
            gate_accepts: vec![gate_accept(GateAcceptKind::Accept)],
            ..fixture()
        };
        assert_eq!(store.write_version(), GATE_ACCEPT_SCHEMA_VERSION);
        let doc = to_toml(&store);
        let keys: Vec<&str> = doc
            .as_table()
            .expect("root table")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(&keys[keys.len() - 2..], ["visual_accept", "gate_accept"]);
        let row: Vec<&str> = doc["gate_accept"][0]
            .as_table()
            .expect("a row table")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            row,
            [
                "milestone",
                "round",
                "at",
                "kind",
                "why",
                "backlog",
                "commands"
            ]
        );
    }

    #[test]
    fn a_store_using_no_schema_7_shape_keeps_its_stamp_and_writes_no_new_key() {
        let visual = PlanStore {
            schema_version: VISUAL_ACCEPT_SCHEMA_VERSION,
            visual_accepts: vec![visual_accept()],
            ..fixture()
        };
        let request = PlanStore {
            schema_version: REQUEST_SCHEMA_VERSION,
            requests: vec![open_request()],
            ..fixture()
        };
        for store in [
            fixture(),
            base_fixture(),
            classed(fixture()),
            request,
            visual,
        ] {
            assert!(!store.holds_gate_accept_shapes());
            let doc = to_toml(&store);
            assert_eq!(
                doc["schema_version"].as_integer(),
                Some(store.schema_version)
            );
            assert!(doc.get("gate_accept").is_none(), "{doc}");
            assert!(doc["approval"][0].get("delta_waiver").is_none(), "{doc}");
            for key in ["blocks", "ready_check", "note"] {
                assert!(doc["handover"][0].get(key).is_none(), "{key}: {doc}");
            }
            if let Some(attempts) = doc.get("attempt") {
                assert!(attempts[0].get("sources").is_none(), "{doc}");
            }
            if let Some(rounds) = doc.get("gate_round") {
                assert!(rounds[0].get("tree").is_none(), "{doc}");
                for command in rounds[0]["commands"].as_array().expect("commands") {
                    for key in ["base_checked", "base_failed_ids", "base_whole_failed"] {
                        assert!(command.get(key).is_none(), "{key}: {doc}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_narrow_gate_run_round_trips_and_stamps_its_tier() {
        let mut narrow = gate_round();
        narrow.scope = GateScope::Narrow;
        let store = PlanStore {
            schema_version: NARROW_SCHEMA_VERSION,
            gate_rounds: vec![gate_round(), narrow],
            ..fixture()
        };
        assert_eq!(store.write_version(), NARROW_SCHEMA_VERSION);
        let doc = to_toml(&store);
        assert_eq!(
            doc["schema_version"].as_integer(),
            Some(NARROW_SCHEMA_VERSION)
        );
        assert!(doc["gate_round"][0].get("scope").is_none(), "{doc}");
        assert_eq!(doc["gate_round"][1]["scope"].as_str(), Some("narrow"));
        assert_eq!(from_toml(&doc).expect("parses"), store);

        let full = PlanStore {
            gate_rounds: vec![gate_round()],
            ..fixture()
        };
        assert!(!full.holds_schema_8_shapes());
        assert!(full.write_version() < NARROW_SCHEMA_VERSION);
    }

    #[test]
    fn each_proof_shape_round_trips_and_stamps_its_tier() {
        type Mark = fn(&mut GateRound);
        let marks: [(&str, Mark); 5] = [
            ("pre_gate", |round| round.pre_gate = true),
            ("not_run", |round| {
                round.commands[1].outcome = CommandOutcome::NotRun;
            }),
            ("source", |round| {
                round.commands[1].source = "accept:1:0".to_string();
            }),
            ("tier", |round| round.commands[0].tier = "cheap".to_string()),
            ("base", |round| round.commands[0].base = "skip".to_string()),
        ];
        for (name, mark) in marks {
            let mut round = gate_round();
            mark(&mut round);
            let store = PlanStore {
                schema_version: PROOF_SCHEMA_VERSION,
                gate_rounds: vec![round],
                ..fixture()
            };
            assert_eq!(store.write_version(), PROOF_SCHEMA_VERSION, "{name}");
            let doc = to_toml(&store);
            assert_eq!(from_toml(&doc).expect("parses"), store, "{name}");
        }
        let plain = PlanStore {
            gate_rounds: vec![gate_round()],
            ..fixture()
        };
        assert!(!plain.holds_proof_shapes());
        let doc = to_toml(&plain);
        assert!(doc["gate_round"][0].get("pre_gate").is_none(), "{doc}");
        for key in ["source", "tier", "base", "held", "unjudged"] {
            assert!(
                doc["gate_round"][0]["commands"][0].get(key).is_none(),
                "{key}: {doc}"
            );
        }
    }

    #[test]
    fn a_held_mark_round_trips_and_stamps_its_tier() {
        let mut round = gate_round();
        round.commands[1].outcome = CommandOutcome::NotRun;
        round.commands[1].held = HELD_JUDGEMENT.to_string();
        let store = PlanStore {
            schema_version: HELD_SCHEMA_VERSION,
            gate_rounds: vec![round],
            ..fixture()
        };
        assert!(store.holds_held_shapes());
        assert_eq!(store.write_version(), HELD_SCHEMA_VERSION);
        let doc = to_toml(&store);
        assert_eq!(
            doc["schema_version"].as_integer(),
            Some(HELD_SCHEMA_VERSION)
        );
        assert_eq!(
            doc["gate_round"][0]["commands"][1]["held"].as_str(),
            Some(HELD_JUDGEMENT)
        );
        assert_eq!(from_toml(&doc).expect("parses"), store);

        let mut unmarked = store.clone();
        unmarked.gate_rounds[0].commands[1].held.clear();
        assert!(!unmarked.holds_held_shapes());
        assert_eq!(unmarked.write_version(), PROOF_SCHEMA_VERSION);
    }

    #[test]
    fn an_unjudged_mark_round_trips_and_stamps_the_held_tier() {
        let mut round = gate_round();
        round.commands[1].outcome = CommandOutcome::NotRun;
        round.commands[1].source = "accept:1:0".to_string();
        round.commands[1].unjudged = true;
        let store = PlanStore {
            schema_version: HELD_SCHEMA_VERSION,
            gate_rounds: vec![round],
            ..fixture()
        };
        assert!(store.holds_held_shapes());
        let doc = to_toml(&store);
        assert_eq!(
            doc["gate_round"][0]["commands"][1]["unjudged"].as_bool(),
            Some(true)
        );
        assert_eq!(from_toml(&doc).expect("parses"), store);

        let mut unmarked = store.clone();
        unmarked.gate_rounds[0].commands[1].unjudged = false;
        assert_eq!(unmarked.write_version(), PROOF_SCHEMA_VERSION);
    }

    #[test]
    fn removing_every_schema_7_shape_returns_the_store_to_its_old_stamp() {
        for (name, mut store) in schema_7_stores() {
            store.gate_accepts.clear();
            store.approvals[0].delta_waiver.clear();
            store.handovers[0].blocks.clear();
            store.handovers[0].ready_check.clear();
            store.handovers[0].note.clear();
            store.attempts[0].sources.clear();
            store.gate_rounds[0].tree.clear();
            let command = &mut store.gate_rounds[0].commands[0];
            command.base_checked = false;
            command.base_failed_ids.clear();
            command.base_whole_failed = false;
            store.schema_version = RUN_RECORDS_SCHEMA_VERSION;
            assert_eq!(to_toml(&store), to_toml(&fixture()), "{name}");
        }
    }

    #[test]
    fn an_unknown_gate_acceptance_kind_is_refused_with_the_vocabulary() {
        let store = PlanStore {
            gate_accepts: vec![gate_accept(GateAcceptKind::Accept)],
            ..fixture()
        };
        let mut raw = to_toml(&store);
        record_mut(&mut raw, "gate_accept")
            .insert("kind".to_string(), TomlValue::String("shrug".to_string()));
        let message = from_toml(&raw).expect_err("unknown kind").to_string();
        assert!(message.contains("shrug"), "{message}");
        assert!(message.contains("extra-round"), "{message}");
    }

    #[test]
    fn a_source_without_fetched_at_is_refused() {
        let (_, store) = schema_7_stores()
            .into_iter()
            .find(|(name, _)| *name == "sources")
            .expect("the sources store");
        let mut raw = to_toml(&store);
        record_mut(&mut raw, "attempt")
            .get_mut("sources")
            .expect("sources")
            .as_array_mut()
            .expect("an array")[0]
            .as_table_mut()
            .expect("a source table")
            .remove("fetched_at");
        let message = from_toml(&raw).expect_err("refused").to_string();
        assert!(message.contains("fetched_at"), "{message}");
    }

    #[test]
    fn a_decision_without_a_class_writes_no_class_key() {
        let doc = to_toml(&fixture());
        assert!(doc["decision"][0].get("class").is_none(), "{doc}");
    }

    #[test]
    fn an_unknown_decision_class_is_refused_with_the_vocabulary() {
        let mut raw = to_toml(&fixture());
        record_mut(&mut raw, "decision")
            .insert("class".to_string(), TomlValue::String("taste".to_string()));
        let message = from_toml(&raw).expect_err("unknown class").to_string();
        assert!(message.contains("taste"), "{message}");
        assert!(
            message.contains(&DecisionClass::VOCABULARY.join(", ")),
            "{message}"
        );
    }

    #[test]
    fn optional_run_record_keys_stay_absent_while_unset() {
        let mut store = fixture();
        store.attempts[0].handover = None;
        let doc = to_toml(&store);
        assert!(doc["attempt"][0].get("handover").is_none(), "{doc}");
        assert!(doc["gate_round"][0]["commands"][0].get("exit").is_some());
        assert!(doc["gate_round"][0]["commands"][1].get("exit").is_none());
        assert_eq!(rendered_round_trip(&store), store);
    }

    #[test]
    fn a_report_entry_without_needs_person_reads_as_needing_one() {
        let mut raw = to_toml(&fixture());
        let entry = record_mut(&mut raw, "report")
            .get_mut("entries")
            .expect("entries")
            .as_array_mut()
            .expect("an array")[1]
            .as_table_mut()
            .expect("an entry table");
        entry.remove("needs_person");
        entry.remove("task");
        let read = from_toml(&raw).expect("parses");
        assert!(read.reports[0].entries[1].needs_person);
        assert_eq!(read.reports[0].entries[1].task, 0);
    }

    #[test]
    fn a_report_entry_ref_round_trips_and_stays_absent_while_empty() {
        let mut store = fixture();
        let doc = to_toml(&store);
        assert!(doc["report"][0]["entries"][0].get("ref").is_none(), "{doc}");
        store.reports[0].entries[0].r#ref = "agent-a1:0123abcd".to_string();
        let read = from_toml(&to_toml(&store)).expect("parses");
        assert_eq!(read.reports[0].entries[0].r#ref, "agent-a1:0123abcd");
    }

    #[test]
    fn a_stored_run_transcript_dirs_key_is_dropped() {
        let mut raw = to_toml(&fixture());
        record_mut(&mut raw, "run").insert(
            "transcript_dirs".to_string(),
            TomlValue::Array(vec![TomlValue::String("/home/x/t".to_string())]),
        );
        let read = from_toml(&raw).expect("parses");
        assert!(to_toml(&read)["run"][0].get("transcript_dirs").is_none());
    }

    #[test]
    fn crlf_run_record_text_normalises_to_lf() {
        let mut store = fixture();
        store.attempts[0].summary = "One.\r\nTwo.".to_string();
        store.reports[0].entries[0].text = "Three.\r\nFour.".to_string();
        let doc = to_toml(&store);
        assert_eq!(doc["attempt"][0]["summary"].as_str(), Some("One.\nTwo."));
        assert_eq!(
            doc["report"][0]["entries"][0]["text"].as_str(),
            Some("Three.\nFour.")
        );
    }

    #[test]
    fn newer_schema_version_is_refused() {
        let mut raw = to_toml(&fixture());
        raw.as_table_mut().expect("root table").insert(
            "schema_version".to_string(),
            TomlValue::Integer(SCHEMA_VERSION + 1),
        );
        let message = from_toml(&raw)
            .expect_err("newer schema rejected")
            .to_string();
        assert!(
            message.contains(&(SCHEMA_VERSION + 1).to_string()),
            "{message}"
        );
        assert!(message.contains("upgrade tomlctl"), "{message}");
    }

    #[test]
    fn unknown_keys_are_dropped() {
        let mut raw = to_toml(&fixture());
        raw.as_table_mut()
            .expect("root table")
            .insert("stray".to_string(), TomlValue::Boolean(true));
        record_mut(&mut raw, "decision").insert("stray".to_string(), TomlValue::Boolean(true));
        let written = to_toml(&from_toml(&raw).expect("parses"));
        assert_eq!(written, to_toml(&fixture()));
    }

    #[test]
    fn an_unknown_vocabulary_value_names_the_record_and_the_choices() {
        let cases = [
            ("decision", "provenance", "guessed", "agent-assumed"),
            ("decision", "door", "revolving", "one-way"),
            ("contract", "kind", "promise", "invariant"),
            ("approval", "review", "waved", "skipped-flag"),
            ("handover", "reason", "whim", "credentials"),
            ("attempt", "block", "torn", "malformed"),
            ("gate_round", "outcome", "meh", "timeout"),
        ];
        for (array, key, bad, listed) in cases {
            let mut raw = to_toml(&fixture());
            record_mut(&mut raw, array).insert(key.to_string(), TomlValue::String(bad.to_string()));
            let message = from_toml(&raw).expect_err(bad).to_string();
            assert!(message.contains(array), "{message}");
            assert!(message.contains(bad), "{message}");
            assert!(message.contains(listed), "{message}");
        }
    }

    #[test]
    fn a_missing_required_key_is_refused() {
        let cases = [
            ("decision", "id"),
            ("decision", "provenance"),
            ("decision", "door"),
            ("contract", "id"),
            ("contract", "kind"),
            ("approval", "commit"),
            ("approval", "at"),
            ("approval", "review"),
            ("run", "step"),
            ("run", "started"),
            ("handover", "id"),
            ("handover", "source_task"),
            ("attempt", "task"),
            ("attempt", "block"),
            ("gate_round", "milestone"),
            ("gate_round", "round"),
            ("gate_round", "seq"),
            ("gate_round", "at"),
            ("gate_round", "outcome"),
            ("report", "at"),
        ];
        for (array, key) in cases {
            let mut raw = to_toml(&fixture());
            record_mut(&mut raw, array).remove(key);
            let message = from_toml(&raw)
                .expect_err(&format!("{array}.{key}"))
                .to_string();
            assert!(message.contains(key), "{array}.{key}: {message}");
        }
    }

    #[test]
    fn a_handover_without_reason_or_text_reads_empty_and_writes_without_them() {
        let mut raw = to_toml(&fixture());
        let row = record_mut(&mut raw, "handover");
        for key in ["reason", "action", "when", "done_when"] {
            row.remove(key);
        }
        let read = from_toml(&raw).expect("absent handover fields are not refused");
        let handover = &read.handovers[0];
        assert_eq!(handover.reason, None);
        assert_eq!(
            (
                handover.action.as_str(),
                handover.when.as_str(),
                handover.done_when.as_str()
            ),
            ("", "", "")
        );

        let written = to_toml(&read);
        let keys: Vec<&str> = written["handover"][0]
            .as_table()
            .expect("a row table")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, ["id", "source_task", "done"]);

        let mut raw = to_toml(&fixture());
        record_mut(&mut raw, "handover")
            .insert("reason".to_string(), TomlValue::String(String::new()));
        assert_eq!(from_toml(&raw).expect("parses").handovers[0].reason, None);
    }

    #[test]
    fn a_handover_writes_its_keys_in_record_order() {
        let doc = to_toml(&fixture());
        let keys: Vec<&str> = doc["handover"][0]
            .as_table()
            .expect("a row table")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys,
            [
                "id",
                "reason",
                "action",
                "when",
                "done_when",
                "source_task",
                "done"
            ]
        );
    }

    #[test]
    fn a_store_read_at_an_older_version_is_written_at_the_current_one() {
        let mut raw = to_toml(&fixture());
        raw.as_table_mut()
            .expect("root table")
            .insert("schema_version".to_string(), TomlValue::Integer(1));
        let read = from_toml(&raw).expect("an older store parses");
        assert_eq!(read.schema_version, 1);
        let written = to_toml(&read);
        assert_eq!(
            written["schema_version"].as_integer(),
            Some(RUN_RECORDS_SCHEMA_VERSION)
        );
    }

    #[test]
    fn a_quoted_flag_is_refused_rather_than_read_as_false() {
        for (array, key) in [
            ("decision", "surfaced"),
            ("decision", "vetoed"),
            ("handover", "done"),
        ] {
            let mut raw = to_toml(&fixture());
            record_mut(&mut raw, array)
                .insert(key.to_string(), TomlValue::String("true".to_string()));
            let message = from_toml(&raw)
                .expect_err(&format!("{array}.{key}"))
                .to_string();
            assert!(message.contains(key), "{message}");
        }
    }

    #[test]
    fn an_open_run_writes_an_empty_finished_and_reads_it_as_none() {
        let store = fixture();
        let mut doc = to_toml(&store);
        let open = &doc["run"][1];
        assert_eq!(open.get("finished").and_then(TomlValue::as_str), Some(""));

        let table = doc
            .as_table_mut()
            .expect("root table")
            .get_mut("run")
            .expect("runs")
            .as_array_mut()
            .expect("an array")[1]
            .as_table_mut()
            .expect("a row table");
        table.remove("finished");
        assert_eq!(from_toml(&doc).expect("parses").runs[1].finished, None);
    }

    #[test]
    fn a_run_outcome_and_reason_round_trip_and_stay_absent_while_unset() {
        let mut store = fixture();
        let doc = to_toml(&store);
        assert!(doc["run"][0].get("outcome").is_none(), "{doc}");
        assert!(doc["run"][0].get("reason").is_none(), "{doc}");
        assert_eq!(from_toml(&doc).expect("parses").runs[0].outcome, None);

        store.runs[0].outcome = Some(RunOutcome::Abandoned);
        store.runs[0].reason = "The session died.".to_string();
        let read = from_toml(&to_toml(&store)).expect("parses");
        assert_eq!(read.runs[0].outcome, Some(RunOutcome::Abandoned));
        assert_eq!(read.runs[0].reason, "The session died.");
    }

    #[test]
    fn a_run_omits_its_optional_keys_while_empty() {
        let doc = to_toml(&fixture());
        for key in [
            "workflow",
            "args_hash",
            "session",
            "tasks",
            "store_digest",
            "digest_at",
        ] {
            assert!(doc["run"][0].get(key).is_some(), "{key}: {doc}");
            assert!(doc["run"][1].get(key).is_none(), "{key}: {doc}");
        }
    }

    #[test]
    fn empty_workflow_keys_in_a_stored_run_read_as_unset() {
        let mut raw = to_toml(&fixture());
        let row = record_mut(&mut raw, "run");
        row.insert("workflow".to_string(), TomlValue::String(String::new()));
        row.insert("args_hash".to_string(), TomlValue::String(String::new()));
        let read = from_toml(&raw).expect("parses");
        assert_eq!(read.runs[0].workflow, "");
        assert_eq!(read.runs[0].args_hash, "");
        assert!(to_toml(&read)["run"][0].get("workflow").is_none());
    }

    #[test]
    fn a_run_is_open_only_with_no_finished_time_skip_reason_or_outcome() {
        let open = Run {
            skip_reason: String::new(),
            ..fixture().runs[1].clone()
        };
        assert!(open.is_open());
        assert!(
            !Run {
                finished: Some(at("2026-11-05T13:30:00Z")),
                ..open.clone()
            }
            .is_open()
        );
        assert!(
            !Run {
                skip_reason: "Low risk.".to_string(),
                ..open.clone()
            }
            .is_open()
        );
        assert!(
            !Run {
                outcome: Some(RunOutcome::Abandoned),
                ..open
            }
            .is_open()
        );
    }

    #[test]
    fn an_unknown_run_outcome_is_refused() {
        let mut raw = to_toml(&fixture());
        record_mut(&mut raw, "run").insert(
            "outcome".to_string(),
            TomlValue::String("exploded".to_string()),
        );
        let message = from_toml(&raw).expect_err("refused").to_string();
        assert!(message.contains("exploded"), "{message}");
    }

    #[test]
    fn a_finished_that_is_no_datetime_is_refused() {
        let mut raw = to_toml(&fixture());
        record_mut(&mut raw, "run").insert(
            "finished".to_string(),
            TomlValue::String("soon".to_string()),
        );
        let message = from_toml(&raw).expect_err("refused").to_string();
        assert!(message.contains("soon"), "{message}");
    }

    #[test]
    fn crlf_text_normalises_to_lf_on_both_sides() {
        let mut store = fixture();
        store.decisions[0].why = "One.\r\nTwo.".to_string();
        store.decisions[0].rejected[0].because = "Three.\r\nFour.".to_string();
        let doc = to_toml(&store);
        assert_eq!(doc["decision"][0]["why"].as_str(), Some("One.\nTwo."));
        assert_eq!(
            doc["decision"][0]["rejected"][0]["because"].as_str(),
            Some("Three.\nFour.")
        );

        let mut raw = to_toml(&fixture());
        record_mut(&mut raw, "decision").insert(
            "why".to_string(),
            TomlValue::String("One.\r\nTwo.".to_string()),
        );
        assert_eq!(
            from_toml(&raw).expect("parses").decisions[0].why,
            "One.\nTwo."
        );
    }

    #[test]
    fn minting_runs_per_prefix_from_the_highest_row() {
        let mut store = PlanStore::default();
        assert_eq!(store.mint_id(RecordKind::Decision), "D1");
        assert_eq!(store.mint_id(RecordKind::Contract), "C1");
        assert_eq!(store.mint_id(RecordKind::Handover), "H1");

        let mut store = fixture();
        store.id_high_water.clear();
        assert_eq!(store.mint_id(RecordKind::Decision), "D2");
        assert_eq!(store.mint_id(RecordKind::Contract), "C2");
    }

    #[test]
    fn a_removed_top_id_is_never_minted_again() {
        let mut store = PlanStore::default();
        let first = store.mint_id(RecordKind::Handover);
        store.handovers.push(Handover {
            id: first,
            reason: None,
            action: String::new(),
            when: String::new(),
            done_when: String::new(),
            source_task: 1,
            done: false,
            blocks: Vec::new(),
            ready_check: String::new(),
            note: String::new(),
        });
        store.handovers.clear();

        let mut reread = from_toml(&to_toml(&store)).expect("parses");
        assert_eq!(reread.mint_id(RecordKind::Handover), "H2");
    }

    /// `items remove --raw-store` writes this table, so a plan write dropping
    /// it would lose the mark that repair left.
    #[test]
    fn a_mark_left_by_the_items_verbs_survives_a_write() {
        let mut raw = TomlValue::Table(Table::new());
        let mut marks = Table::new();
        marks.insert("D".to_string(), TomlValue::Integer(9));
        raw.as_table_mut()
            .expect("root table")
            .insert("id_high_water".to_string(), TomlValue::Table(marks));

        let mut store = from_toml(&to_toml(&from_toml(&raw).expect("parses"))).expect("parses");
        assert_eq!(store.mint_id(RecordKind::Decision), "D10");
    }
}
