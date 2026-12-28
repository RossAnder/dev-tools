//! Field-name constants, the `kind` and `status` vocabularies, the per-status
//! required-field clusters, and the validator for `.claude/backlog.toml`.
//!
//! Owns `backlog_path()`, `read_store()`, `mutate_store()` and `stamp_root()`;
//! every other leaf resolves, reads, writes and stamps the store through them
//! rather than rebuilding the path, the exists/verify/strict ladder or the
//! conversion of an old store. Finding a row by id, and the words for one that
//! is missing, are here too.
//!
//! Two validators, because the invariants sit at two scopes. `validate`
//! takes one item and checks its status cluster; `validate_ids_unique` takes
//! the whole document, because ids are unique across the union of the
//! `backlog` and `compacted` arrays and no single item can answer that.
//! Neither runs implicitly — every write path calls them by hand.
//!
//! `evidence` holds refs written by `backlog add` and `backlog edit`; the
//! evidence directory listing is computed by `show` at read time, so no stored
//! count, flag or path can go stale when a file is copied in.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use super::convert;
use crate::cli::{
    ReadIntegrityArgs, WriteIntegrityArgs, read_integrity_opts, write_integrity_opts,
};
use crate::convert::json_type_name;
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{
    dry_run_read_opts, item_id, items_array, mutate_doc_conditional, on_missing_for,
    read_doc_owned, relativise, repo_or_cwd_root, strict_read_check, warn_if_created,
};
use crate::layout;

/// The `schema_version` a store is written at.
pub(crate) const SCHEMA_VERSION: i64 = 2;

/// Array of live captures. Never `items`, so no generic `items` writer
/// reaches it past `mutate_store`.
pub(crate) const ARRAY_BACKLOG: &str = "backlog";
/// Array of aged-out terminal captures, read by `check` so folding a row
/// away never loses the "we already solved this" answer.
pub(crate) const ARRAY_COMPACTED: &str = "compacted";

/// Document-root stamp, rewritten by every mutating verb. Not a row
/// field: it sits beside the two arrays rather than inside either.
pub(crate) const FIELD_LAST_UPDATED: &str = "last_updated";

pub(crate) const FIELD_ID: &str = "id";
pub(crate) const FIELD_KIND: &str = "kind";
pub(crate) const FIELD_SUMMARY: &str = "summary";
pub(crate) const FIELD_AREA: &str = "area";
pub(crate) const FIELD_TAGS: &str = "tags";
pub(crate) const FIELD_STATUS: &str = "status";
pub(crate) const FIELD_CREATED: &str = "created";
pub(crate) const FIELD_LAST_SEEN: &str = "last_seen";
pub(crate) const FIELD_SEEN_COUNT: &str = "seen_count";
/// A retired key a payload may still carry. No row holds it.
pub(crate) const FIELD_DEDUP_ID: &str = "dedup_id";
pub(crate) const FIELD_ORIGIN: &str = "origin";
pub(crate) const FIELD_TIER: &str = "tier";
/// Rank in the "do next" queue: an integer of 1 or more, present only on live rows.
pub(crate) const FIELD_FOCUS: &str = "focus";
/// Commit the capture was made against. Optional and absent on every row minted
/// before it existed, so a reader treats absence as "unknown vintage", never as a
/// claim about the tree. A consumer working in a worktree compares it with
/// `git merge-base --is-ancestor <base_sha> HEAD` to tell "already fixed" from
/// "not in this checkout yet".
pub(crate) const FIELD_BASE_SHA: &str = "base_sha";
pub(crate) const FIELD_FLOW: &str = "flow";
/// A key no caller may use, refused with a pointer to [`FIELD_PROBLEM`]. No row
/// holds it.
pub(crate) const FIELD_CONTEXT: &str = "context";
/// Every wording a row is known by, as `ids::fingerprint` digests, the birth
/// wording first.
pub(crate) const FIELD_FINGERPRINTS: &str = "fingerprints";
/// What an item needs next, one of [`NEEDS`]. Absent until someone sorts it.
pub(crate) const FIELD_NEED: &str = "need";
/// What a `waiting` item waits for, in words.
pub(crate) const FIELD_WAITS_ON: &str = "waits_on";
/// What is wrong or missing, with any workaround.
pub(crate) const FIELD_PROBLEM: &str = "problem";
/// What to do about it.
pub(crate) const FIELD_PROPOSAL: &str = "proposal";
/// Why it is worth doing.
pub(crate) const FIELD_VALUE: &str = "value";
/// What would settle it.
pub(crate) const FIELD_SETTLED_BY: &str = "settled_by";
/// The prose that tells a reader about an item, in reading order.
pub(crate) const DETAIL_FIELDS: [&str; 4] =
    [FIELD_PROBLEM, FIELD_PROPOSAL, FIELD_VALUE, FIELD_SETTLED_BY];
/// The date the user accepted a direction.
pub(crate) const FIELD_TAKEN: &str = "taken";
pub(crate) const FIELD_PARKED: &str = "parked";
pub(crate) const FIELD_PARK_REASON: &str = "park_reason";
pub(crate) const FIELD_EVIDENCE: &str = "evidence";
pub(crate) const FIELD_RELATED: &str = "related";
pub(crate) const FIELD_DUPLICATE_OF: &str = "duplicate_of";
pub(crate) const FIELD_SUPERSEDES: &str = "supersedes";
pub(crate) const FIELD_PROMOTED: &str = "promoted";
pub(crate) const FIELD_PROMOTED_TO: &str = "promoted_to";
pub(crate) const FIELD_DISMISSED: &str = "dismissed";
pub(crate) const FIELD_DISMISS_REASON: &str = "dismiss_reason";
pub(crate) const FIELD_RESOLVED: &str = "resolved";
pub(crate) const FIELD_RESOLUTION: &str = "resolution";
pub(crate) const FIELD_REOPEN_RATIONALE: &str = "reopen_rationale";
pub(crate) const FIELD_RESOLVED_FLOW: &str = "resolved_flow";
pub(crate) const FIELD_RESOLVED_TASKS: &str = "resolved_tasks";
pub(crate) const FIELD_RESOLVED_COMMITS: &str = "resolved_commits";

/// Compacted-row fields with no live-row counterpart: the three terminal
/// date/companion pairs collapse into one pair, plus the fold date.
pub(crate) const FIELD_TERMINAL_DATE: &str = "terminal_date";
pub(crate) const FIELD_TERMINAL_REASON: &str = "terminal_reason";
pub(crate) const FIELD_COMPACTED_ON: &str = "compacted_on";

pub(crate) const KIND_DEFECT: &str = "defect";
pub(crate) const KIND_DEBT: &str = "debt";
pub(crate) const KIND_DIRECTION: &str = "direction";
pub(crate) const KIND_QUESTION: &str = "question";
/// A kind nobody has settled, and the target for one outside [`ROW_KINDS`].
pub(crate) const KIND_UNSORTED: &str = "unsorted";

/// What a row may be.
pub const ROW_KINDS: &[&str] = &[
    KIND_DEFECT,
    KIND_DEBT,
    KIND_DIRECTION,
    KIND_QUESTION,
    KIND_UNSORTED,
];

pub(crate) const NEED_READY: &str = "ready";
pub(crate) const NEED_DECISION: &str = "decision";
pub(crate) const NEED_INVESTIGATION: &str = "investigation";
/// Held by something outside the item, which `waits_on` names.
pub(crate) const NEED_WAITING: &str = "waiting";

/// Ordered from the need to act on now to the one that has to wait.
pub const NEEDS: &[&str] = &[NEED_READY, NEED_DECISION, NEED_INVESTIGATION, NEED_WAITING];

/// Who may pick a row up: `lite` and `deep` name agent tiers, `human` keeps it
/// for the user.
pub const TIERS: &[&str] = &["lite", "deep", "human"];

pub(crate) const STATUS_OPEN: &str = "open";
pub(crate) const STATUS_PROMOTED: &str = "promoted";
pub(crate) const STATUS_DISMISSED: &str = "dismissed";
pub(crate) const STATUS_RESOLVED: &str = "resolved";

/// Set aside by the user: no longer live, and never compacted.
pub(crate) const STATUS_PARKED: &str = "parked";

/// The statuses a row may take.
pub(crate) const ROW_STATUSES: &[&str] = &[
    STATUS_OPEN,
    STATUS_PROMOTED,
    STATUS_PARKED,
    STATUS_DISMISSED,
    STATUS_RESOLVED,
];

/// Statuses whose row still asks for work. A `promoted` row is a claim on a
/// flow and stays live until that flow's work resolves it or triage moves it.
pub(crate) const LIVE_STATUSES: &[&str] = &[STATUS_OPEN, STATUS_PROMOTED];

pub(crate) fn is_live(status: &str) -> bool {
    LIVE_STATUSES.contains(&status)
}

/// The date field each non-`open` status must carry, and which `open` must
/// carry none of. Each is spelled the same as its status.
#[cfg(test)]
pub(crate) const TERMINAL_DATE_FIELDS: &[&str] = &{
    let mut fields = [""; TERMINAL_CLUSTERS.len()];
    let mut i = 0;
    while i < fields.len() {
        fields[i] = TERMINAL_CLUSTERS[i].1[0];
        i += 1;
    }
    fields
};

/// The typed relation fields, in the order `show` reports them. `related`
/// holds an array of ids; the other two hold a single id.
pub(crate) const RELATION_FIELDS: &[&str] = &[FIELD_RELATED, FIELD_DUPLICATE_OF, FIELD_SUPERSEDES];

/// The promotion claim: required on `promoted`, kept whole or not at all on
/// `resolved` and `dismissed` as the history of where the item was sent, and
/// forbidden on `open`.
pub(crate) const CLAIM_FIELDS: &[&str] = &[FIELD_PROMOTED, FIELD_PROMOTED_TO];

/// What delivered a resolved item. Allowed only on `resolved`.
pub(crate) const RESOLUTION_LINK_FIELDS: &[&str] = &[
    FIELD_RESOLVED_FLOW,
    FIELD_RESOLVED_TASKS,
    FIELD_RESOLVED_COMMITS,
];

/// Fields a status transition owns outright; `clear_for_transition` decides
/// which of them survive a move. A field missing here outlives every
/// transition, so a reopen would leave it stale.
pub const MANAGED_FIELDS: &[&str] = &[
    FIELD_TAKEN,
    FIELD_PROMOTED,
    FIELD_PROMOTED_TO,
    FIELD_PARKED,
    FIELD_PARK_REASON,
    FIELD_DISMISSED,
    FIELD_DISMISS_REASON,
    FIELD_RESOLVED,
    FIELD_RESOLUTION,
    FIELD_REOPEN_RATIONALE,
    FIELD_RESOLVED_FLOW,
    FIELD_RESOLVED_TASKS,
    FIELD_RESOLVED_COMMITS,
];

/// The date/companion pair each non-`open` status owns, and the single source
/// `required_fields` and `terminal_pair` both read. Typed at exactly two, so
/// a status that grows a third required field is a compile error here rather
/// than a silent `None` in the callers that want the pair.
const TERMINAL_CLUSTERS: &[(&str, [&str; 2])] = &[
    (STATUS_PROMOTED, [FIELD_PROMOTED, FIELD_PROMOTED_TO]),
    (STATUS_PARKED, [FIELD_PARKED, FIELD_PARK_REASON]),
    (STATUS_DISMISSED, [FIELD_DISMISSED, FIELD_DISMISS_REASON]),
    (STATUS_RESOLVED, [FIELD_RESOLVED, FIELD_RESOLUTION]),
];

fn cluster_of(status: &str) -> Option<&'static [&'static str; 2]> {
    TERMINAL_CLUSTERS
        .iter()
        .find_map(|(name, fields)| (*name == status).then_some(fields))
}

/// Fields an item must carry non-empty for its `status`. `open` requires
/// none; `reopen_rationale` is optional on it.
pub(crate) fn required_fields(status: &str) -> &'static [&'static str] {
    cluster_of(status).map_or(&[], |fields| fields.as_slice())
}

/// The (date, companion) pair a non-`open` status owns; `None` for `open` and
/// for any unrecognised status.
pub(crate) fn terminal_pair(status: &str) -> Option<(&'static str, &'static str)> {
    cluster_of(status).map(|[date, companion]| (*date, *companion))
}

fn keeps_claim(status: &str) -> bool {
    status == STATUS_RESOLVED || status == STATUS_DISMISSED
}

/// Whether a row at `status` may carry `taken`. Parking or dismissing an item
/// withdraws the acceptance it records.
fn allows_taken(status: &str) -> bool {
    is_live(status) || status == STATUS_RESOLVED
}

/// Remove every managed field `target` does not own, ahead of a transition
/// writing the target's own. A status owns its date/companion pair — `open`
/// owns `reopen_rationale` — `resolved` and `dismissed` also keep the claim,
/// and `promoted` and `resolved` keep `taken`. The resolution link is always
/// removed: a caller resolving with one writes it afterwards, so a bare
/// resolve never inherits a stale link. A target that is not live also drops
/// `focus`, and one that is not `dismissed` drops `duplicate_of`, which says
/// why the row was dismissed. `tier` survives every transition.
pub(crate) fn clear_for_transition(table: &mut toml::Table, target: &str) {
    let keeps_taken = target != STATUS_OPEN && allows_taken(target);
    let owned: &[&str] = match cluster_of(target) {
        Some(pair) => pair.as_slice(),
        None if target == STATUS_OPEN => &[FIELD_REOPEN_RATIONALE],
        None => &[],
    };
    for field in MANAGED_FIELDS {
        if owned.contains(field)
            || (keeps_claim(target) && CLAIM_FIELDS.contains(field))
            || (keeps_taken && *field == FIELD_TAKEN)
        {
            continue;
        }
        table.remove(*field);
    }
    if !is_live(target) {
        table.remove(FIELD_FOCUS);
    }
    if target != STATUS_DISMISSED {
        table.remove(FIELD_DUPLICATE_OF);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ResolutionLink {
    pub(crate) flow: String,
    pub(crate) tasks: Vec<String>,
    pub(crate) commits: Vec<String>,
}

impl ResolutionLink {
    /// Writes all three fields, an empty `commits` included, so every linked
    /// row has one shape.
    pub(crate) fn write_to(&self, table: &mut toml::Table) {
        let strings = |values: &[String]| {
            TomlValue::Array(values.iter().cloned().map(TomlValue::String).collect())
        };
        table.insert(
            FIELD_RESOLVED_FLOW.to_string(),
            TomlValue::String(self.flow.clone()),
        );
        table.insert(FIELD_RESOLVED_TASKS.to_string(), strings(&self.tasks));
        table.insert(FIELD_RESOLVED_COMMITS.to_string(), strings(&self.commits));
    }
}

/// Resolve `<repo-or-cwd-root>/.claude/backlog.toml`, honouring
/// `TOMLCTL_ROOT` through `io::repo_or_cwd_root` so a test sandbox and the
/// real repo resolve by the same precedence. Inside `guard_write_path`'s
/// `.claude/` containment, so the store needs no `--allow-outside`.
pub(crate) fn backlog_path() -> Result<PathBuf> {
    Ok(repo_or_cwd_root()?.join(layout::BACKLOG_STORE))
}

/// The single read seam over the store. Every read verb goes through it, so
/// `--verify-integrity` and `--strict-read` cannot be honoured on one verb
/// and dropped on the next.
///
/// A missing store reads as an empty table — the first capture in a repo
/// runs `check` before anything exists — and `--strict-read` is what turns
/// that into `kind=not_found`. The gate fires before the sidecar check, so a
/// missing file is `not_found` rather than `integrity` even with both flags.
///
/// An old store is converted in memory and left as it is on disk.
pub(crate) fn read_store(integrity: &ReadIntegrityArgs) -> Result<TomlValue> {
    let file = backlog_path()?;
    strict_read_check(&file, integrity.strict_read)?;
    if !file.exists() {
        return Ok(TomlValue::Table(toml::map::Map::new()));
    }
    in_current_format(read_doc_owned(&file, read_integrity_opts(integrity))?)
}

/// The existing store at `file` as a dry run reads it: no lock, no write, and
/// an old store converted in memory.
pub(crate) fn read_for_preview(file: &Path, integrity: &WriteIntegrityArgs) -> Result<TomlValue> {
    in_current_format(read_doc_owned(
        file,
        dry_run_read_opts(integrity.verify_integrity),
    )?)
}

pub(crate) fn in_current_format(doc: TomlValue) -> Result<TomlValue> {
    Ok(convert::convert(doc)?.0)
}

/// What one [`mutate_store`] call did beyond the caller's own change.
pub(crate) struct StoreWrite {
    /// Whether the write created the store.
    pub(crate) created: bool,
    /// `{rows, unsorted, backup}` when the write also persisted a conversion.
    converted: Option<JsonValue>,
}

impl StoreWrite {
    /// Add `converted` to a writing verb's envelope, when there is one.
    pub(crate) fn report_into(self, envelope: &mut JsonValue) {
        if let (Some(converted), Some(map)) = (self.converted, envelope.as_object_mut()) {
            map.insert("converted".to_string(), converted);
        }
    }
}

/// The single write seam over the store at `file`, `<root>/.claude/backlog.toml`:
/// one locked read-modify-write whose closure sees current rows and returns
/// whether to persist.
///
/// The first write to land on an old store persists its conversion too, after
/// copying the original bytes aside; when that copy fails nothing is written.
/// A closure returning `false` leaves an old store unconverted.
pub(crate) fn mutate_store(
    file: &Path,
    integrity: &WriteIntegrityArgs,
    f: impl FnOnce(&mut TomlValue) -> Result<bool>,
) -> Result<StoreWrite> {
    let mut converted = None;
    let created = mutate_doc_conditional(
        file,
        integrity.allow_outside,
        write_integrity_opts(integrity),
        on_missing_for(file, integrity.no_create)?,
        |doc| {
            let stored = std::mem::replace(doc, TomlValue::Boolean(false));
            let (current, tally) = convert::convert(stored)?;
            *doc = current;
            if !f(doc)? {
                return Ok(false);
            }
            if let Some(tally) = tally {
                let root = file.ancestors().nth(2).unwrap_or(file);
                let backup = convert::back_up(file, root)?;
                converted = Some(json!({
                    "rows": tally.rows,
                    "unsorted": tally.unsorted,
                    "backup": relativise(root, &backup),
                }));
            }
            Ok(true)
        },
    )?;
    warn_if_created(file, created);
    Ok(StoreWrite { created, converted })
}

/// Record `today` as the day the store last changed.
pub(crate) fn stamp_root(doc: &mut TomlValue, today: toml::value::Datetime) -> Result<()> {
    let root = doc
        .as_table_mut()
        .context("backlog.toml root is not a table")?;
    root.insert(FIELD_LAST_UPDATED.to_string(), TomlValue::Datetime(today));
    Ok(())
}

/// The row carrying `id`, and whether it sits in the compacted array. A live
/// row is found first.
pub(crate) fn find_row<'a>(doc: &'a TomlValue, id: &str) -> Option<(&'a TomlValue, bool)> {
    [ARRAY_BACKLOG, ARRAY_COMPACTED]
        .into_iter()
        .find_map(|array| {
            items_array(doc, array)
                .iter()
                .find(|row| item_id(row) == Some(id))
                .map(|row| (row, array == ARRAY_COMPACTED))
        })
}

/// [`find_row`] for a verb that takes a live or a compacted row, refusing an
/// id neither array holds.
pub(crate) fn require_row<'a>(doc: &'a TomlValue, id: &str) -> Result<&'a TomlValue> {
    find_row(doc, id)
        .map(|(row, _)| row)
        .ok_or_else(|| tagged_err(ErrorKind::NotFound, backlog_path().ok(), no_row(id)))
}

fn no_row(id: &str) -> String {
    format!("no backlog item with id \"{id}\"")
}

/// The words for an `id` with no live row. `rule` says why the verb takes no
/// compacted one, and is shown only when that is where the id is.
pub(crate) fn missing_live_row(doc: &TomlValue, id: &str, rule: &str) -> String {
    match find_row(doc, id) {
        Some(_) => format!("backlog id \"{id}\" has been compacted; {rule}"),
        None => no_row(id),
    }
}

/// The index in `[[backlog]]` of the row `id` names.
pub(crate) fn live_position(doc: &TomlValue, id: &str) -> Option<usize> {
    items_array(doc, ARRAY_BACKLOG)
        .iter()
        .position(|row| item_id(row) == Some(id))
}

/// [`live_position`], refusing a miss with [`missing_live_row`]'s words.
pub(crate) fn live_index(doc: &TomlValue, id: &str, rule: &str) -> Result<usize> {
    live_position(doc, id).ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            backlog_path().ok(),
            missing_live_row(doc, id, rule),
        )
    })
}

/// Rejection reasons from the two validators. Every variant is a caller
/// mistake rather than an environment failure, hence the single
/// `ErrorKind::Validation` mapping in `kind`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum BacklogError {
    NotAnObject {
        got: &'static str,
    },
    MissingField {
        field: &'static str,
    },
    UnknownStatus {
        status: String,
    },
    MissingStatusField {
        status: String,
        field: &'static str,
    },
    /// A date, companion or resolution-link field belonging to some status
    /// other than the row's own — the reverse half of the status invariant,
    /// and what holds a row to one cluster plus, once past `promoted`, its
    /// claim.
    ForeignTerminalField {
        status: String,
        field: &'static str,
    },
    /// One half of the promotion claim on a row that keeps it as history.
    PartialClaim {
        status: String,
        present: &'static str,
        missing: &'static str,
    },
    UnknownTier {
        tier: String,
    },
    UnknownNeed {
        need: String,
    },
    /// `waits_on` is present exactly when `need` is `waiting`; `need` is the
    /// row's own, empty when it has none.
    MismatchedWait {
        need: String,
    },
    InvalidFocus {
        found: String,
    },
    DuplicateId {
        id: String,
    },
}

impl BacklogError {
    pub(crate) fn kind(&self) -> ErrorKind {
        match self {
            Self::NotAnObject { .. }
            | Self::MissingField { .. }
            | Self::UnknownStatus { .. }
            | Self::MissingStatusField { .. }
            | Self::ForeignTerminalField { .. }
            | Self::PartialClaim { .. }
            | Self::UnknownTier { .. }
            | Self::UnknownNeed { .. }
            | Self::MismatchedWait { .. }
            | Self::InvalidFocus { .. }
            | Self::DuplicateId { .. } => ErrorKind::Validation,
        }
    }

    /// Lift into the `anyhow` chain with the tag `--error-format json`
    /// reads, so a rejected write surfaces as
    /// `{"error":{"kind":"validation",…}}`.
    pub(crate) fn into_tagged(self, file: Option<PathBuf>) -> anyhow::Error {
        tagged_err(self.kind(), file, self.to_string())
    }
}

impl std::fmt::Display for BacklogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAnObject { got } => {
                write!(f, "backlog item must be a JSON object; got {got}")
            }
            Self::MissingField { field } => {
                write!(f, "backlog item is missing required field `{field}`")
            }
            Self::UnknownStatus { status } => write!(
                f,
                "backlog item has unknown status \"{status}\"; expected one of {}",
                ROW_STATUSES.join(", ")
            ),
            Self::MissingStatusField { status, field } => write!(
                f,
                "backlog item with status=\"{status}\" is missing required field `{field}`"
            ),
            Self::ForeignTerminalField { status, field } => write!(
                f,
                "backlog item with status=\"{status}\" must not carry the terminal field `{field}`"
            ),
            Self::PartialClaim {
                status,
                present,
                missing,
            } => write!(
                f,
                "backlog item with status=\"{status}\" carries `{present}` without `{missing}`; \
                 the promotion claim is kept whole or not at all"
            ),
            Self::UnknownTier { tier } => write!(
                f,
                "backlog item has unknown tier \"{tier}\"; expected one of {}",
                TIERS.join(", ")
            ),
            Self::UnknownNeed { need } => write!(
                f,
                "backlog item has unknown need \"{need}\"; expected one of {}",
                NEEDS.join(", ")
            ),
            Self::MismatchedWait { need } if need == NEED_WAITING => write!(
                f,
                "backlog item with need=\"{NEED_WAITING}\" is missing `{FIELD_WAITS_ON}`, which \
                 says what it waits for"
            ),
            Self::MismatchedWait { need } => write!(
                f,
                "backlog item with need=\"{need}\" must not carry `{FIELD_WAITS_ON}`, which \
                 belongs to need=\"{NEED_WAITING}\""
            ),
            Self::InvalidFocus { found } => write!(
                f,
                "backlog item has invalid focus {found}; expected an integer of 1 or more"
            ),
            Self::DuplicateId { id } => {
                write!(f, "backlog id \"{id}\" appears more than once")
            }
        }
    }
}

impl std::error::Error for BacklogError {}

/// Same predicate as `items::is_empty_json`, which is module-private there:
/// `null`, `""` and `[]` count as absent, so a placeholder field an agent
/// never filled in reads as a gap rather than a value.
fn is_empty_json(v: &JsonValue) -> bool {
    match v {
        JsonValue::Null => true,
        JsonValue::String(s) => s.is_empty(),
        JsonValue::Array(a) => a.is_empty(),
        _ => false,
    }
}

fn missing(map: &serde_json::Map<String, JsonValue>, field: &str) -> bool {
    !map.get(field).is_some_and(|v| !is_empty_json(v))
}

/// The word a vocabulary field holds, or its rendering when it is no string.
fn word(value: &JsonValue) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_string)
}

/// Validate one backlog item. `id`, `summary` and `status` are required of
/// every row. The status invariant runs both ways: a row carries the
/// date and companion its own status names, non-empty, and no field from any
/// other status's cluster — so `open` carries no terminal cluster at all,
/// though it may hold `reopen_rationale`. The one exception is the claim
/// (`CLAIM_FIELDS`), which `resolved` and `dismissed` may keep, both halves or
/// neither. The resolution link is `resolved`'s alone, `taken` is refused on a
/// parked or dismissed row, and `waits_on` goes with `need = "waiting"` alone.
///
/// An unknown `status` is rejected rather than coerced, because `triage`,
/// `check` and `compact` all select on the known values and would skip
/// a typo'd row forever. `kind` is not checked here: an unknown one is settled
/// where it is captured.
///
/// Ids are unique across both arrays, which no single item can check — call
/// `validate_ids_unique` on the document too.
///
/// Live `backlog` rows only: a `compacted` row folds its terminal date and
/// companion into `terminal_date` / `terminal_reason`, so it does not satisfy
/// the cluster its `status` names.
pub(crate) fn validate(value: &JsonValue) -> std::result::Result<(), BacklogError> {
    let JsonValue::Object(map) = value else {
        return Err(BacklogError::NotAnObject {
            got: json_type_name(value),
        });
    };
    for field in [FIELD_ID, FIELD_SUMMARY, FIELD_STATUS] {
        if missing(map, field) {
            return Err(BacklogError::MissingField { field });
        }
    }
    let status =
        map.get(FIELD_STATUS)
            .and_then(|v| v.as_str())
            .ok_or(BacklogError::MissingField {
                field: FIELD_STATUS,
            })?;
    if !ROW_STATUSES.contains(&status) {
        return Err(BacklogError::UnknownStatus {
            status: status.to_string(),
        });
    }
    for field in required_fields(status) {
        if missing(map, field) {
            return Err(BacklogError::MissingStatusField {
                status: status.to_string(),
                field,
            });
        }
    }
    let foreign = |field: &'static str| BacklogError::ForeignTerminalField {
        status: status.to_string(),
        field,
    };
    for (owner, pair) in TERMINAL_CLUSTERS {
        if *owner == status || (keeps_claim(status) && pair.as_slice() == CLAIM_FIELDS) {
            continue;
        }
        if let Some(field) = pair.iter().copied().find(|field| !missing(map, field)) {
            return Err(foreign(field));
        }
    }
    if keeps_claim(status) {
        let (held, absent): (Vec<&'static str>, Vec<&'static str>) = CLAIM_FIELDS
            .iter()
            .copied()
            .partition(|field| !missing(map, field));
        if let ([present], [lacking]) = (held.as_slice(), absent.as_slice()) {
            return Err(BacklogError::PartialClaim {
                status: status.to_string(),
                present,
                missing: lacking,
            });
        }
    }
    if status != STATUS_RESOLVED
        && let Some(field) = RESOLUTION_LINK_FIELDS
            .iter()
            .copied()
            .find(|field| !missing(map, field))
    {
        return Err(foreign(field));
    }
    if !allows_taken(status) && !missing(map, FIELD_TAKEN) {
        return Err(foreign(FIELD_TAKEN));
    }
    if let Some(tier) = map.get(FIELD_TIER).filter(|v| !v.is_null())
        && !tier.as_str().is_some_and(|t| TIERS.contains(&t))
    {
        return Err(BacklogError::UnknownTier { tier: word(tier) });
    }
    let need = map.get(FIELD_NEED).filter(|v| !v.is_null());
    if let Some(need) = need
        && !need.as_str().is_some_and(|n| NEEDS.contains(&n))
    {
        return Err(BacklogError::UnknownNeed { need: word(need) });
    }
    let need = need.and_then(JsonValue::as_str).unwrap_or_default();
    if (need == NEED_WAITING) == missing(map, FIELD_WAITS_ON) {
        return Err(BacklogError::MismatchedWait { need: need.into() });
    }
    if let Some(focus) = map.get(FIELD_FOCUS).filter(|v| !v.is_null()) {
        if !focus.as_i64().is_some_and(|n| n >= 1) {
            return Err(BacklogError::InvalidFocus {
                found: focus.to_string(),
            });
        }
        if !is_live(status) {
            return Err(foreign(FIELD_FOCUS));
        }
    }
    Ok(())
}

/// Enforce id-uniqueness across the union of the `backlog` and `compacted`
/// arrays. Content-derived ids do not make a text merge converge — two
/// worktrees minting one discovery agree on `id` and differ on `created`,
/// `origin` and `problem` — so this is what makes such a collision visible
/// rather than silent. A row with no `id` is `validate`'s to reject.
pub(crate) fn validate_ids_unique(doc: &TomlValue) -> std::result::Result<(), BacklogError> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for array in [ARRAY_BACKLOG, ARRAY_COMPACTED] {
        for item in items_array(doc, array) {
            let id = item
                .get(FIELD_ID)
                .and_then(TomlValue::as_str)
                .unwrap_or_default();
            if id.is_empty() {
                continue;
            }
            if !seen.insert(id) {
                return Err(BacklogError::DuplicateId { id: id.to_string() });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert::toml_to_json;
    use serde_json::json;

    fn open_item() -> JsonValue {
        json!({
            "id": "B-a1b2c3d4",
            "summary": "pty readiness probe flakes on slow CI",
            "kind": KIND_DEFECT,
            "status": STATUS_OPEN,
        })
    }

    fn with(status: &str, extra: &[(&str, &str)]) -> JsonValue {
        let mut v = open_item();
        let map = v.as_object_mut().unwrap();
        map.insert(FIELD_STATUS.into(), json!(status));
        for (k, val) in extra {
            map.insert((*k).into(), json!(val));
        }
        v
    }

    #[test]
    fn open_item_needs_no_companion() {
        assert_eq!(validate(&open_item()), Ok(()));
    }

    #[test]
    fn promoted_requires_date_and_target() {
        assert_eq!(
            validate(&with(
                STATUS_PROMOTED,
                &[
                    (FIELD_PROMOTED, "2026-09-01"),
                    (FIELD_PROMOTED_TO, "docs/plans/x.md")
                ]
            )),
            Ok(())
        );
        assert_eq!(
            validate(&with(STATUS_PROMOTED, &[(FIELD_PROMOTED, "2026-09-01")])),
            Err(BacklogError::MissingStatusField {
                status: STATUS_PROMOTED.into(),
                field: FIELD_PROMOTED_TO,
            })
        );
        assert_eq!(
            validate(&with(
                STATUS_PROMOTED,
                &[(FIELD_PROMOTED_TO, "docs/plans/x.md")]
            )),
            Err(BacklogError::MissingStatusField {
                status: STATUS_PROMOTED.into(),
                field: FIELD_PROMOTED,
            })
        );
    }

    #[test]
    fn dismissed_requires_date_and_reason() {
        assert_eq!(
            validate(&with(
                STATUS_DISMISSED,
                &[
                    (FIELD_DISMISSED, "2026-09-01"),
                    (FIELD_DISMISS_REASON, "duplicate of B-7f0e2d91")
                ]
            )),
            Ok(())
        );
        assert_eq!(
            validate(&with(STATUS_DISMISSED, &[(FIELD_DISMISSED, "2026-09-01")])),
            Err(BacklogError::MissingStatusField {
                status: STATUS_DISMISSED.into(),
                field: FIELD_DISMISS_REASON,
            })
        );
    }

    #[test]
    fn resolved_requires_resolution() {
        assert_eq!(
            validate(&with(
                STATUS_RESOLVED,
                &[
                    (FIELD_RESOLVED, "2026-09-01"),
                    (FIELD_RESOLUTION, "fixed in abc123")
                ]
            )),
            Ok(())
        );
        assert_eq!(
            validate(&with(STATUS_RESOLVED, &[(FIELD_RESOLVED, "2026-09-01")])),
            Err(BacklogError::MissingStatusField {
                status: STATUS_RESOLVED.into(),
                field: FIELD_RESOLUTION,
            })
        );
    }

    #[test]
    fn empty_companion_counts_as_missing() {
        let mut v = with(STATUS_RESOLVED, &[(FIELD_RESOLVED, "2026-09-01")]);
        v.as_object_mut()
            .unwrap()
            .insert(FIELD_RESOLUTION.into(), json!(""));
        assert_eq!(
            validate(&v),
            Err(BacklogError::MissingStatusField {
                status: STATUS_RESOLVED.into(),
                field: FIELD_RESOLUTION,
            })
        );
    }

    #[test]
    fn open_rejects_every_terminal_date() {
        for field in TERMINAL_DATE_FIELDS {
            let mut v = open_item();
            v.as_object_mut()
                .unwrap()
                .insert((*field).into(), json!("2026-09-01"));
            assert_eq!(
                validate(&v),
                Err(BacklogError::ForeignTerminalField {
                    status: STATUS_OPEN.into(),
                    field
                }),
                "status=open must reject a `{field}` date"
            );
        }
    }

    #[test]
    fn a_terminal_status_rejects_another_status_cluster() {
        let mut v = with(
            STATUS_DISMISSED,
            &[
                (FIELD_DISMISSED, "2026-09-01"),
                (FIELD_DISMISS_REASON, "superseded by B-7f0e2d91"),
                (FIELD_RESOLVED, "2026-08-01"),
            ],
        );
        assert_eq!(
            validate(&v),
            Err(BacklogError::ForeignTerminalField {
                status: STATUS_DISMISSED.into(),
                field: FIELD_RESOLVED,
            })
        );
        let map = v.as_object_mut().unwrap();
        map.remove(FIELD_RESOLVED);
        map.insert(FIELD_RESOLUTION.into(), json!("fixed in abc123"));
        assert_eq!(
            validate(&v),
            Err(BacklogError::ForeignTerminalField {
                status: STATUS_DISMISSED.into(),
                field: FIELD_RESOLUTION,
            }),
            "the companion is as foreign as the date"
        );
        assert_eq!(
            validate(&with(
                STATUS_PROMOTED,
                &[
                    (FIELD_PROMOTED, "2026-09-01"),
                    (FIELD_PROMOTED_TO, "some-flow"),
                    (FIELD_DISMISSED, "2026-08-01"),
                ]
            )),
            Err(BacklogError::ForeignTerminalField {
                status: STATUS_PROMOTED.into(),
                field: FIELD_DISMISSED,
            }),
            "only the claim outlives its status; no other pair outlives promotion"
        );
    }

    fn claimed(status: &str, date: &str, companion: &str) -> JsonValue {
        with(
            status,
            &[
                (date, "2026-09-01"),
                (companion, "why"),
                (FIELD_PROMOTED, "2026-08-01"),
                (FIELD_PROMOTED_TO, "some-flow"),
            ],
        )
    }

    #[test]
    fn resolved_and_dismissed_rows_keep_a_whole_claim() {
        assert_eq!(
            validate(&claimed(STATUS_RESOLVED, FIELD_RESOLVED, FIELD_RESOLUTION)),
            Ok(())
        );
        assert_eq!(
            validate(&claimed(
                STATUS_DISMISSED,
                FIELD_DISMISSED,
                FIELD_DISMISS_REASON
            )),
            Ok(())
        );
    }

    #[test]
    fn a_partial_claim_is_rejected() {
        for (status, date, companion) in [
            (STATUS_RESOLVED, FIELD_RESOLVED, FIELD_RESOLUTION),
            (STATUS_DISMISSED, FIELD_DISMISSED, FIELD_DISMISS_REASON),
        ] {
            for (present, lacking) in [
                (FIELD_PROMOTED, FIELD_PROMOTED_TO),
                (FIELD_PROMOTED_TO, FIELD_PROMOTED),
            ] {
                let v = with(
                    status,
                    &[(date, "2026-09-01"), (companion, "why"), (present, "x")],
                );
                assert_eq!(
                    validate(&v),
                    Err(BacklogError::PartialClaim {
                        status: status.into(),
                        present,
                        missing: lacking,
                    }),
                    "status={status} with only `{present}`"
                );
            }
        }
    }

    #[test]
    fn resolution_link_fields_belong_to_resolved_alone() {
        let link = ResolutionLink {
            flow: "some-flow".into(),
            tasks: vec!["add-the-thing".into()],
            commits: vec!["abc1234".into()],
        };
        let rows = [
            open_item(),
            with(
                STATUS_PROMOTED,
                &[
                    (FIELD_PROMOTED, "2026-09-01"),
                    (FIELD_PROMOTED_TO, "some-flow"),
                ],
            ),
            with(
                STATUS_DISMISSED,
                &[
                    (FIELD_DISMISSED, "2026-09-01"),
                    (FIELD_DISMISS_REASON, "why"),
                ],
            ),
        ];
        for row in rows {
            let status = row[FIELD_STATUS].as_str().unwrap().to_string();
            let mut table = json_to_table(&row);
            link.write_to(&mut table);
            assert_eq!(
                validate(&toml_to_json(&TomlValue::Table(table))),
                Err(BacklogError::ForeignTerminalField {
                    status: status.clone(),
                    field: FIELD_RESOLVED_FLOW,
                }),
                "status={status} must reject the resolution link"
            );
        }
        let mut resolved =
            json_to_table(&claimed(STATUS_RESOLVED, FIELD_RESOLVED, FIELD_RESOLUTION));
        link.write_to(&mut resolved);
        assert_eq!(validate(&toml_to_json(&TomlValue::Table(resolved))), Ok(()));
    }

    fn json_to_table(v: &JsonValue) -> toml::Table {
        match crate::convert::json_to_toml(v).unwrap() {
            TomlValue::Table(table) => table,
            other => panic!("expected a table, got {other}"),
        }
    }

    fn every_managed_field() -> toml::Table {
        let mut table = json_to_table(&open_item());
        for field in MANAGED_FIELDS {
            table.insert((*field).into(), TomlValue::String("x".into()));
        }
        table
    }

    fn kept(table: &toml::Table) -> Vec<&str> {
        MANAGED_FIELDS
            .iter()
            .copied()
            .filter(|field| table.contains_key(*field))
            .collect()
    }

    #[test]
    fn clear_for_transition_keeps_the_claim_only_past_promotion() {
        let cases: [(&str, &[&str]); 5] = [
            (
                STATUS_RESOLVED,
                &[
                    FIELD_TAKEN,
                    FIELD_PROMOTED,
                    FIELD_PROMOTED_TO,
                    FIELD_RESOLVED,
                    FIELD_RESOLUTION,
                ],
            ),
            (
                STATUS_DISMISSED,
                &[
                    FIELD_PROMOTED,
                    FIELD_PROMOTED_TO,
                    FIELD_DISMISSED,
                    FIELD_DISMISS_REASON,
                ],
            ),
            (
                STATUS_PROMOTED,
                &[FIELD_TAKEN, FIELD_PROMOTED, FIELD_PROMOTED_TO],
            ),
            (STATUS_PARKED, &[FIELD_PARKED, FIELD_PARK_REASON]),
            (STATUS_OPEN, &[FIELD_REOPEN_RATIONALE]),
        ];
        for (target, want) in cases {
            let mut table = every_managed_field();
            clear_for_transition(&mut table, target);
            assert_eq!(kept(&table), want, "target={target}");
            for field in [FIELD_ID, FIELD_SUMMARY, FIELD_STATUS, FIELD_KIND] {
                assert!(
                    table.contains_key(field),
                    "target={target} must keep `{field}`"
                );
            }
        }
    }

    fn open_with(field: &str, value: JsonValue) -> JsonValue {
        let mut v = open_item();
        v.as_object_mut().unwrap().insert(field.into(), value);
        v
    }

    #[test]
    fn tier_must_be_in_the_vocabulary() {
        for tier in TIERS {
            assert_eq!(validate(&open_with(FIELD_TIER, json!(tier))), Ok(()));
        }
        assert_eq!(
            validate(&open_with(FIELD_TIER, json!("cheap"))),
            Err(BacklogError::UnknownTier {
                tier: "cheap".into()
            })
        );
        assert!(matches!(
            validate(&open_with(FIELD_TIER, json!(3))),
            Err(BacklogError::UnknownTier { .. })
        ));
    }

    #[test]
    fn need_must_be_in_the_vocabulary() {
        for need in NEEDS.iter().filter(|n| **n != NEED_WAITING) {
            assert_eq!(validate(&open_with(FIELD_NEED, json!(need))), Ok(()));
        }
        assert_eq!(
            validate(&open_with(FIELD_NEED, json!("thought"))),
            Err(BacklogError::UnknownNeed {
                need: "thought".into()
            })
        );
    }

    #[test]
    fn waits_on_goes_with_waiting_alone() {
        let item = |need: Option<&str>, waits_on: Option<&str>| {
            let mut v = open_item();
            let map = v.as_object_mut().unwrap();
            for (field, value) in [(FIELD_NEED, need), (FIELD_WAITS_ON, waits_on)] {
                if let Some(value) = value {
                    map.insert(field.into(), json!(value));
                }
            }
            v
        };
        assert_eq!(
            validate(&item(Some(NEED_WAITING), Some("a release"))),
            Ok(())
        );
        for (need, waits_on) in [
            (Some(NEED_WAITING), None),
            (Some(NEED_WAITING), Some("")),
            (Some(NEED_READY), Some("a release")),
            (None, Some("a release")),
        ] {
            assert_eq!(
                validate(&item(need, waits_on)),
                Err(BacklogError::MismatchedWait {
                    need: need.unwrap_or_default().into()
                }),
                "need={need:?} waits_on={waits_on:?}"
            );
        }
    }

    #[test]
    fn parked_owns_its_date_and_reason() {
        let pair = [(FIELD_PARKED, "2026-09-01"), (FIELD_PARK_REASON, "later")];
        assert_eq!(validate(&with(STATUS_PARKED, &pair)), Ok(()));
        assert_eq!(
            validate(&with(STATUS_PARKED, &pair[..1])),
            Err(BacklogError::MissingStatusField {
                status: STATUS_PARKED.into(),
                field: FIELD_PARK_REASON,
            })
        );
        assert_eq!(
            validate(&with(STATUS_OPEN, &pair[1..])),
            Err(BacklogError::ForeignTerminalField {
                status: STATUS_OPEN.into(),
                field: FIELD_PARK_REASON,
            })
        );
    }

    #[test]
    fn taken_is_refused_on_parked_and_dismissed_rows_alone() {
        for status in ROW_STATUSES {
            let mut fields = vec![(FIELD_TAKEN, "2026-09-01")];
            if let Some((date, companion)) = terminal_pair(status) {
                fields.extend([(date, "2026-09-02"), (companion, "why")]);
            }
            let want = match *status {
                STATUS_PARKED | STATUS_DISMISSED => Err(BacklogError::ForeignTerminalField {
                    status: (*status).into(),
                    field: FIELD_TAKEN,
                }),
                _ => Ok(()),
            };
            assert_eq!(validate(&with(status, &fields)), want, "{status}");
        }
    }

    #[test]
    fn focus_must_be_a_positive_integer() {
        assert_eq!(validate(&open_with(FIELD_FOCUS, json!(1))), Ok(()));
        for bad in [json!(0), json!(-2), json!(1.5), json!("2")] {
            assert!(
                matches!(
                    validate(&open_with(FIELD_FOCUS, bad.clone())),
                    Err(BacklogError::InvalidFocus { .. })
                ),
                "focus {bad} must be rejected"
            );
        }
    }

    #[test]
    fn focus_is_refused_on_rows_that_are_not_live() {
        for (status, date, companion) in [
            (STATUS_PARKED, FIELD_PARKED, FIELD_PARK_REASON),
            (STATUS_RESOLVED, FIELD_RESOLVED, FIELD_RESOLUTION),
            (STATUS_DISMISSED, FIELD_DISMISSED, FIELD_DISMISS_REASON),
        ] {
            let mut v = with(status, &[(date, "2026-09-01"), (companion, "why")]);
            v.as_object_mut()
                .unwrap()
                .insert(FIELD_FOCUS.into(), json!(2));
            assert_eq!(
                validate(&v),
                Err(BacklogError::ForeignTerminalField {
                    status: status.into(),
                    field: FIELD_FOCUS,
                })
            );
        }
        let mut promoted = with(
            STATUS_PROMOTED,
            &[
                (FIELD_PROMOTED, "2026-09-01"),
                (FIELD_PROMOTED_TO, "some-flow"),
            ],
        );
        promoted
            .as_object_mut()
            .unwrap()
            .insert(FIELD_FOCUS.into(), json!(2));
        assert_eq!(validate(&promoted), Ok(()));
    }

    #[test]
    fn clear_for_transition_drops_focus_unless_the_target_is_live() {
        for (target, keeps_focus) in [
            (STATUS_PARKED, false),
            (STATUS_RESOLVED, false),
            (STATUS_DISMISSED, false),
            (STATUS_PROMOTED, true),
            (STATUS_OPEN, true),
        ] {
            let mut table = json_to_table(&open_item());
            table.insert(FIELD_FOCUS.into(), TomlValue::Integer(3));
            table.insert(FIELD_TIER.into(), TomlValue::String("lite".into()));
            clear_for_transition(&mut table, target);
            assert_eq!(
                table.contains_key(FIELD_FOCUS),
                keeps_focus,
                "target={target}"
            );
            assert!(table.contains_key(FIELD_TIER), "target={target} keeps tier");
        }
    }

    #[test]
    fn clear_for_transition_keeps_duplicate_of_only_on_a_dismissed_row() {
        for target in ROW_STATUSES {
            let mut table = json_to_table(&open_item());
            for field in [FIELD_DUPLICATE_OF, FIELD_SUPERSEDES] {
                table.insert(field.into(), TomlValue::String("B-7f0e2d91".into()));
            }
            clear_for_transition(&mut table, target);
            assert_eq!(
                table.contains_key(FIELD_DUPLICATE_OF),
                *target == STATUS_DISMISSED,
                "target={target}"
            );
            assert!(table.contains_key(FIELD_SUPERSEDES), "target={target}");
        }
    }

    #[test]
    fn open_accepts_reopen_rationale() {
        let mut v = open_item();
        v.as_object_mut().unwrap().insert(
            FIELD_REOPEN_RATIONALE.into(),
            json!("resurfaced on the 2026-09 CI run"),
        );
        assert_eq!(validate(&v), Ok(()));
    }

    #[test]
    fn identity_fields_are_required() {
        for field in [FIELD_ID, FIELD_SUMMARY, FIELD_STATUS] {
            let mut v = open_item();
            v.as_object_mut().unwrap().remove(field);
            assert_eq!(validate(&v), Err(BacklogError::MissingField { field }));
        }
    }

    #[test]
    fn unknown_status_is_rejected() {
        assert_eq!(
            validate(&with("resolvd", &[])),
            Err(BacklogError::UnknownStatus {
                status: "resolvd".into()
            })
        );
    }

    #[test]
    fn non_object_is_rejected() {
        assert_eq!(
            validate(&json!(["not", "an", "object"])),
            Err(BacklogError::NotAnObject { got: "array" })
        );
    }

    #[test]
    fn validate_leaves_an_unknown_kind_to_capture() {
        let mut v = open_item();
        v.as_object_mut()
            .unwrap()
            .insert(FIELD_KIND.into(), json!("regression"));
        assert_eq!(validate(&v), Ok(()));
    }

    #[test]
    fn every_error_maps_to_validation() {
        let err = BacklogError::DuplicateId {
            id: "B-a1b2c3d4".into(),
        };
        assert_eq!(err.kind().as_str(), "validation");
        let tagged = err.into_tagged(None);
        assert!(format!("{tagged:#}").contains("B-a1b2c3d4"));
    }

    fn doc(s: &str) -> TomlValue {
        toml::from_str(s).unwrap()
    }

    const CROSS_ARRAY_COLLISION: &str = r#"
[[backlog]]
id = "B-a1b2c3d4"
summary = "live row"
status = "open"

[[compacted]]
id = "B-a1b2c3d4"
summary = "aged-out row"
status = "resolved"
"#;

    #[test]
    fn ids_are_unique_across_both_arrays() {
        assert_eq!(
            validate_ids_unique(&doc(CROSS_ARRAY_COLLISION)),
            Err(BacklogError::DuplicateId {
                id: "B-a1b2c3d4".into()
            })
        );
    }

    #[test]
    fn ids_are_unique_within_the_backlog_array() {
        let d = doc(r#"
[[backlog]]
id = "B-a1b2c3d4"
summary = "one"
status = "open"

[[backlog]]
id = "B-a1b2c3d4"
summary = "two"
status = "open"
"#);
        assert_eq!(
            validate_ids_unique(&d),
            Err(BacklogError::DuplicateId {
                id: "B-a1b2c3d4".into()
            })
        );
    }

    #[test]
    fn distinct_ids_and_an_empty_store_pass() {
        let d = doc(r#"
[[backlog]]
id = "B-a1b2c3d4"
summary = "one"
status = "open"

[[compacted]]
id = "B-7f0e2d91"
summary = "two"
status = "resolved"
"#);
        assert_eq!(validate_ids_unique(&d), Ok(()));
        assert_eq!(validate_ids_unique(&doc("schema_version = 1\n")), Ok(()));
    }

    #[test]
    fn vocabularies_are_pinned() {
        assert_eq!(TIERS, &["lite", "deep", "human"]);
        assert_eq!(
            ROW_KINDS,
            &["defect", "debt", "direction", "question", "unsorted"]
        );
        assert_eq!(NEEDS, &["ready", "decision", "investigation", "waiting"]);
        assert_eq!(
            ROW_STATUSES,
            &["open", "promoted", "parked", "dismissed", "resolved"]
        );
        assert_eq!(
            TERMINAL_DATE_FIELDS,
            &["promoted", "parked", "dismissed", "resolved"]
        );
        assert_eq!(RELATION_FIELDS, &["related", "duplicate_of", "supersedes"]);
    }

    #[test]
    fn every_terminal_status_owns_a_pair_and_open_owns_none() {
        assert_eq!(terminal_pair(STATUS_OPEN), None);
        assert!(required_fields(STATUS_OPEN).is_empty());
        for status in ROW_STATUSES.iter().filter(|s| **s != STATUS_OPEN) {
            let Some((date, companion)) = terminal_pair(status) else {
                panic!("status=\"{status}\" must own a terminal pair");
            };
            assert_eq!(date, *status, "the date field is spelled as its status");
            assert_eq!(
                required_fields(status),
                &[date, companion],
                "the pair and the required cluster must not disagree"
            );
        }
        assert_eq!(
            terminal_pair(STATUS_PROMOTED),
            Some((CLAIM_FIELDS[0], CLAIM_FIELDS[1])),
            "the claim is the pair `promoted` owns"
        );
        let live: Vec<&str> = ROW_STATUSES
            .iter()
            .copied()
            .filter(|s| is_live(s))
            .collect();
        assert_eq!(live, [STATUS_OPEN, STATUS_PROMOTED]);
        for field in CLAIM_FIELDS.iter().chain(RESOLUTION_LINK_FIELDS) {
            assert!(
                MANAGED_FIELDS.contains(field),
                "`{field}` must be transition-managed or a reopen leaves it stale"
            );
        }
    }

    #[test]
    fn backlog_path_resolves_under_dot_claude() {
        let (root, got) =
            crate::test_support::with_root(|root| (root.to_path_buf(), backlog_path().unwrap()));
        assert_eq!(got, root.join(".claude").join("backlog.toml"));
        assert!(got.ends_with(std::path::Path::new(".claude/backlog.toml")));
    }

    fn read_args(strict_read: bool) -> ReadIntegrityArgs {
        ReadIntegrityArgs {
            verify_integrity: false,
            strict_read,
        }
    }

    #[test]
    fn a_missing_store_reads_empty_and_gates_on_strict_read() {
        let (lenient, strict) = crate::test_support::with_root(|_| {
            (read_store(&read_args(false)), read_store(&read_args(true)))
        });
        assert!(items_array(&lenient.unwrap(), ARRAY_BACKLOG).is_empty());
        let err = strict.unwrap_err();
        assert_eq!(
            err.downcast_ref::<crate::errors::TaggedError>()
                .map_or("other", |tagged| tagged.kind.as_str()),
            "not_found"
        );
    }
}
