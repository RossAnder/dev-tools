//! `items_*` operations over a store's arrays-of-tables. Every function
//! here operates on a parsed `TomlValue` doc (or a mutable one) and returns
//! either JSON output or an `anyhow::Result` — the I/O layer
//! (`mutate_doc`, `read_doc`, containment guards) stays in `io.rs`.
//!
//! This module holds the plumbing other command groups import: get, the
//! guarded row edits, `MutationPlan`, id minting and the high-water mark.
//! NDJSON parsing lives in `ndjson`, re-exported here so every
//! `crate::items::` path resolves unchanged.

use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use toml::Value as TomlValue;

use crate::convert::{maybe_date_coerce, toml_to_json};
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{capture_row_id, item_id, items_array, items_array_mut};

mod ndjson;

pub(crate) use ndjson::{
    batch_err, check_row_keys, json_string, json_strings, parse_ndjson_batch, parse_ndjson_objects,
    row_context, row_err, row_ids, row_string, row_strings, unknown_keys,
};

/// The array index of the first row holding each `id`, the row a scan would
/// find, kept in step with the edits of a batch.
type IdIndex = HashMap<String, usize>;

/// A batch of more edits than this builds an [`IdIndex`]; for fewer, a linear
/// scan per edit is cheaper than building the map.
const ID_INDEX_BUILD_THRESHOLD: usize = 2;

/// The refusal of an id no row of `array_name` holds, with the command that
/// lists the ids that array does hold.
fn no_row_err(array_name: &str, id: &str) -> anyhow::Error {
    let array_flag = if array_name == "items" {
        String::new()
    } else {
        format!(" --array {array_name}")
    };
    anyhow!(
        "no item with id = {id} (run `tomlctl items list <file>{array_flag} --pluck id` to enumerate available ids)"
    )
}

#[cfg(test)]
pub(crate) fn items_get(doc: &TomlValue, id: &str) -> Result<JsonValue> {
    items_get_from(doc, "items", id)
}

/// Array-parametric `items get`. See `List --array`.
pub(crate) fn items_get_from(doc: &TomlValue, array_name: &str, id: &str) -> Result<JsonValue> {
    for item in items_array(doc, array_name) {
        if item_id(item) == Some(id) {
            return Ok(toml_to_json(item));
        }
    }
    Err(no_row_err(array_name, id))
}

/// JSON-side sibling of `items_get_from`. Walks a `JsonValue` doc's
/// named items array and returns a clone of the first object whose `id`
/// field equals `id`. Used by the borrowed-DeTable fast-path in
/// `ItemsOp::Get`'s non-verify-integrity branch — the doc has already
/// been converted from `DeTable<'a>` to `JsonValue` once at the read
/// boundary via `detable_to_json`, so this walker only needs to find
/// and clone the matching item rather than re-traversing a TOML tree.
///
/// Output byte-identity: the returned `JsonValue` is structurally
/// equal to `toml_to_json(matching_toml_item)` for the same underlying
/// data — the `detable_to_json` parity test in `convert.rs` already
/// pins both converters to the same shape. Error message
/// ("no item with id = X") is emitted verbatim from both paths.
pub(crate) fn items_get_from_json(
    doc: &JsonValue,
    array_name: &str,
    id: &str,
) -> Result<JsonValue> {
    for item in crate::io::items_array_json(doc, array_name) {
        if crate::io::item_id_json(item) == Some(id) {
            return Ok(item.clone());
        }
    }
    Err(no_row_err(array_name, id))
}

/// Takes `patch` by value so we can destructure a `JsonValue::Object`
/// into its owned `Map<String, JsonValue>` and iterate `(String, JsonValue)`
/// without per-key `.clone()`. `maybe_date_coerce` still takes `&JsonValue`
/// (to avoid a cascade through `convert.rs` callers); the borrow is fine.
///
/// Fields whose value is "empty" (`JsonValue::Null`, `""`, or `[]`) are
/// silently skipped on write, so a placeholder field an agent never filled
/// in leaves no trace. `Null` is short-circuited here before
/// `maybe_date_coerce` so all three empty shapes share one skip path.
pub(crate) fn items_add_value_to(
    doc: &mut TomlValue,
    patch: JsonValue,
    array_name: &str,
) -> Result<()> {
    let got_type = crate::convert::json_type_name(&patch);
    let JsonValue::Object(obj) = patch else {
        bail!(
            "--json must be a JSON object (e.g. {{\"id\":\"R1\",\"status\":\"open\"}}); got JSON {}",
            got_type
        );
    };
    // Rows in the `items` array are keyed by `id`; an id-less row would be
    // unaddressable by every by-id read and op. Event-log arrays carry no
    // `id`, so the check is scoped to `items`.
    if array_name == "items"
        && !obj
            .get("id")
            .and_then(JsonValue::as_str)
            .is_some_and(|s| !s.is_empty())
    {
        bail!("an `items` row must carry a non-empty string `id` (e.g. {{\"id\":\"R1\", ...}})");
    }
    let mut tbl = toml::Table::with_capacity(obj.len());
    for (k, v) in obj {
        if is_empty_json(&v) {
            continue;
        }
        let coerced = maybe_date_coerce(&k, &v)?;
        tbl.insert(k, coerced);
    }
    let arr = items_array_mut(doc, array_name)?;
    arr.push(TomlValue::Table(tbl));
    Ok(())
}

/// "Empty" predicate shared by `items_add_value_to` /
/// `apply_row_edit`. Returns `true` for `Null`, `""`, and `[]`.
/// Non-empty arrays, numbers, booleans, and nested objects all pass through.
fn is_empty_json(v: &JsonValue) -> bool {
    match v {
        JsonValue::Null => true,
        JsonValue::String(s) => s.is_empty(),
        JsonValue::Array(a) => a.is_empty(),
        _ => false,
    }
}

/// One row's guarded edit: `set` merges, `unset` then removes, and the whole
/// edit is skipped when any `expect` field no longer holds its value, `null`
/// standing for an absent field. An empty `set` value is skipped, as in
/// `items_add_value_to`, so only `unset` clears a field.
#[derive(Debug, Clone, Default)]
pub(crate) struct RowEdit {
    pub(crate) id: String,
    pub(crate) set: serde_json::Map<String, JsonValue>,
    pub(crate) unset: Vec<String>,
    pub(crate) expect: serde_json::Map<String, JsonValue>,
}

/// What [`apply_row_edits`] made of a document: the ids whose edit landed and
/// the edits their `expect` skipped, each in input order.
#[derive(Debug, Clone)]
pub(crate) struct EditedRows {
    pub(crate) new_doc: TomlValue,
    pub(crate) updated: Vec<String>,
    pub(crate) stale: Vec<StaleOp>,
}

/// One edit dropped by its `expect` precondition: the first expected field
/// whose current value differed. `Null` stands for an absent field on
/// either side.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StaleOp {
    pub(crate) id: String,
    pub(crate) field: String,
    pub(crate) expected: JsonValue,
    pub(crate) found: JsonValue,
}

impl StaleOp {
    pub(crate) fn to_json(&self) -> JsonValue {
        serde_json::json!({
            "id": self.id,
            "field": self.field,
            "expected": self.expected,
            "found": self.found,
        })
    }
}

fn stale_against(
    row: &toml::Table,
    id: &str,
    expect: &serde_json::Map<String, JsonValue>,
) -> Option<StaleOp> {
    expect.iter().find_map(|(field, expected)| {
        let found = row.get(field).map(toml_to_json).unwrap_or(JsonValue::Null);
        (&found != expected).then(|| StaleOp {
            id: id.to_string(),
            field: field.clone(),
            expected: expected.clone(),
            found,
        })
    })
}

/// Applies `edits` in order to a copy of `doc`, each seeing the ones before
/// it and landing on the first row that holds its id. An id no row holds
/// fails the whole batch.
pub(crate) fn apply_row_edits(
    doc: &TomlValue,
    array_name: &str,
    edits: Vec<RowEdit>,
) -> Result<EditedRows> {
    let mut new_doc = doc.clone();
    let mut updated: Vec<String> = Vec::with_capacity(edits.len());
    let mut stale: Vec<StaleOp> = Vec::new();
    let mut index =
        (edits.len() > ID_INDEX_BUILD_THRESHOLD).then(|| build_id_index(doc, array_name));
    for edit in edits {
        let id = edit.id.clone();
        let skipped = apply_row_edit(&mut new_doc, array_name, edit, index.as_mut())
            .with_context(|| format!("updating {id}"))?;
        match skipped {
            Some(s) => stale.push(s),
            None => updated.push(id),
        }
    }
    Ok(EditedRows {
        new_doc,
        updated,
        stale,
    })
}

/// Empty when the array is missing or empty, as `items_array` is.
fn build_id_index(doc: &TomlValue, array_name: &str) -> IdIndex {
    let arr = items_array(doc, array_name);
    let mut map = HashMap::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        if let Some(id) = item_id(item) {
            map.entry(id.to_string()).or_insert(idx);
        }
    }
    map
}

/// Applies one edit, finding its row through `index` when given one, which it
/// keeps in step, and by scanning the array otherwise. Returns `Some` for an
/// edit skipped by its `expect`. An indexed row that no longer holds the id
/// means the index fell out of step, and is an error.
fn apply_row_edit(
    doc: &mut TomlValue,
    array_name: &str,
    edit: RowEdit,
    index: Option<&mut IdIndex>,
) -> Result<Option<StaleOp>> {
    let RowEdit {
        id,
        set,
        unset,
        expect,
    } = edit;
    let found = match &index {
        Some(map) => map.get(&id).copied(),
        None => items_array(doc, array_name)
            .iter()
            .position(|item| item_id(item) == Some(&id)),
    };
    let idx = found.ok_or_else(|| no_row_err(array_name, &id))?;
    let row = items_array_mut(doc, array_name)?
        .get_mut(idx)
        .filter(|item| item_id(item) == Some(&id))
        .and_then(TomlValue::as_table_mut)
        .ok_or_else(|| no_row_err(array_name, &id).context("id-index drift"))?;
    if let Some(stale) = stale_against(row, &id, &expect) {
        return Ok(Some(stale));
    }
    let changes_id = set.get("id").is_some_and(|new| new.as_str() != Some(&id))
        || unset.iter().any(|key| key == "id");
    for (k, v) in set {
        if is_empty_json(&v) {
            continue;
        }
        let coerced = maybe_date_coerce(&k, &v)?;
        row.insert(k, coerced);
    }
    for key in &unset {
        row.remove(key);
    }
    if changes_id && let Some(map) = index {
        *map = build_id_index(doc, array_name);
    }
    Ok(None)
}

/// The next `{prefix}{n}` id: one past the highest in `doc[array_name]`, or
/// past the prefix's `[id_high_water]` mark when a removal retired a higher
/// one. The caller holds the write lock and appends the row before minting
/// the next id.
pub(crate) fn items_next_id_in(doc: &TomlValue, array_name: &str, prefix: &str) -> Result<String> {
    let n = next_id_number(doc, array_name, prefix)?;
    Ok(format!("{prefix}{n}"))
}

fn next_id_number(doc: &TomlValue, array_name: &str, prefix: &str) -> Result<u64> {
    validate_id_prefix(prefix)?;
    let mut max_n = id_high_water(doc, prefix);
    for item in items_array(doc, array_name) {
        if let Some(id) = item_id(item)
            && let Some(rest) = id.strip_prefix(prefix)
            && let Ok(n) = rest.parse::<u64>()
            && n > max_n
        {
            max_n = n;
        }
    }
    Ok(max_n + 1)
}

/// Root table mapping an id prefix to the highest number a removal retired,
/// so a deleted top id is never minted again.
const ID_HIGH_WATER: &str = "id_high_water";

fn id_high_water(doc: &TomlValue, prefix: &str) -> u64 {
    doc.get(ID_HIGH_WATER)
        .and_then(TomlValue::as_table)
        .and_then(|t| t.get(prefix))
        .and_then(TomlValue::as_integer)
        .and_then(|n| u64::try_from(n).ok())
        .unwrap_or(0)
}

/// Split `R12` into `("R", 12)` when the id is one minting could have
/// produced: a digit-free prefix (the split `--infer-from-file` makes) and a
/// number with no leading zero. A hash id like `B-de0a0d87` is not split.
fn split_numbered_id(id: &str) -> Option<(&str, u64)> {
    let at = id.find(|c: char| c.is_ascii_digit())?;
    let (prefix, digits) = id.split_at(at);
    if prefix.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = digits.parse().ok()?;
    (n.to_string() == digits).then_some((prefix, n))
}

/// Raise each removed id's prefix entry in `[id_high_water]` to its number
/// where that exceeds the stored value. Only an id `split_numbered_id`
/// accepts as minted records a mark. A removal from the backlog array records
/// nothing: its content-hash ids are never minted, even when all-digit.
pub(crate) fn record_id_high_water(
    doc: &mut TomlValue,
    array_name: &str,
    removed: &[String],
) -> Result<()> {
    if array_name == crate::backlog::schema::ARRAY_BACKLOG {
        return Ok(());
    }
    for id in removed {
        let Some((prefix, n)) = split_numbered_id(id) else {
            continue;
        };
        let Ok(stored) = i64::try_from(n) else {
            continue;
        };
        if n <= id_high_water(doc, prefix) {
            continue;
        }
        let Some(root) = doc.as_table_mut() else {
            continue;
        };
        let entry = root
            .entry(ID_HIGH_WATER)
            .or_insert_with(|| TomlValue::Table(toml::Table::new()));
        let Some(marks) = entry.as_table_mut() else {
            return Err(tagged_err(
                ErrorKind::Validation,
                None,
                "root key `id_high_water` must be a table of prefix = number",
            ));
        };
        marks.insert(prefix.to_string(), TomlValue::Integer(stored));
    }
    Ok(())
}

fn validate_id_prefix(prefix: &str) -> Result<()> {
    // Both prefix-shape rejections are CLI-surface validation failures —
    // tag them `Validation` so `--error-format json` reports the same `kind`
    // regardless of which rule fired. Text output stays identical to a plain
    // `bail!(...)`; `tagged_err`'s `TaggedError` renders its message verbatim
    // under `{:#}` (see `errors.rs` Display note).
    if prefix.is_empty() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "prefix must not be empty — use a letter like R, O, or A",
        ));
    }
    if prefix.chars().all(|c| c.is_ascii_digit()) {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "prefix must not be all-digit — would collide with numeric-suffix parsing",
        ));
    }
    Ok(())
}

/// Stamp a freshly minted `{prefix}{n}` id onto `obj` (as its first key) and
/// return it. The id is computed from `doc` as it stands, so the caller must
/// hold the write lock and append the row before minting the next one.
/// A payload that already carries an `id` is refused rather than overwritten.
fn mint_row_id(
    doc: &TomlValue,
    array_name: &str,
    prefix: &str,
    obj: serde_json::Map<String, JsonValue>,
) -> Result<(serde_json::Map<String, JsonValue>, String)> {
    refuse_supplied_id(&obj)?;
    let id = items_next_id_in(doc, array_name, prefix)?;
    Ok((with_leading_id(obj, &id), id))
}

fn with_leading_id(
    obj: serde_json::Map<String, JsonValue>,
    id: &str,
) -> serde_json::Map<String, JsonValue> {
    let mut stamped = serde_json::Map::with_capacity(obj.len() + 1);
    stamped.insert("id".to_string(), JsonValue::String(id.to_string()));
    stamped.extend(obj.into_iter().filter(|(k, _)| k != "id"));
    stamped
}

fn refuse_supplied_id(obj: &serde_json::Map<String, JsonValue>) -> Result<()> {
    if obj.get("id").is_some_and(|v| !is_empty_json(v)) {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "payload already carries an `id`; drop it or drop --id-prefix",
        ));
    }
    Ok(())
}

/// What a mutation would change. `added`, `updated` and `removed` hold the
/// touched ids in input order, which `--dry-run` prints as they are; `skipped`
/// holds the id of the stored row each capture a deduplicating add left out had
/// matched.
#[derive(Debug, Clone)]
pub(crate) struct MutationPlan {
    pub(crate) added: Vec<String>,
    pub(crate) updated: Vec<String>,
    pub(crate) removed: Vec<String>,
    pub(crate) skipped: Vec<String>,
}

impl MutationPlan {
    /// Concatenation `[...added, ...updated, ...removed]` for the
    /// `--dry-run` summary's `ids` field. First-appearance order within
    /// each category is preserved because the three vectors are built
    /// in input-order. A row with no `id` is counted in its category but
    /// has no entry here.
    pub(crate) fn union_ids(&self) -> Vec<String> {
        self.added
            .iter()
            .chain(&self.updated)
            .chain(&self.removed)
            .filter(|id| !id.is_empty())
            .cloned()
            .collect()
    }
}

/// What [`items_append_minted`] appended.
#[derive(Debug, Clone)]
pub(crate) struct AddManyOutcome {
    /// The minted `id` of each appended row, in input order.
    pub ids: Vec<String>,
}

/// Append `rows` with ids minted under `id_prefix`, in input order; each
/// mint observes the rows appended before it. A row carrying an `id` is
/// refused.
pub(crate) fn items_append_minted(
    doc: &mut TomlValue,
    array_name: &str,
    rows: &[JsonValue],
    id_prefix: &str,
) -> Result<AddManyOutcome> {
    validate_id_prefix(id_prefix)?;
    let mut ids: Vec<String> = Vec::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let row_num = i + 1;
        let row_obj = row.as_object().ok_or_else(|| {
            anyhow!(
                "row {}: must be a JSON object (e.g. {{\"summary\":\"...\"}}); got JSON {}",
                row_num,
                crate::convert::json_type_name(row)
            )
        })?;
        refuse_supplied_id(row_obj).with_context(|| format!("row {row_num}"))?;
        let (stamped, _) = mint_row_id(doc, array_name, id_prefix, row_obj.clone())?;
        let to_add = JsonValue::Object(stamped);
        let row_id = capture_row_id(&to_add);
        items_add_value_to(doc, to_add, array_name)
            .with_context(|| {
                format!(
                    "row {row_num} (per-row add failed; row must be a JSON object with at minimum an `id` field)"
                )
            })?;
        ids.push(row_id);
    }
    Ok(AddManyOutcome { ids })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert::{DATE_KEYS, ScalarType, infer_type, json_to_toml, navigate, set_at_path};
    use crate::query::{self, Predicate, Query};
    use serde_json::json;

    const LEDGER: &str = r#"schema_version = 1
last_updated = 2026-04-16

[[items]]
id = "R1"
file = "src/a.rs"
line = 10
severity = "warning"
effort = "small"
category = "quality"
summary = "foo"
first_flagged = 2026-04-08
rounds = 1
status = "open"

[[items]]
id = "R4"
file = "src/b.rs"
line = 20
severity = "critical"
effort = "small"
category = "quality"
summary = "bar"
first_flagged = 2026-04-08
rounds = 1
status = "fixed"
resolved = 2026-04-08
resolution = "fix in abc123"
"#;

    const CONTEXT: &str = r#"slug = "x"
plan_path = "docs/plans/x.md"
status = "draft"
created = 2026-04-08
updated = 2026-04-08
scope = ["src/**"]

[tasks]
total = 3
completed = 0
in_progress = 0

[artifacts]
tasks = ".claude/flows/x/tasks.toml"
"#;

    fn ctx() -> TomlValue {
        toml::from_str(CONTEXT).unwrap()
    }
    pub(super) fn led() -> TomlValue {
        toml::from_str(LEDGER).unwrap()
    }

    /// Small helper: run a filter-only query against `doc` and return the
    /// resulting items as a `Vec<JsonValue>`. Unwraps the Array-shape output
    /// for the tests below.
    fn run_filter_query(doc: &TomlValue, preds: Vec<Predicate>) -> Vec<JsonValue> {
        let q = Query {
            predicates: preds,
            ..Default::default()
        };
        match query::run(doc, "items", &q).expect("query succeeds") {
            JsonValue::Array(a) => a,
            other => panic!("expected array shape, got {other:?}"),
        }
    }

    #[test]
    fn navigate_finds_nested_value() {
        let doc = ctx();
        assert_eq!(
            navigate(&doc, "tasks.total").and_then(|v| v.as_integer()),
            Some(3)
        );
        assert_eq!(
            navigate(&doc, "artifacts.tasks").and_then(|v| v.as_str()),
            Some(".claude/flows/x/tasks.toml")
        );
        assert!(navigate(&doc, "missing.path").is_none());
    }

    #[test]
    fn navigate_indexes_into_array_with_integer_segment() {
        // `items.0.status` walks through the [[items]] array-of-tables,
        // selects index 0, and reads its `status`. Out-of-bounds yields None.
        let doc = led();
        let first_status = navigate(&doc, "items.0.status").and_then(|v| v.as_str());
        assert_eq!(first_status, Some("open"));
        let second_status = navigate(&doc, "items.1.status").and_then(|v| v.as_str());
        assert_eq!(second_status, Some("fixed"));
        // Out-of-bounds and non-numeric segments return None.
        assert!(navigate(&doc, "items.99.status").is_none());
        assert!(navigate(&doc, "items.oops.status").is_none());
    }

    #[test]
    fn set_at_path_preserves_unrelated_fields_and_created() {
        let mut doc = ctx();
        set_at_path(&mut doc, "status", TomlValue::String("review".into())).unwrap();
        set_at_path(&mut doc, "tasks.completed", TomlValue::Integer(2)).unwrap();
        assert_eq!(
            navigate(&doc, "status").and_then(|v| v.as_str()),
            Some("review")
        );
        assert_eq!(
            navigate(&doc, "tasks.completed").and_then(|v| v.as_integer()),
            Some(2)
        );
        assert_eq!(
            navigate(&doc, "created")
                .and_then(|v| v.as_datetime())
                .map(|d| d.to_string()),
            Some("2026-04-08".into())
        );
        assert_eq!(navigate(&doc, "slug").and_then(|v| v.as_str()), Some("x"));
    }

    #[test]
    fn set_json_replaces_array() {
        let mut doc = ctx();
        let patch: JsonValue = serde_json::from_str(r#"["a/**", "b/**"]"#).unwrap();
        let v = json_to_toml(&patch).unwrap();
        set_at_path(&mut doc, "scope", v).unwrap();
        let scope: Vec<&str> = navigate(&doc, "scope")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(scope, vec!["a/**", "b/**"]);
    }

    #[test]
    fn infer_type_distinguishes_date_int_bool_string() {
        assert!(matches!(infer_type("2026-04-17"), ScalarType::Date));
        assert!(matches!(infer_type("42"), ScalarType::Int));
        assert!(matches!(infer_type("true"), ScalarType::Bool));
        assert!(matches!(infer_type("false"), ScalarType::Bool));
        assert!(matches!(infer_type("review"), ScalarType::Str));
        assert!(matches!(infer_type("2026-4-1"), ScalarType::Str));
    }

    #[test]
    fn items_list_filters_by_status() {
        let doc = led();
        let open = run_filter_query(
            &doc,
            vec![Predicate::Where {
                key: "status".into(),
                rhs: "open".into(),
            }],
        );
        assert_eq!(open.len(), 1);
        assert_eq!(open[0]["id"], "R1");
        let fixed = run_filter_query(
            &doc,
            vec![Predicate::Where {
                key: "status".into(),
                rhs: "fixed".into(),
            }],
        );
        assert_eq!(fixed.len(), 1);
        assert_eq!(fixed[0]["id"], "R4");
    }

    #[test]
    fn roundtrip_preserves_datetime_and_key_order() {
        let doc = ctx();
        let s = toml::to_string_pretty(&doc).unwrap();
        assert!(s.contains("created = 2026-04-08"));
        let slug_pos = s.find("slug =").unwrap();
        let status_pos = s.find("status =").unwrap();
        assert!(slug_pos < status_pos);
    }

    #[test]
    fn json_to_toml_rejects_null() {
        let v: JsonValue = serde_json::from_str("null").unwrap();
        assert!(json_to_toml(&v).is_err());
    }

    #[test]
    fn date_keys_roundtrip_as_toml_datetime() {
        // Exhaustive pin — every entry in DATE_KEYS must round-trip from
        // an ISO-date JSON string through `maybe_date_coerce` into a TOML
        // `Datetime`. If a key is removed from DATE_KEYS or mistyped, this
        // test fails with the offending key named in the assertion message.
        for key in DATE_KEYS {
            let v = JsonValue::String("2026-04-18".into());
            let coerced =
                maybe_date_coerce(key, &v).unwrap_or_else(|e| panic!("{key}: coerce failed: {e}"));
            match coerced {
                TomlValue::Datetime(dt) => {
                    assert_eq!(dt.to_string(), "2026-04-18", "{key} produced wrong dt");
                }
                other => panic!("DATE_KEYS entry {key} did not coerce to Datetime: {other:?}"),
            }
        }
    }

    // ----- row edits: `expect` and `unset` ---------------------------------

    const EXPECT_LEDGER: &str = r#"schema_version = 1

[[items]]
id = "R1"
status = "open"
first_flagged = 2026-04-17

[[items]]
id = "R2"
status = "fixed"

[[items]]
id = "R3"
status = "open"

[[items]]
id = "R4"
status = "open"
"#;

    fn expect_doc() -> TomlValue {
        toml::from_str(EXPECT_LEDGER).unwrap()
    }

    fn status_of(doc: &TomlValue, id: &str) -> String {
        items_get(doc, id).unwrap()["status"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// `fields` holds any of `set`, `unset` and `expect`.
    fn edit(id: &str, fields: JsonValue) -> RowEdit {
        let map = |key: &str| fields[key].as_object().cloned().unwrap_or_default();
        let unset = fields["unset"].as_array().into_iter().flatten();
        RowEdit {
            id: id.into(),
            set: map("set"),
            unset: unset.map(|key| key.as_str().unwrap().into()).collect(),
            expect: map("expect"),
        }
    }

    #[test]
    fn an_expect_mismatch_skips_that_edit_and_lands_the_rest() {
        let edits = vec![
            edit(
                "R1",
                json!({"expect": {"status": "open", "first_flagged": "2026-04-17"}, "set": {"status": "wontfix"}}),
            ),
            edit(
                "R2",
                json!({"expect": {"status": "open"}, "set": {"status": "deferred"}}),
            ),
        ];
        let edited = apply_row_edits(&expect_doc(), "items", edits).unwrap();
        assert_eq!(edited.updated, ["R1"]);
        let stale: Vec<JsonValue> = edited.stale.iter().map(StaleOp::to_json).collect();
        assert_eq!(
            stale,
            [json!({"id": "R2", "field": "status", "expected": "open", "found": "fixed"})]
        );
        assert_eq!(status_of(&edited.new_doc, "R1"), "wontfix");
        assert_eq!(status_of(&edited.new_doc, "R2"), "fixed");
    }

    #[test]
    fn a_null_expect_requires_the_field_absent() {
        let edits = vec![
            edit(
                "R1",
                json!({"expect": {"resolution": null}, "set": {"resolution": "done"}}),
            ),
            edit(
                "R2",
                json!({"expect": {"status": null}, "set": {"status": "open"}}),
            ),
        ];
        let edited = apply_row_edits(&expect_doc(), "items", edits).unwrap();
        assert_eq!(edited.updated, ["R1"]);
        assert_eq!(edited.stale.len(), 1);
        assert_eq!(edited.stale[0].id, "R2");
        assert_eq!(edited.stale[0].found, json!("fixed"));
    }

    #[test]
    fn the_indexed_path_honours_expect() {
        let guarded = |id: &str, status: &str| {
            edit(
                id,
                json!({"expect": {"status": status}, "set": {"status": "wontfix"}}),
            )
        };
        let edits = vec![
            guarded("R1", "open"),
            guarded("R2", "open"),
            guarded("R3", "open"),
            guarded("R4", "fixed"),
        ];
        assert!(edits.len() > ID_INDEX_BUILD_THRESHOLD);
        let edited = apply_row_edits(&expect_doc(), "items", edits).unwrap();
        assert_eq!(edited.updated, ["R1", "R3"]);
        let ids: Vec<&str> = edited.stale.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["R2", "R4"]);
        assert_eq!(status_of(&edited.new_doc, "R2"), "fixed");
        assert_eq!(status_of(&edited.new_doc, "R4"), "open");
    }

    #[test]
    fn a_row_edit_removes_its_unset_fields() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
status = "deferred"
defer_reason = "blocked"
defer_trigger = "when x lands"
summary = "foo"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        let reopen = edit(
            "R1",
            json!({"set": {"status": "open"}, "unset": ["defer_reason", "defer_trigger"]}),
        );
        let edited = apply_row_edits(&doc, "items", vec![reopen]).unwrap();
        assert_eq!(
            items_get(&edited.new_doc, "R1").unwrap(),
            json!({"id": "R1", "status": "open", "summary": "foo"})
        );
    }

    // ----- items list filters ---------------------------------------------

    #[test]
    fn items_list_filters_combine_with_and() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
category = "quality"
summary = "a"
first_flagged = 2026-04-05
status = "open"

[[items]]
id = "R2"
file = "src/b.rs"
category = "quality"
summary = "b"
first_flagged = 2026-04-15
status = "open"

[[items]]
id = "R3"
file = "src/b.rs"
category = "security"
summary = "c"
first_flagged = 2026-04-15
status = "open"

[[items]]
id = "R4"
file = "src/b.rs"
category = "quality"
summary = "d"
first_flagged = 2026-04-15
status = "fixed"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        // status=open AND category=quality AND first_flagged > 2026-04-10.
        // The `@date:` prefix on the WhereGt RHS coerces it to a TOML date,
        // as `--where-gt first_flagged=@date:<d>` would.
        let result = run_filter_query(
            &doc,
            vec![
                Predicate::Where {
                    key: "status".into(),
                    rhs: "open".into(),
                },
                Predicate::Where {
                    key: "category".into(),
                    rhs: "quality".into(),
                },
                Predicate::WhereGt {
                    key: "first_flagged".into(),
                    rhs: "@date:2026-04-10".into(),
                },
            ],
        );
        assert_eq!(result.len(), 1, "expected exactly one item, got {result:?}");
        assert_eq!(result[0]["id"], "R2");
    }

    #[test]
    fn items_list_file_filter_matches_exactly() {
        let doc = led();
        let result = run_filter_query(
            &doc,
            vec![Predicate::Where {
                key: "file".into(),
                rhs: "src/a.rs".into(),
            }],
        );
        assert_eq!(result.len(), 1);
        assert_eq!(result[0]["id"], "R1");
    }

    // ----- items list --count ---------------------------------------------

    #[test]
    fn items_list_count_matches_filter() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
status = "open"
summary = "a"

[[items]]
id = "R2"
status = "open"
summary = "b"

[[items]]
id = "R3"
status = "fixed"
summary = "c"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        let open = run_filter_query(
            &doc,
            vec![Predicate::Where {
                key: "status".into(),
                rhs: "open".into(),
            }],
        );
        // Simulate the dispatch wrapping: count == list.len() for the same filter.
        assert_eq!(open.len(), 2);
        // And a manual-count sanity check using a different filter.
        let fixed = run_filter_query(
            &doc,
            vec![Predicate::Where {
                key: "status".into(),
                rhs: "fixed".into(),
            }],
        );
        assert_eq!(fixed.len(), 1);
    }

    // ----- row edits: the id index ----------------------------------------

    /// Applies `edits` as one batch, which must be large enough to build the
    /// index, and as batches of one, which never do, and returns the document
    /// both leave.
    fn apply_with_and_without_the_index(doc: &TomlValue, edits: Vec<RowEdit>) -> TomlValue {
        let apply = |doc: &TomlValue, edits: Vec<RowEdit>| {
            apply_row_edits(doc, "items", edits).unwrap().new_doc
        };
        assert!(edits.len() > ID_INDEX_BUILD_THRESHOLD);
        let mut scanned = doc.clone();
        for edit in &edits {
            scanned = apply(&scanned, vec![edit.clone()]);
        }
        let indexed = apply(doc, edits);
        assert_eq!(indexed, scanned);
        indexed
    }

    #[test]
    fn a_batch_applies_alike_with_and_without_the_index() {
        let doc = apply_with_and_without_the_index(
            &expect_doc(),
            vec![
                edit("R3", json!({"set": {"status": "wontfix", "summary": ""}})),
                edit("R1", json!({"set": {"status": "fixed"}})),
                edit("R4", json!({"set": {"note": "last"}, "unset": ["status"]})),
            ],
        );
        assert_eq!(
            items_get(&doc, "R3").unwrap(),
            json!({"id": "R3", "status": "wontfix"})
        );
        assert_eq!(
            items_get(&doc, "R4").unwrap(),
            json!({"id": "R4", "note": "last"})
        );
    }

    /// Each row's `id` and `status`, in array order.
    fn ids_and_statuses(doc: &TomlValue) -> Vec<(&str, &str)> {
        items_array(doc, "items")
            .iter()
            .map(|row| (item_id(row).unwrap(), row["status"].as_str().unwrap()))
            .collect()
    }

    fn doc_with_a_repeated_id() -> TomlValue {
        toml::from_str(
            r#"items = [
                { id = "R1", status = "open" },
                { id = "R2", status = "open" },
                { id = "R3", status = "open" },
                { id = "R2", status = "open" },
                { id = "R4", status = "open" },
            ]"#,
        )
        .unwrap()
    }

    #[test]
    fn a_batch_updates_the_first_row_holding_a_repeated_id() {
        let doc = apply_with_and_without_the_index(
            &doc_with_a_repeated_id(),
            vec![
                edit("R2", json!({"set": {"status": "fixed"}})),
                edit("R4", json!({"set": {"status": "wontfix"}})),
                edit("R2", json!({"set": {"status": "deferred"}})),
            ],
        );
        assert_eq!(
            ids_and_statuses(&doc),
            [
                ("R1", "open"),
                ("R2", "deferred"),
                ("R3", "open"),
                ("R2", "open"),
                ("R4", "wontfix"),
            ]
        );
    }

    #[test]
    fn a_batch_reaches_the_rows_after_an_update_that_changed_an_id() {
        let doc = apply_with_and_without_the_index(
            &expect_doc(),
            vec![
                edit("R1", json!({"set": {"id": "R9"}})),
                edit("R2", json!({"set": {"id": "R1"}})),
                edit("R1", json!({"set": {"status": "deferred"}})),
                edit("R9", json!({"set": {"status": "wontfix"}})),
            ],
        );
        assert_eq!(
            ids_and_statuses(&doc),
            [
                ("R9", "wontfix"),
                ("R1", "deferred"),
                ("R3", "open"),
                ("R4", "open"),
            ]
        );
    }

    #[test]
    fn a_batch_reaches_the_rows_after_an_update_that_unset_an_id() {
        let doc = apply_with_and_without_the_index(
            &doc_with_a_repeated_id(),
            vec![
                edit("R2", json!({"set": {"status": "fixed"}, "unset": ["id"]})),
                edit("R2", json!({"set": {"status": "wontfix"}})),
                edit("R4", json!({"set": {"status": "deferred"}})),
            ],
        );
        let rows: Vec<(Option<&str>, &str)> = items_array(&doc, "items")
            .iter()
            .map(|row| (item_id(row), row["status"].as_str().unwrap()))
            .collect();
        assert_eq!(
            rows,
            [
                (Some("R1"), "open"),
                (None, "fixed"),
                (Some("R3"), "open"),
                (Some("R2"), "wontfix"),
                (Some("R4"), "deferred"),
            ]
        );
    }

    // ----- the refusal of an id no row holds ------------------------------

    #[test]
    fn every_refusal_of_an_unknown_id_names_the_command_that_lists_its_array() {
        let doc: TomlValue =
            toml::from_str("items = [{ id = \"R1\" }]\nbacklog = [{ id = \"B1\" }]\n").unwrap();
        let as_json = toml_to_json(&doc);
        for (array, held, command) in [
            ("items", "R1", "`tomlctl items list <file> --pluck id`"),
            (
                "backlog",
                "B1",
                "`tomlctl items list <file> --array backlog --pluck id`",
            ),
        ] {
            let batch = |held_edits: usize| {
                let mut edits = vec![edit(held, json!({})); held_edits];
                edits.push(edit("X9", json!({})));
                apply_row_edits(&doc, array, edits).map(|_| JsonValue::Null)
            };
            for refused in [
                items_get_from(&doc, array, "X9"),
                items_get_from_json(&as_json, array, "X9"),
                batch(0),
                batch(ID_INDEX_BUILD_THRESHOLD),
            ] {
                let msg = format!("{:#}", refused.unwrap_err());
                assert!(msg.contains("no item with id = X9"), "{msg}");
                assert!(msg.contains(command), "{msg}");
            }
        }
    }

    // ----- items_add_value_to ---------------------------------------------

    #[test]
    fn items_add_value_to_allows_id_less_event_log_row() {
        // The id guard is scoped to the `items` ledger array: event-log
        // arrays (vet_events / rollback_events / events) legitimately carry
        // no `id`, so array-append of an id-less row must still succeed.
        let mut doc = led();
        let row: JsonValue =
            serde_json::from_str(r#"{"timestamp":"2026-05-22T00:00:00Z","agent_index":1}"#)
                .unwrap();
        items_add_value_to(&mut doc, row, "vet_events").unwrap();
        let events = items_array(&doc, "vet_events");
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn items_append_minted_mints_ids_and_refuses_a_supplied_one() {
        let mut doc: TomlValue = toml::from_str(
            "[[items]]\nid = \"E1\"\nsummary = \"alpha\"\n\n[[items]]\nid = \"E2\"\nsummary = \"beta\"\n",
        )
        .unwrap();
        let rows = vec![
            serde_json::json!({"summary": "gamma"}),
            serde_json::json!({"summary": "delta"}),
        ];
        let outcome = items_append_minted(&mut doc, "items", &rows, "E").unwrap();
        assert_eq!(outcome.ids, vec!["E3".to_string(), "E4".to_string()]);
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        let added = items.last().and_then(|v| v.as_table()).unwrap();
        assert_eq!(added.get("id").and_then(|v| v.as_str()), Some("E4"));
        assert!(added.get("dedup_id").is_none(), "{added:?}");

        let err = items_append_minted(
            &mut doc,
            "items",
            &[serde_json::json!({"id": "E9", "summary": "x"})],
            "E",
        )
        .unwrap_err();
        assert!(
            format!("{err:#}").contains("already carries an `id`"),
            "{err:#}"
        );
    }
}
