//! Ledger rows, their status classes, and the filter, group-by and sort over an item surface,
//! plus the records of the input store.
//!
//! Rows arrive as the `items` of a `tomlctl::ledger_read` document, and input
//! records as the `inputs` of a `tomlctl::inputs_read` one. Each row
//! type reads with `#[serde(default)]`, so a missing field reads as empty and
//! an unknown one is ignored; a field with an unexpected type reads as empty
//! rather than dropping the row.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use tomlctl::LedgerRef;

/// Which ledger a document came from, from its `kind` string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Kind {
    Backlog,
}

impl Kind {
    pub(crate) fn parse(kind: &str) -> Option<Kind> {
        Some(match kind {
            "backlog" => Self::Backlog,
            _ => return None,
        })
    }
}

/// What a reader last saw of a revisioned file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Seen {
    #[default]
    Unread,
    /// Read, and the file did not exist.
    Missing,
    At(String),
}

impl Seen {
    /// A read's revision, `None` for a missing file.
    pub(crate) fn read(revision: Option<&str>) -> Seen {
        revision.map_or(Seen::Missing, |r| Seen::At(r.to_owned()))
    }

    /// Whether this is the read of `revision`, so a second read of it is no news.
    pub(crate) fn is(&self, revision: Option<&str>) -> bool {
        match (self, revision) {
            (Seen::Missing, None) => true,
            (Seen::At(seen), Some(revision)) => seen == revision,
            _ => false,
        }
    }

    /// Whether any read has landed, a missing file included.
    pub(crate) fn is_read(&self) -> bool {
        *self != Seen::Unread
    }
}

/// The glyph and closed-filter bucket of a status. An unknown status is `Live`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum StatusClass {
    #[default]
    Live,
    Promoted,
    /// Set aside by the user, and no longer live.
    Parked,
    Done,
    Declined,
}

impl StatusClass {
    pub(crate) fn of(status: &str) -> StatusClass {
        match status {
            "promoted" => Self::Promoted,
            "parked" => Self::Parked,
            "resolved" => Self::Done,
            "dismissed" => Self::Declined,
            _ => Self::Live,
        }
    }

    /// Whether the closed toggle hides the row.
    pub(crate) fn is_closed(self) -> bool {
        match self {
            Self::Live | Self::Promoted => false,
            Self::Parked | Self::Done | Self::Declined => true,
        }
    }
}

/// The backlog kind of an item nobody has classified, and what stands in for the need of
/// an unsorted one.
pub(crate) const UNSORTED: &str = "unsorted";

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
#[allow(dead_code)] // mirrors the stored row; fields without an `ItemRow` slot are shown from `raw`
struct BacklogRow {
    id: String,
    kind: String,
    summary: String,
    area: String,
    tags: Vec<String>,
    status: String,
    created: String,
    need: String,
    waits_on: String,
    problem: String,
    proposal: String,
    value: String,
    settled_by: String,
    evidence: Vec<String>,
    promoted: String,
    promoted_to: String,
    parked: String,
    park_reason: String,
    dismissed: String,
    dismiss_reason: String,
    resolved: String,
    resolution: String,
    reopen_rationale: String,
    last_seen: String,
    seen_count: Option<i64>,
    origin: String,
    flow: String,
    base_sha: String,
    related: Vec<String>,
    duplicate_of: String,
    supersedes: String,
    resolved_flow: String,
    resolved_tasks: Vec<String>,
    resolved_commits: Vec<String>,
    tier: String,
    focus: Option<i64>,
}

/// Where a row points: a backlog row's area.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Anchor {
    Area(String),
    #[default]
    None,
}

impl std::fmt::Display for Anchor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Area(text) => f.write_str(text),
            Self::None => Ok(()),
        }
    }
}

/// One row of a ledger, as an item surface lists and details it.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ItemRow {
    /// The ledger id, or `#<position>` (from 1) for a row that has none.
    pub(crate) id: String,
    /// Set for a row without a ledger id, which no write can address.
    pub(crate) read_only: bool,
    pub(crate) summary: String,
    /// What is wrong or missing.
    pub(crate) problem: String,
    /// What to do about it.
    pub(crate) proposal: String,
    /// Why it is worth doing.
    pub(crate) value: String,
    /// What would settle it.
    pub(crate) settled_by: String,
    pub(crate) status: String,
    pub(crate) class: StatusClass,
    /// The backlog kind.
    pub(crate) kind: String,
    /// What the item needs next, as stored; empty until someone sorts it. The list reads
    /// [`ItemRow::sorted_need`] instead.
    pub(crate) need: String,
    /// What a `waiting` item waits for, in words.
    pub(crate) waits_on: String,
    pub(crate) anchor: Anchor,
    /// A date or an RFC 3339 `Z` datetime.
    pub(crate) created: String,
    /// The backlog pickup tier; empty when unset.
    pub(crate) tier: String,
    /// The backlog queue rank, `None` when the row is not queued.
    pub(crate) focus: Option<i64>,
    pub(crate) last_seen: String,
    pub(crate) seen_count: Option<i64>,
    pub(crate) origin: String,
    pub(crate) flow: String,
    /// The date the row left `open`: `resolved`, `dismissed`, `parked` or `promoted`.
    pub(crate) closed: String,
    /// The non-empty rationale and companion fields, by field name, in a fixed order.
    pub(crate) companions: Vec<(&'static str, String)>,
    pub(crate) tags: Vec<String>,
    pub(crate) evidence: Vec<String>,
    pub(crate) raw: Value,
}

/// One ledger document. `revision` is `None` for a ledger file that does not exist.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ledger {
    pub(crate) kind: Kind,
    /// The ref the document was read through. Writes to its rows go to this same ref, so a
    /// write can never target a ledger other than the one whose rows are on screen.
    pub(crate) source: LedgerRef,
    pub(crate) revision: Option<String>,
    pub(crate) rows: Vec<ItemRow>,
}

impl Ledger {
    /// Loads a `tomlctl::ledger_read` document read through `source`. Fails only on an
    /// unknown `kind` or an `items` that is not an array.
    pub(crate) fn from_value(value: Value, source: LedgerRef) -> Result<Ledger, String> {
        let Value::Object(mut doc) = value else {
            return Err("ledger document is not an object".into());
        };
        let kind_text = doc.get("kind").and_then(Value::as_str).unwrap_or("");
        let kind =
            Kind::parse(kind_text).ok_or_else(|| format!("unknown ledger kind {kind_text:?}"))?;
        let path = doc
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let revision = doc
            .get("revision")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let items = match doc.remove("items") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items,
            Some(_) => return Err(format!("{path}: `items` is not an array")),
        };
        let rows = items
            .into_iter()
            .enumerate()
            .map(|(index, raw)| ItemRow::from_raw(kind, index, raw))
            .collect();
        Ok(Ledger {
            kind,
            source,
            revision,
            rows,
        })
    }
}

impl ItemRow {
    fn from_raw(kind: Kind, index: usize, raw: Value) -> ItemRow {
        let mut row = match kind {
            Kind::Backlog => Self::backlog(lenient(&raw)),
        };
        if row.id.is_empty() {
            row.id = format!("#{}", index + 1);
            row.read_only = true;
        }
        row.class = StatusClass::of(&row.status);
        row.raw = raw;
        row
    }

    fn backlog(r: BacklogRow) -> ItemRow {
        let closed = [&r.resolved, &r.dismissed, &r.parked, &r.promoted]
            .into_iter()
            .find(|date| !date.is_empty())
            .cloned()
            .unwrap_or_default();
        let anchor = if r.area.is_empty() {
            Anchor::None
        } else {
            Anchor::Area(r.area)
        };
        ItemRow {
            id: r.id,
            summary: r.summary,
            problem: r.problem,
            proposal: r.proposal,
            value: r.value,
            settled_by: r.settled_by,
            status: r.status,
            kind: r.kind,
            need: r.need,
            waits_on: r.waits_on,
            anchor,
            created: r.created,
            tier: r.tier,
            focus: r.focus,
            last_seen: r.last_seen,
            seen_count: r.seen_count,
            origin: r.origin,
            flow: r.flow,
            closed,
            companions: companions([
                ("resolution", r.resolution),
                ("dismiss_reason", r.dismiss_reason),
                ("park_reason", r.park_reason),
                ("promoted_to", r.promoted_to),
                ("reopen_rationale", r.reopen_rationale),
            ]),
            tags: r.tags,
            evidence: r.evidence,
            ..ItemRow::default()
        }
    }

    /// The item's `need`, or `None` while it is unsorted: it has no `need`, or its kind
    /// is [`UNSORTED`].
    pub(crate) fn sorted_need(&self) -> Option<&str> {
        (!self.need.is_empty() && self.kind != UNSORTED).then_some(self.need.as_str())
    }
}

/// One record of the input store. A row without an `id` reads as `#<position>`
/// (from 1) and is `read_only`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub(crate) struct InputRow {
    pub(crate) id: String,
    #[serde(skip)]
    pub(crate) read_only: bool,
    pub(crate) kind: String,
    pub(crate) author: String,
    pub(crate) status: String,
    /// An RFC 3339 datetime.
    pub(crate) created: String,
    pub(crate) ledger: String,
    pub(crate) flow: String,
    pub(crate) scope: String,
    pub(crate) items: Vec<String>,
    pub(crate) text: String,
    pub(crate) capture_kind: String,
    pub(crate) area: String,
    pub(crate) prompt: String,
    pub(crate) choice: String,
    pub(crate) options: Vec<String>,
    /// The id of the question an `answer` answers.
    pub(crate) answers: String,
    pub(crate) picked: Vec<String>,
    pub(crate) acknowledged: String,
    pub(crate) acknowledged_by: String,
    pub(crate) handled: String,
    pub(crate) handled_by: String,
    pub(crate) handled_note: String,
}

impl InputRow {
    /// `new` or `acknowledged`: no agent has finished with it.
    pub(crate) fn is_pending(&self) -> bool {
        matches!(self.status.as_str(), "new" | "acknowledged")
    }

    pub(crate) fn is_unanswered_question(&self) -> bool {
        self.kind == "question" && self.status == "new"
    }

    pub(crate) fn ledger_kind(&self) -> Option<Kind> {
        Kind::parse(&self.ledger)
    }
}

/// The input store document. `revision` is `None` when the store does not exist.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Inputs {
    pub(crate) path: String,
    pub(crate) revision: Option<String>,
    pub(crate) rows: Vec<InputRow>,
}

impl Inputs {
    /// Loads a `tomlctl::inputs_read` document. Fails only on an `inputs` that
    /// is not an array.
    pub(crate) fn from_value(value: Value) -> Result<Inputs, String> {
        let Value::Object(mut doc) = value else {
            return Err("inputs document is not an object".into());
        };
        let path = doc
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let revision = doc
            .get("revision")
            .and_then(Value::as_str)
            .map(str::to_owned);
        let records = match doc.remove("inputs") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(records)) => records,
            Some(_) => return Err(format!("{path}: `inputs` is not an array")),
        };
        let rows = records
            .iter()
            .enumerate()
            .map(|(index, raw)| {
                let mut row: InputRow = lenient(raw);
                if row.id.is_empty() {
                    row.id = format!("#{}", index + 1);
                    row.read_only = true;
                }
                row
            })
            .collect();
        Ok(Inputs {
            path,
            revision,
            rows,
        })
    }
}

fn companions<const N: usize>(fields: [(&'static str, String); N]) -> Vec<(&'static str, String)> {
    fields
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .collect()
}

/// Reads `raw` as `T`, dropping any field whose value does not read as that
/// field's type. Every field of `T` defaults, so a one-field object reads
/// exactly when that field's type matches.
fn lenient<T: DeserializeOwned + Default>(raw: &Value) -> T {
    T::deserialize(raw).unwrap_or_else(|_| {
        let fitting: Map<String, Value> = raw
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, value)| {
                let one = Map::from_iter([((*key).clone(), (*value).clone())]);
                T::deserialize(Value::Object(one)).is_ok()
            })
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        T::deserialize(Value::Object(fitting)).unwrap_or_default()
    })
}

/// The backlog fixture read through [`LedgerRef::Backlog`] from a throwaway repo root.
#[cfg(test)]
pub(crate) fn backlog_fixture() -> Ledger {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let root = std::env::temp_dir().join(format!("glimpse-backlog-{}-{n}", std::process::id()));
    let claude = root.join(".claude");
    std::fs::create_dir_all(&claude).expect("claude dir");
    let backlog = include_str!("../tests/fixtures/backlog.toml");
    std::fs::write(claude.join("backlog.toml"), backlog).expect("backlog");
    crate::flows::stamp_layout(&root);
    let read = tomlctl::ledger_read(&root, &LedgerRef::Backlog);
    let _ = std::fs::remove_dir_all(&root);
    Ledger::from_value(read.expect("fixture reads"), LedgerRef::Backlog).expect("fixture loads")
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn fixture() -> Ledger {
        backlog_fixture()
    }

    fn row<'a>(ledger: &'a Ledger, id: &str) -> &'a ItemRow {
        ledger
            .rows
            .iter()
            .find(|row| row.id == id)
            .unwrap_or_else(|| panic!("no row {id}"))
    }

    #[test]
    fn a_backlog_row_without_an_id_is_read_only() {
        let value = json!({
            "path": "backlog.toml",
            "kind": "backlog",
            "revision": null,
            "items": [
                {"id": "B-1", "status": "open", "area": "glimpse", "summary": "a"},
                {"status": "resolved", "summary": "b"},
            ],
        });
        let ledger = Ledger::from_value(value, LedgerRef::Backlog).expect("loads");
        assert_eq!(ledger.revision, None);
        let [first, second] = ledger.rows.as_slice() else {
            panic!("two rows expected");
        };
        assert_eq!((first.id.as_str(), first.read_only), ("B-1", false));
        assert_eq!(first.anchor, Anchor::Area("glimpse".into()));
        assert_eq!((second.id.as_str(), second.read_only), ("#2", true));
        assert_eq!(second.class, StatusClass::Done);
    }

    #[test]
    fn backlog_rows_carry_kind_and_area() {
        let ledger = fixture();
        assert_eq!(ledger.kind, Kind::Backlog);
        assert!(ledger.revision.as_deref().is_some_and(|r| r.len() == 64));
        let rows: Vec<(&str, &str, String, StatusClass)> = ledger
            .rows
            .iter()
            .map(|row| {
                (
                    row.id.as_str(),
                    row.kind.as_str(),
                    row.anchor.to_string(),
                    row.class,
                )
            })
            .collect();
        assert_eq!(
            rows,
            [
                (
                    "B-0a1b2c3d",
                    "defect",
                    "glimpse/src/watch.rs".to_owned(),
                    StatusClass::Live
                ),
                (
                    "B-1b2c3d4e",
                    "debt",
                    "tomlctl/src/items.rs".to_owned(),
                    StatusClass::Promoted
                ),
                (
                    "B-2c3d4e5f",
                    "unsorted",
                    "glimpse".to_owned(),
                    StatusClass::Declined
                ),
                (
                    "B-3d4e5f60",
                    "defect",
                    "tomlctl/tests".to_owned(),
                    StatusClass::Done
                ),
                (
                    "B-4e5f6071",
                    "defect",
                    "glimpse/src/ledger.rs".to_owned(),
                    StatusClass::Live
                ),
                (
                    "B-5f607182",
                    "debt",
                    "glimpse/src/ledger.rs".to_owned(),
                    StatusClass::Live
                ),
                (
                    "B-60718293",
                    "debt",
                    "glimpse".to_owned(),
                    StatusClass::Promoted
                ),
                (
                    "B-718293a4",
                    "direction",
                    "glimpse".to_owned(),
                    StatusClass::Live
                ),
                (
                    "B-8293a4b5",
                    "debt",
                    "glimpse/src/theme".to_owned(),
                    StatusClass::Parked
                ),
            ]
        );
        let dismissed = row(&ledger, "B-2c3d4e5f");
        assert_eq!(dismissed.closed, "2026-09-30");
        assert_eq!(dismissed.tags, ["ui"]);
        assert_eq!(
            dismissed.companions,
            [("dismiss_reason", "works as intended".to_owned())]
        );
        let parked = row(&ledger, "B-8293a4b5");
        assert_eq!(parked.closed, "2026-10-09");
        assert_eq!(
            parked.companions,
            [("park_reason", "not while the themes still move".to_owned())]
        );
    }

    #[test]
    fn a_row_without_a_need_or_a_settled_kind_is_unsorted() {
        let ledger = fixture();
        assert_eq!(row(&ledger, "B-718293a4").sorted_need(), Some("decision"));
        assert_eq!(row(&ledger, "B-5f607182").sorted_need(), None);
        let unsettled = ItemRow {
            kind: UNSORTED.to_owned(),
            need: "ready".to_owned(),
            ..ItemRow::default()
        };
        assert_eq!(unsettled.sorted_need(), None);
    }

    #[test]
    fn backlog_rows_carry_tier_queue_and_sighting_fields() {
        let ledger = fixture();
        let first = row(&ledger, "B-4e5f6071");
        assert_eq!(first.created, "2026-10-05T09:30:00Z");
        assert_eq!(first.last_seen, "2026-10-06T08:00:00Z");
        assert_eq!(first.seen_count, Some(3));
        assert_eq!(
            (first.origin.as_str(), first.flow.as_str()),
            ("user", "backlog-queue")
        );
        assert_eq!((first.tier.as_str(), first.focus), ("lite", Some(2)));
        let same_day = row(&ledger, "B-5f607182");
        assert_eq!(&same_day.created[..10], &first.created[..10]);
        assert_eq!((same_day.tier.as_str(), same_day.focus), ("deep", Some(1)));
        let promoted = row(&ledger, "B-60718293");
        assert_eq!((promoted.tier.as_str(), promoted.focus), ("human", Some(4)));
        let queue: Vec<(&str, i64)> = ledger
            .rows
            .iter()
            .filter_map(|row| Some((row.id.as_str(), row.focus?)))
            .collect();
        assert_eq!(
            queue,
            [("B-4e5f6071", 2), ("B-5f607182", 1), ("B-60718293", 4)]
        );
        let untiered = row(&ledger, "B-0a1b2c3d");
        assert_eq!((untiered.tier.as_str(), untiered.focus), ("", None));
        assert_eq!(untiered.seen_count, Some(2));
    }

    #[test]
    fn a_non_integer_focus_reads_as_absent() {
        let value = json!({
            "path": "backlog.toml",
            "kind": "backlog",
            "revision": null,
            "items": [{"id": "B-x", "status": "open", "focus": "soon", "tier": "lite"}],
        });
        let ledger = Ledger::from_value(value, LedgerRef::Backlog).expect("loads");
        assert_eq!(ledger.rows[0].focus, None);
        assert_eq!(ledger.rows[0].tier, "lite");
    }

    #[test]
    fn a_mistyped_field_reads_as_empty_and_keeps_the_row() {
        let value = json!({
            "path": "backlog.toml",
            "kind": "backlog",
            "revision": "ab",
            "items": [{"id": "B-9", "status": "dismissed", "area": 10, "summary": "s"}],
        });
        let ledger = Ledger::from_value(value, LedgerRef::Backlog).expect("loads");
        let row = &ledger.rows[0];
        assert_eq!((row.id.as_str(), row.summary.as_str()), ("B-9", "s"));
        assert_eq!(row.anchor, Anchor::None);
        assert_eq!(row.class, StatusClass::Declined);
        assert!(!row.read_only);
    }

    #[test]
    fn input_records_read_leniently() {
        let value = json!({
            "path": ".claude/inputs.toml",
            "revision": "cd",
            "inputs": [
                {"id": "I1", "kind": "question", "author": "backlog", "status": "new",
                 "created": "2026-10-02T09:00:00Z", "ledger": "backlog", "items": ["B-3"],
                 "prompt": "Defer?", "choice": "multi", "options": ["a", "b"]},
                {"kind": "note", "status": "new", "items": "R4", "text": "t"},
            ],
        });
        let inputs = Inputs::from_value(value).expect("loads");
        assert_eq!(inputs.revision.as_deref(), Some("cd"));
        let [question, note] = inputs.rows.as_slice() else {
            panic!("two rows expected");
        };
        assert!(question.is_unanswered_question() && question.is_pending());
        assert_eq!(question.ledger_kind(), Some(Kind::Backlog));
        assert_eq!(question.options, ["a", "b"]);
        assert_eq!(question.created, "2026-10-02T09:00:00Z");
        assert!(!question.read_only);
        assert_eq!((note.id.as_str(), note.read_only), ("#2", true));
        assert!(note.items.is_empty(), "a mistyped field reads as empty");
        assert_eq!(note.text, "t");
        let missing = json!({"path": "p", "revision": null, "inputs": []});
        assert_eq!(Inputs::from_value(missing).expect("loads").revision, None);
    }

    #[test]
    fn an_unknown_kind_is_an_error() {
        let value = json!({"path": "p", "kind": "tasks", "revision": null, "items": []});
        assert!(Ledger::from_value(value, LedgerRef::Backlog).is_err());
    }
}
