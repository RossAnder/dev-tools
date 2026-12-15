//! The status transitions and tier and queue edits the backlog offers, built into forms and
//! turned into write requests.
//!
//! Every request carries the values glimpse displayed as its compare-and-set guard, and every
//! edit records how to put each row back, so undo restores exactly the fields a write touched.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};
use tomlctl::{
    BACKLOG_KINDS, BACKLOG_MANAGED_FIELDS, BACKLOG_TIERS, BacklogFocus, BacklogTriage, LedgerRef,
    RestoreRow,
};
use tui_input::Input;

use crate::config::ItemColumn;
use crate::form::{Field, FieldValue, Form};
use crate::ledger::{InputRow, ItemRow, Kind, StatusClass, UNSORTED};
use crate::surface::Surface;
use crate::writer::{RequestId, WriteRequest};

/// One companion text field of a transition's form, as `(field, required)`.
pub(crate) type Companion = (&'static str, bool);

/// A move a row can make, with the fields its form asks for. One with no fields is made
/// without a form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Transition {
    /// The state the menu lists, distinct among the moves offered together.
    pub(crate) to: &'static str,
    /// The status the move leaves the row at.
    pub(crate) status: &'static str,
    pub(crate) fields: &'static [Companion],
}

const REOPEN: Transition = Transition {
    to: "open",
    status: "open",
    fields: &[("reopen_rationale", true)],
};
const DISMISS: Transition = Transition {
    to: "dismissed",
    status: "dismissed",
    fields: &[("dismiss_reason", true)],
};
const RESOLVE: Transition = Transition {
    to: "resolved",
    status: "resolved",
    fields: &[("resolution", true)],
};
/// Accepts the item as work: it ends open and ready.
const TAKE: Transition = Transition {
    to: "taken",
    status: "open",
    fields: &[],
};
const PARK: Transition = Transition {
    to: "parked",
    status: "parked",
    fields: &[("park_reason", true)],
};

/// The backlog kind whose open items can be taken or parked here.
const DIRECTION: &str = "direction";
/// What a taken item needs next.
const READY: &str = "ready";

/// The transitions glimpse offers on `row` of a `kind` ledger.
pub(crate) fn offered(kind: Kind, row: &ItemRow) -> &'static [Transition] {
    match (kind, row.status.as_str()) {
        (Kind::Backlog, "open") if row.kind == DIRECTION => &[TAKE, PARK, DISMISS, RESOLVE],
        (Kind::Backlog, "open") => &[DISMISS, RESOLVE],
        (Kind::Backlog, "parked") => &[TAKE, REOPEN, DISMISS, RESOLVE],
        (Kind::Backlog, "dismissed" | "resolved") => &[REOPEN],
        _ => &[],
    }
}

/// The transitions offered on every one of `rows`, in the order the first offers them.
fn common(kind: Kind, rows: &[ItemRow]) -> Vec<Transition> {
    let Some((first, rest)) = rows.split_first() else {
        return Vec::new();
    };
    let mut shared = offered(kind, first).to_vec();
    for row in rest {
        let here = offered(kind, row);
        shared.retain(|t| here.contains(t));
    }
    shared
}

/// The date a backlog move stamps, which glimpse cannot predict and so never guards.
fn backlog_stamp(transition: Transition) -> Option<&'static str> {
    (transition != REOPEN).then_some(transition.to)
}

/// Whether taking `row` would change nothing but the date it was taken.
fn already_taken(row: &ItemRow) -> bool {
    row.status == TAKE.status
        && row.need == READY
        && row.raw.get("taken").is_some_and(|taken| !is_empty(taken))
}

/// Offered first by a tier select the targets disagree on, so submitting leaves each as it is.
pub(crate) const KEEP: &str = "(unchanged)";

/// The rows an action acts on, copied when it opened, so the guard holds what was on screen then.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Selection {
    pub(crate) surface: Surface,
    pub(crate) kind: Kind,
    pub(crate) ledger: LedgerRef,
    pub(crate) rows: Vec<ItemRow>,
}

impl Selection {
    fn label(&self) -> String {
        match self.rows.as_slice() {
            [row] => row.id.clone(),
            rows => format!("{} items", rows.len()),
        }
    }

    /// The distinct displayed statuses, in order.
    pub(crate) fn statuses(&self) -> BTreeSet<&str> {
        self.rows.iter().map(|r| r.status.as_str()).collect()
    }

    pub(crate) fn transitions(&self) -> Vec<Transition> {
        common(self.kind, &self.rows)
    }
}

/// What the open form will do once submitted.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Purpose {
    Transition(Selection, Transition),
    /// The backlog tier select over the marks, else the cursor row.
    Tier(Selection),
    Input(Box<InputForm>),
    /// The column picker; submitting it sets the item surfaces' columns.
    Columns,
}

/// The modal on top of the surfaces. While one is open it takes every key.
#[derive(Debug, Clone)]
pub(crate) enum Overlay {
    /// The action menu: a lone open select whose options are `choices`, by `to`.
    Menu {
        selection: Selection,
        choices: Vec<Transition>,
        form: Form,
    },
    Form {
        purpose: Purpose,
        form: Form,
    },
    /// The live filter; `before` is the filter to restore on cancel.
    Prompt {
        input: Input,
        before: String,
    },
}

impl Overlay {
    /// The form a view draws, `None` for the filter prompt.
    pub(crate) fn form(&self) -> Option<&Form> {
        match self {
            Overlay::Menu { form, .. } | Overlay::Form { form, .. } => Some(form),
            Overlay::Prompt { .. } => None,
        }
    }
}

pub(crate) fn menu(selection: Selection) -> Overlay {
    let choices = selection.transitions();
    let options = choices.iter().map(|t| t.to.to_owned()).collect();
    let form = Form::new(
        format!("{}: {}", selection.label(), status_line(&selection)),
        vec![Field::select("move to", options).opened()],
    );
    Overlay::Menu {
        selection,
        choices,
        form,
    }
}

fn status_line(selection: &Selection) -> String {
    selection
        .statuses()
        .into_iter()
        .collect::<Vec<_>>()
        .join(", ")
}

pub(crate) fn transition_form(selection: &Selection, transition: Transition) -> Form {
    let fields = transition
        .fields
        .iter()
        .map(|&(name, required)| {
            let field = Field::text(name);
            if required { field.required() } else { field }
        })
        .collect();
    Form::new(format!("{} → {}", selection.label(), transition.to), fields)
}

/// How to put one row back as it was: `set` restores, `unset` removes what the write added,
/// guarded on the row still holding `expect`, the values the write left.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RowUndo {
    pub(crate) id: String,
    pub(crate) set: Map<String, Value>,
    pub(crate) unset: Vec<String>,
    pub(crate) expect: Map<String, Value>,
}

impl RowUndo {
    /// Restores each of `touched` from `row`'s raw values: a non-empty one is set back, and
    /// an absent or empty one the write added (`written`) is removed. `status` comes back as
    /// the status displayed, which the write was guarded on.
    fn of(row: &ItemRow, touched: &[&str], written: &Map<String, Value>) -> RowUndo {
        let mut set = Map::new();
        let mut unset = Vec::new();
        for field in touched {
            if *field == "status" {
                set.insert("status".into(), Value::String(row.status.clone()));
                continue;
            }
            match row.raw.get(*field).filter(|v| !is_empty(v)) {
                Some(before) => {
                    set.insert((*field).to_owned(), before.clone());
                }
                None if written.contains_key(*field) => unset.push((*field).to_owned()),
                None => {}
            }
        }
        RowUndo {
            id: row.id.clone(),
            set,
            unset,
            expect: written.clone(),
        }
    }

    fn restore_row(&self) -> RestoreRow {
        RestoreRow {
            id: self.id.clone(),
            set: self.set.clone(),
            unset: self.unset.clone(),
            expect: self.expect.clone(),
        }
    }
}

/// Puts back every one of `rows` in `ledger` as one request, each row still guarded on its
/// own `expect`. The facade refuses a batch naming one id twice.
pub(crate) fn restore<'a>(
    rows: impl IntoIterator<Item = &'a RowUndo>,
    ledger: &LedgerRef,
    next: &mut RequestId,
) -> WriteRequest {
    WriteRequest::Restore {
        request: take(next),
        ledger: ledger.clone(),
        rows: rows.into_iter().map(RowUndo::restore_row).collect(),
    }
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        _ => false,
    }
}

/// The requests one submitted edit makes, each paired with the ids it targets, and the undo
/// of every row it targets.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Plan {
    pub(crate) requests: Vec<(WriteRequest, Vec<String>)>,
    pub(crate) undo: Vec<RowUndo>,
}

fn take(next: &mut RequestId) -> RequestId {
    let id = *next;
    *next += 1;
    id
}

/// The companion values a transition form submitted, by field name, leaving out empty ones.
pub(crate) fn companions(transition: Transition, values: &[FieldValue]) -> Map<String, Value> {
    transition
        .fields
        .iter()
        .zip(values)
        .filter_map(|(&(field, _), value)| match value {
            FieldValue::Text(text) if !text.is_empty() => {
                Some((field.to_owned(), Value::String(text.clone())))
            }
            _ => None,
        })
        .collect()
}

/// One request per displayed status, each guarded on that status, since a facade call takes
/// a single from-status. A take leaves out the rows already taken, which no read would show
/// changed.
pub(crate) fn transition_plan(
    selection: &Selection,
    transition: Transition,
    fields: &Map<String, Value>,
    next: &mut RequestId,
) -> Plan {
    let mut by_status: BTreeMap<&str, Vec<&ItemRow>> = BTreeMap::new();
    for row in &selection.rows {
        if transition == TAKE && already_taken(row) {
            continue;
        }
        by_status.entry(row.status.as_str()).or_default().push(row);
    }
    let mut plan = Plan::default();
    for (status, rows) in by_status {
        let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
        let mut written = fields.clone();
        written.insert("status".into(), Value::String(transition.status.into()));
        if transition == TAKE {
            written.insert("need".into(), Value::String(READY.into()));
        }
        let text = |field: &str| {
            fields
                .get(field)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned()
        };
        let triage = match transition {
            DISMISS => BacklogTriage::Dismiss {
                reason: text("dismiss_reason"),
            },
            RESOLVE => BacklogTriage::Resolve {
                resolution: text("resolution"),
            },
            TAKE => BacklogTriage::Take,
            PARK => BacklogTriage::Park {
                reason: text("park_reason"),
            },
            _ => BacklogTriage::Reopen {
                rationale: text("reopen_rationale"),
            },
        };
        let request = WriteRequest::BacklogTriage {
            request: take(next),
            ids: ids.clone(),
            triage,
            expect_status: status.to_owned(),
        };
        // A backlog move rewrites every managed field, clearing those the new status does
        // not own, so undo has to know the whole set. Parking, resolving or dismissing also
        // drops `focus`, and taking replaces `need` and drops `waits_on`; undo puts them back.
        // A move that keeps `focus` leaves it out, or undo would revert a later queue edit.
        let mut touched: Vec<&str> = BACKLOG_MANAGED_FIELDS.to_vec();
        touched.push("status");
        if StatusClass::of(transition.status).is_closed() {
            touched.push("focus");
        }
        // Only a dismissed row keeps the item it duplicates.
        if StatusClass::of(transition.status) != StatusClass::Declined {
            touched.push("duplicate_of");
        }
        if transition == TAKE {
            touched.extend(["need", "waits_on"]);
        }
        // The stamped date is written but unguarded, so it counts as written for removal only.
        let mut added = written.clone();
        if let Some(stamp) = backlog_stamp(transition) {
            added.insert(stamp.into(), Value::Null);
        }
        for row in rows {
            let mut undo = RowUndo::of(row, &touched, &added);
            undo.expect = written.clone();
            plan.undo.push(undo);
        }
        plan.requests.push((request, ids));
    }
    plan
}

/// The tier option that removes `tier`.
pub(crate) const NO_TIER: &str = "none";

fn tier_of(row: &ItemRow) -> &str {
    row.raw
        .get("tier")
        .and_then(Value::as_str)
        .filter(|t| !t.is_empty())
        .unwrap_or(NO_TIER)
}

/// A single tier select, prefilled with the tier every target shares (`none` when all are
/// untiered); targets that disagree start at [`KEEP`].
pub(crate) fn tier_form(selection: &Selection) -> Form {
    let mut tiers = selection.rows.iter().map(tier_of);
    let first = tiers.next();
    let shared = first.filter(|first| tiers.all(|t| t == *first));
    let mut options: Vec<String> = BACKLOG_TIERS.iter().map(|t| (*t).to_owned()).collect();
    options.push(NO_TIER.to_owned());
    if shared.is_none() {
        options.insert(0, KEEP.to_owned());
    }
    let field = Field::select("tier", options).opened();
    let field = match shared {
        Some(value) => field.with_value(&[value]),
        None => field,
    };
    Form::new(
        format!("tier {}", selection.label()),
        vec![field.required()],
    )
}

/// One request per distinct displayed tier, each row guarded on its own `tier` (`null` for
/// an untiered row). Rows already at the submitted tier are left out.
pub(crate) fn tier_plan(
    selection: &Selection,
    values: &[FieldValue],
    next: &mut RequestId,
) -> Plan {
    let target = match values.first() {
        Some(FieldValue::One(v)) if v != KEEP && !v.trim().is_empty() => v.as_str(),
        _ => return Plan::default(),
    };
    let tier = (target != NO_TIER).then(|| target.to_owned());
    // A clear stays in the map as `null`: undo guards on it, and a restore needs a guard.
    let mut written = Map::new();
    written.insert(
        "tier".into(),
        tier.clone().map_or(Value::Null, Value::String),
    );
    let mut groups: Vec<(&str, Vec<&ItemRow>)> = Vec::new();
    for row in &selection.rows {
        let before = tier_of(row);
        if before == target {
            continue;
        }
        match groups.iter_mut().find(|(b, _)| *b == before) {
            Some((_, rows)) => rows.push(row),
            None => groups.push((before, vec![row])),
        }
    }
    let mut plan = Plan::default();
    for (before, rows) in groups {
        let ids: Vec<String> = rows.iter().map(|r| r.id.clone()).collect();
        let mut expect = Map::new();
        let shown = (before != NO_TIER).then(|| Value::String(before.to_owned()));
        expect.insert("tier".into(), shown.unwrap_or(Value::Null));
        for row in rows {
            plan.undo.push(RowUndo::of(row, &["tier"], &written));
        }
        plan.requests.push((
            WriteRequest::BacklogTier {
                request: take(next),
                ids: ids.clone(),
                tier: tier.clone(),
                expect,
            },
            ids,
        ));
    }
    plan
}

/// One queue write over `queue`, the live `(id, focus)` pairs on screen, sent as the write's
/// guard. It tracks the rows the planner predicts will change, shifted neighbours included,
/// with one undo per row; a prediction of no change is an empty plan.
pub(crate) fn focus_plan(
    queue: &[(String, Option<i64>)],
    op: BacklogFocus,
    next: &mut RequestId,
) -> Result<Plan, String> {
    let changes = tomlctl::backlog_focus_plan(queue, &op).map_err(|e| format!("{e:#}"))?;
    if changes.is_empty() {
        return Ok(Plan::default());
    }
    let mut plan = Plan::default();
    let ids: Vec<String> = changes.iter().map(|c| c.id.clone()).collect();
    for change in changes {
        let mut set = Map::new();
        let mut unset = Vec::new();
        match change.before {
            Some(before) => {
                set.insert("focus".into(), Value::from(before));
            }
            None => unset.push("focus".to_owned()),
        }
        let mut expect = Map::new();
        expect.insert(
            "focus".into(),
            change.after.map_or(Value::Null, Value::from),
        );
        plan.undo.push(RowUndo {
            id: change.id,
            set,
            unset,
            expect,
        });
    }
    plan.requests.push((
        WriteRequest::BacklogFocus {
            request: take(next),
            op,
            expect: queue.to_vec(),
        },
        ids,
    ));
    Ok(plan)
}

/// One submitted write on the undo stack. `outstanding` holds the requests not yet reported;
/// `applied` the ids the reported ones changed or created, the only ones undo touches.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UndoEntry {
    pub(crate) surface: Surface,
    pub(crate) kind: UndoKind,
    pub(crate) outstanding: BTreeSet<RequestId>,
    pub(crate) applied: BTreeSet<String>,
}

/// How an entry is undone.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum UndoKind {
    /// A control edit, put back in one write that guards each row on its own values.
    Rows {
        ledger: LedgerRef,
        rows: Vec<RowUndo>,
    },
    /// An input record the write created, undone by withdrawing it.
    Input,
}

/// The backlog kinds a capture can hint at; `/backlog` settles the real kind and area.
fn capture_kinds() -> impl Iterator<Item = &'static str> {
    BACKLOG_KINDS.iter().copied().filter(|k| *k != UNSORTED)
}
/// The capture kind option that records no hint.
const NO_HINT: &str = "(no hint)";
const NOTE_KINDS: [&str; 2] = ["request", "note"];

/// A form whose submission appends to, answers in or withdraws from the input store.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum InputForm {
    /// A new backlog item in the user's words.
    Capture,
    /// A request or note on the selected rows.
    Request(Selection),
    /// The answer to a `question` record.
    Answer(InputRow),
    /// A yes/no before withdrawing the user's own `new` record.
    Withdraw(InputRow),
}

impl InputForm {
    pub(crate) fn form(&self) -> Form {
        match self {
            InputForm::Capture => {
                let mut kinds = vec![NO_HINT.to_owned()];
                kinds.extend(capture_kinds().map(str::to_owned));
                Form::new(
                    "capture a new item",
                    vec![
                        Field::text("summary").required(),
                        Field::select("kind", kinds),
                        Field::text("area"),
                        Field::text("note"),
                    ],
                )
            }
            InputForm::Request(selection) => Form::new(
                format!("request or note on {}", selection.label()),
                vec![
                    Field::select("kind", NOTE_KINDS.iter().map(|k| (*k).to_owned()).collect())
                        .required(),
                    Field::text("text").required(),
                ],
            ),
            InputForm::Answer(question) => {
                let options = question.options.clone();
                let fields = match question.choice.as_str() {
                    "single" => vec![
                        Field::select("answer", options).required(),
                        Field::text("note"),
                    ],
                    "multi" => vec![Field::multi("answer", options), Field::text("note")],
                    _ => vec![Field::text("answer").required()],
                };
                Form::new(format!("answer {}", question.id), fields).with_prompt(&question.prompt)
            }
            InputForm::Withdraw(record) => Form::new(
                format!("withdraw {}", record.id),
                vec![Field::select("withdraw?", vec!["no".into(), "yes".into()]).opened()],
            )
            .with_prompt(&record.text),
        }
    }

    /// The write the submitted `values` make: `Ok(None)` for a declined withdrawal, and an
    /// error for the form to show when the values cannot make a valid record.
    pub(crate) fn submit(
        &self,
        values: &[FieldValue],
        next: &mut RequestId,
    ) -> Result<Option<WriteRequest>, String> {
        let text = |at: usize| match values.get(at) {
            Some(FieldValue::Text(t)) => t.trim().to_owned(),
            _ => String::new(),
        };
        let one = |at: usize| match values.get(at) {
            Some(FieldValue::One(v)) => v.clone(),
            _ => String::new(),
        };
        let record = match self {
            InputForm::Capture => {
                let summary = text(0);
                if summary.is_empty() {
                    return Err("summary is required".into());
                }
                let mut record = Map::new();
                record.insert("kind".into(), "capture".into());
                let note = text(3);
                let body = if note.is_empty() {
                    summary
                } else {
                    format!("{summary}\n\n{note}")
                };
                record.insert("text".into(), body.into());
                let kind = one(1);
                if capture_kinds().any(|k| k == kind) {
                    record.insert("capture_kind".into(), kind.into());
                }
                let area = text(2);
                if !area.is_empty() {
                    record.insert("area".into(), area.into());
                }
                record
            }
            InputForm::Request(selection) => {
                let kind = one(0);
                let body = text(1);
                if !NOTE_KINDS.contains(&kind.as_str()) || body.is_empty() {
                    return Err("a request or note needs its kind and text".into());
                }
                let mut record = input_target(&selection.ledger)
                    .ok_or_else(|| "this ledger is read-only".to_owned())?;
                record.insert("kind".into(), kind.into());
                record.insert("text".into(), body.into());
                let items = selection.rows.iter().map(|r| Value::from(r.id.clone()));
                record.insert("items".into(), Value::Array(items.collect()));
                record
            }
            InputForm::Answer(question) => {
                let (picked, note) = match values {
                    [FieldValue::One(pick), FieldValue::Text(note)] => {
                        (vec![pick.clone()], note.trim())
                    }
                    [FieldValue::Many(picks), FieldValue::Text(note)] => {
                        (picks.clone(), note.trim())
                    }
                    [FieldValue::Text(answer)] => (Vec::new(), answer.trim()),
                    _ => (Vec::new(), ""),
                };
                let picked: Vec<String> = picked.into_iter().filter(|p| !p.is_empty()).collect();
                if picked.is_empty() && note.is_empty() {
                    return Err("pick an option or write an answer".into());
                }
                return Ok(Some(WriteRequest::InputAnswer {
                    request: take(next),
                    question: question.id.clone(),
                    picked,
                    text: (!note.is_empty()).then(|| note.to_owned()),
                }));
            }
            InputForm::Withdraw(record) => {
                return Ok((one(0) == "yes").then(|| withdraw(vec![record.id.clone()], next)));
            }
        };
        Ok(Some(WriteRequest::InputAdd {
            request: take(next),
            record: Value::Object(record),
        }))
    }
}

/// The column picker: one required multi-select with `current` checked. The checked columns
/// are listed first in their current order and the rest follow in canonical order, so reading
/// the form back keeps the existing order and appends newly checked columns.
pub(crate) fn columns_form(current: &[ItemColumn]) -> Form {
    let mut order: Vec<ItemColumn> = Vec::new();
    for &column in current.iter().chain(ItemColumn::ALL.iter()) {
        if !order.contains(&column) {
            order.push(column);
        }
    }
    let options = order.iter().map(|c| c.as_str().to_owned()).collect();
    let checked: Vec<&str> = current.iter().map(|c| c.as_str()).collect();
    Form::new(
        "columns",
        vec![
            Field::multi("show", options)
                .with_value(&checked)
                .required(),
        ],
    )
}

/// The columns a submitted picker checked, in the order the form listed them.
pub(crate) fn columns_from(form: &Form) -> Vec<ItemColumn> {
    match form.fields.first().map(Field::value) {
        Some(FieldValue::Many(names)) => names
            .iter()
            .filter_map(|name| ItemColumn::parse(name))
            .collect(),
        _ => Vec::new(),
    }
}

/// Withdraws `ids`: the `w` action, and the undo of an input write, whose outcome names the
/// record it created.
pub(crate) fn withdraw(ids: Vec<String>, next: &mut RequestId) -> WriteRequest {
    WriteRequest::InputWithdraw {
        request: take(next),
        ids,
    }
}

/// The `ledger` naming `ledger` as an input record's target; `None` for any ledger but the
/// backlog.
fn input_target(ledger: &LedgerRef) -> Option<Map<String, Value>> {
    matches!(ledger, LedgerRef::Backlog)
        .then(|| Map::from_iter([("ledger".to_owned(), Value::from("backlog"))]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::FormOutcome;
    use crate::ledger::StatusClass;
    use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use serde_json::json;

    fn row(id: &str, status: &str, raw: Value) -> ItemRow {
        ItemRow {
            id: id.into(),
            status: status.into(),
            class: StatusClass::of(status),
            raw,
            ..ItemRow::default()
        }
    }

    fn selection(kind: Kind, ledger: LedgerRef, rows: Vec<ItemRow>) -> Selection {
        Selection {
            surface: Surface::Backlog,
            kind,
            ledger,
            rows,
        }
    }

    #[test]
    fn backlog_reopen_from_two_statuses_splits_per_status() {
        let sel = selection(
            Kind::Backlog,
            LedgerRef::Backlog,
            vec![
                row(
                    "B-1",
                    "dismissed",
                    json!({"id": "B-1", "status": "dismissed", "dismissed": "2026-09-01", "dismiss_reason": "dup", "duplicate_of": "B-9"}),
                ),
                row(
                    "B-2",
                    "resolved",
                    json!({"id": "B-2", "status": "resolved", "resolved": "2026-09-02", "resolution": "done"}),
                ),
            ],
        );
        assert_eq!(sel.transitions(), vec![REOPEN]);
        let fields = companions(REOPEN, &[FieldValue::Text("again".into())]);
        let mut next = 5;
        let plan = transition_plan(&sel, REOPEN, &fields, &mut next);
        let statuses: Vec<_> = plan
            .requests
            .iter()
            .map(|(r, _)| match r {
                WriteRequest::BacklogTriage {
                    expect_status,
                    triage,
                    ..
                } => {
                    assert_eq!(
                        triage,
                        &BacklogTriage::Reopen {
                            rationale: "again".into()
                        }
                    );
                    expect_status.as_str()
                }
                other => panic!("expected a backlog triage, got {other:?}"),
            })
            .collect();
        assert_eq!(statuses, vec!["dismissed", "resolved"]);
        assert_eq!(next, 7);
        let undo = &plan.undo[0];
        assert_eq!(undo.set["status"], "dismissed");
        assert_eq!(undo.set["dismiss_reason"], "dup");
        assert_eq!(undo.set["duplicate_of"], "B-9");
        assert_eq!(undo.unset, vec!["reopen_rationale".to_string()]);
        assert_eq!(undo.expect["status"], "open");
    }

    fn backlog_rows() -> Selection {
        selection(
            Kind::Backlog,
            LedgerRef::Backlog,
            vec![
                row("B-1", "open", json!({"id": "B-1", "tier": "lite"})),
                row("B-2", "open", json!({"id": "B-2"})),
                row("B-3", "open", json!({"id": "B-3", "tier": "deep"})),
                row("B-4", "open", json!({"id": "B-4"})),
            ],
        )
    }

    #[test]
    fn a_tier_form_keeps_disagreeing_rows_and_prefills_a_shared_tier() {
        let form = tier_form(&backlog_rows());
        assert!(matches!(form.fields[0], Field::Select { open: true, .. }));
        assert_eq!(form.fields[0].value(), FieldValue::One(KEEP.into()));
        let untiered = selection(
            Kind::Backlog,
            LedgerRef::Backlog,
            vec![row("B-2", "open", json!({"id": "B-2"}))],
        );
        let form = tier_form(&untiered);
        assert_eq!(form.fields[0].value(), FieldValue::One(NO_TIER.into()));
    }

    #[test]
    fn a_tier_write_groups_rows_by_their_shown_tier() {
        let plan = tier_plan(&backlog_rows(), &[FieldValue::One("deep".into())], &mut 0);
        let requests: Vec<_> = plan
            .requests
            .iter()
            .map(|(r, ids)| match r {
                WriteRequest::BacklogTier { tier, expect, .. } => {
                    (tier.clone(), Value::Object(expect.clone()), ids.clone())
                }
                other => panic!("expected a tier write, got {other:?}"),
            })
            .collect();
        assert_eq!(
            requests,
            vec![
                (
                    Some("deep".into()),
                    json!({"tier": "lite"}),
                    vec!["B-1".to_string()]
                ),
                (
                    Some("deep".into()),
                    json!({"tier": null}),
                    vec!["B-2".to_string(), "B-4".to_string()]
                ),
            ],
            "the row already deep is left out"
        );
        let undo = &plan.undo[0];
        assert_eq!(undo.set["tier"], "lite");
        assert_eq!(undo.expect["tier"], "deep");
        assert_eq!(plan.undo[1].unset, vec!["tier".to_string()]);
        let keep = tier_plan(&backlog_rows(), &[FieldValue::One(KEEP.into())], &mut 0);
        assert_eq!(keep, Plan::default());
    }

    #[test]
    fn a_tier_clear_keeps_its_guard_for_undo() {
        let plan = tier_plan(&backlog_rows(), &[FieldValue::One(NO_TIER.into())], &mut 0);
        let (WriteRequest::BacklogTier { tier, .. }, ids) = &plan.requests[0] else {
            panic!("expected a tier write");
        };
        assert_eq!((tier, ids), (&None, &vec!["B-1".to_string()]));
        let undo = &plan.undo[0];
        assert_eq!(undo.set["tier"], "lite");
        assert_eq!(undo.expect, *json!({"tier": null}).as_object().unwrap());
    }

    fn queue() -> Vec<(String, Option<i64>)> {
        vec![
            ("B-1".into(), Some(1)),
            ("B-2".into(), Some(3)),
            ("B-3".into(), None),
        ]
    }

    #[test]
    fn a_queue_move_tracks_both_swapped_rows_and_undoes_each() {
        let op = BacklogFocus::Move {
            id: "B-2".into(),
            up: true,
        };
        let plan = focus_plan(&queue(), op.clone(), &mut 4).expect("a valid move");
        let [
            (
                WriteRequest::BacklogFocus {
                    request,
                    op: sent,
                    expect,
                },
                ids,
            ),
        ] = plan.requests.as_slice()
        else {
            panic!("expected one focus write, got {:?}", plan.requests);
        };
        assert_eq!((*request, sent, expect), (4, &op, &queue()));
        let mut tracked = ids.clone();
        tracked.sort();
        assert_eq!(tracked, vec!["B-1".to_string(), "B-2".to_string()]);
        let b2 = plan.undo.iter().find(|u| u.id == "B-2").expect("B-2 undo");
        assert_eq!(b2.set["focus"], 3);
        assert_eq!(b2.expect["focus"], 1);
    }

    #[test]
    fn a_queue_add_undo_removes_the_rank_it_gave() {
        let op = BacklogFocus::Add {
            ids: vec!["B-3".into()],
            at: None,
        };
        let plan = focus_plan(&queue(), op, &mut 0).expect("a valid add");
        let [undo] = plan.undo.as_slice() else {
            panic!("expected one undo, got {:?}", plan.undo);
        };
        assert_eq!(undo.id, "B-3");
        assert_eq!(undo.unset, vec!["focus".to_string()]);
        assert_eq!(undo.expect["focus"], 4);
    }

    #[test]
    fn a_queue_move_past_the_end_dispatches_nothing() {
        let op = BacklogFocus::Move {
            id: "B-1".into(),
            up: true,
        };
        let mut next = 0;
        assert_eq!(focus_plan(&queue(), op, &mut next), Ok(Plan::default()));
        assert_eq!(next, 0, "no request id is spent");
    }

    #[test]
    fn a_backlog_dismissal_undo_puts_back_the_rank() {
        let sel = selection(
            Kind::Backlog,
            LedgerRef::Backlog,
            vec![row(
                "B-1",
                "open",
                json!({"id": "B-1", "status": "open", "focus": 2}),
            )],
        );
        let fields = companions(DISMISS, &[FieldValue::Text("dup".into())]);
        let plan = transition_plan(&sel, DISMISS, &fields, &mut 0);
        assert_eq!(plan.undo[0].set["focus"], 2);
    }

    /// A backlog row as a real read builds it, its `raw` form included.
    fn stored(raw: Value) -> ItemRow {
        let text = |field: &str| raw[field].as_str().unwrap_or_default().to_owned();
        ItemRow {
            kind: text("kind"),
            need: text("need"),
            ..row(&text("id"), &text("status"), raw.clone())
        }
    }

    fn backlog(rows: Vec<ItemRow>) -> Selection {
        selection(Kind::Backlog, LedgerRef::Backlog, rows)
    }

    #[test]
    fn directions_offer_take_and_park() {
        let item = |id: &str, kind: &str, status: &str| {
            stored(json!({"id": id, "kind": kind, "status": status}))
        };
        let direction = item("B-1", "direction", "open");
        let defect = item("B-2", "defect", "open");
        let parked = item("B-3", "direction", "parked");
        let offers = |rows: &[&ItemRow]| -> Vec<&str> {
            let rows = rows.iter().map(|r| (*r).clone()).collect();
            backlog(rows).transitions().iter().map(|t| t.to).collect()
        };
        assert_eq!(
            offers(&[&direction]),
            ["taken", "parked", "dismissed", "resolved"]
        );
        assert_eq!(offers(&[&defect]), ["dismissed", "resolved"]);
        assert_eq!(
            offers(&[&parked]),
            ["taken", "open", "dismissed", "resolved"]
        );
        assert_eq!(offers(&[&direction, &defect]), ["dismissed", "resolved"]);
        assert_eq!(
            offers(&[&direction, &parked]),
            ["taken", "dismissed", "resolved"]
        );
        for status in ["promoted", "dismissed", "resolved"] {
            let closed = item("B-4", "direction", status);
            assert!(!offers(&[&closed]).contains(&"taken"), "{status}");
        }
    }

    /// The row `undo` leaves after a move that changed `raw` into `moved`.
    fn undone(undo: &RowUndo, moved: &Value) -> Value {
        let mut row = moved.as_object().expect("a row").clone();
        for (field, value) in &undo.expect {
            assert_eq!(row.get(field), Some(value), "the guard on {field} holds");
        }
        row.extend(undo.set.clone());
        undo.unset.iter().for_each(|field| {
            row.remove(field);
        });
        Value::Object(row)
    }

    #[test]
    fn take_and_park_undo_to_the_displayed_row() {
        let open = json!({
            "id": "B-1", "kind": "direction", "status": "open",
            "need": "waiting", "waits_on": "a release", "focus": 2,
        });
        let unsorted = json!({"id": "B-2", "kind": "direction", "status": "open"});
        let parked = json!({
            "id": "B-3", "kind": "direction", "status": "parked",
            "parked": "2026-10-09", "park_reason": "later",
        });
        let sel = backlog(vec![
            stored(open.clone()),
            stored(unsorted.clone()),
            stored(parked.clone()),
        ]);
        let mut next = 0;
        let plan = transition_plan(&sel, TAKE, &companions(TAKE, &[]), &mut next);
        let sent: Vec<_> = plan
            .requests
            .iter()
            .map(|(request, ids)| match request {
                WriteRequest::BacklogTriage {
                    triage: BacklogTriage::Take,
                    expect_status,
                    ..
                } => (expect_status.as_str(), ids.len()),
                other => panic!("expected a take, got {other:?}"),
            })
            .collect();
        assert_eq!(sent, [("open", 2), ("parked", 1)]);
        let taken = |id: &str| {
            json!({
                "id": id, "kind": "direction", "status": "open",
                "need": "ready", "taken": "2026-10-10",
            })
        };
        let mut queued = taken("B-1");
        queued["focus"] = json!(2);
        assert_eq!(undone(&plan.undo[0], &queued), open);
        assert_eq!(plan.undo[0].set.get("focus"), None);
        assert_eq!(undone(&plan.undo[1], &taken("B-2")), unsorted);
        assert_eq!(undone(&plan.undo[2], &taken("B-3")), parked);

        let sel = backlog(vec![stored(open.clone())]);
        let fields = companions(PARK, &[FieldValue::Text("not yet".into())]);
        let plan = transition_plan(&sel, PARK, &fields, &mut next);
        let [(WriteRequest::BacklogTriage { triage, .. }, _)] = plan.requests.as_slice() else {
            panic!("expected one triage, got {:?}", plan.requests);
        };
        let reason = "not yet".to_owned();
        assert_eq!(triage, &BacklogTriage::Park { reason });
        let moved = json!({
            "id": "B-1", "kind": "direction", "status": "parked",
            "need": "waiting", "waits_on": "a release",
            "parked": "2026-10-10", "park_reason": "not yet",
        });
        assert_eq!(undone(&plan.undo[0], &moved), open);
        assert_eq!(plan.undo[0].set.get("focus"), Some(&json!(2)));
    }

    #[test]
    fn taking_leaves_out_a_row_already_taken() {
        let item = |id: &str, need: &str| {
            stored(json!({
                "id": id, "kind": "direction", "status": "open",
                "need": need, "taken": "2026-10-09",
            }))
        };
        let sel = backlog(vec![item("B-1", "ready"), item("B-2", "decision")]);
        let plan = transition_plan(&sel, TAKE, &Map::new(), &mut 0);
        let [(_, ids)] = plan.requests.as_slice() else {
            panic!("expected one request, got {:?}", plan.requests);
        };
        assert_eq!(ids, &["B-2"]);
        assert_eq!(plan.undo.len(), 1);
    }

    #[test]
    fn a_capture_hints_at_every_kind_but_unsorted() {
        let form = InputForm::Capture.form();
        let Field::Select { options, .. } = &form.fields[1] else {
            panic!("expected the kind select");
        };
        assert_eq!(
            options,
            &[NO_HINT, "defect", "debt", "direction", "question"]
        );
    }

    fn press(form: &mut Form, code: KeyCode) -> FormOutcome {
        form.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
    }

    fn type_str(form: &mut Form, s: &str) {
        for c in s.chars() {
            press(form, KeyCode::Char(c));
        }
    }

    fn submitted(form: &mut Form) -> Vec<FieldValue> {
        match press(form, KeyCode::Enter) {
            FormOutcome::Submit(values) => values,
            other => panic!("expected a submit, got {other:?} ({:?})", form.error),
        }
    }

    #[test]
    fn a_capture_form_submits_an_input_add() {
        let mut form = InputForm::Capture.form();
        type_str(&mut form, "watch leaks a handle");
        press(&mut form, KeyCode::Tab);
        press(&mut form, KeyCode::Enter);
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Enter);
        press(&mut form, KeyCode::Tab);
        type_str(&mut form, "glimpse/src/watch.rs");
        press(&mut form, KeyCode::Tab);
        type_str(&mut form, "seen twice on Windows");
        let values = submitted(&mut form);
        let mut next = 4;
        let request = InputForm::Capture.submit(&values, &mut next);
        assert_eq!(
            request,
            Ok(Some(WriteRequest::InputAdd {
                request: 4,
                record: json!({
                    "kind": "capture",
                    "text": "watch leaks a handle\n\nseen twice on Windows",
                    "capture_kind": "defect",
                    "area": "glimpse/src/watch.rs",
                }),
            }))
        );
        assert_eq!(next, 5);
    }

    #[test]
    fn a_capture_without_a_hint_leaves_kind_and_area_out() {
        let values = [
            FieldValue::Text("tidy the legend".into()),
            FieldValue::One(NO_HINT.into()),
            FieldValue::Text(String::new()),
            FieldValue::Text(String::new()),
        ];
        let Ok(Some(WriteRequest::InputAdd { record, .. })) =
            InputForm::Capture.submit(&values, &mut 0)
        else {
            panic!("expected an input add");
        };
        assert_eq!(
            record,
            json!({"kind": "capture", "text": "tidy the legend"})
        );
    }

    #[test]
    fn a_request_targets_the_selected_rows_in_their_ledger() {
        let sel = selection(
            Kind::Backlog,
            LedgerRef::Backlog,
            vec![row("B-3", "open", json!({})), row("B-7", "open", json!({}))],
        );
        let input = InputForm::Request(sel);
        let mut form = input.form();
        press(&mut form, KeyCode::Tab);
        type_str(&mut form, "merge both");
        let values = submitted(&mut form);
        let Ok(Some(WriteRequest::InputAdd { record, .. })) = input.submit(&values, &mut 0) else {
            panic!("expected an input add");
        };
        assert_eq!(
            record,
            json!({
                "kind": "request",
                "text": "merge both",
                "ledger": "backlog",
                "items": ["B-3", "B-7"],
            })
        );
    }

    fn question(choice: &str, options: &[&str]) -> InputRow {
        InputRow {
            id: "I3".into(),
            kind: "question".into(),
            author: "review".into(),
            status: "new".into(),
            prompt: "which first?".into(),
            choice: choice.into(),
            options: options.iter().map(|o| (*o).to_owned()).collect(),
            ..InputRow::default()
        }
    }

    #[test]
    fn answering_a_multi_question_sends_the_picked_options() {
        let input = InputForm::Answer(question("multi", &["R1", "R2", "R3"]));
        let mut form = input.form();
        press(&mut form, KeyCode::Char(' '));
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Down);
        press(&mut form, KeyCode::Char(' '));
        let values = submitted(&mut form);
        assert_eq!(
            input.submit(&values, &mut 9),
            Ok(Some(WriteRequest::InputAnswer {
                request: 9,
                question: "I3".into(),
                picked: vec!["R1".into(), "R3".into()],
                text: None,
            }))
        );
    }

    #[test]
    fn an_answer_with_nothing_picked_or_written_is_refused() {
        let input = InputForm::Answer(question("multi", &["R1"]));
        let values = [FieldValue::Many(Vec::new()), FieldValue::Text(" ".into())];
        assert!(input.submit(&values, &mut 0).is_err());
        let text = InputForm::Answer(question("text", &[]));
        assert_eq!(
            text.submit(&[FieldValue::Text("after the release".into())], &mut 0),
            Ok(Some(WriteRequest::InputAnswer {
                request: 0,
                question: "I3".into(),
                picked: Vec::new(),
                text: Some("after the release".into()),
            }))
        );
    }

    #[test]
    fn the_column_picker_round_trips_the_current_columns() {
        let current = [ItemColumn::Summary, ItemColumn::Id, ItemColumn::Status];
        let mut form = columns_form(&current);
        assert_eq!(columns_from(&form), current);
        submitted(&mut form);
    }

    #[test]
    fn newly_checked_columns_append_after_the_current_ones() {
        let current = [ItemColumn::Summary, ItemColumn::Id];
        let mut form = columns_form(&current);
        for _ in 0..2 {
            press(&mut form, KeyCode::Down);
        }
        press(&mut form, KeyCode::Char(' '));
        submitted(&mut form);
        assert_eq!(
            columns_from(&form),
            vec![ItemColumn::Summary, ItemColumn::Id, ItemColumn::Status]
        );
    }

    #[test]
    fn the_column_picker_refuses_an_empty_choice() {
        let mut form = columns_form(&[ItemColumn::Id]);
        press(&mut form, KeyCode::Char(' '));
        assert_eq!(press(&mut form, KeyCode::Enter), FormOutcome::Pending);
    }

    #[test]
    fn withdrawing_needs_a_yes() {
        let record = InputRow {
            id: "I5".into(),
            ..InputRow::default()
        };
        let input = InputForm::Withdraw(record);
        assert_eq!(
            input.submit(&[FieldValue::One("no".into())], &mut 0),
            Ok(None)
        );
        assert_eq!(
            input.submit(&[FieldValue::One("yes".into())], &mut 2),
            Ok(Some(WriteRequest::InputWithdraw {
                request: 2,
                ids: vec!["I5".into()],
            }))
        );
    }
}
