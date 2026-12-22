//! The project's owner record, `.claude/owners.toml`: which file or directory
//! holds the one implementation of a concern, so later work extends it rather
//! than writing a second. The `owner` module is unrelated: it reads which user
//! owns a file.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::Result;
use serde_json::{Map, Value as JsonValue, json};
use toml::value::Datetime;
use toml::{Table, Value};

use crate::convert::json_to_toml;
use crate::errors::{ErrorKind, tagged_err};
use crate::generated::{PathGlobs, canonical_path};
use crate::integrity::IntegrityOpts;
use crate::io::{
    OnMissing, ensure_process_root, item_id, items_array_mut, mutate_doc_conditional,
    repo_or_cwd_root,
};
use crate::plan::claims::{escapes, owns_folded};

pub(crate) const STORE: &str = ".claude/owners.toml";
pub(crate) const ARRAY: &str = "owners";

const SCHEMA_VERSION: i64 = 1;
/// The highest id number ever minted, which keeps a removed row's id from
/// being given out again.
const LAST_ID: &str = "last_id";
const KEYS: [&str; 6] = ["id", "concern", "owner", "paths", "source", "added"];
/// The `source` of a row added by hand that names none.
const MANUAL: &str = "manual";

pub(crate) struct Owner {
    pub(crate) id: String,
    pub(crate) concern: String,
    /// A repo-relative file, or a directory that owns every path beneath it.
    pub(crate) owner: String,
    /// The globs naming where the concern arises, as stored.
    pub(crate) paths: Vec<String>,
    pub(crate) source: String,
    /// `YYYY-MM-DD`.
    pub(crate) added: String,
    globs: PathGlobs,
}

/// What a caller gives for a row; the store assigns `id` and `added`.
#[derive(Debug, Clone, Default)]
pub(crate) struct NewOwner {
    pub(crate) concern: String,
    pub(crate) owner: String,
    pub(crate) paths: Vec<String>,
    pub(crate) source: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Appended {
    pub(crate) id: String,
    /// Whether a row already held the concern and was replaced.
    pub(crate) replaced: bool,
}

/// The entries recorded under `root`. Empty with no store; `Err` names the row
/// and key on a malformed one.
pub(crate) fn load(root: &Path) -> Result<Vec<Owner>, String> {
    let path = root.join(STORE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    crate::layout::check_store_path(&path).map_err(|e| format!("{e:#}"))?;
    let doc: Table = toml::from_str(&text)
        .map_err(|e| e.to_string().lines().next().unwrap_or_default().to_string())?;
    entries(root, &doc)
}

/// The entries bearing on any of `files`: those whose owner is or holds a
/// file, and those with a path glob touching one.
pub(crate) fn touched<'a>(entries: &'a [Owner], files: &[String]) -> Vec<&'a Owner> {
    entries
        .iter()
        .filter(|e| {
            files
                .iter()
                .any(|f| owns_folded(&e.owner, f) || e.globs.touches(f))
        })
        .collect()
}

/// Records `row`. A row already holding the same concern, letter case and
/// spacing aside, takes the new owner, paths and source and keeps its `id` and
/// `added`. Nothing is written when the store would be malformed afterwards.
pub(crate) fn append(root: &Path, row: &NewOwner, integrity: IntegrityOpts) -> Result<Appended> {
    append_all(root, std::slice::from_ref(row), integrity)?
        .pop()
        .ok_or_else(|| invalid(format!("{STORE}: nothing was recorded")))
}

/// [`append`] for every row in one write, all or none, answering in the order
/// given. Two rows of one concern are refused: only one of them could land.
pub(crate) fn append_all(
    root: &Path,
    new: &[NewOwner],
    integrity: IntegrityOpts,
) -> Result<Vec<Appended>> {
    let mut seen = BTreeSet::new();
    if let Some(twice) = new.iter().find(|r| !seen.insert(concern_key(&r.concern))) {
        return Err(invalid(format!(
            "two rows name the concern {:?}; give each concern once",
            twice.concern.trim()
        )));
    }
    let mut appended = Vec::new();
    mutate(root, integrity, |doc, today| {
        for row in new {
            appended.push(place(doc, row, today)?);
        }
        if let Some(doc) = doc.as_table() {
            entries(root, doc).map_err(|e| invalid(format!("{STORE}: {e}")))?;
        }
        Ok(())
    })?;
    Ok(appended)
}

/// Appends each entry by itself for a verb whose own write has already landed,
/// returning its report rows: `{<key>, "id", "action"}` for each entry written
/// and `{<key>, "error"}` for each refused, `key` holding what the entry came
/// from. A refusal never stops the entries after it.
pub(crate) fn record_each<O: Into<JsonValue>>(
    key: &str,
    entries: impl IntoIterator<Item = (O, NewOwner)>,
    integrity: IntegrityOpts,
) -> (Vec<JsonValue>, Vec<JsonValue>) {
    let (mut owners, mut errors) = (Vec::new(), Vec::new());
    for (origin, entry) in entries {
        let origin: JsonValue = origin.into();
        match repo_or_cwd_root().and_then(|root| append(&root, &entry, integrity)) {
            Ok(Appended { id, replaced }) => {
                let action = if replaced { "replaced" } else { "added" };
                owners.push(json!({key: origin, "id": id, "action": action}));
            }
            Err(e) => errors.push(json!({key: origin, "error": format!("{e:#}")})),
        }
    }
    (owners, errors)
}

/// Takes the rows `ids` out in one write and returns those ids, each once. An
/// id no row holds fails the whole call. The rows left are not validated, so a
/// malformed row can be removed.
pub(crate) fn remove(root: &Path, ids: &[String], integrity: IntegrityOpts) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let ids: Vec<String> = ids
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .cloned()
        .collect();
    mutate(root, integrity, |doc, _| {
        let last = highest_id(doc)?;
        let rows = items_array_mut(doc, ARRAY)?;
        let unknown: Vec<&str> = ids
            .iter()
            .map(String::as_str)
            .filter(|id| !rows.iter().any(|r| item_id(r) == Some(id)))
            .collect();
        if !unknown.is_empty() {
            return Err(invalid(format!(
                "{STORE}: no owner entry {}",
                unknown.join(", ")
            )));
        }
        rows.retain(|r| item_id(r).is_none_or(|id| !seen.contains(id)));
        set_last_id(doc, last);
        Ok(())
    })?;
    Ok(ids)
}

/// `{"path", "owners"}`: the entries in store order, or with `touching` only
/// those [`touched`] by one of its paths. A missing store has none.
pub(crate) fn list(root: &Path, touching: &[String]) -> Result<JsonValue> {
    for path in touching {
        if let Some(reason) = escapes(path) {
            return Err(invalid(format!(
                "--touching {path:?} {reason}; it must be repo-relative"
            )));
        }
    }
    let entries = load(root).map_err(|e| invalid(format!("{STORE}: {e}")))?;
    let kept: Vec<&Owner> = if touching.is_empty() {
        entries.iter().collect()
    } else {
        touched(&entries, touching)
    };
    let owners: Vec<JsonValue> = kept
        .into_iter()
        .map(|e| {
            json!({
                "id": e.id,
                "concern": e.concern,
                "owner": e.owner,
                "paths": e.paths,
                "source": e.source,
                "added": e.added,
            })
        })
        .collect();
    Ok(json!({"path": STORE, "owners": owners}))
}

/// One row as `owners add` takes it. `Err` names the key at fault.
pub(crate) fn parse_new(fields: &Map<String, JsonValue>) -> Result<NewOwner, String> {
    let who = "owner row";
    let mut table = Table::new();
    for (key, value) in fields {
        match key.as_str() {
            "id" | "added" => {
                return Err(format!(
                    "{who}: `{key}` is assigned by the store, not by add"
                ));
            }
            known if KEYS.contains(&known) => {
                let value = json_to_toml(value).map_err(|e| format!("{who}: `{key}`: {e:#}"))?;
                table.insert(key.clone(), value);
            }
            _ => return Err(format!("{who}: unknown key `{key}`")),
        }
    }
    table
        .entry("source")
        .or_insert_with(|| Value::String(MANUAL.to_string()));
    // The globs are only checked here, so no root is needed to match by.
    ownership(Path::new(""), &table, who).map(|(row, _)| row)
}

/// One read-modify-write of the store under its lock, seeding a missing one;
/// nothing is written when `edit` fails.
fn mutate(
    root: &Path,
    integrity: IntegrityOpts,
    edit: impl FnOnce(&mut Value, Datetime) -> Result<()>,
) -> Result<()> {
    ensure_process_root(root)?;
    let today = crate::time::today_toml_date()?;
    let mut seed = Table::new();
    seed.insert("schema_version".into(), Value::Integer(SCHEMA_VERSION));
    seed.insert("last_updated".into(), Value::Datetime(today));
    seed.insert(LAST_ID.into(), Value::Integer(0));
    let on_missing = OnMissing::Create(Value::Table(seed));
    mutate_doc_conditional(&root.join(STORE), false, integrity, on_missing, |doc| {
        edit(doc, today)?;
        if let Some(doc) = doc.as_table_mut() {
            doc.insert("last_updated".into(), Value::Datetime(today));
        }
        Ok(true)
    })?;
    Ok(())
}

fn place(doc: &mut Value, row: &NewOwner, today: Datetime) -> Result<Appended> {
    let highest = highest_id(doc)?;
    let rows = items_array_mut(doc, ARRAY)?;
    let key = concern_key(&row.concern);
    let held = rows.iter_mut().filter_map(Value::as_table_mut).find(|r| {
        r.get("concern")
            .and_then(Value::as_str)
            .is_some_and(|c| concern_key(c) == key)
    });
    if let Some(held) = held {
        let id = held.get("id").and_then(Value::as_str).unwrap_or_default();
        let id = id.to_string();
        set_ownership(held, row);
        return Ok(Appended { id, replaced: true });
    }
    let next = highest
        .checked_add(1)
        .ok_or_else(|| invalid(format!("{STORE}: no id is left to mint")))?;
    let id = format!("O{next}");
    let mut table = Table::new();
    table.insert("id".into(), Value::String(id.clone()));
    table.insert(
        "concern".into(),
        Value::String(row.concern.trim().to_string()),
    );
    set_ownership(&mut table, row);
    table.insert("added".into(), Value::Datetime(today));
    rows.push(Value::Table(table));
    set_last_id(doc, next);
    Ok(Appended {
        id,
        replaced: false,
    })
}

/// The highest id number ever minted: `last_id`, or that of a row above it.
fn highest_id(doc: &mut Value) -> Result<i64> {
    let last = doc.get(LAST_ID).and_then(Value::as_integer).unwrap_or(0);
    Ok(items_array_mut(doc, ARRAY)?
        .iter()
        .filter_map(|r| id_number(item_id(r)?))
        .fold(last, i64::max))
}

fn set_last_id(doc: &mut Value, last: i64) {
    if let Some(doc) = doc.as_table_mut() {
        doc.insert(LAST_ID.into(), Value::Integer(last));
    }
}

fn set_ownership(table: &mut Table, row: &NewOwner) {
    let owner = row.owner.trim();
    // An escaping path is stored as given, for the check to name.
    let owner = match escapes(owner) {
        None => canonical_path(owner),
        Some(_) => owner.to_string(),
    };
    table.insert("owner".into(), Value::String(owner));
    if row.paths.is_empty() {
        table.remove("paths");
    } else {
        let paths = row
            .paths
            .iter()
            .map(|p| Value::String(p.trim().to_string()))
            .collect();
        table.insert("paths".into(), Value::Array(paths));
    }
    table.insert(
        "source".into(),
        Value::String(row.source.trim().to_string()),
    );
}

fn entries(root: &Path, doc: &Table) -> Result<Vec<Owner>, String> {
    if let Some(version) = doc.get("schema_version")
        && version.as_integer() != Some(SCHEMA_VERSION)
    {
        return Err(format!(
            "`schema_version` is {version}, and this tomlctl reads {SCHEMA_VERSION}"
        ));
    }
    let Some(raw) = doc.get(ARRAY) else {
        return Ok(Vec::new());
    };
    let rows = raw
        .as_array()
        .ok_or_else(|| format!("`{ARRAY}` must be an array of tables"))?;
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let entry = entry(root, row, index)?;
        if !seen.insert(entry.id.clone()) {
            return Err(format!("owner {}: duplicate `id`", entry.id));
        }
        out.push(entry);
    }
    Ok(out)
}

fn entry(root: &Path, row: &Value, index: usize) -> Result<Owner, String> {
    let at = format!("{ARRAY}[{index}]");
    let table = row
        .as_table()
        .ok_or_else(|| format!("{at} must be a table"))?;
    let id = line(table, "id", &at)?;
    if id_number(&id).is_none() {
        return Err(format!("{at}: `id` must look like O1, not {id:?}"));
    }
    let who = format!("owner {id}");
    if let Some(key) = table.keys().find(|k| !KEYS.contains(&k.as_str())) {
        return Err(format!("{who}: unknown key `{key}`"));
    }
    let (row, globs) = ownership(root, table, &who)?;
    let added = match table.get("added") {
        Some(Value::Datetime(d)) if d.date.is_some() && d.time.is_none() => d.to_string(),
        _ => return Err(format!("{who}: `added` must be a date")),
    };
    Ok(Owner {
        id,
        concern: row.concern,
        owner: row.owner,
        paths: row.paths,
        source: row.source,
        added,
        globs,
    })
}

/// The keys a caller gives for a row, checked, with `paths` compiled to match
/// under `root`.
fn ownership(root: &Path, table: &Table, who: &str) -> Result<(NewOwner, PathGlobs), String> {
    let concern = line(table, "concern", who)?;
    let owner = line(table, "owner", who)?;
    if let Some(reason) = escapes(&owner) {
        return Err(format!(
            "{who}: `owner` {owner:?} {reason}; it must be repo-relative"
        ));
    }
    if canonical_path(&owner).is_empty() {
        return Err(format!("{who}: `owner` {owner:?} names no file"));
    }
    let paths = match table.get("paths") {
        None => Vec::new(),
        Some(value) => value
            .as_array()
            .and_then(|items| {
                items
                    .iter()
                    .map(|i| i.as_str().filter(|s| !s.trim().is_empty()))
                    .map(|s| s.map(str::to_string))
                    .collect::<Option<Vec<String>>>()
            })
            .ok_or_else(|| format!("{who}: `paths` must be an array of non-blank strings"))?,
    };
    let globs = PathGlobs::new(root, &paths).map_err(|e| format!("{who}: `paths` {e}"))?;
    let source = text(table, "source", who)?;
    let row = NewOwner {
        concern,
        owner,
        paths,
        source,
    };
    Ok((row, globs))
}

fn text(table: &Table, key: &str, who: &str) -> Result<String, String> {
    match table.get(key).and_then(Value::as_str).map(str::trim) {
        Some(text) if !text.is_empty() => Ok(text.to_string()),
        _ => Err(format!("{who}: `{key}` is missing or blank")),
    }
}

fn line(table: &Table, key: &str, who: &str) -> Result<String, String> {
    let text = text(table, key, who)?;
    if text.contains(char::is_control) {
        return Err(format!("{who}: `{key}` must be one line of text"));
    }
    Ok(text)
}

fn id_number(id: &str) -> Option<i64> {
    let digits = id.strip_prefix('O')?;
    if digits.starts_with('0') || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn concern_key(concern: &str) -> String {
    concern
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn invalid(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::with_root;

    const OPTS: IntegrityOpts = IntegrityOpts {
        write_sidecar: true,
        verify_on_read: false,
    };

    const GOOD: &str = r#"schema_version = 1

[[owners]]
id = "O1"
concern = "ISO date parsing"
owner = "src/dates.rs"
paths = ["src/forms/**/*.rs"]
source = "a review"
added = 2026-01-31

[[owners]]
id = "O2"
concern = "retries"
owner = "src/net"
source = "by hand"
added = 2026-02-01
"#;

    fn new_owner(concern: &str, owner: &str, paths: &[&str]) -> NewOwner {
        NewOwner {
            concern: concern.to_string(),
            owner: owner.to_string(),
            paths: paths.iter().map(|p| p.to_string()).collect(),
            source: "test".to_string(),
        }
    }

    fn put(root: &Path, text: &str) {
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join(crate::layout::LAYOUT_STAMP), "version = 1\n").unwrap();
        fs::write(root.join(STORE), text).unwrap();
    }

    fn parse(text: &str) -> Result<Vec<Owner>, String> {
        entries(Path::new("no-such-root"), &toml::from_str(text).unwrap())
    }

    fn touched_ids(files: &[&str]) -> Vec<String> {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        touched(&parse(GOOD).unwrap(), &files)
            .iter()
            .map(|e| e.id.clone())
            .collect()
    }

    #[test]
    fn a_missing_store_has_no_entries() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path()).unwrap().is_empty());
    }

    #[test]
    fn a_malformed_store_names_the_row_and_key() {
        for (from, to, row, key) in [
            ("concern = \"retries\"\n", "", "owner O2", "`concern`"),
            ("\"retries\"", "\"a\\nb\"", "owner O2", "`concern`"),
            ("\"src/net\"", "\"../net\"", "owner O2", "`owner`"),
            ("\"src/net\"", "\"/net\"", "owner O2", "`owner`"),
            ("\"src/net\"", "\"./\"", "owner O2", "`owner`"),
            ("**/*.rs", "[", "owner O1", "`paths`"),
            ("\"by hand\"", "3", "owner O2", "`source`"),
            ("2026-02-01", "\"soon\"", "owner O2", "`added`"),
            ("id = \"O2\"", "id = \"two\"", "owners[1]", "`id`"),
            ("id = \"O2\"\n", "", "owners[1]", "`id`"),
            ("id = \"O2\"", "id = \"O1\"", "owner O1", "`id`"),
            (
                "id = \"O2\"",
                "id = \"O2\"\nextra = 1",
                "owner O2",
                "`extra`",
            ),
        ] {
            let text = GOOD.replace(from, to);
            assert_ne!(text, GOOD, "{from}");
            let dir = tempfile::tempdir().unwrap();
            put(dir.path(), &text);
            let err = load(dir.path()).err().expect("a malformed store fails");
            assert!(err.contains(row) && err.contains(key), "{err}");
            assert_eq!(err.lines().count(), 1, "{err}");
        }
    }

    #[test]
    fn a_store_of_another_schema_is_refused() {
        let err = parse("schema_version = 2\n").err().expect("refused");
        assert!(err.contains("schema_version"), "{err}");
    }

    #[test]
    fn touched_matches_owner_directory_and_glob() {
        assert_eq!(touched_ids(&["src/dates.rs"]), ["O1"]);
        assert_eq!(touched_ids(&["./src/Dates.rs"]), ["O1"]);
        assert_eq!(touched_ids(&["src/net/http/client.rs"]), ["O2"]);
        assert_eq!(touched_ids(&["src/forms/a/b.rs"]), ["O1"]);
        assert_eq!(touched_ids(&["src/net/x.rs", "src/dates.rs"]), ["O1", "O2"]);
        assert!(touched_ids(&["src/network.rs", "src/formsX/a.rs"]).is_empty());
    }

    #[test]
    fn glob_entry_touches_an_owner_by_its_paths_only_when_it_can_match() {
        let dir = tempfile::tempdir().unwrap();
        put(dir.path(), GOOD);
        fs::create_dir_all(dir.path().join("src/forms/v1.2")).unwrap();
        fs::write(dir.path().join("src/forms/old.ts"), "").unwrap();
        let owners = load(dir.path()).unwrap();
        for (entry, expected) in [
            ("src/forms/new.rs", true),
            ("src/forms", true),
            ("src/forms/v1.2", true),
            ("src/forms/v3.0/", true),
            ("src/forms/new.ts", false),
            ("src/forms/old.ts", false),
        ] {
            let hit = !touched(&owners, &[entry.to_string()]).is_empty();
            assert_eq!(hit, expected, "{entry}");
        }
    }

    #[test]
    fn append_mints_then_replaces_the_same_concern() {
        with_root(|root| {
            let first = append(
                root,
                &new_owner("ISO date parsing", "./src//dates.rs", &["src/**/*.rs"]),
                OPTS,
            )
            .unwrap();
            assert_eq!((first.id.as_str(), first.replaced), ("O1", false));
            let second = append(root, &new_owner("retries", "src/net", &[]), OPTS).unwrap();
            assert_eq!((second.id.as_str(), second.replaced), ("O2", false));
            let again = append(
                root,
                &new_owner("  iso  DATE\tparsing ", "src/time.rs", &[]),
                OPTS,
            )
            .unwrap();
            assert_eq!((again.id.as_str(), again.replaced), ("O1", true));

            let entries = load(root).unwrap();
            assert_eq!(entries.len(), 2);
            assert_eq!(entries[0].concern, "ISO date parsing");
            assert_eq!(entries[0].owner, "src/time.rs");
            assert!(entries[0].paths.is_empty());
            assert!(root.join(format!("{STORE}.sha256")).is_file());
        });
    }

    #[test]
    fn append_never_reuses_a_removed_id() {
        with_root(|root| {
            // No `last_id`: the highest id present counts, and the key is added.
            put(root, GOOD);
            let third = append(root, &new_owner("logging", "src/log.rs", &[]), OPTS).unwrap();
            assert_eq!(third.id, "O3");
            let path = root.join(STORE);
            let mut doc: Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            doc.get_mut(ARRAY)
                .and_then(Value::as_array_mut)
                .unwrap()
                .pop();
            fs::write(&path, toml::to_string(&doc).unwrap()).unwrap();
            fs::remove_file(root.join(format!("{STORE}.sha256"))).unwrap();
            let fourth = append(root, &new_owner("caching", "src/cache.rs", &[]), OPTS).unwrap();
            assert_eq!(fourth.id, "O4");
        });
    }

    #[test]
    fn append_refuses_a_bad_row_and_writes_nothing() {
        with_root(|root| {
            for row in [
                new_owner("x", "../a.rs", &[]),
                new_owner("x", "/a.rs", &[]),
                new_owner(" ", "a.rs", &[]),
                new_owner("a\nb", "a.rs", &[]),
                new_owner("x", "a.rs", &["src/["]),
            ] {
                assert!(append(root, &row, OPTS).is_err(), "{row:?}");
            }
            assert!(!root.join(STORE).exists());
        });
    }
}
