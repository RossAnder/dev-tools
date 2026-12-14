//! The ledger verbs over `[[items]]`: add, add-many, update, remove, the
//! minting `apply`, next-id, backfill and fingerprint, with `--dedupe-by`,
//! the `dedup_id` auto-populate hooks and the disposition status table.

use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value as JsonValue;
use toml::Value as TomlValue;

use super::{
    AddManyOutcome, DedupId, GuardedPlan, MutationPlan, StalePolicy, add_many_with_dedupe,
    compute_apply_mutation_with, defaults_base, is_empty_json, items_add_value_to,
    items_next_id_in, items_remove_from, items_update_value_to, merge_row_over_base,
    next_id_number, record_id_high_water, refuse_supplied_id, validate_id_prefix, with_leading_id,
};
use crate::convert::{json_type_name, str_field, toml_to_json, walk_json_path};
use crate::dedup::{FINGERPRINTED_FIELDS, tier_b_fingerprint_json, tier_b_fingerprint_table};
use crate::io::{capture_row_id, item_id, items_array, items_array_mut};

/// Env-var kill switch for every `dedup_id` auto-populate path. Any
/// value (even empty) disables the hook; the user opts out by simply
/// exporting the variable. Documented in README as the rollback lever.
const DEDUP_ID_KILL_SWITCH: &str = "TOMLCTL_NO_DEDUP_ID";

/// Return `true` iff auto-populate of `dedup_id` should be skipped on
/// this invocation. Checked at every write-funnel hook site.
///
/// Exposed to the CLI dispatch layer so `items backfill-dedup-id` can
/// short-circuit to the documented `disabled-by-env` output without touching
/// the ledger. The backfill subcommand is the one explicit-intent write path
/// whose no-op cue is cleaner at the dispatch boundary than inside a compute
/// helper — every other funnel (add / update / apply / add-many) checks the
/// flag inside the per-funnel hook because the flag only gates the
/// auto-populate side-effect, not the whole operation.
pub(crate) fn dedup_id_disabled() -> bool {
    crate::invocation::env_var_os(DEDUP_ID_KILL_SWITCH).is_some_and(|v| v.into_string().is_ok())
}

/// Auto-populate `dedup_id` on a single-item add. If the caller already
/// set `dedup_id` on the payload (any non-null JSON value), preserve the
/// explicit value. Otherwise compute `tier_b_fingerprint_json` from the
/// payload's fingerprinted fields and insert it.
///
/// Honours `TOMLCTL_NO_DEDUP_ID`: when set, returns without touching `obj`.
///
/// **Ordering vs `--dedupe-by`**: callers go through
/// `items_add_value_with_dedupe_to`, which runs the pre-scan BEFORE
/// delegating to `items_add_value_to` (the single write funnel that hooks
/// into this helper). On a dedupe-match there is no write and no
/// fingerprint computation; on a miss the auto-populate runs as normal.
/// The caller never sees an auto-populated `dedup_id` influence its own
/// pre-scan — preserving `--dedupe-by`'s "raw-equality-on-named-fields"
/// contract.
pub(super) fn apply_dedup_id_on_add(obj: &mut serde_json::Map<String, JsonValue>) {
    if dedup_id_disabled() {
        return;
    }
    // "Explicit" = caller put a `dedup_id` key in the payload. A null value
    // is treated as "unset this field" per the rest of the codebase (see
    // `is_empty_json`): we preserve the existing behaviour (skip) by
    // leaving the caller's null in place — it gets stripped on merge.
    if obj.contains_key("dedup_id") {
        return;
    }
    let fp = tier_b_fingerprint_json(obj);
    obj.insert("dedup_id".to_string(), JsonValue::String(fp));
}

/// Auto-populate `dedup_id` on a single-item update. Four branches
/// (documented in the README Contracts section), where "touches a
/// fingerprinted field" means either a non-empty patch value for one or an
/// `unset` entry naming one the row actually carries:
///   1. Patch explicitly sets `dedup_id` (non-empty string): preserve — no recompute.
///   2. The update touches a fingerprinted field AND does not set `dedup_id`:
///      recompute from the post-merge, post-unset state.
///   3. The update does NOT touch a fingerprinted field AND existing item lacks
///      `dedup_id`: leave absent — `items backfill-dedup-id` is the
///      explicit upgrade path for legacy ledgers.
///   4. The update does NOT touch a fingerprinted field AND existing item HAS
///      `dedup_id`: preserve existing — nothing changed an input to the
///      fingerprint, so the existing digest is still correct.
///
/// Honours `TOMLCTL_NO_DEDUP_ID`.
///
/// `existing_tbl` is the item as it looks BEFORE the merge runs; `patch_obj`
/// is the merge delta and `unset` the key list the caller strips AFTER the
/// merge. Branch 2 builds an in-memory view of "existing plus patch minus
/// unset" restricted to the five fingerprinted fields, hashes that, and
/// stashes the result back into the patch so the downstream merge loop
/// writes it as a normal key-value. Computing before the unset removals
/// would digest a row state that never lands on disk.
///
/// An `unset` naming `dedup_id` still wins: the recomputed digest goes into
/// the patch, the merge writes it, and the caller's removal loop then drops
/// it. That same two-step is the repair for any row whose digest no longer
/// matches its fields — `items update --unset dedup_id` then
/// `items backfill-dedup-id`, since backfill preserves any `dedup_id`
/// already present rather than refreshing it.
///
/// **`{"dedup_id": null}` case**: a JSON null on `dedup_id` is NOT "remove
/// the existing digest" — it's "patch didn't meaningfully touch this
/// field". `is_empty_json` already filters null/empty values out of
/// the merge loop, so the existing value survives untouched. This helper
/// treats a null or empty-string `dedup_id` as "absent in patch" for
/// branch-classification purposes, matching the downstream merge behaviour.
pub(super) fn apply_dedup_id_on_update(
    existing_tbl: &toml::Table,
    patch_obj: &mut serde_json::Map<String, JsonValue>,
    unset: &[String],
) {
    if dedup_id_disabled() {
        return;
    }
    // Branch 1: explicit non-empty `dedup_id` in patch — preserve as-is.
    // Treat null / empty-string as "absent" because `is_empty_json` will
    // strip them in the merge loop; preservation of the existing value
    // is what the user ends up seeing either way.
    let explicit_dedup_id = patch_obj
        .get("dedup_id")
        .map(|v| {
            !matches!(v, JsonValue::Null) && !matches!(v, JsonValue::String(s) if s.is_empty())
        })
        .unwrap_or(false);
    if explicit_dedup_id {
        return;
    }
    // Branch classification by "does this update touch any fingerprinted field"?
    // `is_empty_json` would strip null/empty, so those don't count as
    // touches either — a patch with `{"file": null}` is semantically "don't
    // change file" and should not trigger a recompute.
    let patch_touches = FINGERPRINTED_FIELDS.iter().any(|k| {
        patch_obj
            .get(*k)
            .map(|v| !is_empty_json(v))
            .unwrap_or(false)
    });
    // An `unset` of a fingerprinted field the row does not carry removes
    // nothing, so it leaves every fingerprint input as it was — treating it
    // as a touch would churn digests on a no-op removal.
    let unset_touches = unset.iter().any(|k| {
        FINGERPRINTED_FIELDS.contains(&k.as_str()) && existing_tbl.contains_key(k.as_str())
    });
    if !patch_touches && !unset_touches {
        // Branches 3 and 4: no-op — existing value (absent or present)
        // stays untouched. Branch 3 intentionally does NOT silently
        // populate on an unrelated update; `items backfill-dedup-id` is
        // the canonical upgrade path for legacy ledgers.
        return;
    }
    // Branch 2: recompute from the post-merge, post-unset view.
    let fp = merged_fingerprint(existing_tbl, patch_obj, unset);
    patch_obj.insert("dedup_id".to_string(), JsonValue::String(fp));
}

/// Build the fingerprint from the post-merge, post-unset view of the five
/// fingerprinted fields. For each field: `unset` wins with the empty string
/// (the caller's removal loop runs after the merge); otherwise a non-empty
/// patch string wins; otherwise fall back to `existing_tbl`'s value via
/// `str_field` (empty string on missing / non-string). This is the recompute
/// branch of `apply_dedup_id_on_update`.
fn merged_fingerprint(
    existing_tbl: &toml::Table,
    patch_obj: &serde_json::Map<String, JsonValue>,
    unset: &[String],
) -> String {
    // Build a fresh JSON object holding just the five fingerprinted fields
    // with their post-merge values, then feed it to the canonical JSON-side
    // fingerprinter. This stays in sync with `tier_b_fingerprint_json` —
    // same helper, same field order, same truncation.
    let mut merged = serde_json::Map::with_capacity(FINGERPRINTED_FIELDS.len());
    for &key in &FINGERPRINTED_FIELDS {
        let resolved = if unset.iter().any(|k| k == key) {
            ""
        } else {
            let from_patch = patch_obj.get(key).and_then(|v| match v {
                JsonValue::String(s) if !s.is_empty() => Some(s.as_str()),
                _ => None,
            });
            from_patch.unwrap_or_else(|| str_field(existing_tbl, key))
        };
        merged.insert(key.to_string(), JsonValue::String(resolved.to_string()));
    }
    tier_b_fingerprint_json(&merged)
}

/// Tier-B digest of one stored row, with the field values it hashed.
///
/// The `fields` keys are read off `FINGERPRINTED_FIELDS` rather than
/// transcribed, so the emitted object cannot name a set the hash does not
/// use. The not-found wording is the one `items_get_from` bails with.
pub(crate) fn items_fingerprint(doc: &TomlValue, id: &str) -> Result<JsonValue> {
    for item in items_array(doc, "items") {
        if item_id(item) != Some(id) {
            continue;
        }
        let Some(tbl) = item.as_table() else { continue };
        let fields: serde_json::Map<String, JsonValue> = FINGERPRINTED_FIELDS
            .iter()
            .map(|f| ((*f).to_string(), JsonValue::from(str_field(tbl, f))))
            .collect();
        return Ok(serde_json::json!({
            "id": id,
            "tier": "B",
            "dedup_id": tier_b_fingerprint_table(tbl),
            "fields": fields,
        }));
    }
    bail!(
        "no item with id = {} (run `tomlctl items list <file> --pluck id` to enumerate available ids)",
        id
    )
}

#[cfg(test)]
pub(crate) fn items_add(doc: &mut TomlValue, json: &str) -> Result<()> {
    items_add_to(doc, "items", json)
}

/// Array-parametric `items add`. See `List --array`.
pub(crate) fn items_add_to(doc: &mut TomlValue, array_name: &str, json: &str) -> Result<()> {
    let patch: JsonValue = serde_json::from_str(json).context(
        "parsing --json (expected JSON object, e.g. `{\"id\":\"R1\",\"status\":\"resolved\"}`)",
    )?;
    items_add_value_to(doc, patch, array_name)
}

/// Walk a candidate ledger item by dotted path and convert ONLY the
/// leaf to JSON, mirroring the narrowing semantics of `walk_json_path`
/// (object descent only — no array-index segments). Used by
/// `find_dedupe_match` to compare a payload-side `walk_json_path` result
/// against the candidate's same-path leaf without materialising the
/// candidate's entire `TomlValue::Table` tree as `JsonValue` first. The
/// returned `Option<JsonValue>` matches `walk_json_path`'s `Option<&JsonValue>`
/// shape under `lhs.as_ref() == rhs` so equality semantics (including the
/// missing-on-both-sides convention) carry through unchanged.
fn narrow_toml_field(item: &TomlValue, path: &str) -> Option<JsonValue> {
    let mut cur = item;
    for seg in path.split('.') {
        match cur {
            TomlValue::Table(t) => {
                cur = t.get(seg)?;
            }
            _ => return None,
        }
    }
    Some(toml_to_json(cur))
}

/// Scan `doc[array_name]` for the first existing item whose values at every
/// path in `fields` equal the corresponding values in `payload`. Returns the
/// item's `id` on match, `None` if no match.
///
/// Semantics:
///   - Each entry of `fields` is a dotted path interpreted by
///     `walk_json_path` (object descent only; no array-index segments).
///   - Each candidate field is narrowed to a leaf-only JSON value via
///     `narrow_toml_field`, so the comparison happens in JSON space without
///     materialising the whole candidate item. This keeps "raw JSON
///     equality" stable regardless of TOML surface differences (e.g. a
///     TOML datetime and a JSON string land as `JsonValue::String(...)`
///     in both the candidate and the payload views after coercion).
///   - Missing-on-both-sides is treated as equal (the shared `None`).
///     Missing-on-only-one-side is unequal.
///   - ALL fields must match (logical AND). Empty `fields` returns `None`;
///     callers use the absent-flag path for "no dedupe".
///
/// Deliberately **not** typed-coerced: the `--where` predicate family
/// supports `@int:5`, `@date:2026-04-18` etc. for typed comparison, but
/// `--dedupe-by` does not. Callers wanting a typed compare should use
/// `--where` to pre-filter and a separate script to decide. The help
/// text on `--dedupe-by` documents this.
///
/// **`--dedupe-by` does NOT implicitly include `dedup_id`**. Callers who
/// want fingerprint-based dedup must pass `--dedupe-by dedup_id`
/// explicitly. Keeping the flag orthogonal to the dedup-id auto-populate
/// lets a caller opt into one without the other.
pub(crate) fn find_dedupe_match(
    doc: &TomlValue,
    array_name: &str,
    payload: &JsonValue,
    fields: &[String],
) -> Option<String> {
    if fields.is_empty() {
        return None;
    }
    for item in items_array(doc, array_name) {
        // Narrow per-dedupe-field to a leaf JSON conversion instead of
        // materialising the whole candidate item via `toml_to_json`. Mirrors
        // the `narrow_toml_to_json` fast-path pattern in `query.rs`:
        // walking the dotted path through `TomlValue::Table` arms and only
        // converting the LEAF to JSON keeps the per-row scan cost O(field
        // depth) rather than O(row size). For batch add-many on an N-item
        // ledger with M dedupe rows, this avoids O(N × ledger_size) full-
        // tree clones.
        let all_match = fields.iter().all(|f| {
            let lhs = narrow_toml_field(item, f);
            let rhs = walk_json_path(payload, f);
            lhs.as_ref() == rhs
        });
        if all_match {
            // Prefer the candidate-item's id (from the table) over walking
            // the JSON again; this matches `item_id`'s contract exactly.
            if let Some(id) = item_id(item) {
                return Some(id.to_string());
            }
            // Fallback: item lacks an id field. Return an empty string
            // sentinel so the caller can still surface "matched but
            // untagged" without panicking. In practice every ledger item
            // carries an id.
            return Some(String::new());
        }
    }
    None
}

/// Outcome of a dedupe-aware `items add`. `Added` = appended a fresh
/// row. `Skipped { matched_id }` = pre-scan found an existing row whose
/// dedupe-field values equal the payload's; the doc is left untouched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AddOutcome {
    Added,
    Skipped { matched_id: String },
}

/// Dedupe-aware wrapper around `items_add_value_to`. Empty `fields`
/// short-circuits to the current behaviour (append unconditionally,
/// return `Added`). A non-empty slice runs the pre-scan under the
/// caller-held lock; on match the outcome reports the matched id and
/// the doc is not mutated; on no-match we delegate to
/// `items_add_value_to` for the real insert.
pub(crate) fn items_add_value_with_dedupe_to(
    doc: &mut TomlValue,
    patch: JsonValue,
    array_name: &str,
    dedupe_fields: &[String],
) -> Result<AddOutcome> {
    if !dedupe_fields.is_empty()
        && let Some(matched_id) = find_dedupe_match(doc, array_name, &patch, dedupe_fields)
    {
        return Ok(AddOutcome::Skipped { matched_id });
    }
    items_add_value_to(doc, patch, array_name)?;
    Ok(AddOutcome::Added)
}

#[cfg(test)]
pub(crate) fn items_update(
    doc: &mut TomlValue,
    id: &str,
    json: &str,
    unset: &[String],
) -> Result<()> {
    items_update_to(doc, "items", id, json, unset)
}

/// Array-parametric `items update`. See `List --array`.
pub(crate) fn items_update_to(
    doc: &mut TomlValue,
    array_name: &str,
    id: &str,
    json: &str,
    unset: &[String],
) -> Result<()> {
    let patch: JsonValue = serde_json::from_str(json)
        .context("parsing --json (expected JSON object, e.g. `{\"status\":\"resolved\"}`)")?;
    items_update_value_to(doc, array_name, id, patch, unset)
}

pub(crate) fn items_next_id(doc: &TomlValue, prefix: &str) -> Result<String> {
    items_next_id_in(doc, "items", prefix)
}

/// Sibling of `items_next_id` that scans the ledger's existing ids,
/// infers the (single) letter prefix in use, and delegates to `items_next_id`.
/// Used by `items next-id --infer-from-file` when the caller doesn't want to
/// hard-code the prefix in the invocation — the canonical case being an agent
/// that's handed an arbitrary `<ledger>` path and needs to mint the next id
/// without knowing whether it's an R / O / E (or future) schema.
///
/// Prefix extraction: for each `id` in `[[items]]`, split at the first ASCII
/// digit; everything before the digit is the prefix. Ids with no digit, or
/// ids that start with a digit (empty prefix), are skipped — they can't
/// participate in the monotonic `{prefix}{n}` scheme regardless.
///
/// Error messages are load-bearing (tests assert byte-for-byte):
///
/// - Zero items / zero extractable prefixes: `--infer-from-file requires a
///   non-empty ledger or explicit --prefix`
/// - Multiple distinct prefixes: `--infer-from-file found multiple prefixes
///   ({sorted-csv}); pass --prefix explicitly` — sorted alphabetically so
///   the message is deterministic regardless of item order on disk.
pub(crate) fn items_infer_and_next_id(doc: &TomlValue) -> Result<String> {
    let mut prefixes: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for item in items_array(doc, "items") {
        if let Some(id) = item_id(item)
            && let Some(split) = id.find(|c: char| c.is_ascii_digit())
            && split > 0
        {
            prefixes.insert(id[..split].to_string());
        }
    }
    match prefixes.len() {
        0 => bail!(
            "--infer-from-file requires a non-empty ledger or explicit --prefix (the file has no items with a letter-prefixed `id` to infer from; pass --prefix R/O/A/E directly)"
        ),
        1 => {
            let prefix = prefixes.into_iter().next().expect("len == 1");
            items_next_id(doc, &prefix)
        }
        _ => {
            let joined = prefixes.into_iter().collect::<Vec<_>>().join(", ");
            bail!(
                "--infer-from-file found multiple prefixes ({}); pass --prefix explicitly",
                joined
            )
        }
    }
}

/// Append each row in `rows` to `array_name` inside `doc`, stamping fields
/// from `defaults` first (when `Some`) and shallow-merging per-row keys on
/// top (per-row wins on conflict). Each row must be a JSON object; an
/// array/scalar row is rejected with `row N: must be a JSON object`. Date
/// coercion for `DATE_KEYS` is inherited from `items_add_value_to` — this
/// helper does not reimplement it.
///
/// The batch aborts on the first bad row. No explicit rollback is needed:
/// the caller holds the file lock and all mutation is in-memory until the
/// outer `mutate_doc` persists. Returns the number of rows appended.
pub(crate) fn items_add_many(
    doc: &mut TomlValue,
    array_name: &str,
    rows: &[JsonValue],
    defaults: Option<&JsonValue>,
) -> Result<usize> {
    // Pre-validate defaults once and share the `base` + per-row merge shape
    // with `items_add_many_with_dedupe`.
    let base = defaults_base(defaults)?;
    for (i, row) in rows.iter().enumerate() {
        let row_obj = row.as_object().ok_or_else(|| {
            anyhow!(
                "row {}: must be a JSON object (e.g. {{\"id\":\"R1\",\"summary\":\"...\"}}); got JSON {}",
                i + 1,
                crate::convert::json_type_name(row)
            )
        })?;
        let merged = merge_row_over_base(&base, row_obj);
        items_add_value_to(doc, JsonValue::Object(merged), array_name)
            .with_context(|| {
                format!(
                    "row {} (per-row add failed; row must be a JSON object with at minimum an `id` field)",
                    i + 1
                )
            })?;
    }
    Ok(rows.len())
}

/// Append `rows` to `array_name` with no defaults. Thin wrapper over
/// `items_add_many` so the `array-append` dispatch site stays a one-liner.
pub(crate) fn array_append(
    doc: &mut TomlValue,
    array_name: &str,
    rows: &[JsonValue],
) -> Result<usize> {
    items_add_many(doc, array_name, rows, None)
}

/// A `GuardedPlan` together with the ids minted for its id-less add ops, in
/// op order.
#[derive(Debug, Clone)]
pub(crate) struct MintedPlan {
    pub(crate) guarded: GuardedPlan,
    pub(crate) ids: Vec<String>,
}

/// The CLI's `items apply`. Under `id_prefix`, each add op whose row carries
/// no `id` gets the next of a contiguous run of `{prefix}{n}` ids numbered
/// from `doc` as it stands, and an add op carrying one is refused. The ops
/// then run through `compute_apply_mutation_with`, and the removals that
/// landed raise `[id_high_water]` on the new doc.
pub(crate) fn compute_apply_mutation_minting(
    doc: &TomlValue,
    array_name: &str,
    ops: &JsonValue,
    no_remove: bool,
    policy: StalePolicy,
    id_prefix: Option<&str>,
) -> Result<MintedPlan> {
    let mut ids = Vec::new();
    let minted_ops;
    let ops = match (id_prefix, ops) {
        (Some(prefix), JsonValue::Array(arr)) => {
            let mut next = next_id_number(doc, array_name, prefix)?;
            let mut out = Vec::with_capacity(arr.len());
            for (i, op) in arr.iter().enumerate() {
                let mut op = op.clone();
                if let Some(obj) = op.as_object_mut()
                    && obj.get("op").and_then(JsonValue::as_str) == Some("add")
                    && let Some(JsonValue::Object(row)) = obj.get_mut("json")
                {
                    refuse_supplied_id(row).with_context(|| format!("op {}", i + 1))?;
                    let id = format!("{prefix}{next}");
                    next += 1;
                    *row = with_leading_id(std::mem::take(row), &id);
                    ids.push(id);
                }
                out.push(op);
            }
            minted_ops = JsonValue::Array(out);
            &minted_ops
        }
        (Some(prefix), _) => {
            validate_id_prefix(prefix)?;
            ops
        }
        (None, _) => ops,
    };
    let mut guarded = compute_apply_mutation_with(doc, array_name, ops, no_remove, policy)?;
    record_id_high_water(&mut guarded.plan.new_doc, array_name, &guarded.plan.removed)?;
    Ok(MintedPlan { guarded, ids })
}

/// Pure sibling of `items_remove_from`. Clones `doc`, runs the
/// remove on the clone, and records the removed id. Errors identically
/// to the live path (`no item with id = {id}`). `added` and `updated`
/// stay empty.
pub(crate) fn compute_remove_mutation(
    doc: &TomlValue,
    array_name: &str,
    id: &str,
) -> Result<MutationPlan> {
    let mut new_doc = doc.clone();
    items_remove_from(&mut new_doc, array_name, id)?;
    Ok(MutationPlan {
        new_doc,
        added: Vec::new(),
        updated: Vec::new(),
        removed: vec![id.to_string()],
        skipped: Vec::new(),
    })
}

/// The CLI's `items remove`: `compute_remove_mutation` with the removed id
/// raising `[id_high_water]` on the new doc.
pub(crate) fn compute_remove_mutation_recorded(
    doc: &TomlValue,
    array_name: &str,
    id: &str,
) -> Result<MutationPlan> {
    let mut plan = compute_remove_mutation(doc, array_name, id)?;
    record_id_high_water(&mut plan.new_doc, array_name, &plan.removed)?;
    Ok(plan)
}

/// Pure compute-phase helper for `items backfill-dedup-id`. Clones the
/// doc, walks every item in `array_name`, and populates `dedup_id` on any
/// item that lacks the field via `tier_b_fingerprint` over the same five
/// fingerprinted fields (`file`, `summary`, `severity`, `category`,
/// `symbol`) that `apply_dedup_id_on_add` uses at the add-path funnel.
///
/// Items that already carry a `dedup_id` (any non-null TOML value) are
/// preserved byte-for-byte — preservation is a hard contract. If a legacy
/// `dedup_id` is "wrong" (e.g. produced by an earlier fingerprint version),
/// the backfill subcommand is NOT the fix — the caller must explicitly
/// `items update --json '{"dedup_id":"..."}'` to rewrite it.
///
/// The returned plan records each newly-populated item's `id` in
/// `plan.updated` (in input order). Items lacking an `id` field also get
/// their fingerprint written but surface in `plan.updated` as an empty
/// string — mirroring `compute_apply_mutation`'s per-op id capture contract
/// so the CLI layer's `would_backfill` / `backfilled` count stays faithful
/// to the number of items actually touched. `plan.added` and `plan.removed`
/// stay empty.
///
/// **Kill-switch handling**: intentionally does NOT check
/// `dedup_id_disabled()` — the CLI dispatch layer handles that branch BEFORE
/// calling this helper, so callers that reach here want the backfill to run
/// regardless of env state. Keeping the check outside this function lets
/// the dispatch emit the documented `{"ok":true,"backfilled":0,"reason":
/// "disabled-by-env"}` shape without an extra layer of plumbing.
///
/// **Error surface**: errors identically to `items_array_mut` (bails when
/// the named array exists but isn't an array-of-tables). Empty-array (array
/// absent or zero items) returns an empty-`updated` plan, letting the
/// dispatch skip the write and emit `{"ok":true,"backfilled":0}`.
pub(crate) fn compute_backfill_mutation(doc: &TomlValue, array_name: &str) -> Result<MutationPlan> {
    let mut new_doc = doc.clone();
    let mut updated: Vec<String> = Vec::new();
    // `items_array_mut` auto-creates the array if missing; this keeps the
    // "empty ledger" path a trivial zero-item walk instead of a bail. Write
    // paths across the rest of this module rely on the same semantics.
    let arr = items_array_mut(&mut new_doc, array_name)?;
    for item in arr.iter_mut() {
        // Only table-shaped items participate. Scalar/array entries (unusual
        // in a [[items]] layout but structurally possible for an arbitrary
        // `--array` target) are skipped — they have no field to write into
        // and no fingerprinted fields to read.
        let Some(tbl) = item.as_table_mut() else {
            continue;
        };
        // Contract: preserve any existing `dedup_id` regardless of its value.
        // A present-but-empty-string `dedup_id` is still a deliberate caller
        // choice (`apply_dedup_id_on_update` treats empty-string as "absent
        // in patch" for the RECOMPUTE decision, but not for backfill —
        // backfill only ever FILLS IN a missing field, never overwrites).
        // If a legacy empty value needs replacing, the caller uses
        // `items update`.
        if tbl.contains_key("dedup_id") {
            continue;
        }
        // Use the TOML-side `tier_b_fingerprint_table` over the item table
        // so the backfill digest is byte-identical to what `find-duplicates
        // --tier B` produces. The JSON-side sibling in
        // `apply_dedup_id_on_add` is used at the add path because that path
        // starts from a JSON `Map` payload; here we have the parsed TOML
        // table directly, avoiding an intermediate `toml_to_json` clone.
        // The `_table` variant takes `&Table` directly, so the walk over
        // every item in the array costs no per-row `tbl.clone()`.
        let fp = tier_b_fingerprint_table(tbl);
        let id = tbl
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        tbl.insert("dedup_id".to_string(), TomlValue::String(fp));
        updated.push(id);
    }
    Ok(MutationPlan {
        new_doc,
        added: Vec::new(),
        updated,
        removed: Vec::new(),
        skipped: Vec::new(),
    })
}

/// Dedupe-aware sibling of `items_add_many`. Empty `dedupe_fields`
/// replicates the existing semantics (append every row, return
/// `added == rows.len()`). A non-empty slice runs `find_dedupe_match` on
/// the current doc state before each row; rows that match an existing
/// item are skipped and recorded.
///
/// Atomicity: the caller holds the exclusive lock for the whole
/// operation via `mutate_doc` / `mutate_doc_conditional`, so the
/// pre-scan, the conditional append, and any subsequent pre-scans (each
/// of which observes freshly-added rows from earlier iterations) all
/// happen inside the same critical section. No concurrent writer can
/// slip an identical row between our scan and our append.
///
/// Intra-batch self-dedup: if two rows in the SAME payload would match
/// each other, the second one dedupes against the first because the
/// first has already been appended to `doc`. This is usually what the
/// caller wants (NDJSON with accidental repeats in one pipe).
pub(crate) fn items_add_many_with_dedupe(
    doc: &mut TomlValue,
    array_name: &str,
    rows: &[JsonValue],
    defaults: Option<&JsonValue>,
    dedupe_fields: &[String],
    id_prefix: Option<&str>,
) -> Result<AddManyOutcome> {
    add_many_with_dedupe(
        doc,
        array_name,
        rows,
        defaults,
        dedupe_fields,
        id_prefix,
        DedupId::Populate,
    )
}

/// Pure sibling of `items_add_to` / `items_add_value_to`. Clones the
/// doc, runs the existing add pipeline on the clone, and records the new
/// item's `id` (or empty string if the payload omitted one) in
/// `plan.added`. Errors are byte-identical to the live path
/// (`--json must be a JSON object`, date-coerce failures, etc.) since the
/// same `items_add_value_to` funnel is used.
///
/// `apply_dedup_id_on_add` runs inside `items_add_value_to`, so the
/// dry-run preview is byte-equivalent to a live add even when dedup_id
/// auto-population fires — both paths observe the same env state.
///
/// Takes a parsed `&JsonValue` so the dispatch layer's dedupe / no-dedupe
/// dry-run branches share one parse path and cannot drift on the
/// `parsing --json` context message. Cloning the patch here (rather than
/// forcing the caller to hand ownership in) keeps the compute helper a
/// pure-by-ref function the tests can call multiple times on the same
/// `JsonValue` fixture.
pub(crate) fn compute_add_mutation(
    doc: &TomlValue,
    array_name: &str,
    patch: &JsonValue,
) -> Result<MutationPlan> {
    // Capture the patch's id (if any) BEFORE mutation so the plan reports
    // the same id the live path would persist. An add with no `id` field
    // surfaces as an empty string, mirroring `compute_apply_mutation`'s
    // contract for ad-hoc add ops.
    // Per-plan id capture funnels through `capture_row_id` so this site,
    // the no-dedupe / dedupe arms of `compute_add_many_mutation`, and any
    // future single-row capture share one `unwrap_or("")` rule.
    let id = capture_row_id(patch);
    let mut new_doc = doc.clone();
    // Clone here so the caller's borrow is preserved. `items_add_value_to`
    // consumes the patch by-value (it feeds owned `(String, JsonValue)`
    // pairs into the merge loop without per-key clones); the price of a
    // single top-level Value clone here is dominated by the doc clone above.
    items_add_value_to(&mut new_doc, patch.clone(), array_name)?;
    Ok(MutationPlan {
        new_doc,
        added: vec![id],
        updated: Vec::new(),
        removed: Vec::new(),
        skipped: Vec::new(),
    })
}

/// Pure sibling of `items_add_many` / `items_add_many_with_dedupe`.
/// Empty `dedupe_fields` with no `id_prefix` runs `items_add_many` on a
/// cloned doc; otherwise runs `items_add_many_with_dedupe` and threads
/// `AddManyOutcome.ids` (minted ids included) into `plan.added` and
/// `AddManyOutcome.skipped_rows` into `plan.skipped`.
///
/// `defaults` carries the same `--defaults-json` shape the live `items
/// add-many` accepts; omitting it would make the dry-run preview diverge
/// from the live path's stamping of default fields.
///
/// Per-row id capture: rows lacking an `id` field surface in `plan.added`
/// as an empty string, matching `compute_apply_mutation`'s convention.
/// On the dedupe path, only rows that successfully appended contribute
/// to `plan.added`; skipped rows surface in `plan.skipped` instead.
pub(crate) fn compute_add_many_mutation(
    doc: &TomlValue,
    array_name: &str,
    rows: &[JsonValue],
    defaults: Option<&JsonValue>,
    dedupe_fields: &[String],
    id_prefix: Option<&str>,
) -> Result<MutationPlan> {
    let mut new_doc = doc.clone();
    if dedupe_fields.is_empty() && id_prefix.is_none() {
        // Pre-capture ids from the input rows. `items_add_many` returns
        // only a count; we walk the rows once before delegating so the
        // plan can report ids in input order. A row that fails validation
        // inside `items_add_many` (non-object) errors before any partial
        // ids leak — the discarded `Result` is the same surface as the
        // live path.
        let mut added: Vec<String> = Vec::with_capacity(rows.len());
        for row in rows {
            // Shared `capture_row_id` keeps this no-dedupe arm in step
            // with `compute_add_mutation` and the dedupe arm below.
            added.push(capture_row_id(row));
        }
        let count = items_add_many(&mut new_doc, array_name, rows, defaults)?;
        // Defensive: trim to the number of rows actually appended so the
        // plan never claims more ids than the live path persisted.
        added.truncate(count);
        Ok(MutationPlan {
            new_doc,
            added,
            updated: Vec::new(),
            removed: Vec::new(),
            skipped: Vec::new(),
        })
    } else {
        // `outcome.ids` holds the id of each appended row as written —
        // minted under `id_prefix` — so skipped rows contribute nothing.
        let outcome = items_add_many_with_dedupe(
            &mut new_doc,
            array_name,
            rows,
            defaults,
            dedupe_fields,
            id_prefix,
        )?;
        debug_assert_eq!(outcome.ids.len(), outcome.added);
        Ok(MutationPlan {
            new_doc,
            added: outcome.ids,
            updated: Vec::new(),
            removed: Vec::new(),
            skipped: outcome.skipped_rows,
        })
    }
}

/// Pure sibling of `items_update_to` / `items_update_value_to`.
/// Clones the doc, runs the update pipeline on the clone, and records
/// the touched id in `plan.updated`. Errors are byte-identical to the
/// live path (`no item with id = {id}`, `--json must be a JSON object`,
/// date-coerce failures, etc.).
///
/// `apply_dedup_id_on_update` runs inside `items_update_value_to`, so
/// the dry-run preview is byte-equivalent to a live update even when
/// the dedup_id-recompute branch fires.
pub(crate) fn compute_update_mutation(
    doc: &TomlValue,
    array_name: &str,
    id: &str,
    json: &str,
    unset: &[String],
) -> Result<MutationPlan> {
    let mut new_doc = doc.clone();
    items_update_to(&mut new_doc, array_name, id, json, unset)?;
    Ok(MutationPlan {
        new_doc,
        added: Vec::new(),
        updated: vec![id.to_string()],
        removed: Vec::new(),
        skipped: Vec::new(),
    })
}

/// Pure sibling of `array_append`. Thin forward to
/// `compute_add_many_mutation` with no defaults and no dedupe — the
/// `array-append` subcommand deliberately does not expose either.
pub(crate) fn compute_array_append_mutation(
    doc: &TomlValue,
    array_name: &str,
    rows: &[JsonValue],
) -> Result<MutationPlan> {
    compute_add_many_mutation(doc, array_name, rows, None, &[], None)
}

/// A status that closes an item: the schema's dispositions other than `open`.
/// Anything else — an absent status included — reads as `open`, which is the
/// schema's fail-soft rule and the one selection every ledger verb shares.
pub(crate) fn is_terminal_status(status: &str) -> bool {
    matches!(
        status,
        "fixed" | "wontfix" | "verified-clean" | "deferred" | "applied" | "wontapply" | "discarded"
    )
}

/// The companion fields each disposition status owns, as `(field, required)`
/// pairs. A required field must be present and non-empty under its status;
/// every listed field is removed when an item leaves that status. A status
/// absent from the table, `open` included, owns no fields.
pub const STATUS_COMPANIONS: &[(&str, &[(&str, bool)])] = &[
    ("fixed", &[("resolved", true), ("resolution", true)]),
    ("applied", &[("resolved", true), ("resolution", true)]),
    (
        "deferred",
        &[("defer_reason", true), ("defer_trigger", true)],
    ),
    ("wontfix", &[("wontfix_rationale", true)]),
    ("wontapply", &[("wontapply_rationale", true)]),
    ("verified-clean", &[("verified_note", true)]),
    ("discarded", &[("discard_reason", false)]),
];

/// The `(field, required)` pairs [`STATUS_COMPANIONS`] lists for `status`.
pub(crate) fn status_companions(status: &str) -> &'static [(&'static str, bool)] {
    STATUS_COMPANIONS
        .iter()
        .find(|(s, _)| *s == status)
        .map_or(&[], |(_, fields)| fields)
}

/// Typed error for disposition-specific required-field validation.
///
/// The `[[items]]` ledger schema couples `status` to the companion fields in
/// [`STATUS_COMPANIONS`]. Every read/write path in this module reaches into
/// `TomlValue::Table` directly, so without this check a row with
/// `status = "deferred"` but missing `defer_reason` parses as valid TOML and
/// only surfaces as malformed at render time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DispositionError {
    /// The payload is not a JSON object — disposition validation only makes
    /// sense over an object payload.
    NotAnObject { got: &'static str },
    /// `status` is required for disposition-specific validation but absent
    /// or non-string. (An item without `status` is malformed under the
    /// schema; the field is required for every `[[items]]` row.)
    MissingStatus,
    /// `status` is set to a disposition value (`fixed`, `applied`,
    /// `deferred`, `wontfix`, `wontapply`, `verified-clean`) but one or
    /// more of its required companion fields is missing or empty.
    MissingDispositionField { status: String, field: &'static str },
}

impl std::fmt::Display for DispositionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAnObject { got } => {
                write!(f, "item payload must be a JSON object; got {got}")
            }
            Self::MissingStatus => f.write_str("item is missing required field `status`"),
            Self::MissingDispositionField { status, field } => write!(
                f,
                "item with status=\"{status}\" is missing required field `{field}`"
            ),
        }
    }
}

impl std::error::Error for DispositionError {}

/// Zero-sized typed wrapper that exposes the disposition-required-field
/// check as `Item::validate`. The call sites in this module continue to
/// operate on `TomlValue::Table` / `JsonValue` directly — `Item` is a
/// namespace handle, not a parsed-row container — so adding this entry
/// point does not perturb the existing `items_*` flow.
pub(crate) struct Item;

impl Item {
    /// Validate that a JSON item payload satisfies the disposition-specific
    /// required-field cluster for its `status`. Returns `Ok(())` for the
    /// `open` status (no companion fields required) and for any unknown
    /// status (forward-compatible — new dispositions silently pass until
    /// the taxonomy here is widened). Items without a `status` field error
    /// with `MissingStatus`.
    ///
    /// The required fields are the `required` entries of
    /// [`STATUS_COMPANIONS`].
    ///
    /// "Missing" means absent OR present with an empty value (`""`, `[]`,
    /// `null`) — matching `is_empty_json` semantics so a placeholder field
    /// the agent never filled in is detected as a gap rather than papered
    /// over. `resolved` (a date) is required to be present and non-null;
    /// `is_empty_json` returns `false` for non-string non-null types so a
    /// JSON date string or number passes through.
    pub(crate) fn validate(value: &JsonValue) -> std::result::Result<(), DispositionError> {
        let JsonValue::Object(map) = value else {
            return Err(DispositionError::NotAnObject {
                got: json_type_name(value),
            });
        };
        let status = map
            .get("status")
            .and_then(|v| v.as_str())
            .ok_or(DispositionError::MissingStatus)?;
        let required = status_companions(status)
            .iter()
            .filter(|(_, required)| *required)
            .map(|(field, _)| *field);
        for field in required {
            let present = map.get(field).is_some_and(|v| !is_empty_json(v));
            if !present {
                return Err(DispositionError::MissingDispositionField {
                    status: status.to_string(),
                    field,
                });
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dedup::tier_b_fingerprint;
    use crate::items::tests::{dedupe_fixture, led};
    use crate::items::{items_apply, items_get, items_get_from, items_remove};
    use crate::query::{self, Predicate, Query};
    use crate::test_support::env_lock;

    #[test]
    fn every_companion_status_is_terminal() {
        for (status, _) in STATUS_COMPANIONS {
            assert!(is_terminal_status(status), "{status} must be terminal");
        }
        assert!(is_terminal_status("discarded"));
        assert!(!is_terminal_status("open"));
        assert!(!is_terminal_status(""));
    }

    #[test]
    fn items_add_promotes_iso_date_strings_to_datetime() {
        let mut doc = led();
        items_add(
            &mut doc,
            r#"{"id":"R5","file":"src/c.rs","line":1,"severity":"suggestion","effort":"trivial","category":"quality","summary":"baz","first_flagged":"2026-04-17","rounds":1,"status":"open"}"#,
        )
        .unwrap();
        let item = items_get(&doc, "R5").unwrap();
        assert_eq!(item["first_flagged"], "2026-04-17");
        let serialised = toml::to_string_pretty(&doc).unwrap();
        assert!(
            serialised.contains("first_flagged = 2026-04-17"),
            "expected raw TOML date literal, got:\n{serialised}"
        );
    }

    #[test]
    fn items_update_merges_patch() {
        let mut doc = led();
        items_update(
            &mut doc,
            "R1",
            r#"{"status":"fixed","resolved":"2026-04-17","resolution":"fix in def456","rounds":2}"#,
            &[],
        )
        .unwrap();
        let item = items_get(&doc, "R1").unwrap();
        assert_eq!(item["status"], "fixed");
        assert_eq!(item["rounds"], 2);
        assert_eq!(item["resolved"], "2026-04-17");
        assert_eq!(item["summary"], "foo", "unrelated field must be preserved");
    }

    #[test]
    fn items_next_id_respects_max_and_prefix() {
        let doc = led();
        assert_eq!(items_next_id(&doc, "R").unwrap(), "R5");
        assert_eq!(items_next_id(&doc, "O").unwrap(), "O1");
    }

    #[test]
    fn items_next_id_rejects_empty_prefix() {
        let doc = led();
        let err = items_next_id(&doc, "").unwrap_err();
        assert!(
            err.to_string().contains("prefix must not be empty"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn items_next_id_rejects_numeric_prefix() {
        let doc = led();
        let err = items_next_id(&doc, "123").unwrap_err();
        assert!(
            err.to_string().contains("prefix must not be all-digit"),
            "unexpected error: {err}"
        );
        // Single digit should also be rejected.
        assert!(items_next_id(&doc, "1").is_err());
    }

    #[test]
    fn items_add_does_not_coerce_non_date_keys() {
        let mut doc = led();
        items_add(
            &mut doc,
            r#"{"id":"R99","file":"2026-04-17","line":1,"severity":"suggestion","effort":"trivial","category":"quality","summary":"file name shaped like a date","first_flagged":"2026-04-17","rounds":1,"status":"open"}"#,
        )
        .unwrap();
        let item = items_get(&doc, "R99").unwrap();
        assert_eq!(item["file"], "2026-04-17");
        let serialised = toml::to_string_pretty(&doc).unwrap();
        assert!(
            serialised.contains(r#"file = "2026-04-17""#),
            "expected quoted string for non-date key, got:\n{serialised}"
        );
        assert!(
            serialised.contains("first_flagged = 2026-04-17"),
            "expected date literal for date key, got:\n{serialised}"
        );
    }

    #[test]
    fn items_apply_runs_batch_atomically() {
        let batch_ops = r#"[
            {"op":"add","json":{"id":"R5","file":"src/c.rs","line":1,"severity":"suggestion","effort":"trivial","category":"quality","summary":"baz","first_flagged":"2026-04-17","rounds":1,"status":"open"}},
            {"op":"update","id":"R1","json":{"status":"fixed","resolved":"2026-04-17","resolution":"fix in def456","rounds":2}},
            {"op":"remove","id":"R4"}
        ]"#;

        let mut doc_batch = led();
        items_apply(&mut doc_batch, batch_ops).unwrap();

        let mut doc_seq = led();
        items_add(
            &mut doc_seq,
            r#"{"id":"R5","file":"src/c.rs","line":1,"severity":"suggestion","effort":"trivial","category":"quality","summary":"baz","first_flagged":"2026-04-17","rounds":1,"status":"open"}"#,
        )
        .unwrap();
        items_update(
            &mut doc_seq,
            "R1",
            r#"{"status":"fixed","resolved":"2026-04-17","resolution":"fix in def456","rounds":2}"#,
            &[],
        )
        .unwrap();
        items_remove(&mut doc_seq, "R4").unwrap();

        let s_batch = toml::to_string_pretty(&doc_batch).unwrap();
        let s_seq = toml::to_string_pretty(&doc_seq).unwrap();
        assert_eq!(s_batch, s_seq);
    }

    // ----- items update --unset -------------------------------------------

    #[test]
    fn items_update_unset_removes_field() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
status = "deferred"
defer_reason = "blocked"
defer_trigger = "when channel lands"
summary = "something"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        items_update(
            &mut doc,
            "R1",
            r#"{"status":"open"}"#,
            &["defer_trigger".into(), "defer_reason".into()],
        )
        .unwrap();
        let item = items_get(&doc, "R1").unwrap();
        assert_eq!(item["status"], "open");
        assert!(item.get("defer_reason").is_none());
        assert!(item.get("defer_trigger").is_none());
        assert_eq!(item["summary"], "something");

        // No-op for absent key is fine.
        items_update(&mut doc, "R1", r#"{}"#, &["nonexistent_key".into()]).unwrap();
    }

    // ----- items add/update/remove/list/get --array -----------------------

    #[test]
    fn items_add_to_custom_array_appends_without_touching_items() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
summary = "existing"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        items_add_to(
            &mut doc,
            "rollback_events",
            r#"{"timestamp":"2026-04-18T00:00:00Z","command":"review-apply","cause":"test-R57","items":["R1"],"stash_ref":"stash@{0}"}"#,
        )
        .unwrap();

        // rollback_events has one entry; items untouched.
        let events = doc
            .get("rollback_events")
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(
            events[0].as_table().unwrap().get("cause").unwrap().as_str(),
            Some("test-R57")
        );
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn items_update_remove_list_get_honour_custom_array() {
        let src = r#"schema_version = 1

[[items]]
id = "I1"
status = "open"

[[audit]]
id = "A1"
status = "pending"
detail = "one"

[[audit]]
id = "A2"
status = "pending"
detail = "two"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();

        // query::run on `audit` with status=pending returns only the audit
        // rows — the adjacent `[[items]]` row must not leak into the result.
        let q = Query {
            predicates: vec![Predicate::Where {
                key: "status".into(),
                rhs: "pending".into(),
            }],
            ..Default::default()
        };
        let list = match query::run(&doc, "audit", &q).unwrap() {
            JsonValue::Array(a) => a,
            other => panic!("expected array, got {other:?}"),
        };
        assert_eq!(list.len(), 2);

        // items_get_from fetches by id from the named array.
        let got = items_get_from(&doc, "audit", "A1").unwrap();
        assert_eq!(got["detail"], "one");
        assert!(items_get_from(&doc, "audit", "I1").is_err());

        // items_update_to mutates the named array's record, not `items`.
        items_update_to(&mut doc, "audit", "A1", r#"{"status":"closed"}"#, &[]).unwrap();
        assert_eq!(
            items_get_from(&doc, "audit", "A1").unwrap()["status"],
            "closed"
        );
        assert_eq!(
            items_get_from(&doc, "items", "I1").unwrap()["status"],
            "open"
        );

        // items_remove_from drops from the named array only.
        items_remove_from(&mut doc, "audit", "A2").unwrap();
        let remaining_audit = doc.get("audit").and_then(|v| v.as_array()).unwrap();
        assert_eq!(remaining_audit.len(), 1);
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        assert_eq!(items.len(), 1);
    }

    // ----- indexed apply fast-path ----------------------------------------

    /// Pin the indexed-apply path's correctness: a batch with more than
    /// `ID_INDEX_BUILD_THRESHOLD` `update` ops triggers the HashMap-backed
    /// dispatch, and `add` / `remove` interleaved with updates must still
    /// produce the same final document as the linear-scan path would.
    #[test]
    fn items_apply_indexed_path_matches_linear_for_large_batch() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
status = "open"

[[items]]
id = "R2"
status = "open"

[[items]]
id = "R3"
status = "open"

[[items]]
id = "R4"
status = "open"

[[items]]
id = "R5"
status = "open"

[[items]]
id = "R6"
status = "open"

[[items]]
id = "R7"
status = "open"
"#;
        // 7 updates clear `ID_INDEX_BUILD_THRESHOLD` and trigger the indexed
        // path. Plus an add and a remove to exercise the post-add map
        // bump and post-remove map invalidation.
        let ops = r#"[
            {"op":"update","id":"R1","json":{"status":"fixed"}},
            {"op":"update","id":"R2","json":{"status":"fixed"}},
            {"op":"update","id":"R3","json":{"status":"fixed"}},
            {"op":"update","id":"R4","json":{"status":"fixed"}},
            {"op":"add","json":{"id":"R8","status":"open"}},
            {"op":"remove","id":"R5"},
            {"op":"update","id":"R6","json":{"status":"fixed"}},
            {"op":"update","id":"R8","json":{"status":"fixed"}},
            {"op":"update","id":"R7","json":{"status":"fixed"}}
        ]"#;
        let mut doc_indexed: TomlValue = toml::from_str(src).unwrap();
        items_apply(&mut doc_indexed, ops).unwrap();

        // Build the expected end state by replaying the same ops sequentially
        // through the per-op helpers (which take the linear-scan path).
        let mut doc_linear: TomlValue = toml::from_str(src).unwrap();
        items_update(&mut doc_linear, "R1", r#"{"status":"fixed"}"#, &[]).unwrap();
        items_update(&mut doc_linear, "R2", r#"{"status":"fixed"}"#, &[]).unwrap();
        items_update(&mut doc_linear, "R3", r#"{"status":"fixed"}"#, &[]).unwrap();
        items_update(&mut doc_linear, "R4", r#"{"status":"fixed"}"#, &[]).unwrap();
        items_add(&mut doc_linear, r#"{"id":"R8","status":"open"}"#).unwrap();
        items_remove(&mut doc_linear, "R5").unwrap();
        items_update(&mut doc_linear, "R6", r#"{"status":"fixed"}"#, &[]).unwrap();
        items_update(&mut doc_linear, "R8", r#"{"status":"fixed"}"#, &[]).unwrap();
        items_update(&mut doc_linear, "R7", r#"{"status":"fixed"}"#, &[]).unwrap();

        assert_eq!(
            toml::to_string_pretty(&doc_indexed).unwrap(),
            toml::to_string_pretty(&doc_linear).unwrap(),
            "indexed-apply path must produce byte-identical output to linear-scan path"
        );
    }

    /// Every funnel that demands a JSON object payload shares one
    /// convention: when the caller hands a non-object JSON value (array,
    /// number, string, bool, null) the error must enumerate the actual JSON
    /// type so the caller can correct the shape mismatch without re-reading
    /// the source. Pinned end-to-end through the `items_add_to` funnel,
    /// which feeds `items_add_value_to`.
    #[test]
    fn error_message_partial_enum_rewrite_echoes_actual_json_type() {
        let src = r#"schema_version = 1
[[items]]
id = "R1"
status = "open"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();

        // Sub-case A: JSON array (most common agent-mistake — wrapping the
        // intended payload in a redundant outer array).
        let err = items_add_to(&mut doc, "items", r#"[{"id":"R2"}]"#).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("--json must be a JSON object"),
            "expected the `--json must be a JSON object` lead-in, got: {msg}"
        );
        assert!(
            msg.contains("got JSON array"),
            "expected the actual JSON type echoed (`array`) so the caller can spot the shape mismatch, got: {msg}"
        );

        // Sub-case B: JSON scalar (number) — the rewrite must echo
        // `number` rather than the prior opaque "expected object" text.
        let err = items_add_to(&mut doc, "items", "42").unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("got JSON number"),
            "expected `got JSON number` for scalar payload, got: {msg}"
        );

        // Sub-case C: JSON string — pins that the enumeration covers
        // every JSON type, not just array/number. Same site as A/B
        // (`json_type_name` produces a stable lowercase token per type).
        let err = items_add_to(&mut doc, "items", r#""not an object""#).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("got JSON string"),
            "expected `got JSON string` for string payload, got: {msg}"
        );
    }

    // ----- items_infer_and_next_id ----------------------------------------

    #[test]
    fn items_infer_and_next_id_single_prefix_returns_max_plus_one() {
        // The shared ledger fixture carries two R-prefixed rows, so inference
        // picks `R` as the sole prefix and hands off to `items_next_id`.
        let doc = led();
        assert_eq!(items_infer_and_next_id(&doc).unwrap(), "R5");
    }

    #[test]
    fn items_infer_and_next_id_picks_non_r_prefix() {
        // E-only fixture: pin that inference isn't hard-coded to R.
        let src = r#"schema_version = 1

[[items]]
id = "E1"
summary = "first"

[[items]]
id = "E2"
summary = "second"

[[items]]
id = "E5"
summary = "out of order"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        assert_eq!(items_infer_and_next_id(&doc).unwrap(), "E6");
    }

    #[test]
    fn items_infer_and_next_id_empty_ledger_errors() {
        let doc: TomlValue = toml::from_str("schema_version = 1\n").unwrap();
        let err = items_infer_and_next_id(&doc).unwrap_err();
        let msg = err.to_string();
        assert!(
            msg.contains("--infer-from-file requires a non-empty ledger or explicit --prefix"),
            "expected canonical empty-ledger error prose, got: {msg}"
        );
    }

    #[test]
    fn items_infer_and_next_id_multiple_prefixes_errors_alpha_sorted() {
        // Deliberately insert out of alphabetical order (R, E, F) — the error
        // message must still list them sorted (E, F, R) so the output is
        // deterministic regardless of ledger row order.
        let src = r#"schema_version = 1

[[items]]
id = "R1"
summary = "review"

[[items]]
id = "E2"
summary = "execution"

[[items]]
id = "F3"
summary = "future"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        let err = items_infer_and_next_id(&doc).unwrap_err();
        assert_eq!(
            err.to_string(),
            "--infer-from-file found multiple prefixes (E, F, R); pass --prefix explicitly"
        );
    }

    #[test]
    fn items_infer_and_next_id_skips_digit_leading_and_no_digit_ids() {
        // Malformed ids that can't participate in {prefix}{n} must not
        // contribute to the prefix set: `123` (all digits, empty prefix),
        // `xyz` (no digit). The E-prefixed id is the only legitimate entry;
        // inference picks E.
        let src = r#"schema_version = 1

[[items]]
id = "123"
summary = "digit-only, empty prefix"

[[items]]
id = "xyz"
summary = "no digit"

[[items]]
id = "E7"
summary = "legit"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        assert_eq!(items_infer_and_next_id(&doc).unwrap(), "E8");
    }

    #[test]
    fn items_infer_and_next_id_extracts_multichar_prefix() {
        // Not all prefixes are single chars. `DF` (from a hypothetical
        // "design-finding" schema) must come out whole — prefix extraction
        // splits at the FIRST digit, not after one character.
        let src = r#"schema_version = 1

[[items]]
id = "DF1"
summary = "design finding"

[[items]]
id = "DF4"
summary = "design finding"
"#;
        let doc: TomlValue = toml::from_str(src).unwrap();
        assert_eq!(items_infer_and_next_id(&doc).unwrap(), "DF5");
    }

    // ----- items_next_id on empty doc -------------------------------------

    #[test]
    fn items_next_id_on_empty_doc_returns_prefix_one() {
        // Stand-in for a ledger that exists but has no items yet. The
        // `items next-id` handler in `items_dispatch` covers the "file
        // missing" case by passing its own empty table; this test pins the
        // direct-call behaviour for a doc that has only a header.
        let empty: TomlValue = toml::from_str("schema_version = 1\n").unwrap();
        assert_eq!(items_next_id(&empty, "R").unwrap(), "R1");
    }

    // ----- items add-many + array-append helpers --------------------------

    #[test]
    fn items_add_many_merges_defaults() {
        let mut doc = led();
        let defaults: JsonValue =
            serde_json::from_str(r#"{"status":"open","rounds":1,"severity":"warning"}"#).unwrap();
        let rows: Vec<JsonValue> = vec![
            serde_json::from_str(r#"{"id":"R10","file":"a.rs","line":1,"summary":"a","category":"quality","effort":"small","first_flagged":"2026-04-18"}"#).unwrap(),
            serde_json::from_str(r#"{"id":"R11","file":"b.rs","line":2,"summary":"b","category":"quality","effort":"small","first_flagged":"2026-04-18","severity":"critical"}"#).unwrap(),
        ];
        let n = items_add_many(&mut doc, "items", &rows, Some(&defaults)).unwrap();
        assert_eq!(n, 2);
        let r10 = items_get(&doc, "R10").unwrap();
        assert_eq!(r10["status"], "open");
        assert_eq!(r10["rounds"], 1);
        assert_eq!(r10["severity"], "warning");
        let r11 = items_get(&doc, "R11").unwrap();
        // Per-row severity wins over default.
        assert_eq!(r11["severity"], "critical");
        // Default still stamps non-conflicting fields.
        assert_eq!(r11["status"], "open");
    }

    #[test]
    fn items_add_many_rejects_non_object_row() {
        let mut doc = led();
        let rows: Vec<JsonValue> = vec![
            serde_json::from_str(r#"{"id":"R10","file":"a.rs","line":1,"summary":"a","category":"quality","effort":"small","severity":"warning","first_flagged":"2026-04-18","rounds":1,"status":"open"}"#).unwrap(),
            serde_json::from_str(r#"[1,2]"#).unwrap(),
        ];
        let err = items_add_many(&mut doc, "items", &rows, None).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("row 2"),
            "expected error to mention row 2, got: {msg}"
        );
    }

    #[test]
    fn items_add_many_rejects_id_less_ledger_row() {
        // Regression: an `items` batch whose rows omit `id` (e.g. an agent
        // that put non-id fields in --defaults-json but forgot to thread the
        // minted ids into the NDJSON rows) must fail loudly at write time,
        // not silently land unaddressable rows. The bad row is row 2; row 1
        // carries an id and would otherwise have been appended.
        let mut doc = led();
        let rows: Vec<JsonValue> = vec![
            serde_json::from_str(r#"{"id":"R10","summary":"has id"}"#).unwrap(),
            serde_json::from_str(r#"{"summary":"no id","severity":"warning"}"#).unwrap(),
        ];
        let err = items_add_many(&mut doc, "items", &rows, None).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("non-empty string `id`"),
            "expected id-required error, got: {msg}"
        );
    }

    #[test]
    fn items_add_many_preserves_date_coercion_for_first_flagged() {
        let mut doc = led();
        let defaults: JsonValue =
            serde_json::from_str(r#"{"first_flagged":"2026-04-18","status":"open","rounds":1}"#)
                .unwrap();
        let rows: Vec<JsonValue> = vec![serde_json::from_str(
            r#"{"id":"R20","file":"c.rs","line":3,"severity":"warning","effort":"small","category":"quality","summary":"c"}"#,
        )
        .unwrap()];
        items_add_many(&mut doc, "items", &rows, Some(&defaults)).unwrap();
        let serialised = toml::to_string_pretty(&doc).unwrap();
        assert!(
            serialised.contains("first_flagged = 2026-04-18"),
            "expected raw TOML date literal for first_flagged, got:\n{serialised}"
        );
    }

    #[test]
    fn items_add_many_into_rollback_events_array() {
        let src = r#"schema_version = 1

[[items]]
id = "R1"
summary = "existing"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        let rows: Vec<JsonValue> = vec![
            serde_json::from_str(r#"{"timestamp":"2026-04-18T00:00:00Z","command":"review-apply","cause":"one","items":["R1"],"stash_ref":"stash@{0}"}"#).unwrap(),
            serde_json::from_str(r#"{"timestamp":"2026-04-18T00:01:00Z","command":"optimise-apply","cause":"two","items":["R2"],"stash_ref":"stash@{1}"}"#).unwrap(),
        ];
        let n = items_add_many(&mut doc, "rollback_events", &rows, None).unwrap();
        assert_eq!(n, 2);
        let events = doc
            .get("rollback_events")
            .and_then(|v| v.as_array())
            .expect("rollback_events array");
        assert_eq!(events.len(), 2);
        let first = events[0].as_table().unwrap();
        assert_eq!(first.get("cause").unwrap().as_str(), Some("one"));
        // `timestamp` is not in DATE_KEYS, so it stays a plain string (JSON
        // strings pass through `json_to_toml` as TOML strings). This pins
        // that rollback_events.timestamp is never date-coerced by this path.
        assert_eq!(
            first.get("timestamp").unwrap().as_str(),
            Some("2026-04-18T00:00:00Z")
        );
        // `items` array untouched.
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        assert_eq!(items.len(), 1);
        let serialised = toml::to_string_pretty(&doc).unwrap();
        assert!(
            serialised.contains("[[rollback_events]]"),
            "expected [[rollback_events]] header, got:\n{serialised}"
        );
    }

    #[test]
    fn array_append_matches_items_add_many_with_no_defaults() {
        // Both paths funnel through `items_add_value_to`, which
        // reads the `TOMLCTL_NO_DEDUP_ID` env var. A parallel test that
        // toggles the kill switch would cause one of the two adds here to
        // observe a different env state and emit a divergent `dedup_id`
        // key. Holding the dedup-env lock for the whole test keeps the
        // byte-identity assertion deterministic under `cargo test`.
        let _guard = env_lock();
        let src = r#"schema_version = 1
"#;
        let mut doc_a: TomlValue = toml::from_str(src).unwrap();
        let mut doc_b: TomlValue = toml::from_str(src).unwrap();
        let rows: Vec<JsonValue> = vec![
            serde_json::from_str(r#"{"id":"E1","kind":"note"}"#).unwrap(),
            serde_json::from_str(r#"{"id":"E2","kind":"note"}"#).unwrap(),
        ];
        let n_a = array_append(&mut doc_a, "events", &rows).unwrap();
        let n_b = items_add_many(&mut doc_b, "events", &rows, None).unwrap();
        assert_eq!(n_a, n_b);
        assert_eq!(
            toml::to_string_pretty(&doc_a).unwrap(),
            toml::to_string_pretty(&doc_b).unwrap(),
            "array_append must be byte-identical to items_add_many(.., None)"
        );
    }

    // ----- --dedupe-by (find_dedupe_match unit tests) --------------------

    #[test]
    fn find_dedupe_match_empty_fields_returns_none() {
        // An empty fields slice must behave as "dedupe off" — no scan,
        // no match. The dispatcher uses this to skip the flag entirely;
        // the helper itself pins the contract so a careless refactor
        // can't flip it to "match on everything".
        let doc = dedupe_fixture();
        let payload: JsonValue =
            serde_json::from_str(r#"{"file":"src/a.rs","summary":"alpha"}"#).unwrap();
        let got = find_dedupe_match(&doc, "items", &payload, &[]);
        assert_eq!(got, None, "empty fields must never match");
    }

    #[test]
    fn find_dedupe_match_multi_field_all_must_match() {
        let doc = dedupe_fixture();
        // Both `file` and `summary` match the first item — hit.
        let hit: JsonValue =
            serde_json::from_str(r#"{"file":"src/a.rs","summary":"alpha","status":"new"}"#)
                .unwrap();
        assert_eq!(
            find_dedupe_match(
                &doc,
                "items",
                &hit,
                &["file".to_string(), "summary".to_string()],
            ),
            Some("R1".to_string())
        );

        // `file` matches the first item but `summary` differs — miss.
        let miss: JsonValue =
            serde_json::from_str(r#"{"file":"src/a.rs","summary":"different"}"#).unwrap();
        assert_eq!(
            find_dedupe_match(
                &doc,
                "items",
                &miss,
                &["file".to_string(), "summary".to_string()],
            ),
            None,
            "partial field match must not count as a dedupe hit"
        );
    }

    #[test]
    fn find_dedupe_match_missing_on_both_sides_is_equal() {
        // Neither fixture item nor the payload carries `nonexistent_field`, so
        // both `walk_json_path` calls return `None` — equal by
        // definition. A `--dedupe-by nonexistent_field,file` predicate
        // therefore reduces to the `file` field alone in practice.
        let doc = dedupe_fixture();
        let payload: JsonValue = serde_json::from_str(r#"{"file":"src/a.rs"}"#).unwrap();
        let got = find_dedupe_match(
            &doc,
            "items",
            &payload,
            &["nonexistent_field".to_string(), "file".to_string()],
        );
        assert_eq!(got, Some("R1".to_string()));
    }

    #[test]
    fn find_dedupe_match_missing_on_one_side_is_unequal() {
        // Payload has `file` = src/a.rs (matching the first item) AND
        // `extra_key` = "x", which that item lacks. `extra_key` is missing on
        // the candidate side and present on the payload side → unequal → miss.
        let doc = dedupe_fixture();
        let payload: JsonValue =
            serde_json::from_str(r#"{"file":"src/a.rs","extra_key":"x"}"#).unwrap();
        let got = find_dedupe_match(
            &doc,
            "items",
            &payload,
            &["file".to_string(), "extra_key".to_string()],
        );
        assert_eq!(got, None, "one-sided presence must be unequal");
    }

    #[test]
    fn items_add_value_with_dedupe_to_appends_on_miss_and_skips_on_hit() {
        let mut doc = dedupe_fixture();
        let patch: JsonValue =
            serde_json::from_str(r#"{"id":"R3","file":"src/c.rs","summary":"gamma"}"#).unwrap();
        // First call: no existing row with file=src/c.rs — append.
        let outcome = items_add_value_with_dedupe_to(
            &mut doc,
            patch.clone(),
            "items",
            &["file".to_string(), "summary".to_string()],
        )
        .unwrap();
        assert!(matches!(outcome, AddOutcome::Added));
        // Second call with the same patch: the row now exists → skip, and
        // report its id as `matched_id`. Doc unchanged relative to the
        // post-first-call state.
        let outcome = items_add_value_with_dedupe_to(
            &mut doc,
            patch,
            "items",
            &["file".to_string(), "summary".to_string()],
        )
        .unwrap();
        match outcome {
            AddOutcome::Skipped { matched_id } => assert_eq!(matched_id, "R3"),
            other => panic!("expected Skipped(R3), got {other:?}"),
        }
        // Array length still 3 (the fixture's 2 plus the single add).
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        assert_eq!(items.len(), 3);
    }

    #[test]
    fn items_add_many_with_dedupe_records_skipped_rows_in_input_order() {
        let mut doc = dedupe_fixture();
        let rows: Vec<JsonValue> = vec![
            // Row 1: new → added.
            serde_json::from_str(r#"{"id":"R3","file":"src/c.rs","summary":"gamma"}"#).unwrap(),
            // Row 2: duplicate of the fixture's first item → skipped.
            serde_json::from_str(r#"{"id":"R99","file":"src/a.rs","summary":"alpha"}"#).unwrap(),
            // Row 3: new → added.
            serde_json::from_str(r#"{"id":"R4","file":"src/d.rs","summary":"delta"}"#).unwrap(),
        ];
        let outcome = items_add_many_with_dedupe(
            &mut doc,
            "items",
            &rows,
            None,
            &["file".to_string(), "summary".to_string()],
            None,
        )
        .unwrap();
        assert_eq!(outcome.added, 2);
        assert_eq!(outcome.skipped_rows.len(), 1);
        assert_eq!(outcome.skipped_rows[0].row, 2);
        assert_eq!(outcome.skipped_rows[0].matched_id, "R1");
        // Doc state: original 2 + 2 added = 4.
        let items = doc.get("items").and_then(|v| v.as_array()).unwrap();
        assert_eq!(items.len(), 4);
    }

    // ----- dedup_id auto-populate (helper-level, no I/O) -----------------

    /// Helper: build a patch `Map<String, JsonValue>` from a JSON string for
    /// the dedup_id branch tests. Avoids `.unwrap()` sprawl on each case.
    fn patch_obj(json: &str) -> serde_json::Map<String, JsonValue> {
        match serde_json::from_str::<JsonValue>(json).unwrap() {
            JsonValue::Object(m) => m,
            _ => panic!("expected object"),
        }
    }

    /// Existing-table fixture for the update branch tests — carries all
    /// five fingerprinted fields plus `status` and an existing
    /// `dedup_id` placeholder so every branch has concrete data to diff.
    fn existing_with_dedup_id() -> toml::Table {
        toml::toml! {
            id = "R1"
            file = "src/a.rs"
            summary = "existing summary"
            severity = "minor"
            category = "quality"
            symbol = "foo::bar"
            status = "open"
            dedup_id = "pre_existing_id"
        }
    }

    fn existing_without_dedup_id() -> toml::Table {
        toml::toml! {
            id = "R1"
            file = "src/a.rs"
            summary = "existing summary"
            severity = "minor"
            category = "quality"
            symbol = "foo::bar"
            status = "open"
        }
    }

    /// Branch 1: explicit `dedup_id` in the patch (non-empty string) is
    /// preserved regardless of whether other fingerprinted fields are in
    /// the patch. This is the "caller knows best" override path.
    #[test]
    fn dedup_id_update_branch_1_explicit_preserved_even_with_fingerprint_patch() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        let mut patch = patch_obj(r#"{"summary":"new-summary","dedup_id":"caller_provided"}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &[]);
        assert_eq!(
            patch.get("dedup_id").and_then(|v| v.as_str()),
            Some("caller_provided"),
            "explicit dedup_id must survive a fingerprint-field patch"
        );
    }

    /// Branch 2: a fingerprinted-field patch with no explicit
    /// `dedup_id` triggers recompute from the merged (patch-over-existing)
    /// view. The resulting digest must equal `tier_b_fingerprint_json`
    /// on the merged view (that's the exact contract of this branch).
    #[test]
    fn dedup_id_update_branch_2_fingerprint_field_patch_recomputes() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        let mut patch = patch_obj(r#"{"summary":"new summary"}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &[]);
        let got = patch.get("dedup_id").and_then(|v| v.as_str()).unwrap();
        // Compute expected: merged view's fingerprint.
        let expected_merged: JsonValue = serde_json::json!({
            "file": "src/a.rs",
            "summary": "new summary",
            "severity": "minor",
            "category": "quality",
            "symbol": "foo::bar",
        });
        let expected = crate::dedup::tier_b_fingerprint_json(expected_merged.as_object().unwrap());
        assert_eq!(
            got, expected,
            "branch 2 must recompute from the merged view"
        );
        assert_ne!(
            got, "pre_existing_id",
            "recompute must actually change the digest (summary did change)"
        );
    }

    /// Branch 3: non-fingerprint patch on an item that LACKS `dedup_id`
    /// must leave the patch alone — no silent auto-populate. Filling in a
    /// legacy row is `items backfill-dedup-id`'s job.
    #[test]
    fn dedup_id_update_branch_3_non_fingerprint_patch_legacy_item_preserves_absence() {
        let _guard = env_lock();
        let existing = existing_without_dedup_id();
        let mut patch = patch_obj(r#"{"status":"fixed"}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &[]);
        assert!(
            !patch.contains_key("dedup_id"),
            "branch 3 must NOT auto-populate a legacy item on an unrelated patch"
        );
    }

    /// Branch 4: non-fingerprint patch on an item that already has
    /// `dedup_id` must leave the existing digest intact (no recompute,
    /// no patch mutation — the merge loop skips absent keys).
    #[test]
    fn dedup_id_update_branch_4_non_fingerprint_patch_existing_digest_preserved() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        let mut patch = patch_obj(r#"{"status":"fixed"}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &[]);
        assert!(
            !patch.contains_key("dedup_id"),
            "branch 4 must leave the patch alone so existing dedup_id stays untouched"
        );
    }

    /// Branch 2 via `unset`: removing a fingerprinted field with an empty
    /// patch — the `--unset`-only invocation shape — recomputes from the
    /// post-unset row, so the removed field hashes as the empty string.
    #[test]
    fn dedup_id_update_unset_fingerprinted_field_recomputes_post_unset() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        let mut patch = patch_obj(r#"{}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &["symbol".to_string()]);
        let got = patch
            .get("dedup_id")
            .and_then(|v| v.as_str())
            .expect("an unset of a fingerprinted field must recompute dedup_id");
        let expected_merged: JsonValue = serde_json::json!({
            "file": "src/a.rs",
            "summary": "existing summary",
            "severity": "minor",
            "category": "quality",
            "symbol": "",
        });
        let expected = crate::dedup::tier_b_fingerprint_json(expected_merged.as_object().unwrap());
        assert_eq!(
            got, expected,
            "an unset of a fingerprinted field must hash the post-unset row"
        );
        assert_ne!(
            got, "pre_existing_id",
            "the digest that hashed the removed field must not survive the removal"
        );
    }

    /// `unset` wins over a patch write of the same fingerprinted field —
    /// the caller's removal loop runs after the merge, so the digest must
    /// hash the removal, not the value that gets written and then dropped.
    #[test]
    fn dedup_id_update_unset_beats_patch_for_same_fingerprinted_field() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        let mut patch = patch_obj(r#"{"summary":"written then dropped"}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &["summary".to_string()]);
        let got = patch.get("dedup_id").and_then(|v| v.as_str()).unwrap();
        let expected_merged: JsonValue = serde_json::json!({
            "file": "src/a.rs",
            "summary": "",
            "severity": "minor",
            "category": "quality",
            "symbol": "foo::bar",
        });
        let expected = crate::dedup::tier_b_fingerprint_json(expected_merged.as_object().unwrap());
        assert_eq!(
            got, expected,
            "the digest must reflect the row that lands, not the pre-unset merge"
        );
    }

    /// The negative case: an `unset` naming only non-fingerprinted fields
    /// must not touch the patch, leaving the existing digest byte-identical.
    #[test]
    fn dedup_id_update_unset_non_fingerprinted_field_preserves_digest() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        let mut patch = patch_obj(r#"{}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &["status".to_string()]);
        assert!(
            !patch.contains_key("dedup_id"),
            "an unset outside the fingerprinted set must not churn the digest"
        );
    }

    /// An `unset` of a fingerprinted field the row does not carry removes
    /// nothing, so every fingerprint input is unchanged and the digest must
    /// stay put — otherwise a no-op removal rewrites a legacy digest.
    #[test]
    fn dedup_id_update_unset_absent_fingerprinted_field_preserves_digest() {
        let _guard = env_lock();
        let mut existing = existing_with_dedup_id();
        existing.remove("symbol");
        let mut patch = patch_obj(r#"{}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &["symbol".to_string()]);
        assert!(
            !patch.contains_key("dedup_id"),
            "a removal that removes nothing must not trigger a recompute"
        );
    }

    /// End-to-end through the live mutator: after an `--unset`-only update
    /// the row's `dedup_id` must equal the fingerprint of the row as it
    /// actually landed, which is what `items find-duplicates --tier B`
    /// recomputes when it groups.
    #[test]
    fn items_update_unset_fingerprinted_field_leaves_row_self_consistent() {
        let _guard = env_lock();
        let src = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "existing summary"
severity = "minor"
category = "quality"
symbol = "foo::bar"
status = "open"
dedup_id = "pre_existing_id"
"#;
        let mut doc: TomlValue = toml::from_str(src).unwrap();
        items_update(&mut doc, "R1", r#"{}"#, &["symbol".to_string()]).unwrap();
        let arr = doc.get("items").and_then(|v| v.as_array()).unwrap();
        let tbl = arr[0].as_table().unwrap();
        assert!(!tbl.contains_key("symbol"), "unset must remove the field");
        assert_eq!(
            tbl.get("dedup_id").and_then(|v| v.as_str()),
            Some(tier_b_fingerprint_table(tbl).as_str()),
            "the landed row must hash to its own dedup_id"
        );
    }

    /// `dedup_id: null` in the patch is treated as "patch didn't
    /// mention the field" (preservation path), NOT "remove the existing
    /// digest". Documented as the less-surprising semantics.
    #[test]
    fn dedup_id_update_null_patch_treated_as_absent() {
        let _guard = env_lock();
        let existing = existing_with_dedup_id();
        // Non-fingerprint patch with explicit null dedup_id — both the
        // "explicit" check and the "touches fingerprinted" check should
        // skip, and the patch should end up with null dedup_id that the
        // merge loop will strip.
        let mut patch = patch_obj(r#"{"status":"fixed","dedup_id":null}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &[]);
        assert!(
            matches!(patch.get("dedup_id"), Some(JsonValue::Null)),
            "null dedup_id must survive so the merge loop can skip it; got {:?}",
            patch.get("dedup_id")
        );
    }

    /// The kill-switch env var short-circuits every hook.
    #[test]
    fn dedup_id_kill_switch_disables_auto_populate_on_add() {
        let _guard_lock = env_lock();
        // Serialise against other env-mutating tests — use a guard that
        // restores the var on drop so cargo-test parallel runs stay
        // deterministic.
        struct EnvGuard {
            key: &'static str,
            prev: Option<String>,
        }
        impl Drop for EnvGuard {
            fn drop(&mut self) {
                match &self.prev {
                    Some(v) => unsafe { std::env::set_var(self.key, v) },
                    None => unsafe { std::env::remove_var(self.key) },
                }
            }
        }
        let prev = std::env::var(DEDUP_ID_KILL_SWITCH).ok();
        unsafe { std::env::set_var(DEDUP_ID_KILL_SWITCH, "1") };
        let _guard = EnvGuard {
            key: DEDUP_ID_KILL_SWITCH,
            prev,
        };

        let mut obj = patch_obj(r#"{"file":"src/a.rs","summary":"x"}"#);
        apply_dedup_id_on_add(&mut obj);
        assert!(
            !obj.contains_key("dedup_id"),
            "kill switch must suppress auto-populate on add"
        );

        let existing = existing_without_dedup_id();
        let mut patch = patch_obj(r#"{"summary":"new"}"#);
        apply_dedup_id_on_update(&existing, &mut patch, &[]);
        assert!(
            !patch.contains_key("dedup_id"),
            "kill switch must suppress recompute on update"
        );
    }

    /// An add with no `dedup_id` auto-populates from the payload's
    /// fingerprinted fields. Re-adding the same payload produces an
    /// identical digest (pure function of fields — idempotent).
    #[test]
    fn dedup_id_add_auto_populates_deterministically() {
        let _guard = env_lock();
        let mut obj = patch_obj(
            r#"{"file":"src/a.rs","summary":"x","severity":"warning","category":"bug","symbol":""}"#,
        );
        apply_dedup_id_on_add(&mut obj);
        let fp1 = obj
            .get("dedup_id")
            .and_then(|v| v.as_str())
            .unwrap()
            .to_string();
        assert_eq!(fp1.len(), 16);

        let mut obj2 = patch_obj(
            r#"{"file":"src/a.rs","summary":"x","severity":"warning","category":"bug","symbol":""}"#,
        );
        apply_dedup_id_on_add(&mut obj2);
        let fp2 = obj2
            .get("dedup_id")
            .and_then(|v| v.as_str())
            .unwrap()
            .to_string();
        assert_eq!(fp1, fp2, "same payload must produce the same digest");
    }

    /// Explicit `dedup_id` on the add payload is preserved (no
    /// fingerprint override). Mirrors branch 1 on the add side.
    #[test]
    fn dedup_id_add_preserves_explicit_value() {
        let _guard = env_lock();
        let mut obj =
            patch_obj(r#"{"file":"src/a.rs","summary":"x","dedup_id":"caller_provided"}"#);
        apply_dedup_id_on_add(&mut obj);
        assert_eq!(
            obj.get("dedup_id").and_then(|v| v.as_str()),
            Some("caller_provided"),
            "explicit dedup_id on add must survive"
        );
    }

    /// `items_add_value_to` funnels through `apply_dedup_id_on_add`,
    /// so a JSON payload without `dedup_id` lands on disk with one set.
    /// Integration-style coverage of the full single-add write path.
    #[test]
    fn items_add_value_to_writes_dedup_id_onto_disk() {
        let _guard = env_lock();
        let mut doc: TomlValue = toml::from_str("schema_version = 1\n").unwrap();
        items_add_to(
            &mut doc,
            "items",
            r#"{"id":"R1","file":"src/a.rs","summary":"x","severity":"warning","category":"quality"}"#,
        )
        .unwrap();
        let item = items_get(&doc, "R1").unwrap();
        let fp = item["dedup_id"].as_str().expect("dedup_id auto-populated");
        assert_eq!(fp.len(), 16, "dedup_id must be 16 hex chars; got {fp:?}");
    }

    /// `compute_remove_mutation` serialises byte-identically to a
    /// live `items_remove_from` on the same fixture. Mirrors the
    /// `compute_apply_mutation` invariance for the single-item
    /// remove path.
    #[test]
    fn compute_remove_mutation_matches_live_remove_bytes() {
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
summary = "first"
status = "open"

[[items]]
id = "R2"
summary = "second"
status = "open"
"#;
        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        items_remove_from(&mut live_doc, "items", "R1").unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_remove_mutation(&plan_doc, "items", "R1").unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();

        assert_eq!(live_bytes, plan_bytes);
        assert_eq!(plan.removed, vec!["R1".to_string()]);
        assert!(plan.added.is_empty());
        assert!(plan.updated.is_empty());
    }

    // ----- compute_backfill_mutation ---------------------------------------

    /// Mixed-state ledger where some items already carry
    /// `dedup_id` and others don't. The backfill must touch ONLY the
    /// missing ones, preserving the pre-existing values exactly, and
    /// `plan.updated` must list the newly-populated items' ids in input
    /// order. `plan.new_doc` carries the freshly-populated digests on
    /// the previously-bare items.
    #[test]
    fn compute_backfill_mutation_only_touches_missing() {
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "alpha"
severity = "warning"
category = "quality"

[[items]]
id = "R2"
file = "src/b.rs"
summary = "beta"
severity = "warning"
category = "quality"
dedup_id = "preexisting-value"

[[items]]
id = "R3"
file = "src/c.rs"
summary = "gamma"
severity = "warning"
category = "quality"
"#;
        let doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_backfill_mutation(&doc, "items").unwrap();
        // Only the two items lacking `dedup_id` get updated.
        assert_eq!(
            plan.updated,
            vec!["R1".to_string(), "R3".to_string()],
            "only items missing dedup_id should land in plan.updated"
        );
        assert!(plan.added.is_empty());
        assert!(plan.removed.is_empty());
        // Inspect the new_doc to confirm:
        //   - each item that lacked a dedup_id now has one matching
        //     `tier_b_fingerprint`,
        //   - the item that already carried one keeps it exactly.
        let items = plan
            .new_doc
            .get("items")
            .and_then(|v| v.as_array())
            .unwrap();
        let r1 = items[0].as_table().unwrap();
        let r1_fp = r1.get("dedup_id").and_then(|v| v.as_str()).unwrap();
        assert_eq!(
            r1_fp,
            &tier_b_fingerprint(&TomlValue::Table(r1.clone())),
            "R1's backfilled dedup_id must match tier_b_fingerprint of the item"
        );
        let r2 = items[1].as_table().unwrap();
        assert_eq!(
            r2.get("dedup_id").and_then(|v| v.as_str()),
            Some("preexisting-value"),
            "R2's pre-existing dedup_id must be preserved byte-for-byte"
        );
        let r3 = items[2].as_table().unwrap();
        let r3_fp = r3.get("dedup_id").and_then(|v| v.as_str()).unwrap();
        assert_eq!(
            r3_fp,
            &tier_b_fingerprint(&TomlValue::Table(r3.clone())),
            "R3's backfilled dedup_id must match tier_b_fingerprint of the item"
        );
    }

    /// Idempotence — a ledger where every item already has
    /// `dedup_id` produces an empty `plan.updated`. The CLI dispatch uses
    /// this signal to skip the write entirely (no sidecar churn).
    #[test]
    fn compute_backfill_mutation_idempotent_when_all_present() {
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "alpha"
dedup_id = "0123456789abcdef"

[[items]]
id = "R2"
file = "src/b.rs"
summary = "beta"
dedup_id = "fedcba9876543210"
"#;
        let doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_backfill_mutation(&doc, "items").unwrap();
        assert!(
            plan.updated.is_empty(),
            "no items missing dedup_id → plan.updated empty"
        );
    }

    /// Empty-array ledger. `items_array_mut` auto-creates the
    /// array if missing, so the walk is a no-op and `plan.updated` is empty.
    #[test]
    fn compute_backfill_mutation_empty_ledger() {
        let fixture = "schema_version = 1\n";
        let doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_backfill_mutation(&doc, "items").unwrap();
        assert!(plan.updated.is_empty());
        assert!(plan.added.is_empty());
        assert!(plan.removed.is_empty());
    }

    // ----- compute_add / add_many / update / array_append ------------------

    /// `compute_add_mutation` produces a `new_doc` whose serialised
    /// bytes are byte-identical to a live `items_add_to` on the same
    /// fixture. Mirrors the byte-equivalence guarantee that underpins
    /// `--dry-run` for the apply path.
    #[test]
    fn compute_add_mutation_matches_live_add_bytes() {
        let _guard = env_lock();
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "first"
severity = "warning"
category = "quality"
status = "open"
"#;
        let json = r#"{"id":"R2","file":"src/b.rs","summary":"second","severity":"warning","category":"quality","status":"open"}"#;

        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        items_add_to(&mut live_doc, "items", json).unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let patch: JsonValue = serde_json::from_str(json).unwrap();
        let plan = compute_add_mutation(&plan_doc, "items", &patch).unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();

        assert_eq!(
            live_bytes, plan_bytes,
            "compute_add_mutation new_doc must serialise byte-identically to live add"
        );
        assert_eq!(plan.added, vec!["R2".to_string()]);
        assert!(plan.updated.is_empty());
        assert!(plan.removed.is_empty());
    }

    /// `compute_add_many_mutation` with empty `dedupe_fields`
    /// (delegating to `items_add_many`) and with non-empty `dedupe_fields`
    /// (delegating to `items_add_many_with_dedupe`) both produce
    /// `new_doc` bytes equal to the corresponding live mutator on the
    /// same fixture. Covers the defaults-stamping path so the dry-run
    /// preview is faithful to `--defaults-json`.
    #[test]
    fn compute_add_many_mutation_matches_live_add_many_bytes() {
        let _guard = env_lock();
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "first"
severity = "warning"
category = "quality"
status = "open"
"#;
        let rows: Vec<JsonValue> = vec![
            serde_json::json!({"id":"R2","file":"src/b.rs","summary":"second","severity":"warning","category":"quality","status":"open"}),
            serde_json::json!({"id":"R3","file":"src/c.rs","summary":"third","severity":"warning","category":"quality","status":"open"}),
        ];
        let defaults = serde_json::json!({"first_flagged":"2026-04-08","rounds":1});

        // --- Sub-case A: empty dedupe_fields → items_add_many path ---
        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        items_add_many(&mut live_doc, "items", &rows, Some(&defaults)).unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_add_many_mutation(&plan_doc, "items", &rows, Some(&defaults), &[], None)
            .unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();
        assert_eq!(
            live_bytes, plan_bytes,
            "compute_add_many_mutation (no dedupe) must byte-match live items_add_many"
        );
        assert_eq!(plan.added, vec!["R2".to_string(), "R3".to_string()]);
        assert!(plan.skipped.is_empty());

        // --- Sub-case B: non-empty dedupe_fields → items_add_many_with_dedupe path ---
        // The first of these rows duplicates an existing `summary`, forcing
        // a skip on the second pass; both rows would otherwise append.
        let dup_rows: Vec<JsonValue> = vec![
            serde_json::json!({"id":"R4","file":"src/d.rs","summary":"first","severity":"warning","category":"quality","status":"open"}),
            serde_json::json!({"id":"R5","file":"src/e.rs","summary":"fifth","severity":"warning","category":"quality","status":"open"}),
        ];
        let dedupe = vec!["summary".to_string()];

        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        let live_outcome =
            items_add_many_with_dedupe(&mut live_doc, "items", &dup_rows, None, &dedupe, None)
                .unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan =
            compute_add_many_mutation(&plan_doc, "items", &dup_rows, None, &dedupe, None).unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();
        assert_eq!(
            live_bytes, plan_bytes,
            "compute_add_many_mutation (dedupe) must byte-match live items_add_many_with_dedupe"
        );
        // The duplicate-by-`summary` row is skipped; only the other appends.
        assert_eq!(plan.added, vec!["R5".to_string()]);
        assert_eq!(plan.skipped.len(), 1);
        assert_eq!(plan.skipped[0].row, 1);
        assert_eq!(plan.skipped[0].matched_id, "R1");
        assert_eq!(plan.added.len(), live_outcome.added);
    }

    /// `compute_update_mutation` produces a `new_doc` whose
    /// serialised bytes are byte-identical to a live `items_update_to`
    /// on the same fixture, including the `unset` keys path.
    #[test]
    fn compute_update_mutation_matches_live_update_bytes() {
        let _guard = env_lock();
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "first"
severity = "warning"
category = "quality"
status = "open"
notes = "to be cleared"

[[items]]
id = "R2"
file = "src/b.rs"
summary = "second"
severity = "warning"
category = "quality"
status = "open"
"#;
        let json = r#"{"status":"fixed","resolution":"fix in xyz","resolved":"2026-04-18"}"#;
        let unset = vec!["notes".to_string()];

        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        items_update_to(&mut live_doc, "items", "R1", json, &unset).unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_update_mutation(&plan_doc, "items", "R1", json, &unset).unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();

        assert_eq!(
            live_bytes, plan_bytes,
            "compute_update_mutation new_doc must serialise byte-identically to live update"
        );
        assert_eq!(plan.updated, vec!["R1".to_string()]);
        assert!(plan.added.is_empty());
        assert!(plan.removed.is_empty());
    }

    /// `compute_array_append_mutation` threads the array name
    /// through to `array_append` faithfully — appending to a
    /// non-default array (`rollback_events`) produces a `new_doc` with
    /// bytes equal to a live `array_append` on the same target. This
    /// exercises the "deliberately no defaults / no dedupe" forwarding
    /// path of `compute_array_append_mutation`.
    #[test]
    fn compute_array_append_mutation_targets_named_array() {
        let _guard = env_lock();
        let fixture = r#"schema_version = 1

[[items]]
id = "R1"
file = "src/a.rs"
summary = "first"

[[rollback_events]]
ts = "2026-04-01T00:00:00Z"
note = "baseline"
"#;
        let rows: Vec<JsonValue> = vec![
            serde_json::json!({"ts":"2026-04-18T12:00:00Z","note":"first rollback"}),
            serde_json::json!({"ts":"2026-04-19T12:00:00Z","note":"second rollback"}),
        ];

        let mut live_doc: TomlValue = toml::from_str(fixture).unwrap();
        array_append(&mut live_doc, "rollback_events", &rows).unwrap();
        let live_bytes = toml::to_string_pretty(&live_doc).unwrap();

        let plan_doc: TomlValue = toml::from_str(fixture).unwrap();
        let plan = compute_array_append_mutation(&plan_doc, "rollback_events", &rows).unwrap();
        let plan_bytes = toml::to_string_pretty(&plan.new_doc).unwrap();

        assert_eq!(
            live_bytes, plan_bytes,
            "compute_array_append_mutation new_doc must serialise byte-identically to live array_append on a non-default array"
        );
        // rollback_events rows have no `id` field; ids surface as empty
        // strings — same convention as `compute_apply_mutation` for ad-hoc add ops.
        assert_eq!(plan.added, vec![String::new(), String::new()]);
        assert!(plan.updated.is_empty());
        assert!(plan.removed.is_empty());
        assert!(plan.skipped.is_empty());

        // Sanity: the items array in the original fixture is untouched.
        let items = plan
            .new_doc
            .get("items")
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(items.len(), 1);
        let events = plan
            .new_doc
            .get("rollback_events")
            .and_then(|v| v.as_array())
            .unwrap();
        assert_eq!(
            events.len(),
            3,
            "1 baseline + 2 appended rows in the named array"
        );
    }

    // Disposition-field validation tests for `Item::validate`.

    #[test]
    fn item_validate_rejects_non_object_payload() {
        let arr = serde_json::json!(["R1"]);
        let err = Item::validate(&arr).unwrap_err();
        assert!(matches!(err, DispositionError::NotAnObject { .. }));
    }

    #[test]
    fn item_validate_rejects_payload_missing_status() {
        let v = serde_json::json!({"id": "R1", "summary": "x"});
        assert_eq!(Item::validate(&v), Err(DispositionError::MissingStatus));
    }

    #[test]
    fn item_validate_accepts_open_status_with_no_companion_fields() {
        let v = serde_json::json!({"id": "R1", "status": "open"});
        assert!(Item::validate(&v).is_ok());
    }

    #[test]
    fn item_validate_accepts_unknown_status_forward_compat() {
        // Forward-compat: a status the validator doesn't know about passes.
        let v = serde_json::json!({"id": "R1", "status": "rumination-pending"});
        assert!(Item::validate(&v).is_ok());
    }

    #[test]
    fn item_validate_flags_fixed_missing_resolution() {
        let v = serde_json::json!({"id": "R1", "status": "fixed", "resolved": "2026-04-08"});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "fixed".to_string(),
                field: "resolution"
            }
        );
    }

    #[test]
    fn item_validate_flags_applied_missing_resolved() {
        let v = serde_json::json!({"id": "O1", "status": "applied", "resolution": "fix in abc"});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "applied".to_string(),
                field: "resolved"
            }
        );
    }

    #[test]
    fn item_validate_flags_deferred_missing_defer_trigger() {
        let v = serde_json::json!({"id": "R1", "status": "deferred", "defer_reason": "blocked"});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "deferred".to_string(),
                field: "defer_trigger"
            }
        );
    }

    #[test]
    fn item_validate_accepts_complete_deferred() {
        let v = serde_json::json!({
            "id": "R1",
            "status": "deferred",
            "defer_reason": "blocked",
            "defer_trigger": "when channel lands",
        });
        assert!(Item::validate(&v).is_ok());
    }

    #[test]
    fn item_validate_flags_wontfix_missing_rationale() {
        let v = serde_json::json!({"id": "R1", "status": "wontfix"});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "wontfix".to_string(),
                field: "wontfix_rationale"
            }
        );
    }

    #[test]
    fn item_validate_flags_wontapply_missing_rationale() {
        let v = serde_json::json!({"id": "O1", "status": "wontapply"});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "wontapply".to_string(),
                field: "wontapply_rationale"
            }
        );
    }

    #[test]
    fn item_validate_flags_verified_clean_missing_note() {
        let v = serde_json::json!({"id": "R1", "status": "verified-clean"});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "verified-clean".to_string(),
                field: "verified_note"
            }
        );
    }

    #[test]
    fn item_validate_treats_empty_string_as_missing() {
        // A placeholder field the agent left blank counts as missing — mirrors
        // `is_empty_json` so the validator catches the gap rather than papers
        // over an empty rationale.
        let v = serde_json::json!({"id": "R1", "status": "wontfix", "wontfix_rationale": ""});
        let err = Item::validate(&v).unwrap_err();
        assert_eq!(
            err,
            DispositionError::MissingDispositionField {
                status: "wontfix".to_string(),
                field: "wontfix_rationale"
            }
        );
    }

    #[test]
    fn item_validate_accepts_complete_fixed() {
        let v = serde_json::json!({
            "id": "R1",
            "status": "fixed",
            "resolved": "2026-04-08",
            "resolution": "fixed in abc123",
        });
        assert!(Item::validate(&v).is_ok());
    }
}
