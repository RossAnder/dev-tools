//! `backlog edit` — in-place correction of what a capture says and how it is
//! sorted.
//!
//! The content fields are the ones `fields` gives to [`Writer::Edit`]; every
//! other field is owned by another verb, or minted, and is refused with the
//! verb that owns it. An item keeps its id for life: correcting `summary` or
//! `area` adds the new wording's fingerprint beside the earlier ones, so each
//! wording still finds the item.
//!
//! `apply_edits` works on a clone and swaps it in only when every edited row
//! and the whole document validate, so a failure leaves the caller's document
//! untouched.
//!
//! [`Writer::Edit`]: super::fields::Writer::Edit

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use super::add::{CONTEXT_ADVISORY, field_advisory, preview_doc, settle_kind};
use super::fields::{self, Content, Given, content_fields};
use super::ids;
use super::schema::{
    self, ARRAY_BACKLOG, ARRAY_COMPACTED, FIELD_AREA, FIELD_BASE_SHA, FIELD_CONTEXT,
    FIELD_EVIDENCE, FIELD_FINGERPRINTS, FIELD_FLOW, FIELD_ID, FIELD_KIND, FIELD_LAST_UPDATED,
    FIELD_NEED, FIELD_ORIGIN, FIELD_SUMMARY, FIELD_TAGS, FIELD_TIER, FIELD_WAITS_ON, NEED_WAITING,
};
use crate::cli::WriteIntegrityArgs;
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::io::{
    advise, items_array, items_array_mut, read_ndjson_source, relativise, repo_or_cwd_root,
};
use crate::items::{parse_ndjson_batch, row_err, row_strings};
use crate::output::{Rows, print_rows_compact};

const ROW_ADD_TAGS: &str = "add_tags";
const ROW_REMOVE_TAGS: &str = "remove_tags";
const ROW_ADD_EVIDENCE: &str = "add_evidence";

/// `--ndjson` row keys that amend a stored list rather than replace it, the
/// batch spelling of `--add-tag`, `--remove-tag` and `--add-evidence`.
const ADDITIVE_ROW_KEYS: &[&str] = &[ROW_ADD_TAGS, ROW_REMOVE_TAGS, ROW_ADD_EVIDENCE];

/// Additions to and removals from one list field, removals applied last.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Amend {
    add: Vec<String>,
    remove: Vec<String>,
}

/// One row's edits. A list field's replacement is applied before its
/// amendments.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Edit {
    id: String,
    content: Content,
    amend: BTreeMap<&'static str, Amend>,
    /// One line per retired or unknown spelling the caller used.
    respelled: Vec<String>,
}

impl Edit {
    fn new(
        id: String,
        mut content: Content,
        add_tags: Vec<String>,
        remove_tags: Vec<String>,
        add_evidence: Vec<String>,
    ) -> Self {
        let mut amend = BTreeMap::new();
        for (field, change) in [
            (
                FIELD_TAGS,
                Amend {
                    add: add_tags,
                    remove: remove_tags,
                },
            ),
            (
                FIELD_EVIDENCE,
                Amend {
                    add: add_evidence,
                    remove: Vec::new(),
                },
            ),
        ] {
            if change != Amend::default() {
                amend.insert(field, change);
            }
        }

        let mut respelled = Vec::new();
        if let Some(given) = content.take(FIELD_KIND) {
            let raw = given.values().first().map_or("", String::as_str);
            let (kind, tag, advisory) = settle_kind(raw);
            respelled.extend(advisory);
            if let Some(tag) = tag {
                amend.entry(FIELD_TAGS).or_default().add.push(tag);
            }
            content.put(FIELD_KIND, Given::Text(kind));
        }
        if content.respelled {
            respelled.push(CONTEXT_ADVISORY.to_string());
        }
        Self {
            id,
            content,
            amend,
            respelled,
        }
    }

    fn changes_nothing(&self) -> bool {
        self.content.is_empty() && self.amend.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EditOutcome {
    pub(crate) id: String,
    pub(crate) changed: bool,
}

fn validation_err(msg: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, schema::backlog_path().ok(), msg)
}

/// An id absent from the live rows, worded to say so when it survives only in
/// `[[compacted]]`.
fn not_found(doc: &TomlValue, id: &str) -> anyhow::Error {
    let compacted = items_array(doc, ARRAY_COMPACTED)
        .iter()
        .any(|row| row.get(FIELD_ID).and_then(TomlValue::as_str) == Some(id));
    let msg = if compacted {
        format!(
            "backlog id \"{id}\" has been compacted; only live `[[{ARRAY_BACKLOG}]]` rows can be changed"
        )
    } else {
        format!("no backlog item with id \"{id}\"")
    };
    tagged_err(ErrorKind::NotFound, schema::backlog_path().ok(), msg)
}

/// The index of the live row `id` names.
pub(super) fn live_index(doc: &TomlValue, id: &str) -> Result<usize> {
    items_array(doc, ARRAY_BACKLOG)
        .iter()
        .position(|row| row.get(FIELD_ID).and_then(TomlValue::as_str) == Some(id))
        .ok_or_else(|| not_found(doc, id))
}

fn dedup_keep_order(values: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    values
        .into_iter()
        .filter(|v| seen.insert(v.clone()))
        .collect()
}

fn string_array(table: &toml::Table, field: &str) -> Result<Vec<String>> {
    match table.get(field) {
        None => Ok(Vec::new()),
        Some(TomlValue::Array(items)) => items
            .iter()
            .map(|v| {
                v.as_str().map(str::to_string).ok_or_else(|| {
                    validation_err(format!("backlog field `{field}` holds a non-string entry"))
                })
            })
            .collect(),
        Some(_) => Err(validation_err(format!(
            "backlog field `{field}` is not an array"
        ))),
    }
}

fn set_string_array(table: &mut toml::Table, field: &str, values: Vec<String>) {
    if values.is_empty() {
        table.remove(field);
    } else {
        table.insert(
            field.to_string(),
            TomlValue::Array(values.into_iter().map(TomlValue::String).collect()),
        );
    }
}

fn apply_to_row(row: &mut TomlValue, edit: &Edit) -> Result<()> {
    let table = row
        .as_table_mut()
        .ok_or_else(|| validation_err(format!("backlog item \"{}\" is not a table", edit.id)))?;
    for (name, given) in edit.content.iter() {
        match given {
            // Every row carries an `area`, empty when it has none.
            Given::Cleared if name == FIELD_AREA => {
                table.insert(name.to_string(), TomlValue::String(String::new()));
            }
            Given::Cleared => {
                table.remove(name);
            }
            Given::Text(text) => {
                table.insert(name.to_string(), TomlValue::String(text.clone()));
            }
            Given::List(entries) => {
                set_string_array(table, name, dedup_keep_order(entries.iter().cloned()));
            }
        }
    }
    for (name, amend) in &edit.amend {
        let held = string_array(table, name)?;
        let mut entries = dedup_keep_order(held.into_iter().chain(amend.add.iter().cloned()));
        entries.retain(|entry| !amend.remove.contains(entry));
        set_string_array(table, name, entries);
    }
    if edit.content.get(FIELD_NEED).is_some()
        && edit.content.get(FIELD_WAITS_ON).is_none()
        && table.get(FIELD_NEED).and_then(TomlValue::as_str) != Some(NEED_WAITING)
    {
        table.remove(FIELD_WAITS_ON);
    }
    Ok(())
}

/// Let the live row at `index`, item `id`, be found by this wording, refusing
/// one another item, live or compacted, is already known by.
pub(super) fn know_wording(
    doc: &mut TomlValue,
    index: usize,
    id: &str,
    area: &str,
    summary: &str,
) -> Result<()> {
    let fingerprint = ids::fingerprint(area, summary);
    let known = items_array(doc, ARRAY_BACKLOG)[index]
        .get(FIELD_FINGERPRINTS)
        .and_then(TomlValue::as_array)
        .into_iter()
        .flatten()
        .any(|held| held.as_str() == Some(fingerprint.as_str()));
    if known {
        return Ok(());
    }
    for (array, state) in [(ARRAY_BACKLOG, ""), (ARRAY_COMPACTED, "compacted ")] {
        if let Some(at) = ids::position_of(doc, array, &fingerprint) {
            let other = items_array(doc, array)[at]
                .get(FIELD_ID)
                .and_then(TomlValue::as_str)
                .unwrap_or_default();
            return Err(validation_err(format!(
                "{state}backlog item \"{other}\" already carries the `summary` and `area` \
                 given for \"{id}\" (fingerprint {fingerprint})"
            )));
        }
    }
    if let Some(table) = items_array_mut(doc, ARRAY_BACKLOG)?[index].as_table_mut() {
        let mut held = string_array(table, FIELD_FINGERPRINTS)?;
        held.push(fingerprint);
        set_string_array(table, FIELD_FINGERPRINTS, held);
    }
    Ok(())
}

/// Apply every edit to the live `backlog` rows and validate the result. An
/// unknown id, a duplicate id across edits, a wording another item holds, or
/// a row or document that fails validation returns `Err` with `doc` unchanged.
pub(crate) fn apply_edits(doc: &mut TomlValue, edits: &[Edit]) -> Result<Vec<EditOutcome>> {
    let mut seen = BTreeSet::new();
    for edit in edits {
        if !seen.insert(edit.id.as_str()) {
            return Err(validation_err(format!(
                "backlog id \"{}\" appears in more than one edit",
                edit.id
            )));
        }
    }

    let mut work = doc.clone();
    let mut outcomes = Vec::with_capacity(edits.len());
    for edit in edits {
        let index = live_index(&work, &edit.id)?;
        let row = &mut items_array_mut(&mut work, ARRAY_BACKLOG)?[index];
        let before = row.clone();
        apply_to_row(row, edit)?;
        schema::validate(&toml_to_json(row))
            .map_err(|e| e.into_tagged(schema::backlog_path().ok()))?;
        if [FIELD_SUMMARY, FIELD_AREA]
            .iter()
            .any(|field| edit.content.get(field).is_some())
        {
            let row = &items_array(&work, ARRAY_BACKLOG)[index];
            let [area, summary] = [FIELD_AREA, FIELD_SUMMARY].map(|field| {
                row.get(field)
                    .and_then(TomlValue::as_str)
                    .unwrap_or_default()
                    .to_string()
            });
            know_wording(&mut work, index, &edit.id, &area, &summary)?;
        }
        outcomes.push(EditOutcome {
            id: edit.id.clone(),
            changed: items_array(&work, ARRAY_BACKLOG)[index] != before,
        });
    }
    schema::validate_ids_unique(&work).map_err(|e| e.into_tagged(schema::backlog_path().ok()))?;

    *doc = work;
    Ok(outcomes)
}

/// Every row is checked before the store is locked. A key outside the content
/// fields is refused naming the owning verb; a row naming nothing to edit, or
/// an id an earlier row already named, is refused by line.
fn parse_edit_rows(text: &str) -> Result<Vec<Edit>> {
    let objects = parse_ndjson_batch(text)?;
    let mut first_line: BTreeMap<String, usize> = BTreeMap::new();
    let mut edits = Vec::with_capacity(objects.len());
    for (line, row) in objects {
        let mut content = Content::default();
        for (key, value) in &row {
            if key == FIELD_ID || ADDITIVE_ROW_KEYS.contains(&key.as_str()) {
                continue;
            }
            if let Some(refusal) = fields::refusal_for(key, ADDITIVE_ROW_KEYS) {
                return Err(row_err(line, refusal));
            }
            content
                .give_json(key, value)
                .map_err(|msg| row_err(line, msg))?;
        }
        let id = match row.get(FIELD_ID) {
            Some(JsonValue::String(s)) if !s.trim().is_empty() => s.clone(),
            _ => return Err(row_err(line, "needs a non-empty string `id`")),
        };
        if let Some(first) = first_line.get(&id) {
            return Err(row_err(
                line,
                format!("{id} is already named on line {first}; a batch names each id once"),
            ));
        }
        first_line.insert(id.clone(), line);
        let strings =
            |key: &str| row_strings(line, key, row.get(key)).map(Option::unwrap_or_default);
        let edit = Edit::new(
            id,
            content,
            strings(ROW_ADD_TAGS)?,
            strings(ROW_REMOVE_TAGS)?,
            strings(ROW_ADD_EVIDENCE)?,
        );
        if edit.changes_nothing() {
            return Err(row_err(line, nothing_to_edit(ADDITIVE_ROW_KEYS)));
        }
        edits.push(edit);
    }
    Ok(edits)
}

fn nothing_to_edit(also: &[&str]) -> String {
    let known: Vec<&str> = content_fields()
        .map(|field| field.name)
        .chain(also.iter().copied())
        .collect();
    format!("nothing to edit; give at least one of {}", known.join(", "))
}

/// The old names an edit used, then the publication advisories for every
/// value it writes, each led by its row's id. A removed entry publishes
/// nothing, so it is not scanned.
fn edit_advisories(edits: &[Edit]) -> Vec<String> {
    let mut out = Vec::new();
    for edit in edits {
        let written = edit
            .content
            .iter()
            .flat_map(|(name, given)| given.values().iter().map(move |value| (name, value)));
        let added = edit
            .amend
            .iter()
            .flat_map(|(name, amend)| amend.add.iter().map(move |value| (*name, value)));
        let published = written
            .chain(added)
            .filter(|(name, _)| fields::field(name).is_some_and(|field| field.scanned))
            .filter_map(|(name, value)| field_advisory(name, value));
        out.extend(
            edit.respelled
                .iter()
                .cloned()
                .chain(published)
                .map(|line| format!("{}: {line}", edit.id)),
        );
    }
    out
}

/// Apply the edits under one lock and write only when a row changed,
/// stamping `last_updated` with it. Advisories are carried in the envelope
/// as well as on stderr, as `backlog add` carries them.
fn run_edits(edits: &[Edit], dry_run: bool, integrity: &WriteIntegrityArgs) -> Result<()> {
    let path = schema::backlog_path()?;
    let today = crate::time::today_toml_date()?;
    let advisories = edit_advisories(edits);
    for advisory in &advisories {
        advise!("tomlctl: {advisory}");
    }
    let mut write = None;
    let outcomes = if dry_run {
        apply_edits(&mut preview_doc(&path, integrity)?, edits)?
    } else {
        let mut outcomes = None;
        write = Some(schema::mutate_store(&path, integrity, |doc| {
            let result = apply_edits(doc, edits)?;
            let changed = result.iter().any(|o| o.changed);
            if changed && let Some(root) = doc.as_table_mut() {
                root.insert(FIELD_LAST_UPDATED.to_string(), TomlValue::Datetime(today));
            }
            outcomes = Some(result);
            Ok(changed)
        })?);
        outcomes.expect("the closure runs on every success path")
    };

    let rows: Vec<JsonValue> = outcomes
        .iter()
        .map(|o| json!({"id": o.id, "changed": o.changed}))
        .collect();
    let mut out = json!({
        "ok": true,
        "path": relativise(&repo_or_cwd_root()?, &path),
        "rows": rows,
        "advisories": advisories,
    });
    if dry_run {
        out["dry_run"] = json!(true);
    }
    if let Some(write) = write {
        write.report_into(&mut out);
    }
    print_rows_compact(&out, Rows::Field("rows"))
}

/// The flag form: one id and the fields its flags name.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dispatch(
    id: Option<String>,
    context: Option<String>,
    tags: Option<Vec<String>>,
    add_tags: Vec<String>,
    remove_tags: Vec<String>,
    evidence: Option<Vec<String>>,
    add_evidence: Vec<String>,
    origin: Option<String>,
    flow: Option<String>,
    base_sha: Option<String>,
    tier: Option<Option<String>>,
    set: Vec<String>,
    set_file: Vec<String>,
    clear: Vec<String>,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let id = id
        .ok_or_else(|| tagged_arg_err(ErrorKind::Validation, "id", "`backlog edit` needs an id"))?;
    let content = Content::from_flags(
        [
            (FIELD_CONTEXT, context.map(Given::Text)),
            (FIELD_TAGS, tags.map(Given::List)),
            (FIELD_EVIDENCE, evidence.map(Given::List)),
            (FIELD_ORIGIN, origin.map(Given::Text)),
            (FIELD_FLOW, flow.map(Given::Text)),
            (FIELD_BASE_SHA, base_sha.map(Given::Text)),
            (
                FIELD_TIER,
                tier.map(|tier| tier.map_or(Given::Cleared, Given::Text)),
            ),
        ],
        set,
        set_file,
        &clear,
    )?;
    let edit = Edit::new(id, content, add_tags, remove_tags, add_evidence);
    if edit.changes_nothing() {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "id",
            nothing_to_edit(&[]),
        ));
    }
    run_edits(&[edit], dry_run, &integrity)
}

/// `backlog edit --ndjson`: every row is parsed and checked before the store
/// is locked.
pub(crate) fn dispatch_batch(
    src: &str,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let edits = parse_edit_rows(&read_ndjson_source(src)?)?;
    run_edits(&edits, dry_run, &integrity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backlog::schema::FIELD_PROBLEM;

    fn doc() -> TomlValue {
        let mut doc: TomlValue = toml::from_str(
            r#"
[[backlog]]
id = "B-00000001"
summary = "first"
area = "src"
status = "open"
tags = ["a", "b"]
evidence = ["x.log"]

[[backlog]]
id = "B-00000002"
summary = "second"
area = ""
status = "open"

[[compacted]]
id = "B-00000003"
summary = "aged out"
area = ""
status = "resolved"
"#,
        )
        .unwrap();
        for array in [ARRAY_BACKLOG, ARRAY_COMPACTED] {
            for row in items_array_mut(&mut doc, array).unwrap() {
                let fingerprint = ids::fingerprint(
                    row[FIELD_AREA].as_str().unwrap(),
                    row[FIELD_SUMMARY].as_str().unwrap(),
                );
                set_string_array(
                    row.as_table_mut().unwrap(),
                    FIELD_FINGERPRINTS,
                    vec![fingerprint],
                );
            }
        }
        doc
    }

    /// The edit one `--ndjson` row asks for.
    fn edit(row: JsonValue) -> Edit {
        parse_edit_rows(&row.to_string()).unwrap().remove(0)
    }

    fn apply(doc: &mut TomlValue, row: JsonValue) -> bool {
        apply_edits(doc, &[edit(row)]).unwrap()[0].changed
    }

    fn row<'a>(doc: &'a TomlValue, id: &str) -> &'a TomlValue {
        items_array(doc, ARRAY_BACKLOG)
            .iter()
            .find(|r| r.get(FIELD_ID).and_then(TomlValue::as_str) == Some(id))
            .unwrap()
    }

    fn text<'a>(doc: &'a TomlValue, id: &str, field: &str) -> Option<&'a str> {
        row(doc, id).get(field).map(|v| v.as_str().unwrap())
    }

    fn strs(doc: &TomlValue, id: &str, field: &str) -> Vec<String> {
        string_array(row(doc, id).as_table().unwrap(), field).unwrap()
    }

    #[test]
    fn text_fields_are_set_and_blank_or_null_clears_them() {
        let names = [
            "problem",
            "proposal",
            "value",
            "settled_by",
            "origin",
            "flow",
            "base_sha",
            "tier",
        ];
        for name in names {
            let mut d = doc();
            assert!(apply(&mut d, json!({"id": "B-00000002", name: "lite"})));
            assert_eq!(text(&d, "B-00000002", name), Some("lite"));
            for cleared in [json!(null), json!(" ")] {
                let mut d = d.clone();
                assert!(apply(&mut d, json!({"id": "B-00000002", name: cleared})));
                assert_eq!(text(&d, "B-00000002", name), None, "{name}");
            }
        }
    }

    #[test]
    fn a_batch_row_takes_context_as_problem_but_not_both() {
        let one = edit(json!({"id": "B-00000001", "context": "why"}));
        assert_eq!(
            one.content.get(FIELD_PROBLEM),
            Some(&Given::Text("why".into()))
        );
        assert!(edit_advisories(&[one])[0].contains("`problem`"));

        let err = parse_edit_rows("{\"id\":\"B-00000001\",\"context\":\"a\",\"problem\":\"b\"}\n")
            .unwrap_err();
        assert!(err.to_string().contains("old name"), "{err}");
    }

    #[test]
    fn lists_replace_then_add_then_remove_keeping_order_without_duplicates() {
        let mut d = doc();
        apply(
            &mut d,
            json!({"id": "B-00000001", "add_tags": ["c", "a", "d"], "remove_tags": ["b"],
                   "add_evidence": ["y.log", "x.log"]}),
        );
        assert_eq!(strs(&d, "B-00000001", FIELD_TAGS), ["a", "c", "d"]);
        assert_eq!(strs(&d, "B-00000001", FIELD_EVIDENCE), ["x.log", "y.log"]);

        apply(
            &mut d,
            json!({"id": "B-00000001", "tags": ["z", "y", "z"], "add_tags": ["w"],
                   "evidence": ["only.log"]}),
        );
        assert_eq!(strs(&d, "B-00000001", FIELD_TAGS), ["z", "y", "w"]);
        assert_eq!(strs(&d, "B-00000001", FIELD_EVIDENCE), ["only.log"]);

        apply(
            &mut d,
            json!({"id": "B-00000001", "remove_tags": ["z", "y", "w"], "evidence": []}),
        );
        assert!(row(&d, "B-00000001").get(FIELD_TAGS).is_none());
        assert!(row(&d, "B-00000001").get(FIELD_EVIDENCE).is_none());
    }

    #[test]
    fn an_edit_that_changes_no_value_reports_changed_false() {
        let mut d = doc();
        assert!(!apply(
            &mut d,
            json!({"id": "B-00000001", "add_tags": ["a"], "summary": "first"})
        ));
    }

    #[test]
    fn a_corrected_wording_is_added_to_the_ones_the_row_is_known_by() {
        let mut d = doc();
        let birth = ids::fingerprint("src", "first");
        apply(&mut d, json!({"id": "B-00000001", "summary": "better"}));
        apply(&mut d, json!({"id": "B-00000001", "area": null}));
        let known = [
            birth.clone(),
            ids::fingerprint("src", "better"),
            ids::fingerprint("", "better"),
        ];
        assert_eq!(strs(&d, "B-00000001", FIELD_FINGERPRINTS), known);
        assert_eq!(text(&d, "B-00000001", FIELD_AREA), Some(""));

        // Returning to a held wording, or only re-punctuating, adds nothing.
        apply(
            &mut d,
            json!({"id": "B-00000001", "area": "src", "summary": "First!"}),
        );
        assert_eq!(strs(&d, "B-00000001", FIELD_FINGERPRINTS), known);
    }

    #[test]
    fn a_wording_held_by_a_live_or_compacted_row_is_refused_by_its_id() {
        for (wording, holder) in [("second", "B-00000002"), ("aged out", "B-00000003")] {
            let mut d = doc();
            let before = d.clone();
            let row = json!({"id": "B-00000001", "area": "", "summary": wording});
            let err = apply_edits(&mut d, &[edit(row)]).unwrap_err();
            assert!(err.to_string().contains(holder), "{err}");
            assert_eq!(d, before);
        }
    }

    #[test]
    fn a_blank_summary_is_refused() {
        for blank in [json!(null), json!("  ")] {
            let row = json!({"id": "B-00000001", "summary": blank});
            let err = apply_edits(&mut doc(), &[edit(row)]).unwrap_err();
            assert!(err.to_string().contains("`summary`"), "{err}");
        }
    }

    #[test]
    fn a_kind_is_settled_as_a_capture_settles_it() {
        let mut d = doc();
        let old = edit(json!({"id": "B-00000001", "kind": "flaky-test"}));
        assert!(
            edit_advisories(std::slice::from_ref(&old))[0].contains("now `defect`"),
            "{old:?}"
        );
        apply_edits(&mut d, &[old]).unwrap();
        assert_eq!(text(&d, "B-00000001", FIELD_KIND), Some("defect"));
        assert_eq!(strs(&d, "B-00000001", FIELD_TAGS), ["a", "b", "flaky-test"]);

        apply(&mut d, json!({"id": "B-00000001", "kind": null}));
        assert_eq!(text(&d, "B-00000001", FIELD_KIND), Some("unsorted"));
        assert_eq!(
            strs(&d, "B-00000001", FIELD_FINGERPRINTS),
            [ids::fingerprint("src", "first")]
        );
    }

    #[test]
    fn leaving_waiting_clears_what_it_waited_for() {
        for need in [json!("ready"), json!(null)] {
            let mut d = doc();
            apply(
                &mut d,
                json!({"id": "B-00000001", "need": "waiting", "waits_on": "a release"}),
            );
            apply(&mut d, json!({"id": "B-00000001", "waits_on": "a fix"}));
            assert_eq!(text(&d, "B-00000001", FIELD_WAITS_ON), Some("a fix"));
            apply(&mut d, json!({"id": "B-00000001", "need": need}));
            assert_eq!(text(&d, "B-00000001", FIELD_WAITS_ON), None);
        }
        for row in [
            json!({"id": "B-00000001", "need": "waiting"}),
            json!({"id": "B-00000001", "waits_on": "a fix"}),
            json!({"id": "B-00000001", "need": "ready", "waits_on": "a fix"}),
        ] {
            let err = apply_edits(&mut doc(), &[edit(row)]).unwrap_err();
            assert!(err.to_string().contains("`waits_on`"), "{err}");
        }
    }

    #[test]
    fn unknown_id_is_an_error_naming_it() {
        let row = json!({"id": "B-deadbeef", "origin": "review"});
        let err = apply_edits(&mut doc(), &[edit(row)]).unwrap_err();
        assert!(err.to_string().contains("B-deadbeef"), "{err}");
    }

    #[test]
    fn duplicate_id_across_edits_is_refused() {
        let twice = [0, 1].map(|_| edit(json!({"id": "B-00000001", "origin": "review"})));
        let err = apply_edits(&mut doc(), &twice).unwrap_err();
        assert!(err.to_string().contains("more than one edit"), "{err}");
    }

    #[test]
    fn failure_leaves_the_document_untouched() {
        let mut d: TomlValue = toml::from_str(
            r#"
[[backlog]]
id = "B-00000001"
summary = "first"
status = "open"

[[backlog]]
id = "B-00000002"
summary = "second"
status = "bogus"
"#,
        )
        .unwrap();
        let before = d.clone();
        let edits =
            ["B-00000001", "B-00000002"].map(|id| edit(json!({"id": id, "problem": "changed"})));
        let err = apply_edits(&mut d, &edits).unwrap_err();
        assert!(err.to_string().contains("bogus"), "{err}");
        assert_eq!(d, before);
    }

    #[test]
    fn a_word_outside_its_vocabulary_is_refused() {
        for name in [FIELD_TIER, FIELD_NEED] {
            let row = json!({"id": "B-00000001", name: "nope"});
            let err = apply_edits(&mut doc(), &[edit(row)]).unwrap_err();
            assert!(err.to_string().contains(name), "{err}");
        }
    }

    #[test]
    fn a_field_another_verb_owns_is_refused_by_line() {
        let err = parse_edit_rows("{\"id\":\"B-00000001\",\"focus\":2}\n").unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.starts_with("line 1: ") && msg.contains("`backlog focus`"),
            "{msg}"
        );
    }

    #[test]
    fn an_unknown_batch_row_key_lists_the_additive_keys() {
        let err = parse_edit_rows("{\"id\":\"B-00000001\",\"add_tag\":[\"x\"]}\n").unwrap_err();
        let msg = err.to_string();
        assert!(msg.starts_with("line 1: `add_tag`"), "{msg}");
        assert!(msg.contains("add_tags, remove_tags, add_evidence"), "{msg}");
    }

    #[test]
    fn the_store_guard_names_every_content_field() {
        let path = std::path::Path::new(".claude/backlog.toml");
        let message = crate::store_guard::refuse_owned_store(path, false)
            .unwrap_err()
            .to_string();
        for field in content_fields() {
            assert!(message.contains(field.name), "{}: {message}", field.name);
        }
    }
}
