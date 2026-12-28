//! The store rewrites, as pure transforms of a raw TOML table into the shape
//! the current tomlctl reads. Each is idempotent: a table already in the
//! current shape comes back unchanged. Writing the result, and refusing a
//! value the schema rejects, is `tomlctl::migrate_support`'s.

use toml::{Table, Value};
use tomlctl::layout;

use super::{
    COMMAND_RENAMES, EXPORT_FIELDS, OLD_CHECKPOINTS, OLD_REVIEW_SCOPE_DIR, OLD_REVIEW_STORE_FILE,
    OLD_ROW_CHECKPOINT, REVIEW_VERSION, STRIPPED_ROW_FIELDS, STRIPPED_TASKS_KEYS, TASKS_VERSION,
};

const MILESTONES: &str = "milestones";
const ROW_MILESTONE: &str = "milestone";

/// A tasks store at [`TASKS_VERSION`]: each `[[checkpoints]]` row merged into
/// the `[[milestones]]` row of its id, in checkpoint order, the row key and
/// the audit trail's field renamed to `milestone`, the stripped keys dropped
/// and each finding link naming the renamed review store.
pub(crate) fn tasks_store(doc: &Table) -> Table {
    let mut out = doc.clone();
    for key in STRIPPED_TASKS_KEYS {
        out.remove(key);
    }
    out.insert("schema_version".to_string(), Value::Integer(TASKS_VERSION));

    let checkpoints = tables(doc, OLD_CHECKPOINTS);
    out.remove(OLD_CHECKPOINTS);
    if !checkpoints.is_empty() {
        let merged = merge_milestones(&checkpoints, &tables(doc, MILESTONES));
        out.insert(MILESTONES.to_string(), array_of(merged));
    }

    map_tables(&mut out, "items", |row| {
        if let Some(value) = row.remove(OLD_ROW_CHECKPOINT) {
            row.entry(ROW_MILESTONE.to_string()).or_insert(value);
        }
        for field in STRIPPED_ROW_FIELDS {
            row.remove(field);
        }
    });
    map_tables(&mut out, "changes", |change| {
        if change.get("field").and_then(Value::as_str) == Some(OLD_ROW_CHECKPOINT) {
            change.insert(
                "field".to_string(),
                Value::String(ROW_MILESTONE.to_string()),
            );
        }
    });
    map_tables(&mut out, "finding_links", |link| {
        if let Some(store) = link.get("store").and_then(Value::as_str)
            && let Some(renamed) = review_store_path(store)
        {
            link.insert("store".to_string(), Value::String(renamed));
        }
    });
    out
}

/// The milestones in checkpoint order, each carrying its checkpoint's
/// rationale unless it holds one of its own; a milestone no checkpoint names
/// follows them in its own order.
fn merge_milestones(checkpoints: &[Table], milestones: &[Table]) -> Vec<Table> {
    let id = |t: &Table| t.get("id").and_then(Value::as_str).map(str::to_string);
    let mut out: Vec<Table> = Vec::new();
    for checkpoint in checkpoints {
        let Some(cp_id) = id(checkpoint) else {
            continue;
        };
        if out.iter().any(|m| id(m).as_deref() == Some(cp_id.as_str())) {
            continue;
        }
        let mut merged = milestones
            .iter()
            .find(|m| id(m).as_deref() == Some(cp_id.as_str()))
            .cloned()
            .unwrap_or_else(|| {
                let mut fresh = Table::new();
                fresh.insert("id".to_string(), Value::String(cp_id.clone()));
                fresh
            });
        let own = merged
            .get("rationale")
            .and_then(Value::as_str)
            .is_some_and(|r| !r.trim().is_empty());
        if !own && let Some(rationale) = checkpoint.get("rationale") {
            merged.insert("rationale".to_string(), rationale.clone());
        }
        out.push(merged);
    }
    for milestone in milestones {
        let named = id(milestone);
        if !out.iter().any(|m| id(m) == named) {
            out.push(milestone.clone());
        }
    }
    out
}

/// A review store at [`REVIEW_VERSION`]: each old `[[runs]].command` renamed
/// and the export fields dropped from every finding.
pub(crate) fn review_store(doc: &Table) -> Table {
    let mut out = doc.clone();
    out.insert("schema_version".to_string(), Value::Integer(REVIEW_VERSION));
    map_tables(&mut out, "runs", |run| {
        let current = run.get("command").and_then(Value::as_str).and_then(|c| {
            COMMAND_RENAMES
                .iter()
                .find(|(old, _)| *old == c)
                .map(|(_, new)| *new)
        });
        if let Some(new) = current {
            run.insert("command".to_string(), Value::String(new.to_string()));
        }
    });
    map_tables(&mut out, "findings", |finding| {
        for field in EXPORT_FIELDS {
            finding.remove(field);
        }
    });
    out
}

/// The current path of a review store a finding link names by its old one,
/// `/`-separated; `None` when `store` names no old review store.
pub(crate) fn review_store_path(store: &str) -> Option<String> {
    let normal = store.replace('\\', "/");
    let lead = if normal.starts_with("./") { "./" } else { "" };
    let rel = &normal[lead.len()..];
    let old_scope = format!(".claude/{OLD_REVIEW_SCOPE_DIR}/");
    if let Some(rest) = rel.strip_prefix(&old_scope) {
        return Some(format!("{lead}.claude/{}/{rest}", layout::REVIEW_SCOPE_DIR));
    }
    let (dir, file) = rel.rsplit_once('/')?;
    (file == OLD_REVIEW_STORE_FILE && dir.starts_with(&format!("{}/", layout::FLOWS_DIR)))
        .then(|| format!("{lead}{dir}/{}", layout::REVIEW_STORE_FILE))
}

fn tables(doc: &Table, key: &str) -> Vec<Table> {
    doc.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .cloned()
        .collect()
}

fn array_of(rows: Vec<Table>) -> Value {
    Value::Array(rows.into_iter().map(Value::Table).collect())
}

/// Applies `edit` to every table of the array of tables `key`, leaving any
/// other element as it is.
fn map_tables(doc: &mut Table, key: &str, mut edit: impl FnMut(&mut Table)) {
    if let Some(Value::Array(rows)) = doc.get_mut(key) {
        for row in rows.iter_mut() {
            if let Value::Table(table) = row {
                edit(table);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Table {
        toml::from_str(text).unwrap()
    }

    const OLD_TASKS: &str = r#"schema_version = 5
plan_path = ""
last_import_refs = ["a"]

[policy]
max_parallel = 2

[[checkpoints]]
id = "B"
rationale = "second"

[[checkpoints]]
id = "A"
rationale = "first"

[[checkpoints]]
id = "C"
rationale = "third"

[[milestones]]
id = "A"
gates = ["cargo test"]

[[milestones]]
id = "B"

[[finding_links]]
ref = "fix-it"
store = ".claude/flows/f/review-v2.toml"
fixes = ["F1"]

[[finding_links]]
ref = "scope-it"
store = ".claude\\review-v2\\whole.toml"
fixes = ["F2"]

[[changes]]
ref = "fix-it"
field = "checkpoint"
old = "A"
new = "B"

[[changes]]
ref = "fix-it"
field = "status"

[[items]]
id = 1
checkpoint = "A"
phase = "Phase 1"
phase_depth = 2
deps_note = "after"
acceptance = "x"
heading_depth = 3
"#;

    #[test]
    fn the_tasks_store_merges_checkpoints_and_renames_the_row_key() {
        let out = tasks_store(&parse(OLD_TASKS));
        assert_eq!(out["schema_version"].as_integer(), Some(TASKS_VERSION));
        for key in STRIPPED_TASKS_KEYS.iter().chain(&[OLD_CHECKPOINTS]) {
            assert!(!out.contains_key(*key), "{key}");
        }
        let milestones = tables(&out, MILESTONES);
        let ids: Vec<&str> = milestones
            .iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["B", "A", "C"]);
        assert_eq!(milestones[1]["rationale"].as_str(), Some("first"));
        assert_eq!(milestones[1]["gates"].as_array().unwrap().len(), 1);
        assert_eq!(milestones[2]["rationale"].as_str(), Some("third"));

        let row = &tables(&out, "items")[0];
        assert_eq!(row.get("milestone").and_then(Value::as_str), Some("A"));
        assert!(!row.contains_key(OLD_ROW_CHECKPOINT));
        for field in STRIPPED_ROW_FIELDS {
            assert!(!row.contains_key(field), "{field}");
        }

        let fields: Vec<String> = tables(&out, "changes")
            .iter()
            .map(|c| c["field"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(fields, ["milestone", "status"]);

        let stores: Vec<String> = tables(&out, "finding_links")
            .iter()
            .map(|l| l["store"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(
            stores,
            [
                format!(".claude/flows/f/{}", layout::REVIEW_STORE_FILE),
                format!(".claude/{}/whole.toml", layout::REVIEW_SCOPE_DIR),
            ]
        );
    }

    #[test]
    fn rewriting_a_rewritten_store_changes_nothing() {
        let once = tasks_store(&parse(OLD_TASKS));
        assert_eq!(tasks_store(&once), once);
        let review = review_store(&parse(OLD_REVIEW));
        assert_eq!(review_store(&review), review);
    }

    const OLD_REVIEW: &str = r#"schema_version = 1

[[runs]]
id = "U1"
command = "review-v2"

[[runs]]
id = "U2"
command = "optimise-v2"

[[runs]]
id = "U3"
command = "review-plan-v2"

[[findings]]
id = "F1"
exported = true
exported_as = "R1"
export_ledger = "review"
summary = "kept"
"#;

    #[test]
    fn the_review_store_renames_commands_and_drops_the_export_fields() {
        let out = review_store(&parse(OLD_REVIEW));
        assert_eq!(out["schema_version"].as_integer(), Some(REVIEW_VERSION));
        let commands: Vec<String> = tables(&out, "runs")
            .iter()
            .map(|r| r["command"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(commands, layout::REVIEW_COMMANDS);
        let finding = &tables(&out, "findings")[0];
        for field in EXPORT_FIELDS {
            assert!(!finding.contains_key(field), "{field}");
        }
        assert_eq!(finding["summary"].as_str(), Some("kept"));
    }

    #[test]
    fn only_old_review_store_paths_are_renamed() {
        assert_eq!(
            review_store_path("./.claude/flows/f/review-v2.toml").as_deref(),
            Some(format!("./.claude/flows/f/{}", layout::REVIEW_STORE_FILE).as_str())
        );
        assert_eq!(review_store_path(".claude/flows/f/tasks.toml"), None);
        assert_eq!(review_store_path("elsewhere/review-v2.toml"), None);
        assert_eq!(review_store_path(".claude/review/whole.toml"), None);
    }
}
