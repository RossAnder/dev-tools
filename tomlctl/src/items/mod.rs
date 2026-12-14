//! `items_*` operations over the ledger's array-of-tables. Every function
//! here operates on a parsed `TomlValue` doc (or a mutable one) and returns
//! either JSON output or an `anyhow::Result` — the I/O layer
//! (`mutate_doc`, `read_doc`, containment guards) stays in `io.rs`.
//!
//! The symmetric `items_*` / `items_*_to` pairs let the test-only wrappers
//! default `array_name = "items"` (the ledger's canonical array-of-tables)
//! while production dispatch always passes the `--array` flag through.
//!
//! This module holds the plumbing other command groups import: get, the
//! `apply` op pipeline and `MutationPlan`, id minting and the high-water
//! mark. The ledger verbs live in `ledger`, NDJSON parsing in `ndjson`; both
//! are re-exported here so every `crate::items::` path resolves unchanged.

use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value as JsonValue;
use std::collections::HashMap;
use toml::Value as TomlValue;

use crate::convert::{json_type_name, maybe_date_coerce, toml_to_json};
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{capture_row_id, item_id, item_id_json, items_array, items_array_mut};

mod ledger;
mod ndjson;

pub use ledger::STATUS_COMPANIONS;
pub(crate) use ledger::{
    AddOutcome, Item, array_append, compute_add_many_mutation, compute_add_mutation,
    compute_apply_mutation_minting, compute_array_append_mutation, compute_backfill_mutation,
    compute_remove_mutation_recorded, compute_update_mutation, dedup_id_disabled,
    is_terminal_status, items_add_many, items_add_many_with_dedupe, items_add_to,
    items_add_value_with_dedupe_to, items_fingerprint, items_infer_and_next_id, items_next_id,
    items_update_to, status_companions,
};
pub(crate) use ndjson::{
    parse_apply_ops, parse_ndjson, parse_ndjson_batch, parse_ndjson_objects, row_err, row_ids,
    row_string, row_strings,
};

/// Minimum number of `update` ops in a batch before we pay to build an
/// `id → array_index` HashMap. Below this, the per-op linear scan
/// (`items_update_value_to` walks the array) is cheaper than the up-front
/// map build.
///
/// Tuned for the 1-3 update ops a typical `items apply` batch carries. The
/// dispatch comparison is `update_count > ID_INDEX_BUILD_THRESHOLD`, so 2
/// activates the indexed path from 3 update ops upward; 1 would buy nothing
/// because a single update never amortises the map build, and 0 always
/// builds.
const ID_INDEX_BUILD_THRESHOLD: usize = 2;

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
    bail!(
        "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
        id
    )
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
    bail!(
        "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
        id
    )
}

/// Takes `patch` by value so we can destructure a `JsonValue::Object`
/// into its owned `Map<String, JsonValue>` and iterate `(String, JsonValue)`
/// without per-key `.clone()`. `maybe_date_coerce` still takes `&JsonValue`
/// (to avoid a cascade through `convert.rs` callers); the borrow is fine.
///
/// Fields whose value is "empty" (`JsonValue::Null`, `""`, or `[]`) are
/// silently skipped on write. This keeps ledger rows clean when agents emit
/// placeholder fields they never filled in. An explicit unset of a field
/// should use the dedicated `--unset` flag on `update` (this helper is also
/// the per-row path for `add`, where "unset an absent field" is trivially a
/// no-op). `Null` was already rejected by `json_to_toml`; we now short-circuit
/// it here before `maybe_date_coerce` so all three empty shapes share one
/// skip path.
pub(crate) fn items_add_value_to(
    doc: &mut TomlValue,
    patch: JsonValue,
    array_name: &str,
) -> Result<()> {
    add_value_to(doc, patch, array_name, DedupId::Populate)
}

/// Whether an add stamps the tier-B `dedup_id` fingerprint. Ledgers do;
/// a store whose schema has no such field, like the execution record, skips.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DedupId {
    Populate,
    Skip,
}

fn add_value_to(
    doc: &mut TomlValue,
    patch: JsonValue,
    array_name: &str,
    dedup_id: DedupId,
) -> Result<()> {
    let got_type = crate::convert::json_type_name(&patch);
    let JsonValue::Object(mut obj) = patch else {
        bail!(
            "--json must be a JSON object (e.g. {{\"id\":\"R1\",\"status\":\"open\"}}); got JSON {}",
            got_type
        );
    };
    // Ledger rows in the `items` array are keyed by `id` (the `[[items]]`
    // schema's primary key). Reject an id-less or empty-id row up front:
    // without this guard a batch (`items add-many` / `apply` add-op) whose
    // rows omit `id` lands unaddressable rows that silently break
    // `items list --pluck id`, every `update`/`apply` by-id op, and the
    // dedupe contract — the failure only surfaces downstream, far from the
    // bad write. Event-log arrays (`vet_events`, `rollback_events`,
    // `events`) carry no `id`, so the check is scoped to the ledger array.
    if array_name == "items"
        && !obj
            .get("id")
            .and_then(JsonValue::as_str)
            .is_some_and(|s| !s.is_empty())
    {
        bail!(
            "ledger row must carry a non-empty string `id` (e.g. {{\"id\":\"R1\", ...}}); \
             mint one with `--id-prefix <P>` on `tomlctl items add`, `items add-many` or `items apply`"
        );
    }
    // Auto-populate `dedup_id` from the payload BEFORE conversion to
    // TOML, unless the caller already set it or the env-var kill switch is
    // active. Hooking here covers every single-add path: direct `items add`,
    // `items add-many` (which feeds each merged row through this funnel),
    // `items apply` add-op (via `apply_single_op` / `apply_op_indexed`),
    // and `items_add_value_with_dedupe_to` (which delegates here on a
    // dedupe-miss, so the pre-scan never sees an auto-populated `dedup_id`
    // on its own payload).
    if dedup_id == DedupId::Populate {
        ledger::apply_dedup_id_on_add(&mut obj);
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
/// `items_update_value_to`. Returns `true` for `Null`, `""`, and `[]`.
/// Non-empty arrays, numbers, booleans, and nested objects all pass through.
fn is_empty_json(v: &JsonValue) -> bool {
    match v {
        JsonValue::Null => true,
        JsonValue::String(s) => s.is_empty(),
        JsonValue::Array(a) => a.is_empty(),
        _ => false,
    }
}

/// Takes `patch` by value so we can destructure the `Object` into its
/// owned `Map<String, JsonValue>` and consume each `(String, JsonValue)`
/// without per-key `.clone()`. `maybe_date_coerce` still takes `&JsonValue`
/// (avoids a `convert.rs` cascade); the borrow is fine.
///
/// Mirrors `items_add_value_to` — patch fields whose value is "empty"
/// (`Null`, `""`, `[]`) are skipped rather than written. To explicitly clear
/// a field on an existing row, use the `unset` array (same on the `apply`
/// batch form). The skip applies only to the merge path; `unset` still
/// removes named fields as before.
pub(crate) fn items_update_value_to(
    doc: &mut TomlValue,
    array_name: &str,
    id: &str,
    patch: JsonValue,
    unset: &[String],
) -> Result<()> {
    let got_type = crate::convert::json_type_name(&patch);
    let JsonValue::Object(mut patch_obj) = patch else {
        bail!(
            "--json must be a JSON object (e.g. {{\"status\":\"resolved\"}}); got JSON {}",
            got_type
        );
    };

    let arr = items_array_mut(doc, array_name)?;
    for item in arr.iter_mut() {
        let Some(tbl) = item.as_table_mut() else {
            continue;
        };
        let matches = tbl.get("id").and_then(|v| v.as_str()) == Some(id);
        if !matches {
            continue;
        }
        // Decide whether to recompute `dedup_id` before the merge loop
        // runs. `apply_dedup_id_on_update` inspects the existing table,
        // the patch and the `unset` list and, for branch 2 (a fingerprinted
        // field written or removed, no explicit `dedup_id`), inserts the
        // freshly-computed digest into `patch_obj` so the downstream merge
        // loop writes it as a normal key. Other branches leave `patch_obj`
        // untouched.
        ledger::apply_dedup_id_on_update(tbl, &mut patch_obj, unset);
        for (k, v) in patch_obj {
            if is_empty_json(&v) {
                continue;
            }
            let coerced = maybe_date_coerce(&k, &v)?;
            tbl.insert(k, coerced);
        }
        for key in unset {
            tbl.remove(key);
        }
        return Ok(());
    }
    bail!(
        "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
        id
    )
}

#[cfg(test)]
pub(crate) fn items_apply(doc: &mut TomlValue, ops_json: &str) -> Result<()> {
    items_apply_to(doc, ops_json, "items")
}

#[cfg(test)]
pub(crate) fn items_apply_to(doc: &mut TomlValue, ops_json: &str, array_name: &str) -> Result<()> {
    items_apply_to_opts(doc, ops_json, array_name, false)
}

/// Extended variant of `items_apply_to` honouring the `--no-remove` flag.
/// When `no_remove` is true, the batch is scanned up-front for any `remove` op;
/// if present, the whole apply is refused — no partial mutation occurs because
/// the check runs before the mutation loop.
///
/// Consumes the parsed `ops` array by value (`.into_iter()`) so each op flows
/// by ownership into `apply_single_op`, eliminating per-op patch clones.
///
/// String-parsing wrapper for tests that exercise the live mutator from a
/// JSON literal. Production dispatch goes through `compute_apply_mutation_minting`
/// → `items_apply_parsed_to_opts` so the parse happens once at the CLI
/// boundary; this wrapper is the internal test surface only.
///
/// For batches with `> ID_INDEX_BUILD_THRESHOLD` `update` ops the
/// post-parse path (`items_apply_parsed_to_opts`) builds an
/// `id → array_index` `HashMap` once and uses it for O(1) lookups in
/// `apply_op_indexed` (instead of the per-op linear scan inside
/// `items_update_value_to` / `items_remove_from`). `add` ops append to
/// the map; `remove` ops invalidate it and force a rebuild before the
/// next indexed op needs it. Below threshold we keep the simpler
/// linear-scan path — building the map costs a full array walk that
/// doesn't pay off on small batches.
#[cfg(test)]
pub(crate) fn items_apply_to_opts(
    doc: &mut TomlValue,
    ops_json: &str,
    array_name: &str,
    no_remove: bool,
) -> Result<()> {
    let ops: JsonValue = serde_json::from_str(ops_json).context(
        "parsing --ops (expected JSON array of op objects, e.g. `[{\"op\":\"update\",\"id\":\"R1\",\"json\":{\"status\":\"resolved\"}}]`)"
    )?;
    items_apply_parsed_to_opts(doc, ops, array_name, no_remove, StalePolicy::Abort).map(|_| ())
}

/// What `items apply` does with an `update` / `remove` op whose `expect`
/// precondition no longer matches its row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum StalePolicy {
    /// Fail the whole batch, naming every stale op.
    #[default]
    Abort,
    /// Drop the stale ops and apply the rest.
    Skip,
}

/// One op dropped by its `expect` precondition: the first expected field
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

/// Parse an op's optional `expect` object; `null` means no precondition.
fn take_expect(expect: Option<JsonValue>) -> Result<Option<serde_json::Map<String, JsonValue>>> {
    match expect {
        None | Some(JsonValue::Null) => Ok(None),
        Some(JsonValue::Object(m)) => Ok(Some(m)),
        Some(other) => bail!(
            "op `expect` must be a JSON object of field to expected value (e.g. `{{\"status\":\"open\"}}`, `null` for an absent field), got JSON {}",
            json_type_name(&other)
        ),
    }
}

/// Check `expect` against the row `id`, looked up at `idx` when that slot
/// still holds it and by linear scan otherwise. A missing row passes, so
/// the op itself reports the unknown id.
fn stale_against(
    doc: &TomlValue,
    array_name: &str,
    id: &str,
    idx: Option<usize>,
    expect: &serde_json::Map<String, JsonValue>,
) -> Option<StaleOp> {
    let arr = items_array(doc, array_name);
    let row = idx
        .and_then(|i| arr.get(i))
        .filter(|r| item_id(r) == Some(id))
        .or_else(|| arr.iter().find(|r| item_id(r) == Some(id)))?
        .as_table()?;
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

fn reject_add_expect(obj: &serde_json::Map<String, JsonValue>) -> Result<()> {
    if obj.contains_key("expect") {
        bail!(
            "add op does not take `expect`; a precondition applies only to update and remove ops"
        );
    }
    Ok(())
}

/// The "missing `json`" error for an `add`/`update` op. When row fields were written beside
/// `op` rather than under `json` — the usual slip in a `[[record]]` ops file — it names them.
fn missing_json_err(
    op_name: &str,
    shape: &str,
    obj: &serde_json::Map<String, JsonValue>,
) -> anyhow::Error {
    let stray: Vec<String> = obj
        .keys()
        .filter(|k| !matches!(k.as_str(), "op" | "id" | "expect" | "unset"))
        .map(|k| format!("`{k}`"))
        .collect();
    if stray.is_empty() {
        anyhow!("{op_name} op missing `json` field; required shape is {shape}")
    } else {
        anyhow!(
            "{op_name} op missing `json` field; required shape is {shape}. {} sit beside `op`: nest them under `json` (in a TOML ops file, a `[record.json]` table after `op`)",
            stray.join(", ")
        )
    }
}

/// Post-parse sibling of `items_apply_to_opts`. Takes already-parsed
/// `ops` (consumed by-value to feed the existing `.into_iter()` loop) so
/// callers that have already validated the JSON shape — `compute_apply_mutation`
/// (after walking the array for per-op id capture) and the CLI dispatch layer
/// (after the `MAX_OPS_PER_APPLY` length check) — can avoid a second parse.
/// All validation gates (`--no-remove`, op-shape errors, missing ids) and
/// error surfaces are byte-identical to the string-parsing path.
///
/// Returns the ops `policy` skipped as stale, keyed by op index. Under
/// `Abort` the batch runs to the end so the error names every stale op.
pub(crate) fn items_apply_parsed_to_opts(
    doc: &mut TomlValue,
    ops: JsonValue,
    array_name: &str,
    no_remove: bool,
    policy: StalePolicy,
) -> Result<Vec<(usize, StaleOp)>> {
    let got_type = crate::convert::json_type_name(&ops);
    let JsonValue::Array(arr) = ops else {
        bail!(
            "--ops must be a JSON array (e.g. [{{\"op\":\"update\",\"id\":\"R1\",\"json\":{{...}}}}]); got JSON {}",
            got_type
        );
    };
    // Fail-before-mutate for `--no-remove` is a required property: the flag
    // exists precisely so review-apply/optimise-apply never partially erase
    // audit history before bailing. The scan must therefore stay a separate
    // pre-pass — folded into the mutation loop it would leak writes before
    // the first remove op is discovered.
    if no_remove
        && let Some(i) = arr
            .iter()
            .position(|op| op.get("op").and_then(|v| v.as_str()) == Some("remove"))
    {
        bail!(
            "op[{}] is a remove op, but --no-remove was set; this flag is used by review-apply/optimise-apply to prevent agent-generated payloads from erasing audit history",
            i
        );
    }
    // `ID_INDEX_BUILD_THRESHOLD` is compared against the `update` op count,
    // so we still do one walk over the array regardless of the no-remove flag.
    let update_count: usize = arr
        .iter()
        .filter(|op| op.get("op").and_then(|v| v.as_str()) == Some("update"))
        .count();

    let mut stale: Vec<(usize, StaleOp)> = Vec::new();
    if update_count > ID_INDEX_BUILD_THRESHOLD {
        // Fast path: build the id→index map once, then dispatch each op
        // through `apply_op_indexed`, which performs O(1) lookups for
        // update/remove. The map is owned mutably across the loop and kept
        // in sync (or invalidated on remove) by the helper.
        let mut id_index: Option<HashMap<String, usize>> = Some(build_id_index(doc, array_name)?);
        for (i, op) in arr.into_iter().enumerate() {
            if let Some(s) = apply_op_indexed(doc, op, array_name, &mut id_index)
                .with_context(|| format!("op[{}] failed", i))?
            {
                stale.push((i, s));
            }
        }
    } else {
        for (i, op) in arr.into_iter().enumerate() {
            if let Some(s) =
                apply_single_op(doc, op, array_name).with_context(|| format!("op[{}] failed", i))?
            {
                stale.push((i, s));
            }
        }
    }
    if policy == StalePolicy::Abort && !stale.is_empty() {
        let listed: Vec<String> = stale
            .iter()
            .map(|(i, s)| {
                format!(
                    "op[{}] id = {}: `{}` expected {} but found {}",
                    i, s.id, s.field, s.expected, s.found
                )
            })
            .collect();
        bail!(
            "{} op(s) failed their `expect` precondition, nothing was written (pass `--on-stale skip` to apply the rest): {}",
            stale.len(),
            listed.join("; ")
        );
    }
    Ok(stale)
}

/// Build an `id → array_index` map for `array_name` inside `doc`.
/// Returns an empty map if the array is missing or empty (consistent with
/// how `items_array` returns an empty slice).
fn build_id_index(doc: &TomlValue, array_name: &str) -> Result<HashMap<String, usize>> {
    let arr = items_array(doc, array_name);
    let mut map = HashMap::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        if let Some(id) = item_id(item) {
            map.insert(id.to_string(), idx);
        }
    }
    Ok(map)
}

/// Indexed sibling of `apply_single_op`. Same op-dispatch semantics
/// (and same error messages) but routes `update` / `remove` through the
/// id-index for O(1) target resolution. The `id_index` is `Option` so
/// `remove` can drop it (`.take()`); the next op that needs it rebuilds
/// before lookup. Returns `Some` for an op skipped by its `expect`.
fn apply_op_indexed(
    doc: &mut TomlValue,
    op: JsonValue,
    array_name: &str,
    id_index: &mut Option<HashMap<String, usize>>,
) -> Result<Option<StaleOp>> {
    let got_type = crate::convert::json_type_name(&op);
    let JsonValue::Object(mut obj) = op else {
        bail!(
            "op must be a JSON object (e.g. {{\"op\":\"update\",\"id\":\"R1\",\"json\":{{...}}}}); got JSON {}",
            got_type
        );
    };
    let op_name = obj
        .get("op")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            anyhow!(
                "op missing `op` field; required shape is {{\"op\":\"add|update|remove\",\"id\":\"<id>\",\"json\":{{...}}}}"
            )
        })?
        .to_string();
    match op_name.as_str() {
        "add" => {
            let json = obj.remove("json").ok_or_else(|| {
                missing_json_err("add", r#"{"op":"add","json":{<row fields>}}"#, &obj)
            })?;
            reject_add_expect(&obj)?;
            // Capture the new entry's id (if present + a string) before the
            // value is consumed; on success append it to the index so a
            // later update/remove in the same batch can find it. Route
            // through `item_id_json` so the index-insert path shares the
            // same id-extraction predicate as the `MutationPlan` capture
            // sites (which use `capture_row_id` for their `String` form);
            // divergence here would silently miss the index-insert for ids
            // that those sites would still report in the plan.
            let new_id: Option<String> = item_id_json(&json).map(str::to_string);
            // Capture the array length before the append so the inserted
            // index stays correct even if a future hook (dedupe-skip,
            // batched append) makes `items_add_value_to` grow the array
            // by something other than exactly one element.
            let len_before = items_array(doc, array_name).len();
            items_add_value_to(doc, json, array_name)?;
            if let (Some(id), Some(map)) = (new_id, id_index.as_mut()) {
                map.insert(id, len_before);
            }
            Ok(None)
        }
        "update" => {
            let id = obj
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    anyhow!(
                        "update op missing `id` field; required shape is {{\"op\":\"update\",\"id\":\"<id>\",\"json\":{{<patch>}}}}"
                    )
                })?
                .to_string();
            let json = obj.remove("json").ok_or_else(|| {
                missing_json_err(
                    "update",
                    r#"{"op":"update","id":"<id>","json":{<patch>}}"#,
                    &obj,
                )
            })?;
            let unset = take_unset(obj.remove("unset"))?;
            let expect = take_expect(obj.remove("expect"))?;
            // Lazy-rebuild the index if a previous remove invalidated it.
            if id_index.is_none() {
                *id_index = Some(build_id_index(doc, array_name)?);
            }
            let map = id_index.as_ref().expect("rebuilt above");
            let Some(&idx) = map.get(&id) else {
                bail!(
                    "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
                    id
                );
            };
            if let Some(expect) = expect
                && let Some(stale) = stale_against(doc, array_name, &id, Some(idx), &expect)
            {
                return Ok(Some(stale));
            }
            // Update honours --array. Direct-index update bypasses the
            // linear scan in `items_update_value_to`.
            update_at_index(doc, array_name, idx, &id, json, &unset).map(|()| None)
        }
        "remove" => {
            let id = obj
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    anyhow!(
                        "remove op missing `id` field; required shape is {{\"op\":\"remove\",\"id\":\"<id>\"}}"
                    )
                })?;
            // Remove also follows --array. Order-preserving `Vec::remove`
            // (via `retain`) shifts later indexes by 1.
            //
            // Keep the index alive across `remove` ops by patching it in
            // place — drop the removed key and decrement every index that
            // sat AFTER the removed slot. Still O(map_size) per remove, but
            // it skips the array walk + per-id `to_string` heap churn a
            // fresh `build_id_index` would cost every `update` that follows
            // a `remove` in the same batch. Capture the removed index BEFORE
            // the call so a stale index entry (id-in-map but not-in-doc,
            // which shouldn't happen but is defensively allowed) falls
            // through to the full-rebuild path on the next op needing the map.
            let removed_idx = id_index.as_ref().and_then(|m| m.get(id).copied());
            if let Some(expect) = take_expect(obj.get("expect").cloned())?
                && let Some(stale) = stale_against(doc, array_name, id, removed_idx, &expect)
            {
                return Ok(Some(stale));
            }
            items_remove_from(doc, array_name, id)?;
            match (id_index.as_mut(), removed_idx) {
                (Some(map), Some(idx)) => {
                    map.remove(id);
                    for v in map.values_mut() {
                        if *v > idx {
                            *v -= 1;
                        }
                    }
                }
                _ => {
                    // No live map (already invalidated) or the removed id
                    // was never tracked there: fall back to the full-rebuild
                    // path so the next indexed op sees a consistent view.
                    *id_index = None;
                }
            }
            Ok(None)
        }
        other => bail!(
            "unknown op `{}`; expected one of: add, update, remove",
            other
        ),
    }
}

/// Parse the optional `unset` field of an `update` op into a `Vec<String>`,
/// with the same type-only error messages as `apply_single_op`.
fn take_unset(unset: Option<JsonValue>) -> Result<Vec<String>> {
    match unset {
        None | Some(JsonValue::Null) => Ok(Vec::new()),
        Some(JsonValue::Array(a)) => {
            let mut out = Vec::with_capacity(a.len());
            for (idx, entry) in a.into_iter().enumerate() {
                match entry {
                    JsonValue::String(s) => out.push(s),
                    other => bail!(
                        "update op `unset` must be an array of strings (e.g. `[\"status\",\"resolution\"]`), got JSON {} at index {}",
                        json_type_name(&other),
                        idx
                    ),
                }
            }
            Ok(out)
        }
        Some(other) => bail!(
            "update op `unset` must be a JSON array of strings (e.g. `[\"status\",\"resolution\"]`), got JSON {}",
            json_type_name(&other)
        ),
    }
}

/// O(1) sibling of `items_update_value_to` that takes the
/// already-resolved array index. The `expected_id` parameter is checked
/// defensively against the indexed entry to surface stale-index bugs as a
/// hard error (matches the legacy "no item with id = X" message).
fn update_at_index(
    doc: &mut TomlValue,
    array_name: &str,
    idx: usize,
    expected_id: &str,
    patch: JsonValue,
    unset: &[String],
) -> Result<()> {
    let got_type = crate::convert::json_type_name(&patch);
    let JsonValue::Object(mut patch_obj) = patch else {
        bail!(
            "--json must be a JSON object (e.g. {{\"status\":\"resolved\"}}); got JSON {}",
            got_type
        );
    };
    let arr = items_array_mut(doc, array_name)?;
    let item = arr.get_mut(idx).ok_or_else(|| {
        anyhow!(
            "no item with id = {} (stale id-index; run `tomlctl items list <file> --pluck id` to enumerate available ids)",
            expected_id
        )
    })?;
    let tbl = item.as_table_mut().ok_or_else(|| {
        anyhow!(
            "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
            expected_id
        )
    })?;
    if tbl.get("id").and_then(|v| v.as_str()) != Some(expected_id) {
        bail!(
            "no item with id = {} (id-index drift; run `tomlctl items list <file> --pluck id` to enumerate available ids)",
            expected_id
        );
    }
    // Parity with `items_update_value_to` — run the recompute-branch
    // classifier before the merge loop. The indexed and linear-scan paths
    // share this helper so `dedup_id` never diverges between the two
    // dispatch paths.
    ledger::apply_dedup_id_on_update(tbl, &mut patch_obj, unset);
    // Parity with `items_update_value_to` — skip empty-valued patch fields
    // so the indexed fast-path doesn't diverge from the linear-scan path.
    for (k, v) in patch_obj {
        if is_empty_json(&v) {
            continue;
        }
        let coerced = maybe_date_coerce(&k, &v)?;
        tbl.insert(k, coerced);
    }
    for key in unset {
        tbl.remove(key);
    }
    Ok(())
}

/// Takes `op` by value so the `add`/`update` arms can hand the inner
/// `json` payload to `items_add_value_to` / `items_update_value_to` by
/// value, avoiding a per-row patch clone. Caller (`items_apply_to_opts`)
/// iterates the parsed ops array via `.into_iter()` to feed owned values here.
/// Returns `Some` for an op skipped by its `expect`.
pub(crate) fn apply_single_op(
    doc: &mut TomlValue,
    op: JsonValue,
    array_name: &str,
) -> Result<Option<StaleOp>> {
    let got_type = crate::convert::json_type_name(&op);
    let JsonValue::Object(mut obj) = op else {
        bail!(
            "op must be a JSON object (e.g. {{\"op\":\"update\",\"id\":\"R1\",\"json\":{{...}}}}); got JSON {}",
            got_type
        );
    };
    let op_name = obj
        .get("op")
        .and_then(|v| v.as_str())
        .ok_or_else(|| {
            anyhow!("op missing `op` field; required shape is {{\"op\":\"add|update|remove\",...}}")
        })?
        .to_string();
    match op_name.as_str() {
        "add" => {
            let json = obj.remove("json").ok_or_else(|| {
                missing_json_err("add", r#"{"op":"add","json":{<row fields>}}"#, &obj)
            })?;
            reject_add_expect(&obj)?;
            items_add_value_to(doc, json, array_name).map(|()| None)
        }
        "update" => {
            let id = obj
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    anyhow!(
                        "update op missing `id` field; required shape is {{\"op\":\"update\",\"id\":\"<id>\",\"json\":{{<patch>}}}}"
                    )
                })?
                .to_string();
            let json = obj.remove("json").ok_or_else(|| {
                missing_json_err(
                    "update",
                    r#"{"op":"update","id":"<id>","json":{<patch>}}"#,
                    &obj,
                )
            })?;
            // Share the `unset` parser with `apply_op_indexed` via the
            // `take_unset` helper so the two dispatch paths can't drift on
            // shape errors or `null` handling.
            let unset = take_unset(obj.remove("unset"))?;
            if let Some(expect) = take_expect(obj.remove("expect"))?
                && let Some(stale) = stale_against(doc, array_name, &id, None, &expect)
            {
                return Ok(Some(stale));
            }
            // Update honours the apply-op's --array parameter so a batch
            // targeting e.g. `rollback_events` can update entries there,
            // not just in `[[items]]`.
            items_update_value_to(doc, array_name, &id, json, &unset).map(|()| None)
        }
        "remove" => {
            let id = obj
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| {
                    anyhow!(
                        "remove op missing `id` field; required shape is {{\"op\":\"remove\",\"id\":\"<id>\"}}"
                    )
                })?;
            if let Some(expect) = take_expect(obj.get("expect").cloned())?
                && let Some(stale) = stale_against(doc, array_name, id, None, &expect)
            {
                return Ok(Some(stale));
            }
            // Remove also follows the --array parameter.
            items_remove_from(doc, array_name, id).map(|()| None)
        }
        other => bail!(
            "unknown op `{}`; expected one of: add, update, remove",
            other
        ),
    }
}

#[cfg(test)]
pub(crate) fn items_remove(doc: &mut TomlValue, id: &str) -> Result<()> {
    items_remove_from(doc, "items", id)
}

/// Array-parametric `items remove`. See `List --array`.
pub(crate) fn items_remove_from(doc: &mut TomlValue, array_name: &str, id: &str) -> Result<()> {
    let arr = items_array_mut(doc, array_name)?;
    let before = arr.len();
    arr.retain(|item| item_id(item) != Some(id));
    if arr.len() == before {
        bail!(
            "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
            id
        );
    }
    Ok(())
}

/// Array-parametric `items_next_id`: one past the highest `{prefix}{n}` id in
/// `doc[array_name]`, or past the prefix's `[id_high_water]` mark when a
/// removal retired a higher one. The `--id-prefix` add paths mint through
/// this so an `--array` other than `items` numbers against its own rows.
fn items_next_id_in(doc: &TomlValue, array_name: &str, prefix: &str) -> Result<String> {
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

/// Validate `defaults` as a JSON object (or return an empty map when
/// `None`) and clone into an owned `Map` the caller can reuse per row.
/// Shared by `items_add_many` and `items_add_many_with_dedupe` so the two
/// batch funnels can't drift on the shape-error message or the "no
/// defaults" empty-map branch.
fn defaults_base(defaults: Option<&JsonValue>) -> Result<serde_json::Map<String, JsonValue>> {
    match defaults {
        Some(v) => Ok(v
            .as_object()
            .ok_or_else(|| {
                anyhow!(
                    "--defaults-json must be a JSON object (e.g. {{\"status\":\"open\",\"severity\":\"warning\"}}); got JSON {}",
                    crate::convert::json_type_name(v)
                )
            })?
            .clone()),
        None => Ok(serde_json::Map::new()),
    }
}

/// Build the per-row merged payload — defaults provide the base layer,
/// per-row keys shallow-overwrite on conflict. Pre-sizes the target map
/// for the sum of both sources (over-allocates when the row shadows a
/// default; cheaper than a re-grow inside `extend`).
///
/// Walks `base` once and for each entry clones ONLY the chosen value —
/// the row's when it shadows the default, the default's otherwise — then
/// appends row keys absent from base. Output ordering is load-bearing:
/// defaults appear in `base.iter()` order (with row-supplied values at
/// shadowed positions) and non-shadowed row keys trail in `row_obj.iter()`
/// order, which is what `serde_json::Map`'s `IndexMap` backing yields for
/// an `extend` followed by per-key `insert`.
fn merge_row_over_base(
    base: &serde_json::Map<String, JsonValue>,
    row_obj: &serde_json::Map<String, JsonValue>,
) -> serde_json::Map<String, JsonValue> {
    let mut merged = serde_json::Map::with_capacity(base.len() + row_obj.len());
    for (k, v) in base.iter() {
        match row_obj.get(k.as_str()) {
            Some(rv) => {
                merged.insert(k.clone(), rv.clone());
            }
            None => {
                merged.insert(k.clone(), v.clone());
            }
        }
    }
    for (k, v) in row_obj.iter() {
        if !base.contains_key(k.as_str()) {
            merged.insert(k.clone(), v.clone());
        }
    }
    merged
}

/// Structural summary of what a mutation WOULD change, together with
/// the mutated `new_doc` ready for persistence. Produced by
/// `compute_apply_mutation` / `compute_remove_mutation` (pure: no I/O, no
/// lock, no sidecar), consumed by `apply_mutation` (I/O: lock + atomic
/// tempfile + sidecar).
///
/// `added`, `updated`, `removed` are the ids of items touched by the
/// operation in **input order** — a batch that sequentially adds one row,
/// updates a second and removes a third lands one id in each vector, at the
/// position its op occupied. This is the structural guarantee that underpins
/// `--dry-run`'s `would_change` output — the CLI layer serialises these
/// vectors verbatim.
///
/// `skipped` reuses `SkippedRow` and stays empty on the `compute_*` paths
/// (only the add-many-with-dedupe path populates it, and that path is not
/// covered by `--dry-run` yet — the dedupe decision is inside the mutate
/// closure rather than a pre-split plan).
#[derive(Debug, Clone)]
pub(crate) struct MutationPlan {
    pub(crate) new_doc: TomlValue,
    pub(crate) added: Vec<String>,
    pub(crate) updated: Vec<String>,
    pub(crate) removed: Vec<String>,
    /// Reserved for a future dedupe-aware apply path:
    /// `items_add_many_with_dedupe` already populates a `Vec<SkippedRow>`,
    /// but that lives on its own `AddManyOutcome`. `compute_apply_mutation`
    /// and `compute_remove_mutation` leave this empty.
    pub(crate) skipped: Vec<SkippedRow>,
}

impl MutationPlan {
    /// Concatenation `[...added, ...updated, ...removed]` for the
    /// `--dry-run` summary's `ids` field. First-appearance order within
    /// each category is preserved because the three vectors are built
    /// in input-order by `compute_apply_mutation`. A row with no `id`
    /// (an `array-append` record) is counted in its category but has no
    /// entry here.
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

/// Pure sibling of `items_apply_to_opts`. Clones `doc` into
/// `plan.new_doc`, runs the existing apply pipeline on the clone, and
/// records touched ids per op in input order. No lock, no sidecar, no
/// tempfile — the result is a `MutationPlan` the caller either hands to
/// `apply_mutation` (live path) or serialises for `--dry-run`.
///
/// Errors are byte-identical to the live path: `--no-remove` violation,
/// oversize-ops-count (bounded at the CLI layer via `MAX_OPS_PER_APPLY`
/// BEFORE this helper runs), bad op shapes, missing ids — every error
/// message surfaces at the same point in the computation it would on a
/// real run, just without touching the filesystem.
///
/// The add/update/remove id capture walks the parsed ops list once BEFORE
/// handing it off to `items_apply_parsed_to_opts` (which consumes the list by
/// value via `.into_iter()`). This keeps the capture cost O(ops) with no
/// structural change to the existing dispatch loop.
pub(crate) fn compute_apply_mutation(
    doc: &TomlValue,
    array_name: &str,
    ops: &JsonValue,
    no_remove: bool,
) -> Result<MutationPlan> {
    compute_apply_mutation_with(doc, array_name, ops, no_remove, StalePolicy::Abort)
        .map(|guarded| guarded.plan)
}

/// A `MutationPlan` together with the ops its `StalePolicy::Skip` dropped;
/// a skipped op's id appears in none of the plan's id vectors.
#[derive(Debug, Clone)]
pub(crate) struct GuardedPlan {
    pub(crate) plan: MutationPlan,
    pub(crate) skipped_stale: Vec<StaleOp>,
}

/// `compute_apply_mutation` with each op's `expect` precondition resolved
/// by `policy`.
pub(crate) fn compute_apply_mutation_with(
    doc: &TomlValue,
    array_name: &str,
    ops: &JsonValue,
    no_remove: bool,
    policy: StalePolicy,
) -> Result<GuardedPlan> {
    // Caller hands us an already-parsed `JsonValue`. The dispatch
    // layer already parsed the `--ops` payload to enforce
    // `MAX_OPS_PER_APPLY`; threading the parsed value through here (and
    // into `items_apply_parsed_to_opts` below) avoids a second / third
    // pass over the same bytes.
    let JsonValue::Array(arr) = ops else {
        bail!(
            "--ops must be a JSON array (e.g. [{{\"op\":\"update\",\"id\":\"R1\",\"json\":{{...}}}}]); got JSON {}",
            crate::convert::json_type_name(ops)
        );
    };
    // Walk the ops once to capture per-op ids BEFORE mutation. Update
    // and remove ops carry `id`; add ops carry `json.id`. An op that
    // doesn't declare an id still counts as "touched" (represented by
    // an empty string) so counts stay faithful to the live behaviour.
    let mut added: Vec<(usize, String)> = Vec::new();
    let mut updated: Vec<(usize, String)> = Vec::new();
    let mut removed: Vec<(usize, String)> = Vec::new();
    for (i, op) in arr.iter().enumerate() {
        let Some(obj) = op.as_object() else { continue };
        let op_name = obj.get("op").and_then(|v| v.as_str()).unwrap_or("");
        match op_name {
            "add" => {
                let id = obj
                    .get("json")
                    .and_then(|j| j.as_object())
                    .and_then(|o| o.get("id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                added.push((i, id));
            }
            "update" => {
                let id = obj
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                updated.push((i, id));
            }
            "remove" => {
                let id = obj
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                removed.push((i, id));
            }
            _ => {}
        }
    }
    // Run the existing apply pipeline on a cloned doc so validation gates
    // (--no-remove, unknown ops, missing ids, dedup_id auto-populate via
    // items_add_value_to → apply_dedup_id_on_add, etc.) all fire with
    // byte-identical error surfaces. On error, `added/updated/removed`
    // above are discarded — the live path likewise would not have persisted.
    // Clone `ops` here (rather than at the call site) so the by-ref
    // signature stays ergonomic for the dispatch layer; the clone is over
    // the parsed JSON tree, not a re-parse of the source bytes.
    let mut new_doc = doc.clone();
    let stale =
        items_apply_parsed_to_opts(&mut new_doc, ops.clone(), array_name, no_remove, policy)?;
    let landed = |ids: Vec<(usize, String)>| -> Vec<String> {
        ids.into_iter()
            .filter(|(i, _)| !stale.iter().any(|(s, _)| s == i))
            .map(|(_, id)| id)
            .collect()
    };
    let plan = MutationPlan {
        new_doc,
        added: landed(added),
        updated: landed(updated),
        removed: landed(removed),
        skipped: Vec::new(),
    };
    Ok(GuardedPlan {
        plan,
        skipped_stale: stale.into_iter().map(|(_, s)| s).collect(),
    })
}

/// Aggregate result of a dedupe-aware `items add-many` batch. `added`
/// is the number of rows appended; `skipped_rows` is the per-row skip log
/// in INPUT ORDER (ascending by 1-indexed row number to match
/// `items_add_many`'s existing error-messages). `skipped_rows.len()` is
/// the "skipped" count — the CLI layer emits both so the JSON contract
/// stays explicit.
#[derive(Debug, Clone)]
pub(crate) struct AddManyOutcome {
    pub added: usize,
    /// The `id` of each appended row in input order — minted under
    /// `--id-prefix`, empty for a row that has none.
    pub ids: Vec<String>,
    pub skipped_rows: Vec<SkippedRow>,
}

/// One entry per skipped row in the add-many batch. `row` is
/// **1-indexed** to match the error-message convention elsewhere in
/// `items_add_many` (`row N: must be a JSON object`). `matched_id` is the
/// `id` of the existing item that caused the skip.
#[derive(Debug, Clone)]
pub(crate) struct SkippedRow {
    pub row: usize,
    pub matched_id: String,
}

/// Append `rows` with ids minted under `id_prefix` and no `dedup_id`
/// fingerprint, for a store whose schema does not define that field.
pub(crate) fn items_append_minted(
    doc: &mut TomlValue,
    array_name: &str,
    rows: &[JsonValue],
    id_prefix: &str,
) -> Result<AddManyOutcome> {
    add_many_with_dedupe(
        doc,
        array_name,
        rows,
        None,
        &[],
        Some(id_prefix),
        DedupId::Skip,
    )
}

fn add_many_with_dedupe(
    doc: &mut TomlValue,
    array_name: &str,
    rows: &[JsonValue],
    defaults: Option<&JsonValue>,
    dedupe_fields: &[String],
    id_prefix: Option<&str>,
    dedup_id: DedupId,
) -> Result<AddManyOutcome> {
    // Share the defaults + row-merge shape with `items_add_many`.
    let base = defaults_base(defaults)?;
    if let Some(prefix) = id_prefix {
        validate_id_prefix(prefix)?;
    }
    let mut added: usize = 0;
    let mut ids: Vec<String> = Vec::with_capacity(rows.len());
    let mut skipped_rows: Vec<SkippedRow> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let row_num = i + 1;
        let row_obj = row.as_object().ok_or_else(|| {
            anyhow!(
                "row {}: must be a JSON object (e.g. {{\"id\":\"R1\",\"summary\":\"...\"}}); got JSON {}",
                row_num,
                crate::convert::json_type_name(row)
            )
        })?;
        // Build the merged payload first so dedupe sees the same fields
        // `items_add_value_to` would otherwise persist.
        let merged = merge_row_over_base(&base, row_obj);
        if id_prefix.is_some() {
            refuse_supplied_id(&merged).with_context(|| format!("row {row_num}"))?;
        }
        let merged_val = JsonValue::Object(merged);
        if !dedupe_fields.is_empty()
            && let Some(matched_id) =
                ledger::find_dedupe_match(doc, array_name, &merged_val, dedupe_fields)
        {
            skipped_rows.push(SkippedRow {
                row: row_num,
                matched_id,
            });
            continue;
        }
        // Minting only after the dedupe decision keeps a skipped row from
        // consuming an id; each mint observes the rows appended before it.
        let to_add = match (id_prefix, merged_val) {
            (Some(prefix), JsonValue::Object(obj)) => {
                let (stamped, _) = mint_row_id(doc, array_name, prefix, obj)?;
                JsonValue::Object(stamped)
            }
            (_, v) => v,
        };
        let row_id = capture_row_id(&to_add);
        add_value_to(doc, to_add, array_name, dedup_id).with_context(|| {
            format!(
                "row {} (per-row {}add failed; row must be a JSON object with at minimum an `id` field)",
                row_num,
                if dedupe_fields.is_empty() { "" } else { "dedupe-" }
            )
        })?;
        ids.push(row_id);
        added += 1;
    }
    Ok(AddManyOutcome {
        added,
        ids,
        skipped_rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert::{DATE_KEYS, ScalarType, infer_type, json_to_toml, navigate, set_at_path};
    use crate::query::{self, Predicate, Query};
    use crate::test_support::env_lock;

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
review_ledger = ".claude/flows/x/review-ledger.toml"
optimise_findings = ".claude/flows/x/optimise-findings.toml"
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
            navigate(&doc, "artifacts.review_ledger").and_then(|v| v.as_str()),
            Some(".claude/flows/x/review-ledger.toml")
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
    fn items_remove_drops_matching_item() {
        let mut doc = led();
        items_remove(&mut doc, "R1").unwrap();
        assert!(items_get(&doc, "R1").is_err());
        assert!(items_get(&doc, "R4").is_ok());
        assert!(items_remove(&mut doc, "R999").is_err());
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

    // ----- items apply `expect` --------------------------------------------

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

    #[test]
    fn an_expect_mismatch_aborts_the_batch() {
        let doc = expect_doc();
        let ops: JsonValue = serde_json::from_str(
            r#"[
                {"op":"update","id":"R1","expect":{"status":"open","first_flagged":"2026-04-17"},"json":{"status":"wontfix"}},
                {"op":"update","id":"R2","expect":{"status":"open"},"json":{"status":"deferred"}},
                {"op":"remove","id":"R3","expect":{"status":"deferred"}}
            ]"#,
        )
        .unwrap();
        let err = compute_apply_mutation(&doc, "items", &ops, false).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("2 op(s) failed"), "{msg}");
        assert!(
            msg.contains(r#"op[1] id = R2: `status` expected "open" but found "fixed""#),
            "{msg}"
        );
        assert!(
            msg.contains(r#"op[2] id = R3: `status` expected "deferred" but found "open""#),
            "{msg}"
        );
    }

    #[test]
    fn an_expect_mismatch_is_skipped_under_skip() {
        let doc = expect_doc();
        let ops: JsonValue = serde_json::from_str(
            r#"[
                {"op":"update","id":"R1","expect":{"status":"open"},"json":{"status":"wontfix"}},
                {"op":"update","id":"R2","expect":{"status":"open"},"json":{"status":"deferred"}},
                {"op":"remove","id":"R3","expect":{"status":"deferred"}},
                {"op":"remove","id":"R4","expect":{"status":"open"}}
            ]"#,
        )
        .unwrap();
        let guarded =
            compute_apply_mutation_with(&doc, "items", &ops, false, StalePolicy::Skip).unwrap();
        assert_eq!(guarded.plan.updated, vec!["R1".to_string()]);
        assert_eq!(guarded.plan.removed, vec!["R4".to_string()]);
        let stale: Vec<JsonValue> = guarded.skipped_stale.iter().map(StaleOp::to_json).collect();
        assert_eq!(
            stale,
            vec![
                serde_json::json!({"id":"R2","field":"status","expected":"open","found":"fixed"}),
                serde_json::json!({"id":"R3","field":"status","expected":"deferred","found":"open"}),
            ]
        );
        let new_doc = &guarded.plan.new_doc;
        assert_eq!(status_of(new_doc, "R1"), "wontfix");
        assert_eq!(status_of(new_doc, "R2"), "fixed");
        assert_eq!(status_of(new_doc, "R3"), "open");
        assert!(items_get(new_doc, "R4").is_err());
    }

    #[test]
    fn a_null_expect_requires_the_field_absent() {
        let doc = expect_doc();
        let ops: JsonValue = serde_json::from_str(
            r#"[
                {"op":"update","id":"R1","expect":{"resolution":null},"json":{"resolution":"done"}},
                {"op":"update","id":"R2","expect":{"status":null},"json":{"status":"open"}}
            ]"#,
        )
        .unwrap();
        let guarded =
            compute_apply_mutation_with(&doc, "items", &ops, false, StalePolicy::Skip).unwrap();
        assert_eq!(guarded.plan.updated, vec!["R1".to_string()]);
        assert_eq!(guarded.skipped_stale.len(), 1);
        assert_eq!(guarded.skipped_stale[0].id, "R2");
        assert_eq!(
            guarded.skipped_stale[0].found,
            JsonValue::String("fixed".into())
        );
    }

    #[test]
    fn the_indexed_path_honours_expect() {
        let doc = expect_doc();
        // Three updates clear `ID_INDEX_BUILD_THRESHOLD`, routing every op
        // through `apply_op_indexed`.
        let ops: JsonValue = serde_json::from_str(
            r#"[
                {"op":"update","id":"R1","expect":{"status":"open"},"json":{"status":"wontfix"}},
                {"op":"update","id":"R2","expect":{"status":"open"},"json":{"status":"deferred"}},
                {"op":"update","id":"R3","expect":{"status":"open"},"json":{"status":"wontfix"}},
                {"op":"remove","id":"R4","expect":{"status":"fixed"}}
            ]"#,
        )
        .unwrap();
        let guarded =
            compute_apply_mutation_with(&doc, "items", &ops, false, StalePolicy::Skip).unwrap();
        assert_eq!(
            guarded.plan.updated,
            vec!["R1".to_string(), "R3".to_string()]
        );
        assert!(guarded.plan.removed.is_empty());
        let ids: Vec<&str> = guarded
            .skipped_stale
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(ids, ["R2", "R4"]);
        assert_eq!(status_of(&guarded.plan.new_doc, "R2"), "fixed");
        assert!(items_get(&guarded.plan.new_doc, "R4").is_ok());
        assert!(compute_apply_mutation(&doc, "items", &ops, false).is_err());
    }

    #[test]
    fn an_expect_on_an_add_op_is_rejected() {
        let doc = expect_doc();
        let ops: JsonValue = serde_json::from_str(
            r#"[{"op":"add","expect":{"status":null},"json":{"id":"R9","status":"open"}}]"#,
        )
        .unwrap();
        let err =
            compute_apply_mutation_with(&doc, "items", &ops, false, StalePolicy::Skip).unwrap_err();
        assert!(
            format!("{err:#}").contains("add op does not take `expect`"),
            "{err:#}"
        );
    }

    // ----- items apply --unset --------------------------------------------

    #[test]
    fn items_apply_unset_respected_in_batch() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
status = "deferred"
defer_reason = "blocked"
defer_trigger = "when x lands"
summary = "foo"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        items_apply(
            &mut doc,
            r#"[{"op":"update","id":"R1","json":{"status":"open"},"unset":["defer_reason","defer_trigger"]}]"#,
        )
        .unwrap();
        let item = items_get(&doc, "R1").unwrap();
        assert_eq!(item["status"], "open");
        assert!(item.get("defer_reason").is_none());
        assert!(item.get("defer_trigger").is_none());

        // Missing `unset` in a batch op stays back-compat (no-op, no error).
        items_apply(
            &mut doc,
            r#"[{"op":"update","id":"R1","json":{"rounds":2}}]"#,
        )
        .unwrap();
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
        // The `@date:` prefix on the WhereGt RHS mirrors the
        // CLI-layer `--newer-than` translation in `build_query` so we cover
        // the same code path as the production path does.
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

    #[test]
    fn items_list_newer_than_rejects_bad_date() {
        // Parsing is delegated to the CLI arg handler, which re-uses
        // `toml::value::Datetime::from_str`. Validate that directly.
        let err = "not-a-date".parse::<toml::value::Datetime>().unwrap_err();
        assert!(!err.to_string().is_empty());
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

    // ----- items apply --array --------------------------------------------

    #[test]
    fn items_apply_to_custom_array_appends_without_touching_items() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
summary = "existing"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        let ops = r#"[{"op":"add","json":{"timestamp":"2026-04-18T00:00:00Z","command":"review-apply","cause":"test","items":["R1"],"stash_ref":"stash@{0}"}}]"#;
        items_apply_to(&mut doc, ops, "rollback_events").unwrap();

        // `rollback_events` now has one entry.
        let events = doc
            .get("rollback_events")
            .and_then(|v| v.as_array())
            .expect("rollback_events array");
        assert_eq!(events.len(), 1);
        let evt = events[0].as_table().unwrap();
        assert_eq!(evt.get("command").unwrap().as_str(), Some("review-apply"));
        assert_eq!(evt.get("cause").unwrap().as_str(), Some("test"));

        // [[items]] is untouched — still exactly the single pre-existing entry.
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(
            items[0].as_table().unwrap().get("id").unwrap().as_str(),
            Some("R1")
        );
    }

    // ----- items apply --no-remove ------------------------------------------

    #[test]
    fn items_apply_no_remove_rejects_remove_op() {
        let mut doc = led();
        // Without the flag, a remove op succeeds.
        items_apply(&mut doc, r#"[{"op":"remove","id":"R1"}]"#).unwrap();
        // Target reset.
        let mut doc2 = led();
        // With --no-remove, the same op errors before any mutation.
        let err = items_apply_to_opts(
            &mut doc2,
            r#"[
                {"op":"update","id":"R1","json":{"status":"fixed"}},
                {"op":"remove","id":"R4"}
            ]"#,
            "items",
            true,
        )
        .unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("remove op"),
            "expected remove-op rejection, got: {msg}"
        );
        assert!(msg.contains("op[1]"), "expected index in error, got: {msg}");
        // Confirm no partial mutation: the update target is still `open` and
        // the remove target is still present.
        assert_eq!(items_get(&doc2, "R1").unwrap()["status"], "open");
        assert!(items_get(&doc2, "R4").is_ok());
    }

    // ----- indexed apply fast-path ----------------------------------------

    /// An `update` op for an unknown id under the indexed path must
    /// surface the same `no item with id = X` error as the linear-scan
    /// path does, so callers that rely on the error message keep working.
    #[test]
    fn items_apply_indexed_path_rejects_unknown_update_id() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
status = "open"

[[items]]
id = "R2"
status = "open"
"#;
        // The updates push us over the threshold. Last update targets a
        // missing id; expect the same error message the linear path emits.
        let ops = r#"[
            {"op":"update","id":"R1","json":{"status":"fixed"}},
            {"op":"update","id":"R1","json":{"status":"fixed"}},
            {"op":"update","id":"R1","json":{"status":"fixed"}},
            {"op":"update","id":"R1","json":{"status":"fixed"}},
            {"op":"update","id":"R1","json":{"status":"fixed"}},
            {"op":"update","id":"DOES_NOT_EXIST","json":{"status":"fixed"}}
        ]"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        let err = items_apply(&mut doc, ops).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("no item with id = DOES_NOT_EXIST"),
            "expected unknown-id error, got: {msg}"
        );
    }

    // ----- error-message shape: enum-rejection and state-precondition ------

    /// An unknown op token must enumerate the valid set in the message so an
    /// agent's malformed apply payload gets a directed remediation instead of
    /// an opaque "unknown op" line.
    #[test]
    fn error_message_enum_rejection_lists_valid_ops() {
        let src = r#"schema_version = 1
[[items]]
id = "R1"
status = "open"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        // A single bad-op batch flows through `apply_single_op` (linear path)
        // because the update_count is below `ID_INDEX_BUILD_THRESHOLD`.
        let ops = r#"[{"op":"frobnicate","id":"R1","json":{"status":"fixed"}}]"#;
        let err = items_apply(&mut doc, ops).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("unknown op `frobnicate`"),
            "expected unknown-op echo of the bad token, got: {msg}"
        );
        assert!(
            msg.contains("expected one of: add, update, remove"),
            "expected enumeration of the valid op set, got: {msg}"
        );
    }

    /// Row fields written beside `op` (a flat `[[record]]` ops file) must be named in the
    /// error with the `json` nesting fix; a bare missing `json` keeps the plain message.
    #[test]
    fn error_message_missing_json_names_stray_row_fields() {
        let mut doc: TomlValue = toml::from_str("schema_version = 1\n").unwrap();
        let err =
            items_apply(&mut doc, r#"[{"op":"add","file":"a.ts","summary":"s"}]"#).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("add op missing `json` field"), "got: {msg}");
        assert!(
            msg.contains("`file`, `summary` sit beside `op`"),
            "got: {msg}"
        );
        assert!(msg.contains("[record.json]"), "got: {msg}");

        let err = items_apply(&mut doc, r#"[{"op":"update","id":"R1"}]"#).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("update op missing `json` field"), "got: {msg}");
        assert!(!msg.contains("sit beside"), "got: {msg}");
    }

    /// Every "no item with id" site must include the
    /// `tomlctl items list ... --pluck id` discovery hint so the caller can
    /// enumerate the available ids without digging into the source file.
    #[test]
    fn error_message_state_precondition_suggests_discovery_command() {
        let src = r#"schema_version = 1
[[items]]
id = "R1"
status = "open"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        // `items_remove_from` (and every other "no item with id" site)
        // routes through the same prose. Pick the simplest funnel that
        // exercises the rewrite.
        let err = items_remove_from(&mut doc, "items", "R999").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("no item with id = R999"),
            "expected missing-id echo, got: {msg}"
        );
        assert!(
            msg.contains("tomlctl items list"),
            "expected discovery-command suggestion, got: {msg}"
        );
        assert!(
            msg.contains("--pluck id"),
            "expected `--pluck id` hint for enumeration, got: {msg}"
        );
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

    // ----- shared dedupe fixture ------------------------------------------

    /// Build a small ledger fixture for dedupe tests with two existing
    /// items, shared with the `find_dedupe_match` cases in `ledger` so each
    /// test asserts one branch of that logic in isolation. The first item
    /// carries a nested `meta` object (via `[items.meta]`-style inline table)
    /// so the dotted-path walker is exercised on an item with nested depth.
    pub(super) fn dedupe_fixture() -> TomlValue {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "alpha"
status = "open"
meta = { source_run = "run-42" }

[[items]]
id = "R2"
file = "src/b.rs"
summary = "beta"
status = "open"
"#;
        toml::from_str(src).unwrap()
    }

    #[test]
    fn items_append_minted_mints_ids_without_a_dedup_id() {
        let mut doc = dedupe_fixture();
        let rows = vec![serde_json::json!({"file": "src/c.rs", "summary": "gamma"})];
        let outcome = items_append_minted(&mut doc, "items", &rows, "E").unwrap();
        assert_eq!(outcome.ids, vec!["E1".to_string()]);
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        let added = items.last().and_then(|v| v.as_table()).unwrap();
        assert_eq!(added.get("id").and_then(|v| v.as_str()), Some("E1"));
        assert!(added.get("dedup_id").is_none(), "{added:?}");
    }

    // ----- compute/apply split invariance ---------------------------------

    /// INVARIANCE (unit-level): `compute_apply_mutation`'s
    /// `plan.new_doc`, when serialised through the same
    /// `toml::to_string_pretty` emit path that `write_toml_with_sidecar`
    /// uses, must be byte-identical to the in-place mutated doc produced
    /// by `items_apply_to_opts` (the live path's mutator) serialised the
    /// same way. This is the structural guarantee that underpins
    /// `--dry-run`: if these two bytes ever diverged, the dry-run preview
    /// would lie about what a real run would write.
    ///
    /// Covered op set: mixed add + update + remove, hitting every branch in
    /// `apply_single_op`. The single `update` op keeps the batch below
    /// `ID_INDEX_BUILD_THRESHOLD`, so this is the linear-scan path.
    #[test]
    fn compute_apply_mutation_new_doc_matches_live_apply_bytes() {
        let _guard = env_lock();
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "first"
severity = "warning"
category = "quality"
status = "open"

[[items]]
id = "R2"
file = "src/b.rs"
summary = "second"
severity = "warning"
category = "quality"
status = "open"
"#;
        let ops = r#"[
            {"op":"add","json":{"id":"R3","file":"src/c.rs","summary":"third","severity":"warning","category":"quality","status":"open"}},
            {"op":"update","id":"R1","json":{"status":"fixed","resolution":"fix in xyz","resolved":"2026-04-18"}},
            {"op":"remove","id":"R2"}
        ]"#;

        // Live path: clone + mutate in place.
        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        items_apply_to_opts(&mut live_doc, ops, "items", false).unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        // Compute path: pure, returns MutationPlan.
        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let parsed_ops: JsonValue = serde_json::from_str(ops).unwrap();
        let plan = compute_apply_mutation(&plan_doc, "items", &parsed_ops, false).unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();

        assert_eq!(
            live_bytes, plan_bytes,
            "compute_apply_mutation new_doc must serialise byte-identically to live apply"
        );

        // ids tracking must match the intended semantics.
        assert_eq!(plan.added, vec!["R3".to_string()]);
        assert_eq!(plan.updated, vec!["R1".to_string()]);
        assert_eq!(plan.removed, vec!["R2".to_string()]);
        assert_eq!(
            plan.union_ids(),
            vec!["R3".to_string(), "R1".to_string(), "R2".to_string()],
            "union_ids concats added, updated, removed in that order"
        );
    }

    /// `compute_apply_mutation` with `--no-remove` AND a remove op
    /// errors with the canonical `--no-remove` message — the gate lives
    /// inside the compute phase, so dry-run and live apply surface it
    /// identically.
    #[test]
    fn compute_apply_mutation_no_remove_errors_identically() {
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
summary = "first"
"#;
        let doc: TomlValue = toml::from_str(fixture).unwrap();
        let ops: JsonValue = serde_json::from_str(r#"[{"op":"remove","id":"R1"}]"#).unwrap();
        let err = compute_apply_mutation(&doc, "items", &ops, true).unwrap_err();
        assert!(
            err.to_string()
                .contains("is a remove op, but --no-remove was set"),
            "expected --no-remove gate message; got: {err}"
        );
    }
}
