//! Store, milestone and task-row types, and their TOML conversions.
//!
//! ```toml
//! schema_version = 8
//! last_updated = 2026-09-07
//! audit = true
//! id_high_water = 12
//! side tables / [[milestones]] / [[changes]] / [[items]]
//! ```
//!
//! One `[[milestones]]` row holds a milestone's id, its `rationale` and its
//! execution facts, read as one `MilestoneSpec`; a row recording no execution
//! fact is written as its id and rationale alone. `to_toml` inserts keys in
//! that order and `preserve_order` holds it, so a write is byte-stable with no
//! sort step. Bodies are LF-normalised on both read and write: a lone `\r`
//! forces `toml`'s writer into the escaped `"""` form. Unknown keys are
//! dropped — the store is tool-owned and every write re-emits it from this
//! shape.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use anyhow::{Result, anyhow};
use jiff::Timestamp;
use toml::Value as TomlValue;
use toml::map::Map;
use toml::value::Datetime;

use super::surfaces::{Surface, surfaces_from_toml, surfaces_to_toml};
use crate::errors::{ErrorKind, tagged_err};
use crate::io::LAST_UPDATED;
use crate::time::{as_date, instant};

/// The one version this binary reads and writes. A store at any other version
/// predates the layout this binary knows, and the migration brings it across.
pub(crate) const SCHEMA_VERSION: i64 = 8;

/// `elaboration` for a milestone recording none: detail upfront is the norm.
pub(crate) const ELABORATION_UPFRONT: &str = "upfront";
pub(crate) const ELABORATION_DEFERRED: &str = "deferred";
pub(crate) const ELABORATION_ELABORATED: &str = "elaborated";
/// Set by `plan milestone drop` alone, and final.
pub(crate) const ELABORATION_DROPPED: &str = "dropped";

pub(crate) const KIND_FORWARD: &str = "forward";
pub(crate) const KIND_FALSIFIER: &str = "falsifier";
pub(crate) const KIND_GUARD: &str = "guard";
pub(crate) const ACCEPT_KINDS: [&str; 3] = [KIND_FORWARD, KIND_FALSIFIER, KIND_GUARD];

pub(crate) const RUN_BY_WORKER: &str = "worker";
pub(crate) const RUN_BY_GATE: &str = "gate";
pub(crate) const RUN_BY_COVERED: &str = "covered";
/// A judged acceptance: an inspector reads `behaviour` against the entry's
/// `states`, so it has no command and nothing probes it.
pub(crate) const RUN_BY_LOOK: &str = "look";
pub(crate) const RUN_BY_OWNERS: [&str; 4] =
    [RUN_BY_WORKER, RUN_BY_GATE, RUN_BY_COVERED, RUN_BY_LOOK];

/// An accept check whose command changes something outside the working tree,
/// such as a deploy or an install; only the gate may run it.
pub(crate) const EFFECT_EXTERNAL: &str = "external";
pub(crate) const EFFECTS: [&str; 1] = [EFFECT_EXTERNAL];

pub(crate) const BINDING_REQUIRED: &str = "required";
pub(crate) const BINDING_SUGGESTED: &str = "suggested";
pub(crate) const MEANS_BINDINGS: [&str; 2] = [BINDING_REQUIRED, BINDING_SUGGESTED];

/// The one probe verdict that clears `plan/probe-unhealthy`.
pub(crate) const VERDICT_HEALTHY: &str = "healthy";

/// The verdicts of a premise's probe.
pub(crate) const VERDICT_HOLDS: &str = "holds";
pub(crate) const VERDICT_FAILS: &str = "fails";

/// Opens the `[[changes]]` key of a milestone's rows, which no task's trail shares.
pub(crate) const MILESTONE_REF_PREFIX: &str = "milestone:";

/// The `[[changes]]` key of the milestone `id`.
pub(crate) fn milestone_ref(id: &str) -> String {
    format!("{MILESTONE_REF_PREFIX}{id}")
}

/// The trail field of a row that changed milestone. A removal writes one too,
/// with an empty `new`.
pub(crate) const MILESTONE_FIELD: &str = "milestone";

/// The trail field of a milestone deferred, elaborated or dropped.
pub(crate) const ELABORATION_FIELD: &str = "elaboration";

/// The agents whose name on a row says a worker has started it.
pub(crate) const WORKER_AGENTS: [&str; 2] = ["plan-worker-lite", "plan-worker-deep"];

/// Who a `[[changes]]` row names when the caller gives no `actor`.
pub(crate) const DEFAULT_ACTOR: &str = "orchestrator";

type Table = Map<String, TomlValue>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Store {
    /// The version as read. `to_toml` stamps from the store's content instead.
    pub(crate) schema_version: i64,
    /// Bare TOML date, absent until the first mutation stamps it.
    pub(crate) last_updated: Option<Datetime>,
    /// The annotation a `Files` entry carried in the plan, keyed by `ref` and
    /// path. A row's `files` holds bare paths — every consumer of a file claim
    /// compares them — so an annotation the author wrote has nowhere else to
    /// live and the render would drop it.
    pub(crate) file_notes: Vec<FileNote>,
    /// Backlog items a row closes or references, keyed by `ref`.
    pub(crate) backlog_links: Vec<BacklogLink>,
    /// Review findings a row fixes or settles, keyed by `ref`.
    pub(crate) finding_links: Vec<FindingLink>,
    /// Set by approval: from then on a plan field changes only with a reason,
    /// and each change leaves a row in `changes`.
    pub(crate) audit: bool,
    /// The highest id a removal retired from the store, `0` while none has.
    /// Plan records and premises name tasks by id, so a retired id must never
    /// be minted for another task.
    pub(crate) id_high_water: u32,
    pub(crate) specs: Vec<TaskSpec>,
    /// The milestones in store order, each id once.
    pub(crate) milestones: Vec<MilestoneSpec>,
    /// The audit trail, keyed by `ref` or `milestone:<id>`. Outlives the row it
    /// records, so a removal stays visible as a tombstone.
    pub(crate) changes: Vec<Change>,
    pub(crate) items: Vec<TaskRow>,
}

/// One `Files` entry's trailing annotation — `(new)` and the like — against
/// the row that claims the path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FileNote {
    pub(crate) r#ref: String,
    pub(crate) file: String,
    pub(crate) note: String,
}

impl FileNote {
    fn is_empty(&self) -> bool {
        self.r#ref.is_empty() || self.file.is_empty() || self.note.trim().is_empty()
    }

    /// The concern a note of the form `(owns: <concern>)` declares its file the
    /// owner of, blank when the form names none. The form opens the note or
    /// follows its one leading parenthetical, such as `(new)`; anywhere else it
    /// is prose.
    pub(crate) fn owned_concern(&self) -> Option<&str> {
        let (first, rest) = parenthetical(&self.note)?;
        owns_form(first).or_else(|| owns_form(parenthetical(rest)?.0))
    }
}

/// The inside of the parenthetical `text` opens with, to its matching `)`, and
/// the text after it.
fn parenthetical(text: &str) -> Option<(&str, &str)> {
    let inner = text.trim_start().strip_prefix('(')?;
    let mut depth = 1;
    for (at, ch) in inner.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some((&inner[..at], &inner[at + 1..]));
        }
    }
    None
}

fn owns_form(inner: &str) -> Option<&str> {
    let (word, concern) = inner.split_once(':')?;
    word.trim()
        .eq_ignore_ascii_case("owns")
        .then(|| concern.trim())
}

/// The change a `Files` note declares for its path; a note declaring neither
/// is an edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileKind {
    New,
    Delete,
}

impl FileKind {
    /// Reads only a note opening with a parenthetical whose first word, spaces
    /// aside, is the whole of it or is followed by `,`, `;`, `:` or `—`, so
    /// `(new thread)`, an addition to an existing file, is no new file. The
    /// word is `new`, `create` or `created` for a new file and `delete`,
    /// `deleted`, `remove` or `removed` for a deletion, in any case.
    pub(crate) fn of_note(note: &str) -> Option<Self> {
        let inner = note.trim_start().strip_prefix('(')?.trim_start();
        let word_len = inner
            .find(|ch: char| !ch.is_alphabetic())
            .unwrap_or(inner.len());
        let (word, rest) = inner.split_at(word_len);
        if !rest.trim_start().starts_with([')', ',', ';', ':', '—']) {
            return None;
        }
        match word.to_lowercase().as_str() {
            "new" | "create" | "created" => Some(Self::New),
            "delete" | "deleted" | "remove" | "removed" => Some(Self::Delete),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BacklogLink {
    pub(crate) r#ref: String,
    pub(crate) closes: Vec<String>,
    pub(crate) refs: Vec<String>,
}

impl BacklogLink {
    fn is_empty(&self) -> bool {
        self.r#ref.is_empty() || (self.closes.is_empty() && self.refs.is_empty())
    }
}

/// `store` is the review store's repo-relative path. `fixes` are findings the
/// row's work resolves; `settles` are findings it investigates and proposes a
/// fix for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FindingLink {
    pub(crate) r#ref: String,
    pub(crate) store: String,
    pub(crate) fixes: Vec<String>,
    pub(crate) settles: Vec<String>,
}

impl FindingLink {
    pub(crate) fn is_empty(&self) -> bool {
        self.r#ref.is_empty() || (self.fixes.is_empty() && self.settles.is_empty())
    }
}

/// A row's spec, keyed by `ref`. Vocabulary fields here and below stay `String`
/// so the writers, not the reader, decide what is out of vocabulary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TaskSpec {
    pub(crate) r#ref: String,
    pub(crate) outcome: String,
    pub(crate) constraints: Vec<String>,
    pub(crate) accept: Vec<Accept>,
    pub(crate) premises: Vec<Premise>,
    pub(crate) means: Vec<Means>,
    pub(crate) design: Vec<String>,
    pub(crate) precedent: Vec<String>,
    pub(crate) executor: String,
    /// The id of the milestone surface the row builds, `""` for none.
    pub(crate) surface: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Accept {
    pub(crate) behaviour: String,
    /// Must exit non-zero when `behaviour` does not hold.
    pub(crate) check: String,
    pub(crate) kind: String,
    /// The positive control's command; `""` when there is none.
    pub(crate) positive: String,
    /// An absent key reads as `true`, so only an explicit `false` is probed and
    /// an unlabelled command never runs.
    pub(crate) writes_build: bool,
    /// `""` when absent, which `owner` derives from `writes_build`.
    pub(crate) run_by: String,
    /// The gate command a `covered` check is covered by; `""` when absent.
    pub(crate) covered_by: String,
    /// The milestone capture states a `look` entry is judged on; empty on
    /// every other owner.
    pub(crate) states: Vec<String>,
    /// `external` for a command with an effect outside the working tree; `""`
    /// when absent.
    pub(crate) effect: String,
    /// Seconds the check is expected to run: `plan task-check` leaves one
    /// longer than its budget to the gate, which sizes its timeout from it.
    pub(crate) expected_s: Option<u64>,
    pub(crate) probe: Option<Probe>,
}

impl Accept {
    /// Who runs the check: the stored `run_by`, else `worker` for a check marked
    /// as not writing the build and `gate` for any other.
    pub(crate) fn owner(&self) -> &str {
        if !self.run_by.is_empty() {
            &self.run_by
        } else if self.writes_build {
            RUN_BY_GATE
        } else {
            RUN_BY_WORKER
        }
    }

    /// Why `run_by`, `covered_by`, `states` and `effect` cannot stand together
    /// with `writes_build` and `check`, `None` when they can. A worker may
    /// own a check that builds, a `look` entry is judged, never run, and only
    /// the gate runs a command with an external effect, so no probe ever does.
    pub(crate) fn owner_problem(&self) -> Option<String> {
        if !self.run_by.is_empty() && !RUN_BY_OWNERS.contains(&self.run_by.as_str()) {
            return Some(format!(
                "`run_by` is `{}` — expected one of {}",
                self.run_by,
                RUN_BY_OWNERS.join(", ")
            ));
        }
        if !self.effect.is_empty() {
            if !EFFECTS.contains(&self.effect.as_str()) {
                return Some(format!(
                    "`effect` is `{}` — expected one of {}",
                    self.effect,
                    EFFECTS.join(", ")
                ));
            }
            if self.owner() != RUN_BY_GATE {
                return Some(format!(
                    "`effect = \"{}\"` is allowed only on a check the gate runs, and this \
                     one's owner is `{}`",
                    self.effect,
                    self.owner()
                ));
            }
        }
        if self.run_by == RUN_BY_LOOK {
            if self.states.is_empty() {
                return Some(
                    "`run_by = \"look\"` needs `states`: the capture states it is judged on"
                        .to_string(),
                );
            }
            if !self.check.trim().is_empty() {
                return Some(
                    "`run_by = \"look\"` needs an empty `check`: an inspector judges the \
                     behaviour, nothing runs"
                        .to_string(),
                );
            }
        } else if !self.states.is_empty() {
            return Some("`states` is allowed only with `run_by = \"look\"`".to_string());
        }
        match (self.run_by == RUN_BY_COVERED, self.covered_by.is_empty()) {
            (true, true) => Some("`run_by = \"covered\"` needs a `covered_by` gate".to_string()),
            (false, false) => {
                Some("`covered_by` is allowed only with `run_by = \"covered\"`".to_string())
            }
            _ => None,
        }
    }
}

/// One probe run against an `Accept`. An rc is `None` for a control that did
/// not run, which a missing positive command makes the normal case for `pos_rc`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Probe {
    pub(crate) at: String,
    pub(crate) neg_rc: Option<i64>,
    pub(crate) pos_rc: Option<i64>,
    pub(crate) verdict: String,
    /// The content digest of the tree a premise was checked on, held only when
    /// the tree read the same as its verdict was recorded; always `None` on an
    /// accept entry's probe.
    pub(crate) tree: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Premise {
    pub(crate) claim: String,
    pub(crate) check: String,
    /// `base` or `after:<id>`.
    pub(crate) at: String,
    /// `neg_rc` holds the check's exit code; `pos_rc` is always `None`.
    pub(crate) probe: Option<Probe>,
}

/// The `at` of a premise checked before any task runs; the other form,
/// `after:<id>`, is read by [`premise_target`].
pub(crate) const PREMISE_AT_BASE: &str = "base";

/// The id in a canonical `after:<id>`. `after:+3` and `after:007` read as
/// nothing: a reader joining on the stored string would miss the row.
pub(crate) fn premise_target(at: &str) -> Option<u32> {
    let id = at.strip_prefix("after:")?;
    id.parse::<u32>().ok().filter(|n| n.to_string() == id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Means {
    pub(crate) text: String,
    pub(crate) binding: String,
    pub(crate) detail: String,
}

/// One `[[milestones]]` row: a milestone's id, its goal as `rationale`, and
/// its execution facts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MilestoneSpec {
    pub(crate) id: String,
    pub(crate) rationale: String,
    pub(crate) gates: Vec<String>,
    pub(crate) elaboration: String,
    pub(crate) defer_reason: String,
    pub(crate) gate_probes: Vec<GateProbe>,
    pub(crate) after: Vec<String>,
    /// The capture states the milestone's visual pass judges.
    pub(crate) ui_states: Vec<String>,
    /// Planted-defect states the inspector must fail.
    pub(crate) ui_controls: Vec<String>,
    /// What each named state or control shows, with its route and fixture.
    /// A control's text reads like a clean state's: only `ui_controls` marks it.
    pub(crate) ui_describe: BTreeMap<String, String>,
    /// Gates, each the exact command of one of `gates`, whose effect reaches
    /// outside the working tree.
    pub(crate) external_gates: Vec<String>,
    /// Comparison or snapshot gates, each the exact command of one of `gates`,
    /// whose verdict is proved on the unchanged tree.
    pub(crate) baseline_gates: Vec<String>,
    /// At most one proof per baseline gate.
    pub(crate) baseline_proofs: Vec<BaselineProof>,
    /// Whether the milestone adds or reshapes a UI surface; `None` until the
    /// call is recorded.
    pub(crate) ui: Option<bool>,
    /// Commands that rerun only the named failed tests of one of `gates`.
    pub(crate) gate_reruns: Vec<GateRerun>,
    /// Lock files one of `gates` takes, which a reap may remove.
    pub(crate) gate_locks: Vec<GateLock>,
    /// Repo-relative directories the base tree links from the main tree.
    pub(crate) base_links: Vec<String>,
    /// Repo-relative untracked or ignored files the base tree copies in.
    pub(crate) base_copies: Vec<String>,
    /// Repo-relative directories whose git-ignored files the base tree takes in.
    pub(crate) base_overlays: Vec<String>,
    /// The command run after a base rerun, `""` when the milestone sets none.
    pub(crate) base_cleanup: String,
    /// The brief's success criterion ids, `S<n>`, the milestone works towards.
    pub(crate) serves: Vec<String>,
    /// What kind of support work the milestone is, `""` when none is recorded.
    pub(crate) support: String,
    /// Why the milestone was dropped, `""` while it is not.
    pub(crate) drop_reason: String,
    /// The ids of the rows the drop removed, ascending. A plan record naming
    /// one is settled rather than dangling.
    pub(crate) dropped_rows: Vec<u32>,
    /// The files those rows claimed, in `normal_path` form.
    pub(crate) dropped_files: Vec<String>,
    /// The surfaces the milestone builds or reshapes. A milestone holds these
    /// or the `ui_*` lists, never both.
    pub(crate) surfaces: Vec<Surface>,
}

/// The template that reruns only the failed tests of `gate`, one of its
/// milestone's gates; `{ids}`, `{ids_regex}` and `{ids_each:<flag>}` stand for
/// the failed ids.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GateRerun {
    pub(crate) gate: String,
    pub(crate) rerun: String,
}

/// A repo-relative lock file that `gate`, one of its milestone's gates, takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GateLock {
    pub(crate) gate: String,
    pub(crate) lock: String,
}

pub(crate) const BASELINE_PASS: &str = "pass";
pub(crate) const BASELINE_FAIL: &str = "fail";
pub(crate) const BASELINE_NULL_CONTROL: &str = "null-control";

/// The verdict of a baseline gate run on the unchanged tree. A `null-control`
/// proof names in `task` the milestone row whose accept runs the gate's tool on
/// the base against itself; `pass` and `fail` carry no task.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BaselineProof {
    pub(crate) gate: String,
    pub(crate) verdict: String,
    pub(crate) at: Option<Datetime>,
    pub(crate) task: Option<u32>,
}

/// A cheap command that fails where `gate`, one of its milestone's gates, cannot
/// pass in this environment. `verdict` is `holds`, `fails` or `broken` once
/// recorded, `""` before; `at` is the head it was recorded at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GateProbe {
    pub(crate) gate: String,
    pub(crate) probe: String,
    pub(crate) verdict: String,
    pub(crate) at: String,
}

impl MilestoneSpec {
    /// A milestone recording no execution fact.
    pub(crate) fn new(id: &str, rationale: &str) -> Self {
        Self {
            id: id.to_string(),
            rationale: rationale.to_string(),
            gates: Vec::new(),
            elaboration: ELABORATION_UPFRONT.to_string(),
            defer_reason: String::new(),
            gate_probes: Vec::new(),
            after: Vec::new(),
            ui_states: Vec::new(),
            ui_controls: Vec::new(),
            ui_describe: BTreeMap::new(),
            external_gates: Vec::new(),
            baseline_gates: Vec::new(),
            baseline_proofs: Vec::new(),
            ui: None,
            gate_reruns: Vec::new(),
            gate_locks: Vec::new(),
            base_links: Vec::new(),
            base_copies: Vec::new(),
            base_overlays: Vec::new(),
            base_cleanup: String::new(),
            serves: Vec::new(),
            support: String::new(),
            drop_reason: String::new(),
            dropped_rows: Vec::new(),
            dropped_files: Vec::new(),
            surfaces: Vec::new(),
        }
    }

    pub(crate) fn surface(&self, id: &str) -> Option<&Surface> {
        self.surfaces.iter().find(|surface| surface.id == id)
    }

    pub(crate) fn is_deferred(&self) -> bool {
        self.elaboration == ELABORATION_DEFERRED
    }

    pub(crate) fn is_dropped(&self) -> bool {
        self.elaboration == ELABORATION_DROPPED
    }

    /// Whether the row records any execution fact, which decides whether its
    /// fact keys are written.
    pub(crate) fn has_facts(&self) -> bool {
        *self != Self::new(&self.id, &self.rationale)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) at: Option<Datetime>,
    pub(crate) r#ref: String,
    pub(crate) field: String,
    pub(crate) old: String,
    pub(crate) new: String,
    pub(crate) actor: String,
    pub(crate) reason: String,
}

impl Change {
    /// An entry with no readable time counts as not written later.
    pub(crate) fn written_after(&self, since: Timestamp) -> bool {
        self.at
            .as_ref()
            .and_then(instant)
            .is_some_and(|at| at > since)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TaskRow {
    pub(crate) id: u32,
    pub(crate) r#ref: String,
    pub(crate) title: String,
    pub(crate) effort: Effort,
    pub(crate) status: Status,
    /// The milestone the task belongs to; `""` for none.
    pub(crate) milestone: String,
    pub(crate) files: Vec<String>,
    pub(crate) needs: Vec<u32>,
    pub(crate) coupling: Vec<u32>,
    pub(crate) action: String,
    pub(crate) detail: String,
    pub(crate) agent: String,
    pub(crate) commit: String,
}

impl TaskRow {
    /// Whether the row carries a commit; a blank one is none.
    pub(crate) fn has_commit(&self) -> bool {
        !self.commit.trim().is_empty()
    }

    /// Whether the row is done and stamped with the commit it landed in.
    pub(crate) fn is_committed(&self) -> bool {
        self.status == Status::Done && self.has_commit()
    }

    /// Whether a worker has started the row and no commit holds its edits yet,
    /// so they are in the working tree.
    pub(crate) fn is_started(&self) -> bool {
        WORKER_AGENTS.contains(&self.agent.as_str()) && !self.has_commit()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Status {
    #[default]
    Pending,
    InProgress,
    Done,
    Failed,
    Deferred,
    Parked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Effort {
    S,
    M,
    L,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            last_updated: None,
            file_notes: Vec::new(),
            backlog_links: Vec::new(),
            finding_links: Vec::new(),
            audit: false,
            id_high_water: 0,
            specs: Vec::new(),
            milestones: Vec::new(),
            changes: Vec::new(),
            items: Vec::new(),
        }
    }
}

/// The refusal of an id [`Store::find`] finds no row for.
pub(crate) fn unknown_task(id: u32) -> anyhow::Error {
    tagged_err(
        ErrorKind::NotFound,
        None,
        format!("no task {id} in the store"),
    )
}

/// The refusal of an id [`MilestoneSpec::surface`] finds no surface for.
pub(crate) fn unknown_surface(milestone: &str, id: &str) -> anyhow::Error {
    tagged_err(
        ErrorKind::NotFound,
        None,
        format!("milestone `{milestone}` holds no surface `{id}`"),
    )
}

impl Store {
    pub(crate) fn next_id(&self) -> u32 {
        self.items
            .iter()
            .map(|row| row.id)
            .fold(self.id_high_water, u32::max)
            .saturating_add(1)
    }

    pub(crate) fn find(&self, id: u32) -> Option<&TaskRow> {
        self.items.iter().find(|row| row.id == id)
    }

    pub(crate) fn find_ref(&self, r#ref: &str) -> Option<&TaskRow> {
        self.items.iter().find(|row| row.r#ref == r#ref)
    }

    pub(crate) fn milestone_refs(&self, milestone: &str) -> BTreeSet<&str> {
        self.items
            .iter()
            .filter(|row| row.milestone == milestone)
            .map(|row| row.r#ref.as_str())
            .collect()
    }

    /// The findings the milestone's rows fix, by review store path: in store
    /// order of the rows, then of each row's links, each finding once.
    pub(crate) fn fixed_findings(&self, milestone: &str) -> BTreeMap<&str, Vec<&str>> {
        let mut fixed: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for row in self.items.iter().filter(|row| row.milestone == milestone) {
            for link in self.finding_links.iter().filter(|l| l.r#ref == row.r#ref) {
                for finding in &link.fixes {
                    let findings = fixed.entry(link.store.as_str()).or_default();
                    if !findings.contains(&finding.as_str()) {
                        findings.push(finding);
                    }
                }
            }
        }
        fixed
    }

    pub(crate) fn file_note(&self, r#ref: &str, file: &str) -> Option<&str> {
        self.file_notes
            .iter()
            .find(|entry| entry.r#ref == r#ref && entry.file == file)
            .map(|entry| entry.note.as_str())
    }

    pub(crate) fn links_for(&self, r#ref: &str) -> Option<&BacklogLink> {
        self.backlog_links.iter().find(|entry| entry.r#ref == r#ref)
    }

    pub(crate) fn spec_for(&self, r#ref: &str) -> Option<&TaskSpec> {
        self.specs.iter().find(|entry| entry.r#ref == r#ref)
    }

    /// Accept entry `index`, counted from 0, of the row with id `task`.
    pub(crate) fn accept_of(&self, task: u32, index: usize) -> Option<&Accept> {
        self.accept_of_ref(&self.find(task)?.r#ref, index)
    }

    pub(crate) fn accept_of_ref(&self, r#ref: &str, index: usize) -> Option<&Accept> {
        self.spec_for(r#ref)?.accept.get(index)
    }

    /// The surface `row` builds, `None` when its spec names none.
    pub(crate) fn surface_of(&self, row: &TaskRow) -> Option<&str> {
        self.spec_for(&row.r#ref)
            .map(|spec| spec.surface.as_str())
            .filter(|surface| !surface.is_empty())
    }

    pub(crate) fn in_deferred_milestone(&self, row: &TaskRow) -> bool {
        self.milestone(&row.milestone)
            .is_some_and(MilestoneSpec::is_deferred)
    }

    pub(crate) fn milestone(&self, id: &str) -> Option<&MilestoneSpec> {
        self.milestones.iter().find(|spec| spec.id == id)
    }

    /// Whether milestone `id` holds rows and every one is committed.
    pub(crate) fn milestone_committed(&self, id: &str) -> bool {
        let mut rows = self
            .items
            .iter()
            .filter(|row| row.milestone == id)
            .peekable();
        rows.peek().is_some() && rows.all(TaskRow::is_committed)
    }

    /// Whether `spec` is dropped and still holds no row. A row put in it after
    /// the drop is live work, so the milestone then reads by its rows again.
    pub(crate) fn finished_by_drop(&self, spec: &MilestoneSpec) -> bool {
        spec.is_dropped() && !self.items.iter().any(|row| row.milestone == spec.id)
    }

    /// The refs a task's audit trail is keyed on, live or tombstoned. A ref names
    /// one task's trail for the life of the store, so none of these can be claimed
    /// by a row that does not already hold it.
    pub(crate) fn trail_refs(&self) -> impl Iterator<Item = &str> {
        self.changes
            .iter()
            .map(|change| change.r#ref.as_str())
            .filter(|r#ref| !r#ref.starts_with(MILESTONE_REF_PREFIX))
    }

    /// Drops the file notes, backlog links, finding links and spec keyed on
    /// `ref`, so a row claiming a freed `ref` does not read a removed row's
    /// entries as its own. `changes` stays: a tombstone must outlive the row it
    /// records.
    pub(crate) fn drop_ref_entries(&mut self, r#ref: &str) {
        self.file_notes.retain(|entry| entry.r#ref != r#ref);
        self.backlog_links.retain(|entry| entry.r#ref != r#ref);
        self.finding_links.retain(|entry| entry.r#ref != r#ref);
        self.specs.retain(|entry| entry.r#ref != r#ref);
    }
}

impl Status {
    pub(crate) const VOCABULARY: &'static [&'static str] = &[
        "pending",
        "in-progress",
        "done",
        "failed",
        "deferred",
        "parked",
    ];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::InProgress => "in-progress",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Deferred => "deferred",
            Self::Parked => "parked",
        }
    }

    /// Case-sensitive: `Done` is not `done`.
    pub(crate) fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pending" => Some(Self::Pending),
            "in-progress" => Some(Self::InProgress),
            "done" => Some(Self::Done),
            "failed" => Some(Self::Failed),
            "deferred" => Some(Self::Deferred),
            "parked" => Some(Self::Parked),
            _ => None,
        }
    }

    fn parse_in_row(raw: &str, id: u32) -> Result<Self> {
        Self::parse(raw).ok_or_else(|| {
            anyhow!(
                "task {id}: unknown status `{raw}` — expected one of {}",
                Self::VOCABULARY.join(", ")
            )
        })
    }
}

impl Effort {
    pub(crate) const VOCABULARY: &'static [&'static str] = &["S", "M", "L"];

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::S => "S",
            Self::M => "M",
            Self::L => "L",
        }
    }

    /// Case-sensitive: `s` is not `S`.
    pub(crate) fn parse(raw: &str) -> Option<Self> {
        match raw {
            "S" => Some(Self::S),
            "M" => Some(Self::M),
            "L" => Some(Self::L),
            _ => None,
        }
    }

    fn parse_in_row(raw: &str, id: u32) -> Result<Self> {
        Self::parse(raw).ok_or_else(|| {
            anyhow!(
                "task {id}: unknown effort `{raw}` — expected one of {}",
                Self::VOCABULARY.join(", ")
            )
        })
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl fmt::Display for Effort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The form a row's `files` path and a path naming it are compared in, with
/// backslashes folded and any leading `./` gone. Stored paths stay as written.
pub(crate) fn normal_path(path: &str) -> String {
    path.replace('\\', "/").trim_start_matches("./").to_string()
}

pub(crate) fn from_toml(doc: &TomlValue) -> Result<Store> {
    let root = doc
        .as_table()
        .ok_or_else(|| anyhow!("tasks store root is not a table"))?;

    let schema_version = root.get("schema_version").and_then(TomlValue::as_integer);
    // A newer store holds keys this shape drops, and the next write would
    // re-emit it still stamped with its own version — the loss is invisible
    // to the binary that wrote it.
    if let Some(version) = schema_version.filter(|version| *version > SCHEMA_VERSION) {
        return Err(anyhow!(
            "tasks store schema_version {version} is newer than the supported \
             {SCHEMA_VERSION} — upgrade tomlctl to read this store"
        ));
    }
    if schema_version != Some(SCHEMA_VERSION) {
        let found = schema_version.map_or_else(|| "no".to_string(), |v| v.to_string());
        return Err(unmigrated(&format!(
            "the tasks store holds schema_version {found}, not {SCHEMA_VERSION}"
        )));
    }
    // A hand-edited store at this version may still carry the pre-8
    // membership keys; dropping them would lose each row's milestone.
    if root.contains_key("checkpoints") {
        return Err(unmigrated(
            "the tasks store holds a [[checkpoints]] table, which schema_version 8 folded into \
             [[milestones]]",
        ));
    }
    let milestones = table_array(root, "milestones")?
        .iter()
        .enumerate()
        .map(|(index, value)| milestone_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    let items = table_array(root, "items")?
        .iter()
        .enumerate()
        .map(|(index, value)| row_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    let mut file_notes = table_array(root, "file_notes")?
        .iter()
        .enumerate()
        .map(|(index, value)| file_note_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    file_notes.retain(|entry| !entry.is_empty());
    let mut backlog_links = table_array(root, "backlog_links")?
        .iter()
        .enumerate()
        .map(|(index, value)| backlog_link_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    backlog_links.retain(|entry| !entry.is_empty());
    let mut finding_links = table_array(root, "finding_links")?
        .iter()
        .enumerate()
        .map(|(index, value)| finding_link_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    finding_links.retain(|entry| !entry.is_empty());
    let mut specs = table_array(root, "specs")?
        .iter()
        .enumerate()
        .map(|(index, value)| spec_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    specs.retain(|entry| !entry.r#ref.is_empty());
    let mut changes = table_array(root, "changes")?
        .iter()
        .enumerate()
        .map(|(index, value)| change_from_toml(value, index))
        .collect::<Result<Vec<_>>>()?;
    changes.retain(|entry| !entry.r#ref.is_empty());
    // Strict where a malformed `writes_build` is not: reading this flag as
    // false would lift the audit requirement off an approved plan.
    let audit = match root.get("audit") {
        Some(raw) => raw
            .as_bool()
            .ok_or_else(|| anyhow!("`audit` is not a boolean"))?,
        None => false,
    };
    // Strict on the same terms: reading a damaged mark as `0` would mint a
    // retired id and erase the mark at the next write.
    let id_high_water = match root.get("id_high_water") {
        Some(raw) => raw
            .as_integer()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| anyhow!("`id_high_water` is not a non-negative integer"))?,
        None => 0,
    };

    Ok(Store {
        schema_version: SCHEMA_VERSION,
        last_updated: root.get(LAST_UPDATED).and_then(as_date),
        file_notes,
        backlog_links,
        finding_links,
        audit,
        id_high_water,
        specs,
        milestones,
        changes,
        items,
    })
}

pub(crate) fn to_toml(store: &Store) -> TomlValue {
    let Store {
        schema_version: _,
        last_updated,
        file_notes,
        backlog_links,
        finding_links,
        audit,
        id_high_water,
        specs,
        milestones,
        changes,
        items,
    } = store;

    let finding_links: Vec<TomlValue> = finding_links
        .iter()
        .filter(|entry| !entry.is_empty())
        .map(finding_link_to_toml)
        .collect();
    let specs: Vec<TomlValue> = specs
        .iter()
        .filter(|entry| !entry.r#ref.is_empty())
        .map(spec_to_toml)
        .collect();
    let milestones: Vec<TomlValue> = milestones
        .iter()
        .filter(|entry| !entry.id.is_empty())
        .map(milestone_to_toml)
        .collect();
    let changes: Vec<TomlValue> = changes
        .iter()
        .filter(|entry| !entry.r#ref.is_empty())
        .map(change_to_toml)
        .collect();

    let mut root = Table::new();
    root.insert(
        "schema_version".to_string(),
        TomlValue::Integer(SCHEMA_VERSION),
    );
    if let Some(date) = last_updated {
        root.insert(LAST_UPDATED.to_string(), TomlValue::Datetime(*date));
    }
    if *audit {
        root.insert("audit".to_string(), TomlValue::Boolean(true));
    }
    if *id_high_water > 0 {
        root.insert(
            "id_high_water".to_string(),
            TomlValue::Integer(i64::from(*id_high_water)),
        );
    }
    // Each side table is omitted while empty rather than written as `[]`.
    let notes: Vec<TomlValue> = file_notes
        .iter()
        .filter(|entry| !entry.is_empty())
        .map(file_note_to_toml)
        .collect();
    if !notes.is_empty() {
        root.insert("file_notes".to_string(), TomlValue::Array(notes));
    }
    let links: Vec<TomlValue> = backlog_links
        .iter()
        .filter(|entry| !entry.is_empty())
        .map(backlog_link_to_toml)
        .collect();
    if !links.is_empty() {
        root.insert("backlog_links".to_string(), TomlValue::Array(links));
    }
    for (key, entries) in [
        ("finding_links", finding_links),
        ("specs", specs),
        ("milestones", milestones),
        ("changes", changes),
    ] {
        if !entries.is_empty() {
            root.insert(key.to_string(), TomlValue::Array(entries));
        }
    }
    root.insert(
        "items".to_string(),
        TomlValue::Array(items.iter().map(row_to_toml).collect()),
    );
    TomlValue::Table(root)
}

/// The refusal for a store in a shape this binary no longer reads, naming
/// what gave it away. `layout::UNMIGRATED_MESSAGE` speaks of a missing stamp,
/// which a store copied into a stamped repository does not lack.
fn unmigrated(found: &str) -> anyhow::Error {
    anyhow!(
        "{found}, a shape this tomlctl no longer reads; {}",
        crate::layout::RUN_MIGRATION
    )
}

fn file_note_from_toml(value: &TomlValue, index: usize) -> Result<FileNote> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("file_notes[{index}] is not a table"))?;
    Ok(FileNote {
        r#ref: str_or(table, "ref", ""),
        file: str_or(table, "file", ""),
        note: lf(&str_or(table, "note", "")),
    })
}

fn file_note_to_toml(entry: &FileNote) -> TomlValue {
    let FileNote { r#ref, file, note } = entry;
    let mut table = Table::new();
    table.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
    table.insert("file".to_string(), TomlValue::String(file.clone()));
    table.insert("note".to_string(), TomlValue::String(lf(note)));
    TomlValue::Table(table)
}

fn backlog_link_from_toml(value: &TomlValue, index: usize) -> Result<BacklogLink> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("backlog_links[{index}] is not a table"))?;
    Ok(BacklogLink {
        r#ref: str_or(table, "ref", ""),
        closes: str_array(table, "closes"),
        refs: str_array(table, "refs"),
    })
}

fn backlog_link_to_toml(entry: &BacklogLink) -> TomlValue {
    let BacklogLink {
        r#ref,
        closes,
        refs,
    } = entry;
    let mut table = Table::new();
    table.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
    table.insert("closes".to_string(), str_arr_value(closes));
    table.insert("refs".to_string(), str_arr_value(refs));
    TomlValue::Table(table)
}

fn finding_link_from_toml(value: &TomlValue, index: usize) -> Result<FindingLink> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("finding_links[{index}] is not a table"))?;
    Ok(FindingLink {
        r#ref: str_or(table, "ref", ""),
        store: str_or(table, "store", ""),
        fixes: str_array(table, "fixes"),
        settles: str_array(table, "settles"),
    })
}

fn finding_link_to_toml(entry: &FindingLink) -> TomlValue {
    let FindingLink {
        r#ref,
        store,
        fixes,
        settles,
    } = entry;
    let mut table = Table::new();
    table.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
    table.insert("store".to_string(), TomlValue::String(store.clone()));
    table.insert("fixes".to_string(), str_arr_value(fixes));
    table.insert("settles".to_string(), str_arr_value(settles));
    TomlValue::Table(table)
}

fn spec_from_toml(value: &TomlValue, index: usize) -> Result<TaskSpec> {
    let context = format!("specs[{index}]");
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("{context} is not a table"))?;
    Ok(TaskSpec {
        r#ref: str_or(table, "ref", ""),
        outcome: lf(&str_or(table, "outcome", "")),
        constraints: lf_array(table, "constraints"),
        accept: sub_tables(table, "accept", &context)?
            .into_iter()
            .map(|entry| accept_from_toml(entry, &context))
            .collect::<Result<Vec<_>>>()?,
        premises: sub_tables(table, "premises", &context)?
            .into_iter()
            .map(|entry| premise_from_toml(entry, &context))
            .collect::<Result<Vec<_>>>()?,
        means: sub_tables(table, "means", &context)?
            .into_iter()
            .map(means_from_toml)
            .collect(),
        design: str_array(table, "design"),
        precedent: str_array(table, "precedent"),
        executor: str_or(table, "executor", ""),
        surface: str_or(table, "surface", ""),
    })
}

/// Only `ref` is always written; an empty field is left out, which
/// [`spec_from_toml`] reads back as that empty value, so a sparse entry keeps
/// the bytes it was stored with across an unrelated write.
fn spec_to_toml(entry: &TaskSpec) -> TomlValue {
    let TaskSpec {
        r#ref,
        outcome,
        constraints,
        accept,
        premises,
        means,
        design,
        precedent,
        executor,
        surface,
    } = entry;
    let mut table = Table::new();
    table.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
    if !outcome.is_empty() {
        table.insert("outcome".to_string(), TomlValue::String(lf(outcome)));
    }
    if !constraints.is_empty() {
        table.insert("constraints".to_string(), lf_arr_value(constraints));
    }
    if !accept.is_empty() {
        table.insert(
            "accept".to_string(),
            TomlValue::Array(accept.iter().map(accept_to_toml).collect()),
        );
    }
    if !premises.is_empty() {
        table.insert(
            "premises".to_string(),
            TomlValue::Array(premises.iter().map(premise_to_toml).collect()),
        );
    }
    if !means.is_empty() {
        table.insert(
            "means".to_string(),
            TomlValue::Array(means.iter().map(means_to_toml).collect()),
        );
    }
    if !design.is_empty() {
        table.insert("design".to_string(), str_arr_value(design));
    }
    if !precedent.is_empty() {
        table.insert("precedent".to_string(), str_arr_value(precedent));
    }
    if !executor.is_empty() {
        table.insert("executor".to_string(), TomlValue::String(executor.clone()));
    }
    if !surface.is_empty() {
        table.insert("surface".to_string(), TomlValue::String(surface.clone()));
    }
    TomlValue::Table(table)
}

fn accept_from_toml(table: &Table, context: &str) -> Result<Accept> {
    let probe = match table.get("probe") {
        Some(raw) => Some(probe_from_toml(raw.as_table().ok_or_else(|| {
            anyhow!("{context}: an `accept` entry's `probe` is not a table")
        })?)),
        None => None,
    };
    let expected_s = match table.get("expected_s") {
        Some(raw) => Some(
            raw.as_integer()
                .and_then(|n| u64::try_from(n).ok())
                .ok_or_else(|| {
                    anyhow!(
                        "{context}: an `accept` entry's `expected_s` is not a non-negative integer"
                    )
                })?,
        ),
        None => None,
    };
    Ok(Accept {
        behaviour: lf(&str_or(table, "behaviour", "")),
        check: lf(&str_or(table, "check", "")),
        kind: str_or(table, "kind", ""),
        positive: lf(&str_or(table, "positive", "")),
        writes_build: table
            .get("writes_build")
            .and_then(TomlValue::as_bool)
            .unwrap_or(true),
        run_by: str_or(table, "run_by", ""),
        covered_by: lf(&str_or(table, "covered_by", "")),
        states: str_array(table, "states"),
        effect: str_or(table, "effect", ""),
        expected_s,
        probe,
    })
}

/// `run_by`, `covered_by`, `states`, `effect` and `expected_s` are written only
/// when set, so an entry carrying none of them keeps the bytes it was stored with.
fn accept_to_toml(entry: &Accept) -> TomlValue {
    let Accept {
        behaviour,
        check,
        kind,
        positive,
        writes_build,
        run_by,
        covered_by,
        states,
        effect,
        expected_s,
        probe,
    } = entry;
    let mut table = Table::new();
    table.insert("behaviour".to_string(), TomlValue::String(lf(behaviour)));
    table.insert("check".to_string(), TomlValue::String(lf(check)));
    table.insert("kind".to_string(), TomlValue::String(kind.clone()));
    table.insert("positive".to_string(), TomlValue::String(lf(positive)));
    table.insert(
        "writes_build".to_string(),
        TomlValue::Boolean(*writes_build),
    );
    if !run_by.is_empty() {
        table.insert("run_by".to_string(), TomlValue::String(run_by.clone()));
    }
    if !covered_by.is_empty() {
        table.insert("covered_by".to_string(), TomlValue::String(lf(covered_by)));
    }
    if !states.is_empty() {
        table.insert("states".to_string(), str_arr_value(states));
    }
    if !effect.is_empty() {
        table.insert("effect".to_string(), TomlValue::String(effect.clone()));
    }
    if let Some(expected_s) = expected_s {
        table.insert(
            "expected_s".to_string(),
            TomlValue::Integer(i64::try_from(*expected_s).unwrap_or(i64::MAX)),
        );
    }
    if let Some(probe) = probe {
        table.insert("probe".to_string(), probe_to_toml(probe));
    }
    TomlValue::Table(table)
}

fn probe_from_toml(table: &Table) -> Probe {
    Probe {
        at: str_or(table, "at", ""),
        neg_rc: table.get("neg_rc").and_then(TomlValue::as_integer),
        pos_rc: table.get("pos_rc").and_then(TomlValue::as_integer),
        verdict: str_or(table, "verdict", ""),
        tree: table
            .get("tree")
            .and_then(TomlValue::as_str)
            .map(str::to_string),
    }
}

fn probe_to_toml(entry: &Probe) -> TomlValue {
    let Probe {
        at,
        neg_rc,
        pos_rc,
        verdict,
        tree,
    } = entry;
    let mut table = Table::new();
    table.insert("at".to_string(), TomlValue::String(at.clone()));
    if let Some(rc) = neg_rc {
        table.insert("neg_rc".to_string(), TomlValue::Integer(*rc));
    }
    if let Some(rc) = pos_rc {
        table.insert("pos_rc".to_string(), TomlValue::Integer(*rc));
    }
    table.insert("verdict".to_string(), TomlValue::String(verdict.clone()));
    if let Some(tree) = tree {
        table.insert("tree".to_string(), TomlValue::String(tree.clone()));
    }
    TomlValue::Table(table)
}

fn premise_from_toml(table: &Table, context: &str) -> Result<Premise> {
    let probe = match table.get("probe") {
        Some(raw) => Some(probe_from_toml(raw.as_table().ok_or_else(|| {
            anyhow!("{context}: a `premises` entry's `probe` is not a table")
        })?)),
        None => None,
    };
    Ok(Premise {
        claim: lf(&str_or(table, "claim", "")),
        check: lf(&str_or(table, "check", "")),
        at: str_or(table, "at", ""),
        probe,
    })
}

fn premise_to_toml(entry: &Premise) -> TomlValue {
    let Premise {
        claim,
        check,
        at,
        probe,
    } = entry;
    let mut table = Table::new();
    table.insert("claim".to_string(), TomlValue::String(lf(claim)));
    table.insert("check".to_string(), TomlValue::String(lf(check)));
    table.insert("at".to_string(), TomlValue::String(at.clone()));
    if let Some(probe) = probe {
        table.insert("probe".to_string(), probe_to_toml(probe));
    }
    TomlValue::Table(table)
}

fn means_from_toml(table: &Table) -> Means {
    Means {
        text: lf(&str_or(table, "text", "")),
        binding: str_or(table, "binding", ""),
        detail: lf(&str_or(table, "detail", "")),
    }
}

fn means_to_toml(entry: &Means) -> TomlValue {
    let Means {
        text,
        binding,
        detail,
    } = entry;
    let mut table = Table::new();
    table.insert("text".to_string(), TomlValue::String(lf(text)));
    table.insert("binding".to_string(), TomlValue::String(binding.clone()));
    table.insert("detail".to_string(), TomlValue::String(lf(detail)));
    TomlValue::Table(table)
}

fn milestone_from_toml(value: &TomlValue, index: usize) -> Result<MilestoneSpec> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("milestones[{index}] is not a table"))?;
    let id = str_or(table, "id", "");
    if id.is_empty() {
        return Err(anyhow!("milestones[{index}] has no `id`"));
    }
    let gate_probes = match table.get("gate_probes") {
        Some(raw) => raw
            .as_array()
            .ok_or_else(|| anyhow!("milestones[{index}].gate_probes is not an array"))?
            .iter()
            .enumerate()
            .map(|(at, entry)| {
                let entry = entry.as_table().ok_or_else(|| {
                    anyhow!("milestones[{index}].gate_probes[{at}] is not a table")
                })?;
                Ok(GateProbe {
                    gate: lf(&str_or(entry, "gate", "")),
                    probe: lf(&str_or(entry, "probe", "")),
                    verdict: str_or(entry, "verdict", ""),
                    at: str_or(entry, "at", ""),
                })
            })
            .collect::<Result<Vec<_>>>()?,
        None => Vec::new(),
    };
    let baseline_proofs = match table.get("baseline_proofs") {
        Some(raw) => raw
            .as_array()
            .ok_or_else(|| anyhow!("milestones[{index}].baseline_proofs is not an array"))?
            .iter()
            .enumerate()
            .map(|(at, entry)| baseline_proof_from_toml(entry, index, at))
            .collect::<Result<Vec<_>>>()?,
        None => Vec::new(),
    };
    // Strict: reading a damaged call as absent would erase it at the next write.
    let ui = match table.get("ui") {
        Some(raw) => Some(
            raw.as_bool()
                .ok_or_else(|| anyhow!("milestones[{index}].ui is not a boolean"))?,
        ),
        None => None,
    };
    let ui_describe = ui_describe_from_toml(table, index)?;
    let gate_reruns = gate_pairs(table, index, "gate_reruns", "rerun")?
        .into_iter()
        .map(|(gate, rerun)| GateRerun { gate, rerun })
        .collect();
    let gate_locks = gate_pairs(table, index, "gate_locks", "lock")?
        .into_iter()
        .map(|(gate, lock)| GateLock { gate, lock })
        .collect();
    Ok(MilestoneSpec {
        id,
        rationale: lf(&str_or(table, "rationale", "")),
        gates: lf_array(table, "gates"),
        elaboration: str_or(table, "elaboration", ELABORATION_UPFRONT),
        defer_reason: lf(&str_or(table, "defer_reason", "")),
        gate_probes,
        after: lf_array(table, "after"),
        ui_states: str_array(table, "ui_states"),
        ui_controls: str_array(table, "ui_controls"),
        ui_describe,
        external_gates: lf_array(table, "external_gates"),
        baseline_gates: lf_array(table, "baseline_gates"),
        baseline_proofs,
        ui,
        gate_reruns,
        gate_locks,
        base_links: lf_array(table, "base_links"),
        base_copies: lf_array(table, "base_copies"),
        base_overlays: lf_array(table, "base_overlays"),
        base_cleanup: lf(&str_or(table, "base_cleanup", "")),
        serves: str_array(table, "serves"),
        support: lf(&str_or(table, "support", "")),
        drop_reason: lf(&str_or(table, "drop_reason", "")),
        dropped_rows: id_array(table, "dropped_rows", &format!("milestones[{index}]"))?,
        dropped_files: lf_array(table, "dropped_files"),
        surfaces: surfaces_from_toml(table, index)?,
    })
}

/// A milestone's `ui_describe` table, empty when the key is absent. Strict, so
/// a damaged description is never read as absent and erased at the next write.
fn ui_describe_from_toml(table: &Table, index: usize) -> Result<BTreeMap<String, String>> {
    let Some(raw) = table.get("ui_describe") else {
        return Ok(BTreeMap::new());
    };
    raw.as_table()
        .ok_or_else(|| anyhow!("milestones[{index}].ui_describe is not a table"))?
        .iter()
        .map(|(name, text)| {
            let text = text
                .as_str()
                .ok_or_else(|| anyhow!("milestones[{index}].ui_describe.{name} is not a string"))?;
            Ok((name.clone(), lf(text)))
        })
        .collect()
}

/// The `(gate, <value>)` pairs of a milestone's `key` array of tables, empty
/// when the key is absent.
fn gate_pairs(
    table: &Table,
    index: usize,
    key: &str,
    value: &str,
) -> Result<Vec<(String, String)>> {
    let Some(raw) = table.get(key) else {
        return Ok(Vec::new());
    };
    raw.as_array()
        .ok_or_else(|| anyhow!("milestones[{index}].{key} is not an array"))?
        .iter()
        .enumerate()
        .map(|(at, entry)| {
            let entry = entry
                .as_table()
                .ok_or_else(|| anyhow!("milestones[{index}].{key}[{at}] is not a table"))?;
            Ok((
                lf(&str_or(entry, "gate", "")),
                lf(&str_or(entry, value, "")),
            ))
        })
        .collect()
}

fn gate_pairs_value<'a>(
    pairs: impl Iterator<Item = (&'a String, &'a String)>,
    value: &str,
) -> TomlValue {
    TomlValue::Array(
        pairs
            .map(|(gate, text)| {
                let mut entry = Table::new();
                entry.insert("gate".to_string(), TomlValue::String(lf(gate)));
                entry.insert(value.to_string(), TomlValue::String(lf(text)));
                TomlValue::Table(entry)
            })
            .collect(),
    )
}

fn baseline_proof_from_toml(value: &TomlValue, index: usize, at: usize) -> Result<BaselineProof> {
    let entry = value
        .as_table()
        .ok_or_else(|| anyhow!("milestones[{index}].baseline_proofs[{at}] is not a table"))?;
    let task = match entry.get("task") {
        Some(raw) => Some(
            raw.as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| {
                    anyhow!(
                        "milestones[{index}].baseline_proofs[{at}].task is not a non-negative \
                         integer"
                    )
                })?,
        ),
        None => None,
    };
    Ok(BaselineProof {
        gate: lf(&str_or(entry, "gate", "")),
        verdict: str_or(entry, "verdict", ""),
        at: entry.get("at").and_then(as_date),
        task,
    })
}

fn baseline_proof_to_toml(entry: &BaselineProof) -> TomlValue {
    let BaselineProof {
        gate,
        verdict,
        at,
        task,
    } = entry;
    let mut table = Table::new();
    table.insert("gate".to_string(), TomlValue::String(lf(gate)));
    table.insert("verdict".to_string(), TomlValue::String(verdict.clone()));
    if let Some(at) = at {
        table.insert("at".to_string(), TomlValue::Datetime(*at));
    }
    if let Some(task) = task {
        table.insert("task".to_string(), TomlValue::Integer(i64::from(*task)));
    }
    TomlValue::Table(table)
}

/// A row recording no execution fact is written as its id and rationale, and
/// every field after `defer_reason` only when it holds a value, so a milestone
/// keeps the bytes it was stored with.
fn milestone_to_toml(entry: &MilestoneSpec) -> TomlValue {
    let mut table = Table::new();
    table.insert("id".to_string(), TomlValue::String(entry.id.clone()));
    table.insert(
        "rationale".to_string(),
        TomlValue::String(lf(&entry.rationale)),
    );
    if !entry.has_facts() {
        return TomlValue::Table(table);
    }
    let MilestoneSpec {
        id: _,
        rationale: _,
        gates,
        elaboration,
        defer_reason,
        gate_probes,
        after,
        ui_states,
        ui_controls,
        ui_describe,
        external_gates,
        baseline_gates,
        baseline_proofs,
        ui,
        gate_reruns,
        gate_locks,
        base_links,
        base_copies,
        base_overlays,
        base_cleanup,
        serves,
        support,
        drop_reason,
        dropped_rows,
        dropped_files,
        surfaces,
    } = entry;
    table.insert("gates".to_string(), lf_arr_value(gates));
    table.insert(
        "elaboration".to_string(),
        TomlValue::String(elaboration.clone()),
    );
    table.insert(
        "defer_reason".to_string(),
        TomlValue::String(lf(defer_reason)),
    );
    if !gate_probes.is_empty() {
        let entries = gate_probes
            .iter()
            .map(|entry| {
                let GateProbe {
                    gate,
                    probe,
                    verdict,
                    at,
                } = entry;
                let mut probe_table = Table::new();
                probe_table.insert("gate".to_string(), TomlValue::String(lf(gate)));
                probe_table.insert("probe".to_string(), TomlValue::String(lf(probe)));
                probe_table.insert("verdict".to_string(), TomlValue::String(verdict.clone()));
                probe_table.insert("at".to_string(), TomlValue::String(at.clone()));
                TomlValue::Table(probe_table)
            })
            .collect();
        table.insert("gate_probes".to_string(), TomlValue::Array(entries));
    }
    if !after.is_empty() {
        table.insert("after".to_string(), lf_arr_value(after));
    }
    if !ui_states.is_empty() {
        table.insert("ui_states".to_string(), str_arr_value(ui_states));
    }
    if !ui_controls.is_empty() {
        table.insert("ui_controls".to_string(), str_arr_value(ui_controls));
    }
    if !ui_describe.is_empty() {
        let described = ui_describe
            .iter()
            .map(|(name, text)| (name.clone(), TomlValue::String(lf(text))))
            .collect();
        table.insert("ui_describe".to_string(), TomlValue::Table(described));
    }
    if !external_gates.is_empty() {
        table.insert("external_gates".to_string(), lf_arr_value(external_gates));
    }
    if !baseline_gates.is_empty() {
        table.insert("baseline_gates".to_string(), lf_arr_value(baseline_gates));
    }
    if let Some(ui) = ui {
        table.insert("ui".to_string(), TomlValue::Boolean(*ui));
    }
    if !baseline_proofs.is_empty() {
        let entries = baseline_proofs.iter().map(baseline_proof_to_toml).collect();
        table.insert("baseline_proofs".to_string(), TomlValue::Array(entries));
    }
    if !gate_reruns.is_empty() {
        let pairs = gate_reruns.iter().map(|entry| (&entry.gate, &entry.rerun));
        table.insert("gate_reruns".to_string(), gate_pairs_value(pairs, "rerun"));
    }
    if !gate_locks.is_empty() {
        let pairs = gate_locks.iter().map(|entry| (&entry.gate, &entry.lock));
        table.insert("gate_locks".to_string(), gate_pairs_value(pairs, "lock"));
    }
    if !base_links.is_empty() {
        table.insert("base_links".to_string(), lf_arr_value(base_links));
    }
    if !base_copies.is_empty() {
        table.insert("base_copies".to_string(), lf_arr_value(base_copies));
    }
    if !base_overlays.is_empty() {
        table.insert("base_overlays".to_string(), lf_arr_value(base_overlays));
    }
    if !base_cleanup.is_empty() {
        table.insert(
            "base_cleanup".to_string(),
            TomlValue::String(lf(base_cleanup)),
        );
    }
    if !serves.is_empty() {
        table.insert("serves".to_string(), str_arr_value(serves));
    }
    if !support.is_empty() {
        table.insert("support".to_string(), TomlValue::String(lf(support)));
    }
    if !drop_reason.is_empty() {
        table.insert(
            "drop_reason".to_string(),
            TomlValue::String(lf(drop_reason)),
        );
    }
    if !dropped_rows.is_empty() {
        table.insert("dropped_rows".to_string(), id_arr_value(dropped_rows));
    }
    if !dropped_files.is_empty() {
        table.insert("dropped_files".to_string(), lf_arr_value(dropped_files));
    }
    if !surfaces.is_empty() {
        table.insert("surfaces".to_string(), surfaces_to_toml(surfaces));
    }
    TomlValue::Table(table)
}

fn change_from_toml(value: &TomlValue, index: usize) -> Result<Change> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("changes[{index}] is not a table"))?;
    Ok(Change {
        at: table.get("at").and_then(as_date),
        r#ref: str_or(table, "ref", ""),
        field: str_or(table, "field", ""),
        old: lf(&str_or(table, "old", "")),
        new: lf(&str_or(table, "new", "")),
        actor: str_or(table, "actor", ""),
        reason: lf(&str_or(table, "reason", "")),
    })
}

fn change_to_toml(entry: &Change) -> TomlValue {
    let Change {
        at,
        r#ref,
        field,
        old,
        new,
        actor,
        reason,
    } = entry;
    let mut table = Table::new();
    if let Some(date) = at {
        table.insert("at".to_string(), TomlValue::Datetime(*date));
    }
    table.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
    table.insert("field".to_string(), TomlValue::String(field.clone()));
    table.insert("old".to_string(), TomlValue::String(lf(old)));
    table.insert("new".to_string(), TomlValue::String(lf(new)));
    table.insert("actor".to_string(), TomlValue::String(actor.clone()));
    table.insert("reason".to_string(), TomlValue::String(lf(reason)));
    TomlValue::Table(table)
}

fn row_from_toml(value: &TomlValue, index: usize) -> Result<TaskRow> {
    let table = value
        .as_table()
        .ok_or_else(|| anyhow!("items[{index}] is not a table"))?;
    let id = table
        .get("id")
        .and_then(TomlValue::as_integer)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| anyhow!("items[{index}] has no non-negative integer `id`"))?;

    let r#ref = str_or(table, "ref", "");
    if r#ref.is_empty() {
        return Err(anyhow!("task {id}: `ref` is missing or empty"));
    }
    let title = str_or(table, "title", "");
    if title.is_empty() {
        return Err(anyhow!("task {id}: `title` is missing or empty"));
    }
    let effort = match table.get("effort") {
        Some(raw) => Effort::parse_in_row(
            raw.as_str()
                .ok_or_else(|| anyhow!("task {id}: `effort` is not a string"))?,
            id,
        )?,
        None => return Err(anyhow!("task {id}: `effort` is missing")),
    };
    let status = match table.get("status") {
        Some(raw) => Status::parse_in_row(
            raw.as_str()
                .ok_or_else(|| anyhow!("task {id}: `status` is not a string"))?,
            id,
        )?,
        None => Status::default(),
    };

    if table.contains_key("checkpoint") {
        return Err(unmigrated(&format!(
            "task {id} holds a `checkpoint` key, which schema_version 8 renamed `milestone`"
        )));
    }

    let row_context = format!("task {id}");
    Ok(TaskRow {
        id,
        r#ref,
        title,
        effort,
        status,
        milestone: str_or(table, "milestone", ""),
        files: str_array(table, "files"),
        needs: id_array(table, "needs", &row_context)?,
        coupling: id_array(table, "coupling", &row_context)?,
        action: lf(&str_or(table, "action", "")),
        detail: lf(&str_or(table, "detail", "")),
        agent: str_or(table, "agent", ""),
        commit: str_or(table, "commit", ""),
    })
}

fn row_to_toml(row: &TaskRow) -> TomlValue {
    let TaskRow {
        id,
        r#ref,
        title,
        effort,
        status,
        milestone,
        files,
        needs,
        coupling,
        action,
        detail,
        agent,
        commit,
    } = row;

    let mut table = Table::new();
    table.insert("id".to_string(), TomlValue::Integer(i64::from(*id)));
    table.insert("ref".to_string(), TomlValue::String(r#ref.clone()));
    table.insert("title".to_string(), TomlValue::String(title.clone()));
    table.insert(
        "effort".to_string(),
        TomlValue::String(effort.as_str().to_string()),
    );
    table.insert(
        "status".to_string(),
        TomlValue::String(status.as_str().to_string()),
    );
    table.insert(
        "milestone".to_string(),
        TomlValue::String(milestone.clone()),
    );
    table.insert("files".to_string(), str_arr_value(files));
    table.insert("needs".to_string(), id_arr_value(needs));
    table.insert("coupling".to_string(), id_arr_value(coupling));
    table.insert("action".to_string(), TomlValue::String(lf(action)));
    table.insert("detail".to_string(), TomlValue::String(lf(detail)));
    table.insert("agent".to_string(), TomlValue::String(agent.clone()));
    table.insert("commit".to_string(), TomlValue::String(commit.clone()));
    TomlValue::Table(table)
}

/// Collapse CRLF and lone CR to LF, so the writer never falls back to the
/// escaped string form a lone `\r` forces.
pub(crate) fn lf(body: &str) -> String {
    if body.contains('\r') {
        body.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        body.to_string()
    }
}

pub(crate) fn str_or(table: &Table, key: &str, fallback: &str) -> String {
    table
        .get(key)
        .and_then(TomlValue::as_str)
        .unwrap_or(fallback)
        .to_string()
}

pub(crate) fn str_array(table: &Table, key: &str) -> Vec<String> {
    table
        .get(key)
        .and_then(TomlValue::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(TomlValue::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub(crate) fn lf_array(table: &Table, key: &str) -> Vec<String> {
    str_array(table, key).iter().map(|s| lf(s)).collect()
}

/// The tables under `key`, or none when absent. Refuses rather than skips a
/// malformed entry, as `table_array` does, naming the spec that holds it.
fn sub_tables<'a>(table: &'a Table, key: &str, context: &str) -> Result<Vec<&'a Table>> {
    let Some(raw) = table.get(key) else {
        return Ok(Vec::new());
    };
    raw.as_array()
        .ok_or_else(|| anyhow!("{context}: `{key}` is not an array of tables"))?
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            entry
                .as_table()
                .ok_or_else(|| anyhow!("{context}: `{key}[{index}]` is not a table"))
        })
        .collect()
}

pub(crate) fn id_array(table: &Table, key: &str, context: &str) -> Result<Vec<u32>> {
    let Some(raw) = table.get(key) else {
        return Ok(Vec::new());
    };
    let arr = raw
        .as_array()
        .ok_or_else(|| anyhow!("{context}: `{key}` is not an array"))?;
    arr.iter()
        .map(|entry| {
            entry
                .as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| anyhow!("{context}: `{key}` holds a non-id entry `{entry}`"))
        })
        .collect()
}

/// The array under `key`, or an empty slice when absent. A present
/// non-array is an error rather than an empty read — silently dropping a
/// hand-edited `items` table would look like an empty store.
fn table_array<'a>(table: &'a Table, key: &str) -> Result<&'a [TomlValue]> {
    match table.get(key) {
        None => Ok(&[]),
        Some(raw) => raw
            .as_array()
            .map(Vec::as_slice)
            .ok_or_else(|| anyhow!("`{key}` is not an array of tables")),
    }
}

pub(crate) fn str_arr_value(values: &[String]) -> TomlValue {
    TomlValue::Array(
        values
            .iter()
            .map(|s| TomlValue::String(s.clone()))
            .collect(),
    )
}

pub(crate) fn lf_arr_value(values: &[String]) -> TomlValue {
    TomlValue::Array(values.iter().map(|s| TomlValue::String(lf(s))).collect())
}

fn id_arr_value(values: &[u32]) -> TomlValue {
    TomlValue::Array(
        values
            .iter()
            .map(|id| TomlValue::Integer(i64::from(*id)))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_commit_leaves_a_row_and_its_milestone_uncommitted() {
        let mut store = fixture();
        let id = store.items[0].milestone.clone();
        store.items.retain(|row| row.milestone == id);
        for row in &mut store.items {
            row.status = Status::Done;
            row.commit = "abc1234".to_string();
        }
        assert!(store.milestone_committed(&id));
        assert!(!store.milestone_committed("holds-no-row"));

        store.items[0].commit = " ".to_string();
        assert!(!store.items[0].is_committed());
        assert!(!store.milestone_committed(&id));
    }

    #[test]
    fn an_entry_is_later_only_past_the_instant_and_never_when_undated() {
        let mut change = Change {
            at: None,
            r#ref: "row".to_string(),
            field: "detail".to_string(),
            old: String::new(),
            new: String::new(),
            actor: String::new(),
            reason: String::new(),
        };
        let since: Timestamp = "2026-11-06T13:00:00Z".parse().expect("an instant");
        for (at, later) in [
            ("2026-11-06T13:00:01Z", true),
            ("2026-11-06T13:00:00Z", false),
            ("2026-11-07", false),
        ] {
            change.at = Some(at.parse().expect("a datetime parses"));
            assert_eq!(change.written_after(since), later, "{at}");
        }
        change.at = None;
        assert!(!change.written_after(since));
    }

    #[test]
    fn fixed_findings_follow_the_rows_and_name_each_once() {
        let mut store = fixture();
        let row = |r#ref: &str, milestone: &str| TaskRow {
            r#ref: r#ref.to_string(),
            milestone: milestone.to_string(),
            ..fixture().items.remove(0)
        };
        store.items = vec![row("one", "A"), row("two", "A"), row("other", "B")];
        let link = |r#ref: &str, store: &str, fixes: &[&str]| FindingLink {
            r#ref: r#ref.to_string(),
            store: store.to_string(),
            fixes: fixes.iter().map(|id| id.to_string()).collect(),
            settles: vec!["F9".to_string()],
        };
        store.finding_links = vec![
            link("two", "r.toml", &["F1", "F2"]),
            link("other", "r.toml", &["F4"]),
            link("one", "r.toml", &["F3", "F2"]),
            link("one", "s.toml", &["F1"]),
            link("two", "settled.toml", &[]),
        ];
        assert_eq!(
            store.fixed_findings("A"),
            BTreeMap::from([("r.toml", vec!["F3", "F2", "F1"]), ("s.toml", vec!["F1"])])
        );
    }

    #[test]
    fn a_blank_commit_is_no_commit_and_leaves_a_worked_row_started() {
        let mut row = fixture().items.remove(0);
        row.agent = WORKER_AGENTS[0].to_string();
        for blank in ["", " ", "\t\n"] {
            row.commit = blank.to_string();
            assert!(!row.has_commit(), "{blank:?}");
            assert!(row.is_started(), "{blank:?}");
        }
        row.commit = "abc1234".to_string();
        assert!(row.has_commit());
        assert!(!row.is_started());

        row.commit = String::new();
        row.agent = "orchestrator".to_string();
        assert!(!row.is_started());
    }

    /// Parses `text` as a store at the current version.
    fn parse(text: &str) -> Result<Store> {
        let doc: TomlValue = toml::from_str(&format!("schema_version = {SCHEMA_VERSION}\n{text}"))
            .expect("the fixture parses");
        from_toml(&doc)
    }

    fn fixture() -> Store {
        Store {
            schema_version: SCHEMA_VERSION,
            last_updated: Some("2026-09-07".parse().expect("bare date parses")),
            file_notes: vec![FileNote {
                r#ref: "wire-the-renderer".to_string(),
                file: "tomlctl/src/tasks/markdown.rs".to_string(),
                note: "(new)".to_string(),
            }],
            backlog_links: vec![BacklogLink {
                r#ref: "wire-the-renderer".to_string(),
                closes: vec!["B3".to_string()],
                refs: vec!["B1".to_string(), "B7".to_string()],
            }],
            finding_links: Vec::new(),
            audit: false,
            id_high_water: 0,
            specs: Vec::new(),
            milestones: vec![MilestoneSpec::new(
                "A",
                "shared kit and the document panel — buildable alone",
            )],
            changes: Vec::new(),
            items: vec![
                TaskRow {
                    id: 1,
                    r#ref: "seed-the-store".to_string(),
                    title: "Seed the store".to_string(),
                    effort: Effort::S,
                    status: Status::Done,
                    milestone: "A".to_string(),
                    files: vec!["tomlctl/src/tasks/store.rs".to_string()],
                    needs: Vec::new(),
                    coupling: Vec::new(),
                    action: "Seed it.".to_string(),
                    detail: String::new(),
                    agent: "implement-lite".to_string(),
                    commit: "0d1bf49".to_string(),
                },
                TaskRow {
                    id: 12,
                    r#ref: "wire-the-renderer".to_string(),
                    title: "Wire the renderer".to_string(),
                    effort: Effort::L,
                    status: Status::InProgress,
                    milestone: String::new(),
                    files: vec![
                        "tomlctl/src/tasks/render.rs".to_string(),
                        "tomlctl/src/tasks/markdown.rs".to_string(),
                    ],
                    needs: vec![1],
                    coupling: vec![1],
                    action: "First line.\n\nSecond line.".to_string(),
                    detail: "Rewrite the three sections in place.".to_string(),
                    agent: String::new(),
                    commit: String::new(),
                },
            ],
        }
    }

    fn row_mut(doc: &mut TomlValue, index: usize) -> &mut Table {
        doc.as_table_mut()
            .expect("root table")
            .get_mut("items")
            .expect("items array")
            .as_array_mut()
            .expect("items is an array")[index]
            .as_table_mut()
            .expect("row table")
    }

    #[test]
    fn store_round_trips_through_toml() {
        let store = fixture();
        assert_eq!(from_toml(&to_toml(&store)).expect("parses"), store);
    }

    #[test]
    fn crlf_bodies_normalise_to_lf() {
        let mut store = fixture();
        store.items[1].action = "First line.\r\nSecond line.".to_string();
        let mut doc = to_toml(&store);
        assert_eq!(
            row_mut(&mut doc, 1)
                .get("action")
                .and_then(TomlValue::as_str),
            Some("First line.\nSecond line.")
        );

        let mut raw = to_toml(&fixture());
        row_mut(&mut raw, 1).insert(
            "action".to_string(),
            TomlValue::String("First line.\r\nSecond line.".to_string()),
        );
        assert_eq!(
            from_toml(&raw).expect("parses").items[1].action,
            "First line.\nSecond line."
        );
    }

    #[test]
    fn unknown_status_names_the_row_id() {
        let mut raw = to_toml(&fixture());
        row_mut(&mut raw, 1).insert("status".to_string(), TomlValue::String("ready".to_string()));
        let message = from_toml(&raw)
            .expect_err("unknown status rejected")
            .to_string();
        assert!(message.contains("12"), "{message}");
        assert!(message.contains("ready"), "{message}");
    }

    #[test]
    fn an_unannotated_store_neither_reads_nor_writes_file_notes() {
        let mut store = fixture();
        store.file_notes = Vec::new();
        let doc = to_toml(&store);
        assert!(
            !doc.as_table()
                .expect("root table")
                .contains_key("file_notes")
        );
        assert_eq!(from_toml(&doc).expect("parses").file_notes, vec![]);
    }

    /// An entry naming no path or carrying no note annotates nothing, so it is
    /// dropped on both sides rather than kept as a row nothing can clear.
    #[test]
    fn a_file_note_with_no_path_or_no_note_is_dropped() {
        let mut store = fixture();
        store.file_notes.push(FileNote {
            r#ref: "seed-the-store".to_string(),
            file: "tomlctl/src/tasks/store.rs".to_string(),
            note: "  ".to_string(),
        });
        store.file_notes.push(FileNote {
            r#ref: "seed-the-store".to_string(),
            file: String::new(),
            note: "(new)".to_string(),
        });
        let read = from_toml(&to_toml(&store)).expect("parses");
        assert_eq!(read.file_notes, fixture().file_notes);
        assert_eq!(
            read.file_note("wire-the-renderer", "tomlctl/src/tasks/markdown.rs"),
            Some("(new)")
        );
        assert_eq!(read.file_note("wire-the-renderer", "nothing.rs"), None);
    }

    #[test]
    fn owner_note_names_its_concern_and_leaves_the_kind() {
        use FileKind::{Delete, New};
        for (note, concern, kind) in [
            ("(owns: ISO date parsing)", Some("ISO date parsing"), None),
            (
                "(new) (owns: ISO date parsing)",
                Some("ISO date parsing"),
                Some(New),
            ),
            (
                "(new)\n(Owns:  retries ) shared",
                Some("retries"),
                Some(New),
            ),
            ("(delete) (owns: x)", Some("x"), Some(Delete)),
            (
                "(owns: dates (ISO) and times)",
                Some("dates (ISO) and times"),
                None,
            ),
            ("(owns: )", Some(""), None),
            ("(new)", None, Some(New)),
            ("(new thread)", None, None),
            ("(owns: unclosed", None, None),
            ("documents the (owns: x) form", None, None),
            ("(new) documents the (owns: x) form", None, Some(New)),
        ] {
            let entry = FileNote {
                r#ref: "row".to_string(),
                file: "a.rs".to_string(),
                note: note.to_string(),
            };
            assert_eq!(entry.owned_concern(), concern, "{note}");
            assert_eq!(FileKind::of_note(note), kind, "{note}");
        }
    }

    #[test]
    fn backlog_links_round_trip_and_answer_by_ref() {
        let read = from_toml(&to_toml(&fixture())).expect("parses");
        assert_eq!(read.backlog_links, fixture().backlog_links);
        assert_eq!(
            read.links_for("wire-the-renderer")
                .map(|link| link.closes.clone()),
            Some(vec!["B3".to_string()])
        );
        assert_eq!(read.links_for("seed-the-store"), None);
    }

    /// A store linking nothing writes back without the key, and an entry
    /// naming no item is dropped on both sides.
    #[test]
    fn an_unlinked_store_neither_reads_nor_writes_backlog_links() {
        let mut store = fixture();
        store.backlog_links = vec![BacklogLink {
            r#ref: "seed-the-store".to_string(),
            closes: Vec::new(),
            refs: Vec::new(),
        }];
        let doc = to_toml(&store);
        assert!(
            !doc.as_table()
                .expect("root table")
                .contains_key("backlog_links")
        );
        assert_eq!(from_toml(&doc).expect("parses").backlog_links, vec![]);

        let mut raw = to_toml(&fixture());
        raw.as_table_mut()
            .expect("root table")
            .insert("backlog_links".to_string(), {
                let mut table = Table::new();
                table.insert("ref".to_string(), TomlValue::String("seed".to_string()));
                TomlValue::Array(vec![TomlValue::Table(table)])
            });
        assert_eq!(from_toml(&raw).expect("parses").backlog_links, vec![]);
    }

    /// Every side table populated and `audit` set, with every optional shape
    /// present at least once: a probe with and without a positive control, a
    /// `writes_build = false` row, a dated change.
    fn full_fixture() -> Store {
        Store {
            audit: true,
            id_high_water: 40,
            specs: vec![TaskSpec {
                r#ref: "wire-the-renderer".to_string(),
                outcome: "the render round-trips\nacross two lines".to_string(),
                constraints: vec!["must not change the public signature".to_string()],
                accept: vec![
                    Accept {
                        behaviour: "a retry after 429 waits the header's delay".to_string(),
                        check: "cargo nextest run -E 'test(retry_after)'".to_string(),
                        kind: "forward".to_string(),
                        positive: "printf ok".to_string(),
                        writes_build: false,
                        run_by: String::new(),
                        covered_by: String::new(),
                        states: Vec::new(),
                        effect: String::new(),
                        expected_s: None,
                        probe: Some(Probe {
                            at: "0d1bf49".to_string(),
                            neg_rc: Some(1),
                            pos_rc: Some(0),
                            verdict: "healthy".to_string(),
                            tree: None,
                        }),
                    },
                    Accept {
                        behaviour: "the guard still holds".to_string(),
                        check: "true".to_string(),
                        kind: "guard".to_string(),
                        positive: String::new(),
                        writes_build: false,
                        run_by: "gate".to_string(),
                        covered_by: String::new(),
                        states: Vec::new(),
                        effect: String::new(),
                        expected_s: None,
                        probe: Some(Probe {
                            at: "0d1bf49".to_string(),
                            neg_rc: Some(0),
                            pos_rc: None,
                            verdict: "guard-alone".to_string(),
                            tree: None,
                        }),
                    },
                    Accept {
                        behaviour: "the suite passes".to_string(),
                        check: "cargo test".to_string(),
                        kind: "guard".to_string(),
                        positive: String::new(),
                        writes_build: true,
                        run_by: "covered".to_string(),
                        covered_by: "cargo nextest run --manifest-path x/Cargo.toml".to_string(),
                        states: Vec::new(),
                        effect: String::new(),
                        expected_s: None,
                        probe: None,
                    },
                ],
                premises: vec![Premise {
                    claim: "fn parse exists in src/a.rs".to_string(),
                    check: "grep -q 'fn parse' src/a.rs".to_string(),
                    at: "after:1".to_string(),
                    probe: Some(Probe {
                        at: "0d1bf49".to_string(),
                        neg_rc: Some(0),
                        pos_rc: None,
                        verdict: "holds".to_string(),
                        tree: Some("c0ffee".to_string()),
                    }),
                }],
                means: vec![Means {
                    text: "use the backoff helper".to_string(),
                    binding: "required".to_string(),
                    detail: "why this is required".to_string(),
                }],
                design: vec!["design/store.md#locking".to_string()],
                precedent: vec!["src/b.rs:40".to_string()],
                executor: "lite".to_string(),
                surface: "library".to_string(),
            }],
            milestones: vec![MilestoneSpec {
                gates: vec!["cargo nextest run --manifest-path x/Cargo.toml".to_string()],
                elaboration: "deferred".to_string(),
                defer_reason: "depends on what A produces".to_string(),
                gate_probes: vec![GateProbe {
                    gate: "cargo nextest run --manifest-path x/Cargo.toml".to_string(),
                    probe: "cargo nextest list --manifest-path x/Cargo.toml".to_string(),
                    verdict: "holds".to_string(),
                    at: "0d1bf49".to_string(),
                }],
                ..MilestoneSpec::new("A", "shared kit and the document panel — buildable alone")
            }],
            changes: vec![Change {
                at: Some("2026-11-05".parse().expect("bare date parses")),
                r#ref: "wire-the-renderer".to_string(),
                field: "spec.outcome".to_string(),
                old: "before".to_string(),
                new: "after".to_string(),
                actor: "orchestrator".to_string(),
                reason: "the probe failed".to_string(),
            }],
            finding_links: vec![FindingLink {
                r#ref: "wire-the-renderer".to_string(),
                store: ".claude/review/auth.toml".to_string(),
                fixes: vec!["F3".to_string(), "F7".to_string()],
                settles: Vec::new(),
            }],
            ..fixture()
        }
    }

    fn root_mut(doc: &mut TomlValue) -> &mut Table {
        doc.as_table_mut().expect("root table")
    }

    /// The bytes a store has on disk, held as a literal so an emitted empty
    /// table or a changed stamp cannot pass by moving both sides of the
    /// comparison. The milestone with execution facts and the one without
    /// both stay one row each.
    #[test]
    fn a_store_round_trips_byte_identical() {
        const STORE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "the store"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""

[[milestones]]
id = "B"
rationale = "the reader"

[[items]]
id = 1
ref = "seed-the-store"
title = "Seed the store"
effort = "S"
status = "pending"
milestone = "A"
files = ["tomlctl/src/tasks/store.rs"]
needs = []
coupling = []
action = "Seed it."
detail = ""
agent = ""
commit = ""
"#;
        let doc: TomlValue = toml::from_str(STORE).expect("the literal parses");
        let store = from_toml(&doc).expect("parses");
        assert_eq!(
            store
                .milestones
                .iter()
                .map(|m| (m.id.as_str(), m.rationale.as_str()))
                .collect::<Vec<_>>(),
            [("A", "the store"), ("B", "the reader")]
        );
        assert_eq!(store.milestones[1], MilestoneSpec::new("B", "the reader"));
        assert_eq!(store.items[0].milestone, "A");
        assert_eq!(
            toml::to_string(&to_toml(&store)).expect("serialises"),
            STORE,
            "the store changed on the way through"
        );
    }

    /// A hand-written spec names only the fields it uses; a write that
    /// changes a row must leave every such entry as it was.
    #[test]
    fn a_sparse_spec_survives_an_unrelated_write_byte_identical() {
        const STORE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[specs]]
ref = "seed-the-store"
outcome = "the store exists"

[[specs]]
ref = "wire-the-reader"
outcome = "the reader loads it"
executor = "lite"

[[specs.accept]]
behaviour = "the reader test passes"
check = "cargo test reader"
kind = "forward"
positive = ""
writes_build = true

[[specs]]
ref = "no-fields-yet"

[[items]]
id = 1
ref = "seed-the-store"
title = "Seed the store"
effort = "S"
status = "pending"
milestone = ""
files = ["tomlctl/src/tasks/store.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;
        let doc: TomlValue = toml::from_str(STORE).expect("the literal parses");
        let mut store = from_toml(&doc).expect("parses");
        assert_eq!(store.specs[0].executor, "");
        assert!(store.specs[0].accept.is_empty());
        assert_eq!(store.specs[2].outcome, "");
        store.items[0].status = Status::InProgress;
        assert_eq!(
            toml::to_string(&to_toml(&store)).expect("serialises"),
            STORE.replacen("status = \"pending\"", "status = \"in-progress\"", 1),
            "an untouched spec changed on an unrelated write"
        );
    }

    #[test]
    fn a_store_with_every_side_table_round_trips_exactly() {
        let store = full_fixture();
        let text = toml::to_string(&to_toml(&store)).expect("serialises");
        assert!(text.starts_with("schema_version = 8\n"), "{text}");
        assert!(text.contains("\naudit = true\n"), "{text}");

        let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
        let read = from_toml(&reparsed).expect("parses");
        assert_eq!(read, store);
        assert_eq!(toml::to_string(&to_toml(&read)).expect("serialises"), text);
    }

    #[test]
    fn a_milestone_ui_list_round_trips() {
        for (states, controls) in [
            (vec!["empty-cart".to_string()], Vec::new()),
            (Vec::new(), vec!["clipped-label".to_string()]),
        ] {
            let mut store = full_fixture();
            store.milestones[0].ui_states = states.clone();
            store.milestones[0].ui_controls = controls.clone();
            let text = toml::to_string(&to_toml(&store)).expect("serialises");
            assert_eq!(text.contains("ui_states = "), !states.is_empty(), "{text}");
            assert_eq!(
                text.contains("ui_controls = "),
                !controls.is_empty(),
                "{text}"
            );
            let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
            assert_eq!(from_toml(&reparsed).expect("parses"), store);
        }
    }

    #[test]
    fn a_milestone_ui_description_round_trips_and_is_skipped_when_empty() {
        let mut store = full_fixture();
        let plain = toml::to_string(&to_toml(&store)).expect("serialises");
        assert!(!plain.contains("ui_describe"), "{plain}");
        store.milestones[0].ui_states = vec!["empty-cart".to_string()];
        store.milestones[0].ui_describe = BTreeMap::from([(
            "empty-cart".to_string(),
            "the cart page with no items, at /cart, fixture empty".to_string(),
        )]);
        let text = toml::to_string(&to_toml(&store)).expect("serialises");
        assert!(text.contains("ui_describe"), "{text}");
        let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
        assert_eq!(from_toml(&reparsed).expect("parses"), store);
    }

    #[test]
    fn a_damaged_ui_description_is_refused_not_dropped() {
        let damage = |value: TomlValue| -> String {
            let mut doc = to_toml(&full_fixture());
            doc.as_table_mut()
                .and_then(|root| root.get_mut("milestones"))
                .and_then(|m| m.as_array_mut())
                .and_then(|m| m.first_mut())
                .and_then(|m| m.as_table_mut())
                .expect("first milestone table")
                .insert("ui_describe".to_string(), value);
            from_toml(&doc).expect_err("refused").to_string()
        };
        let not_table = damage(TomlValue::String("x".to_string()));
        assert!(
            not_table.contains("ui_describe is not a table"),
            "{not_table}"
        );
        let mut bad = toml::map::Map::new();
        bad.insert("empty-cart".to_string(), TomlValue::Integer(3));
        let not_string = damage(TomlValue::Table(bad));
        assert!(
            not_string.contains("ui_describe.empty-cart is not a string"),
            "{not_string}"
        );
    }

    #[test]
    fn an_empty_store_writes_the_version_and_no_side_table() {
        assert_eq!(Store::default().schema_version, SCHEMA_VERSION);
        let doc = to_toml(&Store::default());
        let root = doc.as_table().expect("root table");
        assert_eq!(
            root.get("schema_version"),
            Some(&TomlValue::Integer(SCHEMA_VERSION))
        );
        for key in [
            "audit",
            "id_high_water",
            "specs",
            "milestones",
            "changes",
            "finding_links",
        ] {
            assert!(!root.contains_key(key), "`{key}` was written while empty");
        }
        assert_eq!(from_toml(&doc).expect("parses"), Store::default());
    }

    /// An entry with no key can never be looked up, so it is dropped on read
    /// and never emitted; a milestone row with no id is a damaged store.
    #[test]
    fn an_entry_with_no_key_is_dropped_on_both_sides() {
        let mut raw = to_toml(&fixture());
        for key in ["specs", "changes", "finding_links"] {
            let mut entry = Table::new();
            entry.insert("outcome".to_string(), TomlValue::String("x".to_string()));
            root_mut(&mut raw).insert(
                key.to_string(),
                TomlValue::Array(vec![TomlValue::Table(entry)]),
            );
        }
        let read = from_toml(&raw).expect("parses");
        assert_eq!(read.specs, vec![]);
        assert_eq!(read.changes, vec![]);
        assert_eq!(read.finding_links, vec![]);

        let message = parse("[[milestones]]\nrationale = \"x\"\n")
            .expect_err("an id-less milestone is refused")
            .to_string();
        assert!(message.contains("milestones[0]"), "{message}");

        let mut keyless = full_fixture();
        keyless.specs[0].r#ref = String::new();
        keyless.milestones[0].id = String::new();
        keyless.changes[0].r#ref = String::new();
        keyless.finding_links[0].r#ref = String::new();
        let doc = to_toml(&keyless);
        let root = doc.as_table().expect("root table");
        for key in ["specs", "milestones", "changes", "finding_links"] {
            assert!(!root.contains_key(key), "`{key}` kept a keyless entry");
        }
    }

    #[test]
    fn an_absent_writes_build_reads_true_and_an_explicit_false_survives() {
        let accept = |extra: &str| -> Accept {
            parse(&format!(
                "[[specs]]\nref = \"r\"\n[[specs.accept]]\nbehaviour = \"b\"\n\
                 check = \"c\"\n{extra}"
            ))
            .expect("parses")
            .specs
            .remove(0)
            .accept
            .remove(0)
        };
        assert!(accept("").writes_build);
        assert!(accept("writes_build = true\n").writes_build);
        assert!(!accept("writes_build = false\n").writes_build);
        assert_eq!(accept("").probe, None);
    }

    #[test]
    fn an_accept_expected_duration_round_trips_and_a_negative_is_refused() {
        let parse = |extra: &str| {
            parse(&format!(
                "[[specs]]\nref = \"r\"\n[[specs.accept]]\nbehaviour = \"b\"\n\
                 check = \"c\"\n{extra}"
            ))
        };
        let accept = parse("expected_s = 1800\n")
            .expect("parses")
            .specs
            .remove(0)
            .accept
            .remove(0);
        assert_eq!(accept.expected_s, Some(1800));
        let TomlValue::Table(table) = accept_to_toml(&accept) else {
            panic!("an accept entry writes a table");
        };
        assert_eq!(table["expected_s"].as_integer(), Some(1800));
        let plain = parse("").expect("parses").specs.remove(0).accept.remove(0);
        assert_eq!(plain.expected_s, None);
        let TomlValue::Table(table) = accept_to_toml(&plain) else {
            panic!("an accept entry writes a table");
        };
        assert!(!table.contains_key("expected_s"));
        assert!(parse("expected_s = -1\n").is_err());
        assert!(parse("expected_s = \"long\"\n").is_err());
    }

    #[test]
    fn an_absent_run_by_takes_its_owner_from_writes_build_and_writes_no_key() {
        let entry = |writes_build: bool| Accept {
            behaviour: "b".to_string(),
            check: "c".to_string(),
            kind: KIND_GUARD.to_string(),
            positive: String::new(),
            writes_build,
            run_by: String::new(),
            covered_by: String::new(),
            states: Vec::new(),
            effect: String::new(),
            expected_s: None,
            probe: None,
        };
        assert_eq!(entry(false).owner(), RUN_BY_WORKER);
        assert_eq!(entry(true).owner(), RUN_BY_GATE);
        let doc = accept_to_toml(&entry(false));
        let table = doc.as_table().expect("a table");
        assert!(!table.contains_key("run_by") && !table.contains_key("covered_by"));

        let gate = Accept {
            run_by: RUN_BY_GATE.to_string(),
            ..entry(false)
        };
        assert_eq!(gate.owner(), RUN_BY_GATE);
        assert_eq!(gate.owner_problem(), None);
        let building_worker = Accept {
            run_by: RUN_BY_WORKER.to_string(),
            ..entry(true)
        };
        assert_eq!(
            building_worker.owner_problem(),
            None,
            "a worker may run its own building reproducer"
        );
        let stray_cover = Accept {
            covered_by: "cargo test".to_string(),
            ..entry(true)
        };
        assert!(stray_cover.owner_problem().is_some());
    }

    fn look_entry() -> Accept {
        Accept {
            behaviour: "the empty cart reads as empty".to_string(),
            check: String::new(),
            kind: KIND_FORWARD.to_string(),
            positive: String::new(),
            writes_build: true,
            run_by: RUN_BY_LOOK.to_string(),
            covered_by: String::new(),
            states: vec!["empty-cart".to_string()],
            effect: String::new(),
            expected_s: None,
            probe: None,
        }
    }

    #[test]
    fn accept_look_needs_states_and_an_empty_check() {
        assert_eq!(look_entry().owner(), RUN_BY_LOOK);
        assert_eq!(look_entry().owner_problem(), None);
        let stateless = Accept {
            states: Vec::new(),
            ..look_entry()
        };
        let problem = stateless.owner_problem().expect("refused");
        assert!(problem.contains("states"), "{problem}");
        let checked = Accept {
            check: "grep -q a f".to_string(),
            ..look_entry()
        };
        let problem = checked.owner_problem().expect("refused");
        assert!(problem.contains("check"), "{problem}");
    }

    #[test]
    fn accept_look_states_are_refused_on_every_other_owner() {
        for run_by in ["", RUN_BY_WORKER, RUN_BY_GATE] {
            let entry = Accept {
                check: "grep -q a f".to_string(),
                writes_build: false,
                run_by: run_by.to_string(),
                ..look_entry()
            };
            let problem = entry.owner_problem().expect("refused");
            assert!(problem.contains("`states`"), "{run_by}: {problem}");
        }
    }

    #[test]
    fn accept_look_round_trips() {
        let mut store = full_fixture();
        store.specs[0].accept.push(look_entry());
        let text = toml::to_string(&to_toml(&store)).expect("serialises");
        assert!(text.contains("states = [\"empty-cart\"]"), "{text}");
        let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
        assert_eq!(from_toml(&reparsed).expect("parses"), store);

        let plain = toml::to_string(&to_toml(&full_fixture())).expect("serialises");
        assert!(!plain.contains("states"), "{plain}");
    }

    fn external_entry(run_by: &str) -> Accept {
        Accept {
            behaviour: "the preview deploys".to_string(),
            check: "bun run preview:deploy".to_string(),
            kind: KIND_FORWARD.to_string(),
            positive: String::new(),
            writes_build: true,
            run_by: run_by.to_string(),
            covered_by: String::new(),
            states: Vec::new(),
            effect: EFFECT_EXTERNAL.to_string(),
            expected_s: None,
            probe: None,
        }
    }

    /// A gate-run entry marked external writes `effect`, and the entry
    /// round-trips.
    #[test]
    fn accept_effect_round_trips() {
        for run_by in ["", RUN_BY_GATE] {
            let entry = external_entry(run_by);
            assert_eq!(entry.owner_problem(), None, "{run_by}");
            let mut store = full_fixture();
            store.specs[0].accept.push(entry);
            let text = toml::to_string(&to_toml(&store)).expect("serialises");
            assert!(text.contains("effect = \"external\""), "{text}");
            let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
            assert_eq!(from_toml(&reparsed).expect("parses"), store);
        }
        let plain = toml::to_string(&to_toml(&full_fixture())).expect("serialises");
        assert!(!plain.contains("effect"), "{plain}");
    }

    #[test]
    fn accept_effect_is_refused_unless_the_gate_runs_the_check() {
        let worker = Accept {
            writes_build: false,
            ..external_entry(RUN_BY_WORKER)
        };
        let covered = Accept {
            covered_by: "cargo test".to_string(),
            ..external_entry(RUN_BY_COVERED)
        };
        let look = Accept {
            effect: EFFECT_EXTERNAL.to_string(),
            ..look_entry()
        };
        let implied_worker = Accept {
            writes_build: false,
            ..external_entry("")
        };
        for entry in [worker, covered, look, implied_worker] {
            let problem = entry.owner_problem().expect("refused");
            assert!(problem.contains("`effect"), "{problem}");
        }
        let unknown = Accept {
            effect: "deploy".to_string(),
            ..external_entry(RUN_BY_GATE)
        };
        let problem = unknown.owner_problem().expect("refused");
        assert!(problem.contains("external"), "{problem}");
    }

    #[test]
    fn a_milestone_external_gate_list_round_trips() {
        let mut store = full_fixture();
        store.milestones[0].external_gates = store.milestones[0].gates.clone();
        let text = toml::to_string(&to_toml(&store)).expect("serialises");
        assert!(text.contains("external_gates = "), "{text}");
        let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
        assert_eq!(from_toml(&reparsed).expect("parses"), store);
    }

    #[test]
    fn milestone_gate_metadata_round_trips() {
        let gate = "cargo nextest run --manifest-path x/Cargo.toml".to_string();
        let cases: [fn(&mut MilestoneSpec, &str); 4] = [
            |spec, gate| {
                spec.gate_reruns = vec![GateRerun {
                    gate: gate.to_string(),
                    rerun: "cargo nextest run -E {ids_regex}".to_string(),
                }]
            },
            |spec, gate| {
                spec.gate_locks = vec![GateLock {
                    gate: gate.to_string(),
                    lock: "target/.lock".to_string(),
                }]
            },
            |spec, _| spec.base_links = vec!["node_modules".to_string()],
            |spec, _| spec.base_copies = vec![".env".to_string()],
        ];
        for set in cases {
            let mut store = full_fixture();
            set(&mut store.milestones[0], &gate);
            let text = toml::to_string(&to_toml(&store)).expect("serialises");
            let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
            assert_eq!(from_toml(&reparsed).expect("parses"), store, "{text}");
        }
        let plain = toml::to_string(&to_toml(&full_fixture())).expect("serialises");
        assert!(
            !plain.contains("gate_reruns")
                && !plain.contains("gate_locks")
                && !plain.contains("base_"),
            "{plain}"
        );
    }

    #[test]
    fn milestone_base_overlays_and_cleanup_round_trip() {
        let cases: [fn(&mut MilestoneSpec); 2] = [
            |spec| spec.base_overlays = vec!["web".to_string()],
            |spec| spec.base_cleanup = "rm -rf web/dist".to_string(),
        ];
        for set in cases {
            let mut store = full_fixture();
            set(&mut store.milestones[0]);
            let text = toml::to_string(&to_toml(&store)).expect("serialises");
            let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
            assert_eq!(from_toml(&reparsed).expect("parses"), store, "{text}");
        }
    }

    /// Baseline gates, their proofs and the ui call each round-trip; a
    /// null-control proof keeps its task.
    #[test]
    fn milestone_baseline_fields_and_ui_round_trip() {
        let gate = "cargo nextest run --manifest-path x/Cargo.toml".to_string();
        let proofs = vec![
            BaselineProof {
                gate: gate.clone(),
                verdict: BASELINE_PASS.to_string(),
                at: Some("2026-11-21T10:00:00Z".parse().expect("a datetime")),
                task: None,
            },
            BaselineProof {
                gate: gate.clone(),
                verdict: BASELINE_NULL_CONTROL.to_string(),
                at: Some("2026-11-21T11:00:00Z".parse().expect("a datetime")),
                task: Some(7),
            },
        ];
        let cases: [fn(&mut MilestoneSpec, &[BaselineProof]); 3] = [
            |spec, _| spec.baseline_gates = spec.gates.clone(),
            |spec, proofs| {
                spec.baseline_gates = spec.gates.clone();
                spec.baseline_proofs = proofs.to_vec();
            },
            |spec, _| spec.ui = Some(false),
        ];
        for set in cases {
            let mut store = full_fixture();
            set(&mut store.milestones[0], &proofs);
            let text = toml::to_string(&to_toml(&store)).expect("serialises");
            let reparsed: TomlValue = toml::from_str(&text).expect("the output parses");
            assert_eq!(from_toml(&reparsed).expect("parses"), store, "{text}");
        }
        let plain = toml::to_string(&to_toml(&full_fixture())).expect("serialises");
        assert!(
            !plain.contains("baseline") && !plain.contains("ui ="),
            "{plain}"
        );
    }

    #[test]
    fn a_malformed_ui_call_or_proof_task_is_refused() {
        for (key, value) in [
            ("ui", TomlValue::String("yes".to_string())),
            (
                "baseline_proofs",
                TomlValue::Array(vec![TomlValue::String("pass".to_string())]),
            ),
        ] {
            let mut doc = to_toml(&full_fixture());
            let milestone = doc["milestones"].as_array_mut().expect("milestones")[0]
                .as_table_mut()
                .expect("a table");
            milestone.insert(key.to_string(), value);
            let err = from_toml(&doc).expect_err("refused");
            assert!(err.to_string().contains(key), "{err}");
        }
    }

    /// A spec holding a bare string where a table belongs is a damaged store,
    /// not an empty spec, and reading it as empty would let the next write
    /// erase it.
    #[test]
    fn a_malformed_spec_entry_names_where_it_is() {
        let refused = |text: &str| -> String {
            parse(text)
                .expect_err("malformed spec rejected")
                .to_string()
        };
        let message = refused("[[specs]]\nref = \"r\"\naccept = \"nope\"\n");
        assert!(message.contains("specs[0]"), "{message}");
        assert!(message.contains("accept"), "{message}");
        let message = refused("[[specs]]\nref = \"r\"\nmeans = [\"nope\"]\n");
        assert!(message.contains("means[0]"), "{message}");
        let message = refused("[[specs]]\nref = \"r\"\n[[specs.accept]]\nprobe = \"nope\"\n");
        assert!(message.contains("probe"), "{message}");
        let message = refused("[[specs]]\nref = \"r\"\n[[specs.premises]]\nprobe = \"nope\"\n");
        assert!(message.contains("`premises` entry's `probe`"), "{message}");
    }

    /// Absent reads as off, but a value that is not a boolean must not: that
    /// would silently lift auditing from an approved plan.
    #[test]
    fn a_non_boolean_audit_is_refused() {
        let mut raw = to_toml(&fixture());
        root_mut(&mut raw).insert("audit".to_string(), TomlValue::String("true".to_string()));
        let message = from_toml(&raw).expect_err("rejected").to_string();
        assert!(message.contains("audit"), "{message}");
    }

    /// Reading a damaged mark as `0` would hand a retired id to the next task.
    #[test]
    fn a_malformed_id_high_water_is_refused() {
        for bad in [TomlValue::Integer(-1), TomlValue::String("7".to_string())] {
            let mut raw = to_toml(&fixture());
            root_mut(&mut raw).insert("id_high_water".to_string(), bad);
            let message = from_toml(&raw).expect_err("rejected").to_string();
            assert!(message.contains("id_high_water"), "{message}");
        }
    }

    #[test]
    fn a_mark_above_every_row_sets_the_next_id_and_one_below_does_not() {
        let mark = |id_high_water| Store {
            id_high_water,
            ..fixture()
        };
        assert_eq!(mark(40).next_id(), 41);
        assert_eq!(mark(3).next_id(), 13);
        let emptied = Store {
            id_high_water: 40,
            ..Store::default()
        };
        assert_eq!(emptied.next_id(), 41);
    }

    #[test]
    fn a_dropped_milestone_round_trips_what_its_drop_recorded() {
        let spec = MilestoneSpec {
            elaboration: ELABORATION_DROPPED.to_string(),
            defer_reason: "waits on A".to_string(),
            drop_reason: "the goal moved".to_string(),
            dropped_rows: vec![2, 3],
            dropped_files: vec!["src/b.rs".to_string()],
            ..MilestoneSpec::new("B", "the reader")
        };
        let store = Store {
            milestones: vec![spec.clone()],
            ..Store::default()
        };
        let read = from_toml(&to_toml(&store)).expect("parses");
        assert_eq!(read.milestones, [spec]);
    }

    #[test]
    fn a_milestone_recording_no_elaboration_reads_upfront() {
        let read = parse("[[milestones]]\nid = \"A\"\ngates = []\n").expect("parses");
        assert_eq!(read.milestones[0].elaboration, ELABORATION_UPFRONT);
        assert_eq!(read.milestones[0].gates, Vec::<String>::new());
    }

    /// A row holding only its id and rationale is a milestone with no
    /// execution facts recorded yet.
    #[test]
    fn a_milestone_row_with_only_its_goal_reads_no_facts() {
        let read =
            parse("[[milestones]]\nid = \"A\"\nrationale = \"the store\"\n").expect("parses");
        assert_eq!(read.milestones, vec![MilestoneSpec::new("A", "the store")]);
    }

    #[test]
    fn a_milestone_after_list_round_trips_and_is_omitted_when_empty() {
        let read = parse(
            "[[milestones]]\nid = \"B\"\nafter = [\"A\"]\n\n[[milestones]]\nid = \"C\"\ngates = []\n",
        )
        .expect("parses");
        assert_eq!(read.milestones[0].after, vec!["A".to_string()]);
        assert!(read.milestones[1].after.is_empty());
        let written = to_toml(&read);
        let tables = written["milestones"].as_array().expect("milestones");
        assert!(tables[0].as_table().expect("table").contains_key("after"));
        assert!(!tables[1].as_table().expect("table").contains_key("after"));
        assert_eq!(
            from_toml(&written).expect("parses").milestones,
            read.milestones
        );
    }

    #[test]
    fn side_table_bodies_normalise_to_lf_on_write_and_read() {
        let mut store = full_fixture();
        store.specs[0].outcome = "one\r\ntwo".to_string();
        store.specs[0].constraints = vec!["three\r\nfour".to_string()];
        store.specs[0].accept[0].behaviour = "five\rsix".to_string();
        store.changes[0].old = "seven\r\neight".to_string();
        let doc = to_toml(&store);
        let read = from_toml(&doc).expect("parses");
        assert_eq!(read.specs[0].outcome, "one\ntwo");
        assert_eq!(read.specs[0].constraints, vec!["three\nfour".to_string()]);
        assert_eq!(read.specs[0].accept[0].behaviour, "five\nsix");
        assert_eq!(read.changes[0].old, "seven\neight");

        assert_eq!(
            parse("[[specs]]\nref = \"r\"\noutcome = \"one\\r\\ntwo\"\n")
                .expect("parses")
                .specs[0]
                .outcome,
            "one\ntwo"
        );
    }

    /// A row claiming a freed `ref` must not inherit the old spec, but the
    /// tombstone for the removed row has to stay readable.
    #[test]
    fn dropping_a_ref_takes_its_spec_and_leaves_its_changes() {
        let mut store = full_fixture();
        store.specs.push(TaskSpec {
            r#ref: "seed-the-store".to_string(),
            ..store.specs[0].clone()
        });
        store.drop_ref_entries("wire-the-renderer");
        assert_eq!(
            store
                .specs
                .iter()
                .map(|entry| entry.r#ref.as_str())
                .collect::<Vec<_>>(),
            vec!["seed-the-store"]
        );
        assert_eq!(store.changes, full_fixture().changes);
        assert_eq!(store.file_notes, vec![]);
        assert_eq!(store.backlog_links, vec![]);
    }

    #[test]
    fn newer_schema_version_is_refused() {
        let mut raw = to_toml(&fixture());
        raw.as_table_mut().expect("root table").insert(
            "schema_version".to_string(),
            TomlValue::Integer(SCHEMA_VERSION),
        );
        assert!(
            from_toml(&raw).is_ok(),
            "the newest version is this binary's own"
        );
        let newer = SCHEMA_VERSION + 1;
        raw.as_table_mut()
            .expect("root table")
            .insert("schema_version".to_string(), TomlValue::Integer(newer));
        let message = from_toml(&raw)
            .expect_err("newer schema rejected")
            .to_string();
        assert!(message.contains(&newer.to_string()), "{message}");
        assert!(message.contains(&SCHEMA_VERSION.to_string()), "{message}");
    }

    /// An older or unstamped store marks a store the migration has not reached.
    #[test]
    fn an_unmigrated_store_is_refused_naming_the_migration() {
        for (found, version) in [("schema_version 7", Some(7)), ("schema_version no", None)] {
            let mut raw = to_toml(&fixture());
            let root = root_mut(&mut raw);
            root.remove("schema_version");
            if let Some(version) = version {
                root.insert("schema_version".to_string(), TomlValue::Integer(version));
            }
            let message = from_toml(&raw).expect_err("refused").to_string();
            assert!(message.contains(found), "{message}");
            assert!(message.contains("cargo xtask migrate"), "{message}");
        }
    }

    /// A current-version store still holding the pre-8 membership keys is
    /// refused rather than read with its milestone membership dropped.
    #[test]
    fn old_checkpoint_keys_on_a_current_store_are_refused() {
        let mut raw = to_toml(&fixture());
        root_mut(&mut raw).insert("checkpoints".to_string(), TomlValue::Array(Vec::new()));
        let message = from_toml(&raw).expect_err("refused").to_string();
        assert!(message.contains("[[checkpoints]]"), "{message}");
        assert!(message.contains("cargo xtask migrate"), "{message}");

        let mut raw = to_toml(&fixture());
        let row = root_mut(&mut raw)
            .get_mut("items")
            .and_then(TomlValue::as_array_mut)
            .and_then(|rows| rows.first_mut())
            .and_then(TomlValue::as_table_mut)
            .expect("a row table");
        row.insert(
            "checkpoint".to_string(),
            TomlValue::String("M1".to_string()),
        );
        let message = from_toml(&raw).expect_err("refused").to_string();
        assert!(message.contains("`checkpoint`"), "{message}");
        assert!(message.contains("cargo xtask migrate"), "{message}");
    }

    #[test]
    fn lookups_and_next_id_span_the_rows() {
        let store = fixture();
        assert_eq!(store.next_id(), 13);
        assert_eq!(
            store.find(12).map(|row| row.r#ref.as_str()),
            Some("wire-the-renderer")
        );
        assert_eq!(store.find(99), None);
        assert_eq!(store.find_ref("seed-the-store").map(|row| row.id), Some(1));
        assert_eq!(Store::default().next_id(), 1);
    }

    #[test]
    fn a_milestones_audit_rows_hold_no_tasks_ref() {
        let change = |r#ref: &str| Change {
            at: None,
            r#ref: r#ref.to_string(),
            field: "*".to_string(),
            old: String::new(),
            new: String::new(),
            actor: String::new(),
            reason: String::new(),
        };
        let store = Store {
            changes: vec![change("milestone:A"), change("gone")],
            ..Store::default()
        };
        assert_eq!(store.trail_refs().collect::<Vec<_>>(), ["gone"]);
    }
}
