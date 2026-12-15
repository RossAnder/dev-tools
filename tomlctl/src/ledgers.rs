//! Silent surface over the repo backlog a library consumer browses and
//! triages. Nothing here prints, and every function takes the repo root
//! explicitly rather than resolving it from the process.
//!
//! The writes edit control fields only — the backlog `tier` and the undo of
//! a consumer's own writes — each guarded by a per-row compare-and-set. A
//! stale row is skipped and reported, never overwritten, and no write
//! restamps the store's `last_updated`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Map, Value as JsonValue, json};
use sha2::{Digest, Sha256};
use toml::Value as TomlValue;
use toml::de::DeTable;

use crate::backlog::schema as backlog_schema;
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::{IntegrityOpts, hex_lower};
use crate::io::{ensure_process_root, item_id, items_array, parse_toml_bytes, relativise_under};
use crate::items::{StaleOp, StalePolicy, compute_apply_mutation_with};

/// One ledger file a library consumer reads and writes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LedgerRef {
    Backlog,
}

impl LedgerRef {
    /// The ledger's file under `root`.
    pub fn path(&self, root: &Path) -> Result<PathBuf> {
        let claude = root.join(".claude");
        Ok(match self {
            Self::Backlog => claude.join("backlog.toml"),
        })
    }

    /// The `kind` string [`crate::ledger_read`] reports.
    fn kind(&self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
        }
    }

    /// The array-of-tables holding the ledger's rows.
    fn array(&self) -> &'static str {
        match self {
            Self::Backlog => backlog_schema::ARRAY_BACKLOG,
        }
    }

    fn in_current_format(&self, doc: TomlValue) -> Result<TomlValue> {
        match self {
            Self::Backlog => backlog_schema::in_current_format(doc),
        }
    }

    /// One facade write to the ledger at `path`: the sidecar kept current and
    /// never verified, a missing file refused. `f` returns whether to persist.
    fn mutate(&self, path: &Path, f: impl FnOnce(&mut TomlValue) -> Result<bool>) -> Result<()> {
        match self {
            Self::Backlog => {
                backlog_schema::mutate_store(path, &crate::backlog_facade_write(), f).map(drop)
            }
        }
    }
}

/// `{"path", "kind", "revision", "items"}` for one ledger, where `revision`
/// is the hex sha256 of the bytes read and the items are in the current row
/// format, whatever the file holds. A missing file reads as no items and a
/// null revision. Returns `None`, parsing nothing, when the bytes hash to
/// `known`.
pub(crate) fn read(
    root: &Path,
    ledger: &LedgerRef,
    known: Option<&str>,
) -> Result<Option<JsonValue>> {
    let path = ledger.path(root)?;
    let shown = relativise_under(root, &path).unwrap_or_else(|| path.display().to_string());
    let kind = ledger.kind();
    let bytes = match fs::read(&path) {
        Ok(bytes) => Some(bytes),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            return Err(anyhow::Error::new(e).context(format!("reading {}", path.display())));
        }
    };
    let Some(bytes) = bytes else {
        return Ok(Some(
            json!({"path": shown, "kind": kind, "revision": null, "items": []}),
        ));
    };
    let revision = hex_lower(&Sha256::digest(&bytes));
    if known == Some(revision.as_str()) {
        return Ok(None);
    }
    let array = ledger.array();
    let doc = ledger.in_current_format(parse_toml_bytes(&path, bytes)?)?;
    let items: Vec<JsonValue> = match doc.get(array) {
        None => Vec::new(),
        Some(TomlValue::Array(rows)) => rows.iter().map(toml_to_json).collect(),
        Some(_) => bail!("{}: `{array}` is not an array", path.display()),
    };
    Ok(Some(
        json!({"path": shown, "kind": kind, "revision": revision, "items": items}),
    ))
}

/// Parses `bytes`, read from `path`, without the owned `toml::Value` tree,
/// failing a non-UTF-8 or malformed file with the error and `parse` tag
/// `parse_toml_bytes` gives it.
pub(crate) fn with_borrowed_doc<R>(
    path: &Path,
    bytes: Vec<u8>,
    f: impl FnOnce(&DeTable<'_>) -> Result<R>,
) -> Result<R> {
    let source = String::from_utf8(bytes).map_err(|_| {
        anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "stream did not contain valid UTF-8",
        ))
        .context(format!("reading {}", path.display()))
    })?;
    let doc = DeTable::parse(&source).map_err(|e| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.to_owned()),
            format!("parsing {}: {}", path.display(), e),
        )
    })?;
    f(doc.get_ref())
}

/// Every facade write keeps the sidecar current and never verifies it.
pub(crate) const FACADE_WRITE: IntegrityOpts = IntegrityOpts {
    write_sidecar: true,
    verify_on_read: false,
};

/// What a restore may write on each ledger: the status values a consumer
/// can move a row away from, and the fields its writes touch.
fn restorable(ledger: &LedgerRef) -> (&'static [&'static str], Vec<&'static str>) {
    match ledger {
        LedgerRef::Backlog => (
            &[
                backlog_schema::STATUS_OPEN,
                backlog_schema::STATUS_PARKED,
                backlog_schema::STATUS_DISMISSED,
                backlog_schema::STATUS_RESOLVED,
            ],
            {
                let mut fields = backlog_schema::MANAGED_FIELDS.to_vec();
                fields.extend([
                    backlog_schema::FIELD_TIER,
                    backlog_schema::FIELD_FOCUS,
                    backlog_schema::FIELD_NEED,
                    backlog_schema::FIELD_WAITS_ON,
                    backlog_schema::FIELD_DUPLICATE_OF,
                ]);
                fields
            },
        ),
    }
}

fn is_empty(value: &JsonValue) -> bool {
    match value {
        JsonValue::Null => true,
        JsonValue::String(s) => s.is_empty(),
        JsonValue::Array(a) => a.is_empty(),
        _ => false,
    }
}

/// One row's guarded edit: `set` merges, `unset` removes, and the whole edit
/// is skipped when any `expect` field no longer holds its value.
struct RowEdit {
    id: String,
    set: Map<String, JsonValue>,
    unset: Vec<String>,
    expect: Map<String, JsonValue>,
}

/// Applies `edits` in one locked read-modify-write, validating every row it
/// changes with `validate`. Returns `{"applied", "skipped_stale"}`; a row
/// that is gone is stale on `id`, found `null`. Nothing is written when no
/// edit lands.
fn write_guarded(
    root: &Path,
    ledger: &LedgerRef,
    edits: Vec<RowEdit>,
    validate: impl Fn(&JsonValue) -> Result<()>,
) -> Result<JsonValue> {
    ensure_process_root(root)?;
    let path = ledger.path(root)?;
    if !path.is_file() {
        bail!("no ledger at {}", path.display());
    }
    let array = ledger.array();
    let mut applied: Vec<String> = Vec::new();
    let mut stale: Vec<StaleOp> = Vec::new();
    ledger.mutate(&path, |doc| {
        let present: BTreeSet<&str> = items_array(doc, array).iter().filter_map(item_id).collect();
        let mut ops = Vec::new();
        for edit in edits {
            if !present.contains(edit.id.as_str()) {
                stale.push(StaleOp {
                    field: "id".into(),
                    expected: JsonValue::String(edit.id.clone()),
                    found: JsonValue::Null,
                    id: edit.id,
                });
                continue;
            }
            ops.push(json!({
                "op": "update",
                "id": edit.id,
                "json": edit.set,
                "unset": edit.unset,
                "expect": edit.expect,
            }));
        }
        if ops.is_empty() {
            return Ok(false);
        }
        let guarded = compute_apply_mutation_with(
            doc,
            array,
            &JsonValue::Array(ops),
            true,
            StalePolicy::Skip,
        )?;
        stale.extend(guarded.skipped_stale);
        let plan = guarded.plan;
        for id in &plan.updated {
            let row = items_array(&plan.new_doc, array)
                .iter()
                .find(|row| item_id(row) == Some(id.as_str()))
                .expect("an updated row is present");
            validate(&toml_to_json(row)).with_context(|| format!("{id} would be invalid"))?;
        }
        if plan.updated.is_empty() {
            return Ok(false);
        }
        applied = plan.updated;
        *doc = plan.new_doc;
        Ok(true)
    })?;
    let skipped: Vec<JsonValue> = stale.iter().map(StaleOp::to_json).collect();
    Ok(json!({"applied": applied, "skipped_stale": skipped}))
}

fn unique(ids: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    ids.iter()
        .filter(|id| seen.insert(id.as_str()))
        .cloned()
        .collect()
}

/// Sets `tier` (or removes it, for `None`) on each backlog row of `ids` whose
/// fields still match `expect`; `{"tier": null}` expects an untiered row.
pub(crate) fn set_backlog_tier(
    root: &Path,
    ids: &[String],
    tier: Option<&str>,
    expect: Map<String, JsonValue>,
) -> Result<JsonValue> {
    if let Some(tier) = tier
        && !backlog_schema::TIERS.contains(&tier)
    {
        bail!(
            "`{}` must be one of {}",
            backlog_schema::FIELD_TIER,
            backlog_schema::TIERS.join(", ")
        );
    }
    if expect.is_empty() {
        bail!("a tier write needs an `expect` precondition");
    }
    let (set, unset) = match tier {
        Some(tier) => {
            let mut set = Map::new();
            set.insert(backlog_schema::FIELD_TIER.into(), json!(tier));
            (set, Vec::new())
        }
        None => (Map::new(), vec![backlog_schema::FIELD_TIER.to_string()]),
    };
    let edits = unique(ids)
        .into_iter()
        .map(|id| RowEdit {
            id,
            set: set.clone(),
            unset: unset.clone(),
            expect: expect.clone(),
        })
        .collect();
    write_guarded(root, &LedgerRef::Backlog, edits, |row| {
        backlog_schema::validate(row).map_err(|e| e.into_tagged(None))
    })
}

/// What to put back on one row: `set` restores values and `unset` removes
/// fields the write added, provided the row still holds `expect`.
#[derive(Debug, Clone, PartialEq)]
pub struct RestoreRow {
    pub id: String,
    pub set: Map<String, JsonValue>,
    pub unset: Vec<String>,
    pub expect: Map<String, JsonValue>,
}

/// Puts back what one consumer write changed on each of `rows`, in one
/// locked write; each row is guarded on its own `expect`. Only the fields
/// and from-statuses a consumer writes are accepted, and one refused row
/// refuses the call. The result is not re-validated, so a row that was
/// malformed before the write can still be returned to exactly that state.
pub(crate) fn restore(root: &Path, ledger: &LedgerRef, rows: Vec<RestoreRow>) -> Result<JsonValue> {
    let (statuses, fields) = restorable(ledger);
    let mut ids = BTreeSet::new();
    for row in &rows {
        let RestoreRow {
            id,
            set,
            unset,
            expect,
        } = row;
        if !ids.insert(id.as_str()) {
            bail!("restore names `{id}` more than once");
        }
        if expect.is_empty() {
            bail!("restore needs an `expect` precondition");
        }
        for (field, value) in set {
            if field == "status" {
                if !value.as_str().is_some_and(|s| statuses.contains(&s)) {
                    bail!(
                        "restore cannot set status {value}; expected one of {}",
                        statuses.join(", ")
                    );
                }
            } else if !fields.contains(&field.as_str()) {
                bail!("restore does not write `{field}`");
            } else if is_empty(value) {
                bail!("restore cannot set `{field}` to an empty value; unset it instead");
            }
        }
        for field in unset {
            if !fields.contains(&field.as_str()) {
                bail!("restore does not remove `{field}`");
            }
            if set.contains_key(field) {
                bail!("restore both sets and removes `{field}`");
            }
        }
    }
    let edits = rows
        .into_iter()
        .map(|row| RowEdit {
            id: row.id,
            set: row.set,
            unset: row.unset,
            expect: row.expect,
        })
        .collect();
    write_guarded(root, ledger, edits, |_| Ok(()))
}

#[cfg(test)]
mod tests {
    use crate::test_support::with_root;

    #[test]
    fn a_matching_known_revision_reads_nothing_and_another_reads_in_full() {
        with_root(|root| {
            let ledger = super::LedgerRef::Backlog;
            let path = ledger.path(root).unwrap();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "[[backlog]]\nid = \"B1\"\n").unwrap();
            let full = crate::ledger_read(root, &ledger).unwrap();
            let revision = full["revision"].as_str().unwrap().to_string();
            assert_eq!(full["items"].as_array().unwrap().len(), 1);

            let same = crate::ledger_read_if_changed(root, &ledger, Some(&revision)).unwrap();
            assert!(same.is_none());

            let other = crate::ledger_read_if_changed(root, &ledger, Some("0000")).unwrap();
            assert_eq!(other.unwrap(), full);
        });
    }

    #[test]
    fn an_undone_reopen_puts_the_duplicate_edge_back() {
        use serde_json::json;
        with_root(|root| {
            let ledger = super::LedgerRef::Backlog;
            let path = ledger.path(root).unwrap();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let source = r#"schema_version = 2

[[backlog]]
id = "B-aaaaaaaa"
kind = "defect"
summary = "first"
area = ""
status = "dismissed"
dismissed = 2026-08-02
dismiss_reason = "duplicate of B-bbbbbbbb"
duplicate_of = "B-bbbbbbbb"
created = 2026-08-01
last_seen = 2026-08-01
seen_count = 1
fingerprints = ["aaaaaaaaaaaaaaaa"]
"#;
            std::fs::write(&path, source).unwrap();
            let read = || crate::ledger_read(root, &ledger).unwrap()["items"][0].clone();
            let before = read();
            let reopen = crate::BacklogTriage::Reopen {
                rationale: "not the same".into(),
            };
            crate::backlog_triage(root, &["B-aaaaaaaa".into()], reopen, "dismissed").unwrap();
            assert!(read().get("duplicate_of").is_none());

            let set = ["status", "dismissed", "dismiss_reason", "duplicate_of"]
                .map(|field| (field.to_string(), before[field].clone()));
            let row = super::RestoreRow {
                id: "B-aaaaaaaa".into(),
                set: set.into_iter().collect(),
                unset: vec!["reopen_rationale".into()],
                expect: json!({"status": "open"}).as_object().unwrap().clone(),
            };
            crate::ledger_restore_many(root, &ledger, vec![row]).unwrap();
            assert_eq!(read(), before);
        });
    }

    #[test]
    fn items_read_as_the_owned_toml_conversion_renders_them() {
        with_root(|root| {
            let ledger = super::LedgerRef::Backlog;
            let path = ledger.path(root).unwrap();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let source = r#"schema_version = 2
last_updated = 2026-10-02

[[backlog]]
id = "B1"
fingerprints = ["0000000000000000"]
first_flagged = 2026-10-02
seen_at = 2026-10-02T08:30:00Z
local = 2026-10-02T08:30:00.125
time = 08:30:00
count = 42
hex = 0xff
ratio = 0.5
escaped = "a \"quoted\" é line\n"
nested = [[1, 2], ["a"], []]
inline = { k = "v", n = -7 }

[[backlog.vet_events]]
at = 2026-10-02
verdict = "kept"
"#;
            std::fs::write(&path, source).unwrap();
            let doc = toml::from_str::<toml::Value>(source).unwrap();
            let expected = crate::convert::toml_to_json(&doc)["backlog"].clone();
            let read = crate::ledger_read(root, &ledger).unwrap();
            assert_eq!(read["items"], expected);
            assert_eq!(
                serde_json::to_string(&read["items"]).unwrap(),
                serde_json::to_string(&expected).unwrap()
            );

            std::fs::write(&path, "[[backlog]]\nid = \n").unwrap();
            let err = crate::ledger_read(root, &ledger).unwrap_err();
            let shown = format!("{err:#}");
            assert!(
                shown.starts_with(&format!("parsing {}:", path.display())),
                "{shown}"
            );
        });
    }

    #[test]
    fn an_out_of_range_integer_fails_the_read_rather_than_reading_as_null() {
        with_root(|root| {
            let ledger = super::LedgerRef::Backlog;
            let path = ledger.path(root).unwrap();
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(
                &path,
                "[[backlog]]\nid = \"B1\"\n\n[[backlog]]\nid = \"B2\"\nline = 99999999999999999999\n",
            )
            .unwrap();
            let shown = format!("{:#}", crate::ledger_read(root, &ledger).unwrap_err());
            assert!(
                shown.starts_with(&format!("parsing {}:", path.display()))
                    && shown.contains("line = 99999999999999999999"),
                "{shown}"
            );
        });
    }
}
