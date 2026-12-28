//! The entry points `cargo xtask migrate` writes and checks a repository's
//! stores through, so a migrated store is parsed, written and re-read by the
//! same schema code the binary runs, the read of its uncommitted paths, and
//! the name of a store's sidecar.
//!
//! Every function that reads or writes takes the repository root explicitly and
//! sits below the layout-stamp refusal: the migration calls them before the
//! stamp exists. They read with `fs` and the schema modules' `from_toml`, never
//! through the checked readers, and write through `write_toml_with_sidecar` or
//! `atomic_write`. Nothing here knows a layout older than the one this tomlctl
//! reads; the old names and the transform from them live in the migration.

use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result};
use toml::Value as TomlValue;

use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::IntegrityOpts;
pub use crate::integrity::sidecar_name;
use crate::layout::{LAYOUT_STAMP, LAYOUT_STAMP_CONTENT, REVIEW_SCOPE_DIR, REVIEW_STORE_FILE};
use crate::plan::schema::{self as plan_schema, PlanStore, RunOutcome};
use crate::plan::worktree::{git_status, parse_status};

/// Where a review store lives: beside a flow's other stores, or in the scope
/// directory for a review bound to no flow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewStoreAt {
    /// `.claude/flows/<slug>/` with the review store's file name.
    Flow(String),
    /// `.claude/<scope dir>/<scope>.toml`.
    Scope(String),
}

/// One unfinished `[[run]]` row of a flow's plan store, oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenRun {
    pub step: String,
    /// Empty on a step with no Workflow.
    pub workflow: String,
    /// Empty when the launch recorded none.
    pub run_id: String,
    /// RFC 3339, as the store holds it.
    pub started: String,
}

/// The changed and untracked paths at or under `paths`, sorted, a rename as
/// both its paths. Each of `paths` is a name, never a pattern, and an empty
/// list is the whole tree.
pub fn uncommitted_paths(root: &Path, paths: &[String]) -> Result<Vec<String>> {
    let status = git_status(root, &[], paths)?;
    Ok(parse_status(&status, &[]).into_iter().collect())
}

/// The path of the tasks store of flow `slug` under `root`.
pub fn tasks_store_path(root: &Path, slug: &str) -> Result<PathBuf> {
    Ok(flow_dir(root, slug)?.join(crate::SNAPSHOT_INPUTS[0]))
}

/// The path of the review store `at` names under `root`.
pub fn review_store_path(root: &Path, at: &ReviewStoreAt) -> Result<PathBuf> {
    match at {
        ReviewStoreAt::Flow(slug) => Ok(flow_dir(root, slug)?.join(REVIEW_STORE_FILE)),
        ReviewStoreAt::Scope(scope) => {
            validate_scope(scope)?;
            Ok(root
                .join(".claude")
                .join(REVIEW_SCOPE_DIR)
                .join(format!("{scope}.toml")))
        }
    }
}

/// The path of the plan store of flow `slug` under `root`.
pub fn plan_store_path(root: &Path, slug: &str) -> Result<PathBuf> {
    Ok(flow_dir(root, slug)?.join(crate::SNAPSHOT_INPUTS[2]))
}

/// The path of the agents store of flow `slug` under `root`.
pub fn agents_store_path(root: &Path, slug: &str) -> Result<PathBuf> {
    Ok(flow_dir(root, slug)?.join(crate::agents::schema::STORE_FILE))
}

/// Rewrites flow `slug`'s agents store in place under its lock. The store is
/// read inside the lock, so a row a live hook wrote after any earlier read is
/// kept; `rewrite` edits the parsed document and returns whether it changed
/// anything. Only then is the result checked against the agents schema and
/// written with its sidecar, and what landed re-verified. Returns whether it
/// wrote; a missing store is never created, and a store whose sidecar
/// disagrees with it is refused before anything is written.
pub fn write_agents_store(
    root: &Path,
    slug: &str,
    rewrite: impl FnOnce(&mut TomlValue) -> Result<bool>,
) -> Result<bool> {
    let path = agents_store_path(root, slug)?;
    if !path.is_file() {
        return Ok(false);
    }
    let wrote = crate::io::with_exclusive_lock_in(root, &path, || {
        if crate::integrity::sidecar_path(&path).exists() {
            crate::integrity::verify_integrity(&path)?;
        }
        let mut doc = read_doc(&path)?;
        if !rewrite(&mut doc)? {
            return Ok(false);
        }
        parse_as(&path, &doc, |d| {
            crate::agents::schema::from_toml(d).map(|_| TomlValue::Boolean(true))
        })?;
        crate::io::write_toml_with_sidecar(&path, &doc, SIDECAR)?;
        Ok(true)
    })?;
    if wrote {
        crate::integrity::verify_integrity(&path)?;
    }
    Ok(wrote)
}

/// Parses `doc` as a tasks store at this tomlctl's one version, writes it
/// canonically with its sidecar to flow `slug`'s tasks store, and re-reads it
/// with integrity verified. A value the schema refuses writes nothing.
pub fn write_tasks_store(root: &Path, slug: &str, doc: &TomlValue) -> Result<()> {
    let path = tasks_store_path(root, slug)?;
    let canonical = parse_as(&path, doc, |d| {
        crate::tasks::schema::from_toml(d).map(|s| crate::tasks::schema::to_toml(&s))
    })?;
    write_and_verify(root, &path, &canonical, verify_tasks_at)
}

/// Parses `doc` as a review store at this tomlctl's one version, writes it
/// canonically with its sidecar where `at` names, and re-reads it with
/// integrity verified. A value the schema refuses writes nothing.
pub fn write_review_store(root: &Path, at: &ReviewStoreAt, doc: &TomlValue) -> Result<()> {
    let path = review_store_path(root, at)?;
    let canonical = parse_as(&path, doc, |d| {
        crate::review::from_toml(d).map(|s| crate::review::to_toml(&s))
    })?;
    write_and_verify(root, &path, &canonical, verify_review_at)
}

/// Verifies flow `slug`'s tasks store against its sidecar and parses it with
/// this tomlctl's schema.
pub fn verify_tasks_store(root: &Path, slug: &str) -> Result<()> {
    verify_tasks_at(&tasks_store_path(root, slug)?)
}

/// Verifies the review store `at` names against its sidecar and parses it
/// with this tomlctl's schema.
pub fn verify_review_store(root: &Path, at: &ReviewStoreAt) -> Result<()> {
    verify_review_at(&review_store_path(root, at)?)
}

/// Verifies flow `slug`'s plan store against its sidecar and parses it with
/// this tomlctl's schema.
pub fn verify_plan_store(root: &Path, slug: &str) -> Result<()> {
    let path = plan_store_path(root, slug)?;
    crate::integrity::verify_integrity(&path)?;
    read_plan(&path).map(|_| ())
}

/// Checks `file` against its `.sha256` sidecar, failing on a missing or
/// malformed sidecar or a digest mismatch. Parses nothing.
pub fn verify_integrity(file: &Path) -> Result<()> {
    crate::integrity::verify_integrity(file)
}

/// The unfinished runs of flow `slug`'s plan store, in store order. A flow
/// with no plan store has none.
pub fn open_runs(root: &Path, slug: &str) -> Result<Vec<OpenRun>> {
    let path = plan_store_path(root, slug)?;
    if !path.is_file() {
        return Ok(Vec::new());
    }
    Ok(read_plan(&path)?
        .runs
        .iter()
        .filter(|run| run.is_open())
        .map(|run| OpenRun {
            step: run.step.clone(),
            workflow: run.workflow.clone(),
            run_id: run.run_id.clone(),
            started: run.started.to_string(),
        })
        .collect())
}

/// Closes every unfinished run of `step` in flow `slug`'s plan store as
/// abandoned with `reason`, as `plan run abandon` does, and returns how many
/// it closed. Refuses an empty reason, a step with no unfinished run, and a
/// store whose sidecar disagrees with it, so a mismatch is never re-digested
/// into a pass. The store is re-read with integrity verified after the write.
pub fn abandon_runs(root: &Path, slug: &str, step: &str, reason: &str) -> Result<usize> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(refusal(None, "the abandon reason is empty"));
    }
    let path = plan_store_path(root, slug)?;
    crate::io::with_exclusive_lock_in(root, &path, || {
        if crate::integrity::sidecar_path(&path).exists() {
            crate::integrity::verify_integrity(&path)?;
        }
        let mut plan = read_plan(&path)?;
        let finished = crate::time::now_toml_datetime()?;
        let mut abandoned = 0usize;
        for run in plan
            .runs
            .iter_mut()
            .filter(|run| run.step == step && run.is_open())
        {
            run.finished = Some(finished);
            run.outcome = Some(RunOutcome::Abandoned);
            run.reason = reason.to_string();
            abandoned += 1;
        }
        if abandoned == 0 {
            return Err(refusal(
                Some(&path),
                format!("no unfinished run of step `{step}` in {}", path.display()),
            ));
        }
        plan.last_updated = Some(crate::time::today_toml_date()?);
        crate::io::write_toml_with_sidecar(&path, &plan_schema::to_toml(&plan), SIDECAR)?;
        Ok(abandoned)
    })
    .and_then(|abandoned| {
        verify_plan_store(root, slug)?;
        Ok(abandoned)
    })
}

/// Writes the layout stamp under `root`, replacing any stamp already there.
/// The migration calls it last, once every store it wrote verifies.
pub fn write_layout_stamp(root: &Path) -> Result<()> {
    let stamp = root.join(LAYOUT_STAMP);
    let claude = root.join(".claude");
    fs::create_dir_all(&claude).with_context(|| format!("creating {}", claude.display()))?;
    crate::io::atomic_write(&stamp, LAYOUT_STAMP_CONTENT.as_bytes())
}

/// Removes every `[[active]]` entry of the flow registry whose `slug` is one
/// of `slugs`, writes it with its sidecar and verifies what landed. Returns
/// the slugs removed, in registry order; a missing registry removes nothing.
pub fn prune_registry(root: &Path, slugs: &[String]) -> Result<Vec<String>> {
    let path = crate::flow::active::active_flow_path(root);
    prune_array(root, &path, "active", "slug", slugs)
}

/// Removes every `[[inputs]]` record whose `id` is one of `ids`, writes the
/// store with its sidecar and verifies what landed. Returns the ids removed,
/// in store order; a missing store removes nothing.
pub fn remove_input_records(root: &Path, ids: &[String]) -> Result<Vec<String>> {
    prune_array(root, &crate::inputs::path(root), "inputs", "id", ids)
}

/// `.claude/settings.json` under `root`, parsed, with its path; `None` when
/// the file is missing.
fn read_settings(root: &Path) -> Result<Option<(PathBuf, serde_json::Value)>> {
    let path = root.join(".claude").join("settings.json");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let doc = serde_json::from_str(&text).map_err(|e| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.clone()),
            format!("parsing {}: {e}", path.display()),
        )
    })?;
    Ok(Some((path, doc)))
}

/// Each dotted key path of `keys` that `.claude/settings.json` holds, either
/// as one literal key (`"a.b"`) or nested (`{"a": {"b": …}}`), in `keys`
/// order. A missing file holds none.
pub fn settings_keys_present(root: &Path, keys: &[&str]) -> Result<Vec<String>> {
    let Some((_, doc)) = read_settings(root)? else {
        return Ok(Vec::new());
    };
    Ok(keys
        .iter()
        .filter(|key| {
            doc.get(**key).is_some()
                || key
                    .split('.')
                    .try_fold(&doc, |node, part| node.get(part))
                    .is_some()
        })
        .map(|key| (*key).to_string())
        .collect())
}

/// Removes each dotted key path of `keys` from `.claude/settings.json`, as a
/// literal key and nested alike, and any object the removal leaves empty,
/// keeping every other key in its order. Returns the paths removed; a missing
/// file removes nothing.
pub fn remove_settings_keys(root: &Path, keys: &[String]) -> Result<Vec<String>> {
    let Some((path, mut doc)) = read_settings(root)? else {
        return Ok(Vec::new());
    };
    let removed: Vec<String> = keys
        .iter()
        .filter(|key| {
            let literal = doc
                .as_object_mut()
                .is_some_and(|map| map.shift_remove(key.as_str()).is_some());
            let nested = remove_json_path(&mut doc, &key.split('.').collect::<Vec<_>>());
            literal || nested
        })
        .cloned()
        .collect();
    if !removed.is_empty() {
        let mut out = serde_json::to_string_pretty(&doc).context("serialising JSON")?;
        out.push('\n');
        crate::io::atomic_write(&path, out.as_bytes())?;
    }
    Ok(removed)
}

/// Rewrites the local-mode block of the repository's exclude file with this
/// tomlctl's patterns, when the file holds one. Returns whether it changed; a
/// repository whose stores are tracked has no block and is left alone.
pub fn rewrite_exclude_block(root: &Path) -> Result<bool> {
    let exclude = crate::flow::tracking::exclude_path(root)?;
    let holds_block = fs::read_to_string(&exclude).is_ok_and(|text| {
        text.lines()
            .any(|line| line.trim_end() == crate::flow::tracking::BLOCK_START)
    });
    if !holds_block {
        return Ok(false);
    }
    Ok(crate::flow::tracking::write_block(&exclude, true)? == "written")
}

/// Drops the rows of the array of tables `key` in the TOML at `path` whose
/// string field `field` is one of `values`, under the store's lock. Rows named
/// by `id` leave their numbers retired, so no later row is given one. A store
/// whose sidecar disagrees with it is refused before anything is written.
fn prune_array(
    root: &Path,
    path: &Path,
    key: &str,
    field: &str,
    values: &[String],
) -> Result<Vec<String>> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let removed = crate::io::with_exclusive_lock_in(root, path, || {
        if crate::integrity::sidecar_path(path).exists() {
            crate::integrity::verify_integrity(path)?;
        }
        let mut doc = read_doc(path)?;
        let Some(rows) = doc.get_mut(key).and_then(TomlValue::as_array_mut) else {
            return Ok(Vec::new());
        };
        let mut removed = Vec::new();
        rows.retain(|row| {
            let value = row.get(field).and_then(TomlValue::as_str);
            match value.filter(|v| values.iter().any(|want| want == v)) {
                Some(v) => {
                    removed.push(v.to_string());
                    false
                }
                None => true,
            }
        });
        if !removed.is_empty() {
            if field == "id" {
                crate::items::record_id_high_water(&mut doc, key, &removed)?;
            }
            crate::io::write_toml_with_sidecar(path, &doc, SIDECAR)?;
        }
        Ok(removed)
    })?;
    if !removed.is_empty() {
        crate::integrity::verify_integrity(path)?;
    }
    Ok(removed)
}

/// Removes the value at `parts` below `doc`, then any object on the way that
/// the removal left empty. Returns whether a value was removed.
fn remove_json_path(doc: &mut serde_json::Value, parts: &[&str]) -> bool {
    let Some((first, rest)) = parts.split_first() else {
        return false;
    };
    let Some(map) = doc.as_object_mut() else {
        return false;
    };
    if rest.is_empty() {
        return map.shift_remove(*first).is_some();
    }
    let Some(child) = map.get_mut(*first) else {
        return false;
    };
    let removed = remove_json_path(child, rest);
    if removed && child.as_object().is_some_and(serde_json::Map::is_empty) {
        map.shift_remove(*first);
    }
    removed
}

const SIDECAR: IntegrityOpts = IntegrityOpts {
    write_sidecar: true,
    verify_on_read: false,
};

fn flow_dir(root: &Path, slug: &str) -> Result<PathBuf> {
    crate::flow::validate_slug(slug)?;
    Ok(crate::layout::flow_dir(root, slug))
}

/// A scope names one file in the scope directory, so it is one plain path
/// component and nothing that could climb out of it.
fn validate_scope(scope: &str) -> Result<()> {
    let mut components = Path::new(scope).components();
    let plain = matches!(components.next(), Some(Component::Normal(_)))
        && components.next().is_none()
        && !scope.contains(['/', '\\']);
    if plain {
        Ok(())
    } else {
        Err(refusal(
            None,
            format!("review scope `{scope}` is not one plain file name"),
        ))
    }
}

fn refusal(path: Option<&Path>, msg: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, path.map(Path::to_path_buf), msg)
}

/// `canonical` over `doc`, with a schema refusal tagged as a parse failure of
/// `path`.
fn parse_as(
    path: &Path,
    doc: &TomlValue,
    canonical: impl FnOnce(&TomlValue) -> Result<TomlValue>,
) -> Result<TomlValue> {
    canonical(doc).map_err(|err| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.to_path_buf()),
            format!("the value for {} is refused: {err:#}", path.display()),
        )
    })
}

/// Writes `canonical` with its sidecar under the store's lock, then runs
/// `verify` over what landed.
fn write_and_verify(
    root: &Path,
    path: &Path,
    canonical: &TomlValue,
    verify: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    crate::io::with_exclusive_lock_in(root, path, || {
        crate::io::write_toml_with_sidecar(path, canonical, SIDECAR)
    })?;
    verify(path)
}

fn read_doc(path: &Path) -> Result<TomlValue> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    crate::io::parse_toml_bytes(path, bytes)
}

fn verify_tasks_at(path: &Path) -> Result<()> {
    crate::integrity::verify_integrity(path)?;
    parse_as(path, &read_doc(path)?, |d| {
        crate::tasks::schema::from_toml(d).map(|_| TomlValue::Boolean(true))
    })
    .map(|_| ())
}

fn verify_review_at(path: &Path) -> Result<()> {
    crate::integrity::verify_integrity(path)?;
    parse_as(path, &read_doc(path)?, |d| {
        crate::review::from_toml(d).map(|_| TomlValue::Boolean(true))
    })
    .map(|_| ())
}

fn read_plan(path: &Path) -> Result<PlanStore> {
    let doc = read_doc(path)?;
    plan_schema::from_toml(&doc).map_err(|err| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.to_path_buf()),
            format!("parsing {}: {err:#}", path.display()),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLUG: &str = "quiet-river";

    const TASKS: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "the store"

[[items]]
id = 1
ref = "seed-the-store"
title = "Seed the store"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/a.rs"]
needs = []
action = "Seed it."
"#;

    const REVIEW: &str = r#"schema_version = 3
last_updated = 2026-10-12

[[runs]]
id = "U1"
command = "review"
family = "code"
depth = "standard"
started = "2026-10-12T10:00:00Z"
base = "e23b918"
scope = ["src/**"]

[[findings]]
id = "F1"
run = "U1"
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
summary = "a summary"
severity = "major"
status = "open"
first_seen = 2026-10-12
"#;

    const PLAN: &str = r#"schema_version = 9

[[run]]
step = "investigate"
started = 2026-11-05T12:00:00Z
finished = 2026-11-05T12:30:00Z

[[run]]
step = "implement:A"
workflow = "implement-milestone"
run_id = "wf_1"
started = 2026-11-06T09:00:00Z
finished = ""

[[run]]
step = "review"
started = 2026-11-06T10:00:00Z
finished = ""
"#;

    fn parse(text: &str) -> TomlValue {
        toml::from_str(text).expect("the fixture parses")
    }

    fn on_disk(path: &Path) -> TomlValue {
        read_doc(path).expect("the written store parses")
    }

    #[test]
    fn a_tasks_store_round_trips_with_its_sidecar() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let doc = parse(TASKS);
        write_tasks_store(root, SLUG, &doc).expect("the store is written");
        let path = tasks_store_path(root, SLUG).unwrap();
        verify_integrity(&path).expect("the sidecar matches");
        verify_tasks_store(root, SLUG).expect("the store verifies");
        let store = crate::tasks::schema::from_toml(&on_disk(&path)).unwrap();
        assert_eq!(store, crate::tasks::schema::from_toml(&doc).unwrap());
        assert_eq!(store.items[0].r#ref, "seed-the-store");
    }

    #[test]
    fn a_review_store_round_trips_at_a_flow_and_a_scope() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let doc = parse(REVIEW);
        for at in [
            ReviewStoreAt::Flow(SLUG.to_string()),
            ReviewStoreAt::Scope("whole-tree".to_string()),
        ] {
            write_review_store(root, &at, &doc).expect("the store is written");
            verify_review_store(root, &at).expect("the store verifies");
            let path = review_store_path(root, &at).unwrap();
            let store = crate::review::from_toml(&on_disk(&path)).unwrap();
            assert_eq!(store, crate::review::from_toml(&doc).unwrap());
        }
    }

    #[test]
    fn a_malformed_value_is_refused_and_writes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let older_tasks = parse("schema_version = 7\n");
        let err = write_tasks_store(root, SLUG, &older_tasks).expect_err("an older tasks store");
        assert!(format!("{err:#}").contains("refused"), "{err:#}");
        assert!(!tasks_store_path(root, SLUG).unwrap().exists());

        let bad_review = parse("schema_version = 3\n[[findings]]\nid = 4\n");
        let at = ReviewStoreAt::Flow(SLUG.to_string());
        assert!(write_review_store(root, &at, &bad_review).is_err());
        assert!(!review_store_path(root, &at).unwrap().exists());
    }

    #[test]
    fn a_tampered_store_fails_verification() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        write_tasks_store(root, SLUG, &parse(TASKS)).unwrap();
        let path = tasks_store_path(root, SLUG).unwrap();
        let mut text = fs::read_to_string(&path).unwrap();
        text.push_str("\n# edited by hand\n");
        fs::write(&path, text).unwrap();
        assert!(verify_tasks_store(root, SLUG).is_err());
    }

    #[test]
    fn a_path_outside_the_store_directories_is_refused() {
        let root = Path::new("r");
        assert!(tasks_store_path(root, "../escape").is_err());
        for scope in ["", "..", "a/b", "a\\b"] {
            let at = ReviewStoreAt::Scope(scope.to_string());
            assert!(review_store_path(root, &at).is_err(), "{scope:?}");
        }
    }

    fn seed_plan(root: &Path) -> PathBuf {
        let path = plan_store_path(root, SLUG).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, PLAN).unwrap();
        path
    }

    #[test]
    fn open_runs_lists_the_unfinished_rows_in_store_order() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert!(open_runs(root, SLUG).unwrap().is_empty(), "no plan store");
        seed_plan(root);
        let open = open_runs(root, SLUG).unwrap();
        let steps: Vec<_> = open.iter().map(|r| r.step.as_str()).collect();
        assert_eq!(steps, ["implement:A", "review"]);
        assert_eq!(open[0].run_id, "wf_1");
        assert_eq!(open[0].workflow, "implement-milestone");
        assert_eq!(open[0].started, "2026-11-06T09:00:00Z");
    }

    #[test]
    fn abandoning_a_step_closes_its_open_rows_with_the_reason() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = seed_plan(root);
        let closed = abandon_runs(root, SLUG, "implement:A", "  for the move  ").unwrap();
        assert_eq!(closed, 1);
        verify_plan_store(root, SLUG).expect("the store verifies");
        let plan = read_plan(&path).unwrap();
        let run = plan.runs.iter().find(|r| r.step == "implement:A").unwrap();
        assert_eq!(run.outcome, Some(RunOutcome::Abandoned));
        assert_eq!(run.reason, "for the move");
        assert!(run.finished.is_some());
        let steps: Vec<_> = open_runs(root, SLUG)
            .unwrap()
            .into_iter()
            .map(|r| r.step)
            .collect();
        assert_eq!(steps, ["review"]);
        assert!(abandon_runs(root, SLUG, "implement:A", "again").is_err());
        assert!(abandon_runs(root, SLUG, "review", "  ").is_err());
    }

    #[test]
    fn abandoning_refuses_a_store_its_sidecar_disagrees_with() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = seed_plan(root);
        crate::io::write_sidecar_for(&path, b"other bytes").unwrap();
        let err = abandon_runs(root, SLUG, "review", "cutover").expect_err("a mismatch");
        assert!(format!("{err:#}").contains("integrity"), "{err:#}");
        assert_eq!(fs::read_to_string(&path).unwrap(), PLAN);
    }

    #[test]
    fn the_registry_and_inputs_lose_only_the_named_rows() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let registry = crate::flow::active::active_flow_path(root);
        fs::create_dir_all(registry.parent().unwrap()).unwrap();
        fs::write(
            &registry,
            "schema_version = 1\n\n[[active]]\nslug = \"keep\"\n\n[[active]]\nslug = \"gone\"\n",
        )
        .unwrap();
        crate::io::write_sidecar_for(&registry, &fs::read(&registry).unwrap()).unwrap();
        let removed = prune_registry(root, &["gone".to_string(), "absent".to_string()]).unwrap();
        assert_eq!(removed, ["gone"]);
        verify_integrity(&registry).expect("the sidecar is rewritten");
        let text = fs::read_to_string(&registry).unwrap();
        assert!(text.contains("keep") && !text.contains("gone"), "{text}");
        assert!(
            prune_registry(root, &["gone".to_string()])
                .unwrap()
                .is_empty()
        );

        let inputs = crate::inputs::path(root);
        fs::write(
            &inputs,
            "[[inputs]]\nid = \"I1\"\n\n[[inputs]]\nid = \"I2\"\n",
        )
        .unwrap();
        assert_eq!(
            remove_input_records(root, &["I1".to_string()]).unwrap(),
            ["I1"]
        );
        verify_integrity(&inputs).expect("a sidecar is written");
        assert!(!fs::read_to_string(&inputs).unwrap().contains("I1"));
    }

    #[test]
    fn pruning_refuses_a_store_its_sidecar_disagrees_with() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let inputs = crate::inputs::path(root);
        fs::create_dir_all(inputs.parent().unwrap()).unwrap();
        fs::write(&inputs, "[[inputs]]\nid = \"I1\"\n").unwrap();
        crate::io::write_sidecar_for(&inputs, b"other bytes").unwrap();
        assert!(remove_input_records(root, &["I1".to_string()]).is_err());
        assert!(fs::read_to_string(&inputs).unwrap().contains("I1"));
    }

    #[test]
    fn settings_keys_go_with_any_object_they_leave_empty() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert!(
            remove_settings_keys(root, &["a".to_string()])
                .unwrap()
                .is_empty()
        );
        let path = root.join(".claude/settings.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"z": 1, "plansDirectory": "docs/plans", "tomlctl": {"plansDirectories": ["x"]}, "a": 2}"#,
        )
        .unwrap();
        let keys = [
            "plansDirectory".to_string(),
            "tomlctl.plansDirectories".to_string(),
            "missing.key".to_string(),
        ];
        let removed = remove_settings_keys(root, &keys).unwrap();
        assert_eq!(removed, ["plansDirectory", "tomlctl.plansDirectories"]);
        let doc: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let left: Vec<&String> = doc.as_object().unwrap().keys().collect();
        assert_eq!(left, ["z", "a"]);
    }

    #[test]
    fn a_literal_dotted_settings_key_is_found_and_removed() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = root.join(".claude/settings.json");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"tomlctl.plansDirectories": ["x"], "keep": 1}"#).unwrap();
        let keys = ["plansDirectory", "tomlctl.plansDirectories"];
        assert_eq!(
            settings_keys_present(root, &keys).unwrap(),
            ["tomlctl.plansDirectories"]
        );
        let removed =
            remove_settings_keys(root, &["tomlctl.plansDirectories".to_string()]).unwrap();
        assert_eq!(removed, ["tomlctl.plansDirectories"]);
        let doc: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(doc, serde_json::json!({"keep": 1}));
        assert!(settings_keys_present(root, &keys).unwrap().is_empty());
    }

    #[test]
    fn the_exclude_block_is_rewritten_only_where_one_exists() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let status = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["init", "-q"])
            .status()
            .unwrap();
        assert!(status.success());
        let exclude = crate::flow::tracking::exclude_path(root).unwrap();
        fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        fs::write(&exclude, "target/\n").unwrap();
        assert!(!rewrite_exclude_block(root).unwrap());
        assert_eq!(fs::read_to_string(&exclude).unwrap(), "target/\n");

        let start = crate::flow::tracking::BLOCK_START;
        fs::write(&exclude, format!("target/\n{start}\n/.claude/flows/\n")).unwrap();
        assert!(rewrite_exclude_block(root).unwrap());
        let text = fs::read_to_string(&exclude).unwrap();
        assert!(text.starts_with("target/\n"), "{text}");
        for pattern in crate::flow::tracking::patterns() {
            assert!(text.contains(&pattern), "{pattern}: {text}");
        }
        assert!(
            !rewrite_exclude_block(root).unwrap(),
            "a second run changes nothing"
        );
    }

    const AGENTS: &str = r#"schema_version = 1

[[agents]]
id = "A1"
harness = "claude-code"
session_id = "s1"
kind = "subagent"
status = "stopped"
transcript_path = "/abs/projects/p/s1/subagents/agent-a.jsonl"
"#;

    fn set_path(doc: &mut TomlValue, to: &str) -> bool {
        let row = &mut doc["agents"][0];
        let changed = row["transcript_path"].as_str() != Some(to);
        row["transcript_path"] = TomlValue::String(to.to_string());
        changed
    }

    #[test]
    fn the_agents_store_is_rewritten_only_when_the_rewrite_changes_it() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        assert!(!write_agents_store(root, SLUG, |_| Ok(true)).unwrap());
        let path = agents_store_path(root, SLUG).unwrap();
        assert!(!path.exists(), "a missing store is not created");

        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, AGENTS).unwrap();
        let rel = "s1/subagents/agent-a.jsonl";
        assert!(write_agents_store(root, SLUG, |doc| Ok(set_path(doc, rel))).unwrap());
        verify_integrity(&path).expect("a sidecar is written");
        let store = crate::agents::schema::from_toml(&on_disk(&path)).unwrap();
        assert_eq!(store.agents[0].transcript_path, rel);

        let before = fs::read(&path).unwrap();
        assert!(!write_agents_store(root, SLUG, |doc| Ok(set_path(doc, rel))).unwrap());
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn the_agents_store_refuses_a_schema_break_and_a_sidecar_mismatch() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let path = agents_store_path(root, SLUG).unwrap();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, AGENTS).unwrap();
        let broke = write_agents_store(root, SLUG, |doc| {
            doc["agents"][0]["id"] = TomlValue::String(String::new());
            Ok(true)
        });
        assert!(broke.is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), AGENTS);

        crate::io::write_sidecar_for(&path, b"other bytes").unwrap();
        assert!(write_agents_store(root, SLUG, |_| Ok(true)).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), AGENTS);
    }

    #[test]
    fn the_stamp_lifts_the_refusal() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        seed_plan(root);
        assert!(crate::layout::require_migrated(root).is_err());
        write_layout_stamp(root).unwrap();
        assert_eq!(
            fs::read_to_string(root.join(LAYOUT_STAMP)).unwrap(),
            LAYOUT_STAMP_CONTENT
        );
        crate::layout::require_migrated(root).unwrap();
    }
}
