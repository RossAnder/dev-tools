//! `backlog relate` — typed edges between items.
//!
//! Three edges over one write path. `relates-to` is symmetric and carries no
//! status change; `duplicates` and `supersedes` are directed and dismiss one
//! side, so each clears the cluster it does not write, stamps the dismissal
//! date alongside the reason, and re-checks the row through
//! `schema::validate` before the document is persisted.
//!
//! Ids are resolved inside the `schema::mutate_store` closure, against the
//! post-lock document, and a miss returns `Err` so nothing is written.
//! `compacted` rows do not count — an edge onto an aged-out row would be
//! rewritten by the next `compact`. Removing an edge needs only its subject,
//! so one whose other end is gone can still be taken off.

use std::collections::VecDeque;

use anyhow::Result;
use serde_json::json;
use toml::Value as TomlValue;
use toml::value::Datetime;

use super::schema::{
    self, ARRAY_BACKLOG, FIELD_DISMISS_REASON, FIELD_DISMISSED, FIELD_DUPLICATE_OF, FIELD_ID,
    FIELD_LAST_UPDATED, FIELD_RELATED, FIELD_STATUS, FIELD_SUPERSEDES, STATUS_DISMISSED,
};
use crate::cli::{RelationKind, WriteIntegrityArgs};
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{items_array, items_array_mut, relativise, repo_or_cwd_root};
use crate::output::print_json_compact;

pub(crate) fn dispatch(
    a: String,
    to: String,
    relation: RelationKind,
    remove: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let path = schema::backlog_path()?;
    let today = crate::time::today_toml_date()?;

    let mut changed = false;
    let write = schema::mutate_store(&path, &integrity, |doc| {
        changed = if remove {
            remove_relation(doc, &a, &to, relation, today)?
        } else {
            apply_relation(doc, &a, &to, relation, today)?
        };
        Ok(changed)
    })?;

    let mut out = json!({
        "ok": true,
        "relation": relation_name(relation),
        "a": a,
        "b": to,
        "changed": changed,
        "path": relativise(&repo_or_cwd_root()?, &path),
    });
    write.report_into(&mut out);
    print_json_compact(&out)
}

fn relation_name(relation: RelationKind) -> &'static str {
    match relation {
        RelationKind::RelatesTo => "relates-to",
        RelationKind::Duplicates => "duplicates",
        RelationKind::Supersedes => "supersedes",
    }
}

fn validation_err(msg: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, schema::backlog_path().ok(), msg)
}

fn not_found(id: &str) -> anyhow::Error {
    tagged_err(
        ErrorKind::NotFound,
        schema::backlog_path().ok(),
        format!("no `[[backlog]]` item with id \"{id}\"; a compacted item cannot be related"),
    )
}

fn index_of(items: &[TomlValue], id: &str) -> Option<usize> {
    items
        .iter()
        .position(|item| item.get(FIELD_ID).and_then(TomlValue::as_str) == Some(id))
}

/// The ids from `keeper` to `loser`, each dismissed in favour of the next, or
/// `None` when no such chain exists or a live item also stands for `keeper`.
///
/// An item can have several stand-ins, its own `duplicate_of` and every item
/// whose `supersedes` names it, so all of them are followed, shortest chain
/// first. An id with no row ends its branch, and no id is visited twice.
fn chain_back_to(items: &[TomlValue], keeper: &str, loser: &str) -> Option<Vec<String>> {
    let names = |row: &TomlValue, field: &str, id: &str| {
        row.get(field).and_then(TomlValue::as_str) == Some(id)
    };
    let mut seen = vec![keeper];
    let mut queue = VecDeque::from([vec![keeper]]);
    let mut found = None;
    while let Some(chain) = queue.pop_front() {
        let id = *chain.last()?;
        let Some(idx) = index_of(items, id) else {
            continue;
        };
        if !names(&items[idx], FIELD_STATUS, STATUS_DISMISSED) {
            return None;
        }
        let duplicate_of = items[idx]
            .get(FIELD_DUPLICATE_OF)
            .and_then(TomlValue::as_str);
        let superseding = items
            .iter()
            .filter(|row| names(row, FIELD_SUPERSEDES, id))
            .filter_map(|row| row.get(FIELD_ID).and_then(TomlValue::as_str));
        for next in duplicate_of.into_iter().chain(superseding) {
            let mut longer = chain.clone();
            longer.push(next);
            if next == loser {
                found.get_or_insert(longer);
            } else if !seen.contains(&next) {
                seen.push(next);
                queue.push_back(longer);
            }
        }
    }
    found.map(|chain| chain.into_iter().map(str::to_string).collect())
}

/// Refuse a directed edge that would leave every item it joins dismissed in
/// favour of another, or overwrite the one id its field already holds.
fn refuse_conflict(
    items: &[TomlValue],
    (subject, object): (&TomlValue, &TomlValue),
    a: &str,
    b: &str,
    relation: RelationKind,
) -> Result<()> {
    let text = |row: &TomlValue, field: &str| {
        row.get(field)
            .and_then(TomlValue::as_str)
            .unwrap_or_default()
            .to_string()
    };
    let (field, (keeper, keeper_id), (loser, loser_id)) = match relation {
        RelationKind::RelatesTo => return Ok(()),
        RelationKind::Duplicates => (FIELD_DUPLICATE_OF, (object, b), (subject, a)),
        RelationKind::Supersedes => (FIELD_SUPERSEDES, (subject, a), (object, b)),
    };
    if text(keeper, FIELD_STATUS) == STATUS_DISMISSED {
        let reopen = format!("`backlog triage {keeper_id} --reopen --rationale <TEXT>`");
        if text(keeper, FIELD_DUPLICATE_OF) == loser_id {
            return Err(validation_err(format!(
                "\"{keeper_id}\" is dismissed as a duplicate of \"{loser_id}\", so this edge would \
                 leave neither item live; run {reopen} first"
            )));
        }
        if text(loser, FIELD_SUPERSEDES) == keeper_id {
            return Err(validation_err(format!(
                "\"{keeper_id}\" is dismissed because \"{loser_id}\" supersedes it, so this edge \
                 would leave neither item live; run {reopen} first, then `backlog relate \
                 {loser_id} --to {keeper_id} --as supersedes --remove`"
            )));
        }
        if let Some(chain) = chain_back_to(items, keeper_id, loser_id) {
            return Err(validation_err(format!(
                "\"{keeper_id}\" is dismissed, and the items that stand for it lead back to \
                 \"{loser_id}\" ({}), so this edge would leave none of them live; run {reopen} \
                 first",
                chain.join(" -> ")
            )));
        }
    }
    let held = text(subject, field);
    if held.is_empty() || held == b {
        return Ok(());
    }
    let instead = if relation == RelationKind::Supersedes {
        format!("record this one with `backlog relate {b} --to {a} --as duplicates`")
    } else {
        format!(
            "take that edge off first with `backlog relate {a} --to {held} --as duplicates --remove`"
        )
    };
    Err(validation_err(format!(
        "\"{a}\" already has `{field}` = \"{held}\", and the field holds one id; {instead}"
    )))
}

/// Take one edge off, reporting whether the document changed. No status moves.
fn remove_relation(
    doc: &mut TomlValue,
    a: &str,
    b: &str,
    relation: RelationKind,
    today: Datetime,
) -> Result<bool> {
    let items = items_array(doc, ARRAY_BACKLOG);
    let ia = index_of(items, a).ok_or_else(|| not_found(a))?;
    let ib = index_of(items, b);

    let array = items_array_mut(doc, ARRAY_BACKLOG)?;
    let changed = match relation {
        RelationKind::RelatesTo => {
            let forward = drop_related(&mut array[ia], b)?;
            let back = match ib {
                Some(ib) => drop_related(&mut array[ib], a)?,
                None => false,
            };
            forward || back
        }
        RelationKind::Duplicates => clear_edge(&mut array[ia], FIELD_DUPLICATE_OF, b)?,
        RelationKind::Supersedes => clear_edge(&mut array[ia], FIELD_SUPERSEDES, b)?,
    };
    if changed && let Some(root) = doc.as_table_mut() {
        root.insert(FIELD_LAST_UPDATED.to_string(), TomlValue::Datetime(today));
    }
    Ok(changed)
}

/// Write one edge, reporting whether the document changed. Every rejection
/// happens before the first mutation, so a caller that propagates the `Err`
/// leaves the document untouched.
fn apply_relation(
    doc: &mut TomlValue,
    a: &str,
    b: &str,
    relation: RelationKind,
    today: Datetime,
) -> Result<bool> {
    if a == b {
        return Err(validation_err(format!(
            "backlog id \"{a}\" cannot be related to itself"
        )));
    }
    let items = items_array(doc, ARRAY_BACKLOG);
    let ia = index_of(items, a).ok_or_else(|| not_found(a))?;
    let ib = index_of(items, b).ok_or_else(|| not_found(b))?;
    refuse_conflict(items, (&items[ia], &items[ib]), a, b, relation)?;

    let array = items_array_mut(doc, ARRAY_BACKLOG)?;
    let changed = match relation {
        RelationKind::RelatesTo => {
            let forward = append_related(&mut array[ia], b)?;
            let back = append_related(&mut array[ib], a)?;
            forward || back
        }
        RelationKind::Duplicates => {
            let edge = set_edge(&mut array[ia], FIELD_DUPLICATE_OF, b)?;
            let dismissed = dismiss(&mut array[ia], today, format!("duplicate of {b}"))?;
            edge || dismissed
        }
        RelationKind::Supersedes => {
            let edge = set_edge(&mut array[ia], FIELD_SUPERSEDES, b)?;
            let dismissed = dismiss(&mut array[ib], today, format!("superseded by {a}"))?;
            edge || dismissed
        }
    };

    for idx in [ia, ib] {
        schema::validate(&toml_to_json(&array[idx]))
            .map_err(|e| e.into_tagged(schema::backlog_path().ok()))?;
    }

    if changed && let Some(root) = doc.as_table_mut() {
        root.insert(FIELD_LAST_UPDATED.to_string(), TomlValue::Datetime(today));
    }
    Ok(changed)
}

fn table_of<'a>(item: &'a mut TomlValue, field: &str) -> Result<&'a mut toml::Table> {
    item.as_table_mut()
        .ok_or_else(|| validation_err(format!("backlog row is not a table; cannot set `{field}`")))
}

fn append_related(item: &mut TomlValue, id: &str) -> Result<bool> {
    let table = table_of(item, FIELD_RELATED)?;
    let entry = table
        .entry(FIELD_RELATED.to_string())
        .or_insert_with(|| TomlValue::Array(Vec::new()));
    let array = entry.as_array_mut().ok_or_else(|| {
        validation_err(format!("backlog field `{FIELD_RELATED}` is not an array"))
    })?;
    if array
        .iter()
        .any(|v| v.as_str().is_some_and(|existing| existing == id))
    {
        return Ok(false);
    }
    array.push(TomlValue::String(id.to_string()));
    Ok(true)
}

/// Remove `id` from `related`, and the field with its last entry.
fn drop_related(item: &mut TomlValue, id: &str) -> Result<bool> {
    let table = table_of(item, FIELD_RELATED)?;
    let Some(array) = table
        .get_mut(FIELD_RELATED)
        .and_then(TomlValue::as_array_mut)
    else {
        return Ok(false);
    };
    let before = array.len();
    array.retain(|held| held.as_str() != Some(id));
    let (changed, emptied) = (array.len() != before, array.is_empty());
    if changed && emptied {
        table.remove(FIELD_RELATED);
    }
    Ok(changed)
}

fn clear_edge(item: &mut TomlValue, field: &'static str, target: &str) -> Result<bool> {
    let table = table_of(item, field)?;
    if table.get(field).and_then(TomlValue::as_str) != Some(target) {
        return Ok(false);
    }
    table.remove(field);
    Ok(true)
}

fn set_edge(item: &mut TomlValue, field: &'static str, target: &str) -> Result<bool> {
    let table = table_of(item, field)?;
    if table.get(field).and_then(TomlValue::as_str) == Some(target) {
        return Ok(false);
    }
    table.insert(field.to_string(), TomlValue::String(target.to_string()));
    Ok(true)
}

/// An already-dismissed row keeps the date and reason it was dismissed with:
/// the first dismissal is the one that carries the context.
///
/// Clearing through `schema::clear_for_transition` is what lets an edge
/// dismiss a `promoted` or `resolved` row: `schema::validate` refuses a row
/// still carrying another status's date or companion. A promoted row keeps
/// its claim.
fn dismiss(item: &mut TomlValue, today: Datetime, reason: String) -> Result<bool> {
    let table = table_of(item, FIELD_STATUS)?;
    if table.get(FIELD_STATUS).and_then(TomlValue::as_str) == Some(STATUS_DISMISSED) {
        return Ok(false);
    }
    schema::clear_for_transition(table, STATUS_DISMISSED);
    table.insert(
        FIELD_STATUS.to_string(),
        TomlValue::String(STATUS_DISMISSED.to_string()),
    );
    table.insert(FIELD_DISMISSED.to_string(), TomlValue::Datetime(today));
    table.insert(FIELD_DISMISS_REASON.to_string(), TomlValue::String(reason));
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::with_root;
    use std::fs;

    const STORE: &str = r#"schema_version = 1
last_updated = 2026-08-01

[[backlog]]
id = "B-a1b2c3d4"
summary = "readiness probe flakes"
status = "open"

[[backlog]]
id = "B-7f0e2d91"
summary = "readiness gate races the prompt write"
status = "open"

[[compacted]]
id = "B-0000dead"
summary = "aged out"
status = "resolved"
"#;

    fn today() -> Datetime {
        "2026-09-02".parse().unwrap()
    }

    fn doc() -> TomlValue {
        toml::from_str(STORE).unwrap()
    }

    fn row<'a>(doc: &'a TomlValue, id: &str) -> &'a TomlValue {
        items_array(doc, ARRAY_BACKLOG)
            .iter()
            .find(|item| item.get(FIELD_ID).and_then(TomlValue::as_str) == Some(id))
            .unwrap()
    }

    fn related(doc: &TomlValue, id: &str) -> Vec<String> {
        row(doc, id)
            .get(FIELD_RELATED)
            .and_then(TomlValue::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn status(doc: &TomlValue, id: &str) -> String {
        row(doc, id)
            .get(FIELD_STATUS)
            .and_then(TomlValue::as_str)
            .unwrap_or_default()
            .to_string()
    }

    fn kind_of(err: &anyhow::Error) -> &'static str {
        err.downcast_ref::<crate::errors::TaggedError>()
            .map_or("other", |tagged| tagged.kind.as_str())
    }

    #[test]
    fn relates_to_writes_both_directions() {
        let mut d = doc();
        assert!(
            apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::RelatesTo,
                today()
            )
            .unwrap()
        );
        assert_eq!(related(&d, "B-a1b2c3d4"), vec!["B-7f0e2d91".to_string()]);
        assert_eq!(related(&d, "B-7f0e2d91"), vec!["B-a1b2c3d4".to_string()]);
        assert_eq!(status(&d, "B-a1b2c3d4"), "open");
        assert_eq!(
            d.get(FIELD_LAST_UPDATED).unwrap().as_datetime().unwrap(),
            &today()
        );
    }

    #[test]
    fn relates_to_is_idempotent() {
        let mut d = doc();
        apply_relation(
            &mut d,
            "B-a1b2c3d4",
            "B-7f0e2d91",
            RelationKind::RelatesTo,
            today(),
        )
        .unwrap();
        let before = toml::to_string(&d).unwrap();
        assert!(
            !apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::RelatesTo,
                today()
            )
            .unwrap()
        );
        assert_eq!(toml::to_string(&d).unwrap(), before);
        assert_eq!(related(&d, "B-a1b2c3d4").len(), 1);
    }

    #[test]
    fn duplicates_dismisses_the_subject_and_validates() {
        let mut d = doc();
        assert!(
            apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::Duplicates,
                today()
            )
            .unwrap()
        );
        let subject = row(&d, "B-a1b2c3d4");
        assert_eq!(
            subject.get(FIELD_DUPLICATE_OF).unwrap().as_str(),
            Some("B-7f0e2d91")
        );
        assert_eq!(status(&d, "B-a1b2c3d4"), STATUS_DISMISSED);
        assert_eq!(
            subject.get(FIELD_DISMISS_REASON).unwrap().as_str(),
            Some("duplicate of B-7f0e2d91")
        );
        assert_eq!(
            subject.get(FIELD_DISMISSED).unwrap().as_datetime(),
            Some(&today())
        );
        assert_eq!(schema::validate(&toml_to_json(subject)), Ok(()));
        assert_eq!(status(&d, "B-7f0e2d91"), "open");
    }

    #[test]
    fn duplicates_keeps_an_earlier_dismissal() {
        let mut d = doc();
        apply_relation(
            &mut d,
            "B-a1b2c3d4",
            "B-7f0e2d91",
            RelationKind::Duplicates,
            today(),
        )
        .unwrap();
        let later: Datetime = "2026-10-05".parse().unwrap();
        assert!(
            !apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::Duplicates,
                later
            )
            .unwrap()
        );
        assert_eq!(
            row(&d, "B-a1b2c3d4")
                .get(FIELD_DISMISSED)
                .unwrap()
                .as_datetime(),
            Some(&today())
        );
    }

    #[test]
    fn duplicates_clears_the_terminal_cluster_it_replaces() {
        let mut d: TomlValue = toml::from_str(
            r#"schema_version = 1

[[backlog]]
id = "B-a1b2c3d4"
summary = "fixed once, then found to be a duplicate"
status = "resolved"
resolved = 2026-08-01
resolution = "fixed in abc123"

[[backlog]]
id = "B-7f0e2d91"
summary = "the original"
status = "open"
"#,
        )
        .unwrap();
        assert!(
            apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::Duplicates,
                today()
            )
            .unwrap()
        );
        let subject = row(&d, "B-a1b2c3d4");
        assert_eq!(subject.get(schema::FIELD_RESOLVED), None);
        assert_eq!(subject.get(schema::FIELD_RESOLUTION), None);
        assert_eq!(status(&d, "B-a1b2c3d4"), STATUS_DISMISSED);
        assert_eq!(schema::validate(&toml_to_json(subject)), Ok(()));
    }

    #[test]
    fn duplicates_keeps_the_claim_of_a_promoted_row() {
        let mut d: TomlValue = toml::from_str(
            r#"schema_version = 1

[[backlog]]
id = "B-a1b2c3d4"
summary = "sent to a flow, then found to be a duplicate"
status = "promoted"
promoted = 2026-08-01
promoted_to = "some-flow"

[[backlog]]
id = "B-7f0e2d91"
summary = "the original"
status = "open"
"#,
        )
        .unwrap();
        assert!(
            apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::Duplicates,
                today()
            )
            .unwrap()
        );
        let subject = row(&d, "B-a1b2c3d4");
        assert_eq!(status(&d, "B-a1b2c3d4"), STATUS_DISMISSED);
        assert_eq!(
            subject
                .get(schema::FIELD_PROMOTED_TO)
                .and_then(TomlValue::as_str),
            Some("some-flow")
        );
        assert!(subject.get(schema::FIELD_PROMOTED).is_some());
        assert_eq!(schema::validate(&toml_to_json(subject)), Ok(()));
    }

    #[test]
    fn supersedes_dismisses_the_object_not_the_subject() {
        let mut d = doc();
        assert!(
            apply_relation(
                &mut d,
                "B-a1b2c3d4",
                "B-7f0e2d91",
                RelationKind::Supersedes,
                today()
            )
            .unwrap()
        );
        assert_eq!(status(&d, "B-a1b2c3d4"), "open");
        assert_eq!(status(&d, "B-7f0e2d91"), STATUS_DISMISSED);
        let object = row(&d, "B-7f0e2d91");
        assert_eq!(
            object.get(FIELD_DISMISS_REASON).unwrap().as_str(),
            Some("superseded by B-a1b2c3d4")
        );
        assert_eq!(schema::validate(&toml_to_json(object)), Ok(()));
        assert_eq!(
            row(&d, "B-a1b2c3d4")
                .get(FIELD_SUPERSEDES)
                .unwrap()
                .as_str(),
            Some("B-7f0e2d91")
        );
    }

    const A: &str = "B-a1b2c3d4";
    const B: &str = "B-7f0e2d91";
    const C: &str = "B-cccccccc";

    fn three() -> TomlValue {
        let third =
            format!("\n[[backlog]]\nid = \"{C}\"\nsummary = \"third\"\nstatus = \"open\"\n");
        toml::from_str(&format!("{STORE}{third}")).unwrap()
    }

    fn held(doc: &TomlValue, id: &str, field: &str) -> Option<String> {
        row(doc, id)
            .get(field)
            .and_then(TomlValue::as_str)
            .map(str::to_string)
    }

    #[test]
    fn an_edge_back_onto_the_item_that_dismissed_its_survivor_is_refused() {
        use RelationKind::{Duplicates, Supersedes};
        // Each pair of edges would dismiss one item and then the other.
        for (first, second) in [
            ((A, B, Duplicates), (B, A, Duplicates)),
            ((A, B, Supersedes), (B, A, Supersedes)),
            ((A, B, Duplicates), (A, B, Supersedes)),
            ((A, B, Supersedes), (A, B, Duplicates)),
        ] {
            let mut d = doc();
            apply_relation(&mut d, first.0, first.1, first.2, today()).unwrap();
            let before = toml::to_string(&d).unwrap();
            let dismissed = [A, B]
                .into_iter()
                .find(|id| status(&d, id) == STATUS_DISMISSED)
                .unwrap();
            let err = apply_relation(&mut d, second.0, second.1, second.2, today()).unwrap_err();
            assert_eq!(kind_of(&err), "validation", "{first:?} then {second:?}");
            let msg = format!("{err:#}");
            assert!(
                msg.contains(&format!("triage {dismissed} --reopen")),
                "{msg}"
            );
            assert_eq!(toml::to_string(&d).unwrap(), before);
        }
    }

    fn dismissed_chain(rows: &[(&str, &str, &str)]) -> TomlValue {
        let rows: String = rows
            .iter()
            .map(|(id, status, edge)| {
                let dismissal = if *status == STATUS_DISMISSED {
                    "dismissed = 2026-08-01\ndismiss_reason = \"stood for\"\n"
                } else {
                    ""
                };
                format!(
                    "\n[[backlog]]\nid = \"{id}\"\nsummary = \"{id}\"\n\
                     status = \"{status}\"\n{dismissal}{edge}\n"
                )
            })
            .collect();
        toml::from_str(&format!("schema_version = 1\n{rows}")).unwrap()
    }

    #[test]
    fn a_stored_circle_or_a_missing_id_ends_the_walk() {
        const D: &str = "B-dddddddd";
        let to = |id: &str| format!("duplicate_of = \"{id}\"");
        for a_points_to in [B, "B-0000dead"] {
            let mut d = dismissed_chain(&[
                (A, STATUS_DISMISSED, &to(a_points_to)),
                (B, STATUS_DISMISSED, &to(C)),
                (C, STATUS_DISMISSED, &to(A)),
                (D, "open", ""),
            ]);
            assert!(apply_relation(&mut d, D, A, RelationKind::Duplicates, today()).unwrap());
            assert_eq!(status(&d, D), STATUS_DISMISSED);
        }
    }

    #[test]
    fn a_live_stand_in_beside_the_chain_allows_the_edge() {
        let supersedes = format!("supersedes = \"{A}\"");
        let duplicate = format!("duplicate_of = \"{B}\"");
        for (other, refused) in [("open", false), (STATUS_DISMISSED, true)] {
            let mut d = dismissed_chain(&[
                (A, STATUS_DISMISSED, &duplicate),
                (B, STATUS_DISMISSED, &format!("duplicate_of = \"{C}\"")),
                (C, "open", ""),
                ("B-dddddddd", other, &supersedes),
            ]);
            let result = apply_relation(&mut d, C, A, RelationKind::Duplicates, today());
            assert_eq!(result.is_err(), refused, "other stand-in {other}");
        }
    }

    #[test]
    fn a_second_edge_never_overwrites_the_first() {
        for (relation, field, says) in [
            (
                RelationKind::Supersedes,
                FIELD_SUPERSEDES,
                format!("relate {C} --to {A} --as duplicates"),
            ),
            (
                RelationKind::Duplicates,
                FIELD_DUPLICATE_OF,
                format!("relate {A} --to {B} --as duplicates --remove"),
            ),
        ] {
            let mut d = three();
            apply_relation(&mut d, A, B, relation, today()).unwrap();
            let before = toml::to_string(&d).unwrap();
            let err = apply_relation(&mut d, A, C, relation, today()).unwrap_err();
            assert_eq!(kind_of(&err), "validation");
            assert!(format!("{err:#}").contains(&says), "{err:#}");
            assert_eq!(toml::to_string(&d).unwrap(), before);
            assert_eq!(held(&d, A, field).as_deref(), Some(B));
            assert!(!apply_relation(&mut d, A, B, relation, today()).unwrap());
        }
    }

    #[test]
    fn removing_an_edge_takes_it_off_and_moves_no_status() {
        for relation in [
            RelationKind::RelatesTo,
            RelationKind::Duplicates,
            RelationKind::Supersedes,
        ] {
            let mut d = three();
            apply_relation(&mut d, A, B, relation, today()).unwrap();
            let statuses = [A, B].map(|id| status(&d, id));
            assert!(
                !remove_relation(&mut d, A, C, relation, today()).unwrap(),
                "an edge to another item is not this one"
            );
            assert!(remove_relation(&mut d, A, B, relation, today()).unwrap());
            for id in [A, B] {
                for field in schema::RELATION_FIELDS {
                    assert_eq!(row(&d, id).get(field), None, "{relation:?} {id}");
                }
            }
            assert_eq!([A, B].map(|id| status(&d, id)), statuses);
            assert!(!remove_relation(&mut d, A, B, relation, today()).unwrap());
        }
    }

    #[test]
    fn an_edge_to_an_item_that_is_gone_can_be_removed() {
        let mut d: TomlValue = toml::from_str(&STORE.replacen(
            "status = \"open\"\n",
            "status = \"open\"\nrelated = [\"B-0000dead\", \"B-7f0e2d91\"]\n\
             supersedes = \"B-deadbeef\"\n",
            1,
        ))
        .unwrap();
        let relates = RelationKind::RelatesTo;
        assert!(remove_relation(&mut d, A, "B-0000dead", relates, today()).unwrap());
        assert_eq!(related(&d, A), [B]);
        let supersedes = RelationKind::Supersedes;
        assert!(remove_relation(&mut d, A, "B-deadbeef", supersedes, today()).unwrap());
        assert_eq!(held(&d, A, FIELD_SUPERSEDES), None);

        let err = remove_relation(&mut d, "B-0000dead", A, relates, today()).unwrap_err();
        assert_eq!(kind_of(&err), "not_found");
    }

    #[test]
    fn a_self_edge_is_a_validation_error() {
        let mut d = doc();
        let err = apply_relation(
            &mut d,
            "B-a1b2c3d4",
            "B-a1b2c3d4",
            RelationKind::RelatesTo,
            today(),
        )
        .unwrap_err();
        assert_eq!(kind_of(&err), "validation");
        assert_eq!(
            toml::to_string(&d).unwrap(),
            toml::to_string(&doc()).unwrap()
        );
    }

    #[test]
    fn an_unknown_or_compacted_id_is_not_found() {
        for (a, b) in [
            ("B-deadbeef", "B-7f0e2d91"),
            ("B-a1b2c3d4", "B-deadbeef"),
            // A compacted row is not a write target.
            ("B-a1b2c3d4", "B-0000dead"),
        ] {
            let mut d = doc();
            let err = apply_relation(&mut d, a, b, RelationKind::RelatesTo, today()).unwrap_err();
            assert_eq!(kind_of(&err), "not_found", "{a} -> {b}");
            assert_eq!(
                toml::to_string(&d).unwrap(),
                toml::to_string(&doc()).unwrap(),
                "{a} -> {b}"
            );
        }
    }

    fn args() -> WriteIntegrityArgs {
        WriteIntegrityArgs {
            allow_outside: false,
            no_write_integrity: false,
            verify_integrity: false,
            strict_integrity: false,
            no_create: false,
        }
    }

    #[test]
    fn dispatch_is_byte_stable_on_a_re_run_and_leaves_evidence_alone() {
        let (first, second, evidence, err_bytes, before_err) = with_root(|root| {
            let store = root.join(".claude").join("backlog.toml");
            fs::write(&store, STORE).unwrap();
            let evidence_dir = root
                .join(".claude")
                .join("backlog-evidence")
                .join("B-a1b2c3d4");
            fs::create_dir_all(&evidence_dir).unwrap();
            fs::write(evidence_dir.join(".evidence"), "B-a1b2c3d4  probe\n").unwrap();
            fs::write(evidence_dir.join("run.log"), b"trace").unwrap();

            dispatch(
                "B-a1b2c3d4".to_string(),
                "B-7f0e2d91".to_string(),
                RelationKind::Duplicates,
                false,
                args(),
            )
            .unwrap();
            let first = fs::read(&store).unwrap();
            dispatch(
                "B-a1b2c3d4".to_string(),
                "B-7f0e2d91".to_string(),
                RelationKind::Duplicates,
                false,
                args(),
            )
            .unwrap();
            let second = fs::read(&store).unwrap();

            let evidence = super::super::evidence::list_dir(&evidence_dir).unwrap();

            let before_err = fs::read(&store).unwrap();
            let err = dispatch(
                "B-a1b2c3d4".to_string(),
                "B-deadbeef".to_string(),
                RelationKind::RelatesTo,
                false,
                args(),
            )
            .unwrap_err();
            (
                first,
                second,
                evidence,
                fs::read(&store).unwrap(),
                (before_err, kind_of(&err)),
            )
        });

        assert_eq!(first, second, "a re-run must rewrite identical bytes");
        assert!(String::from_utf8_lossy(&first).contains("duplicate of B-7f0e2d91"));
        assert_eq!(evidence, Some(vec![("run.log".to_string(), 5)]));
        let (before, kind) = before_err;
        assert_eq!(kind, "not_found");
        assert_eq!(before, err_bytes, "a rejected relate writes nothing");
    }
}
