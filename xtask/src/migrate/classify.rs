//! Reading one repository into a [`RepoPlan`]: its flows sorted into v1 and
//! v2, what the migration would discard, rename and rewrite there, the
//! authored values the rewrite would drop, and what blocks it. Nothing here
//! writes.
//!
//! Stores are read as raw TOML, never through tomlctl's schema, which refuses
//! the old shapes; tomlctl is called only for the integrity check, the
//! open-run and settings probes and the uncommitted paths, which sit below
//! its layout refusal.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path};

use toml::{Table, Value};
use tomlctl::layout::{self, LAYOUT_STAMP, LAYOUT_VERSION};
use tomlctl::migrate_support::{self, sidecar_name};

use super::{
    COMMAND_RENAMES, EXCLUDE_BLOCK_START, EXPORT_FIELDS, OLD_CHECKPOINTS, OLD_REVIEW_SCOPE_DIR,
    OLD_REVIEW_STORE_FILE, OLD_ROW_CHECKPOINT, PLANS_DIRECTORY_KEYS, RUN_DIR_RENAMES,
    STRIPPED_ROW_FIELDS, STRIPPED_TASKS_KEYS, V1_FLOW_FILES, V1_INPUT_LEDGERS, V1_LEDGER_DIRS,
    V1_LEDGER_FILES, block_patterns,
};

/// What the migration would do to one repository. Every path is relative to
/// `root` and `/`-separated; a directory's ends in `/`.
#[derive(Debug, Default)]
pub(crate) struct RepoPlan {
    pub root: std::path::PathBuf,
    /// The repository carries the current layout stamp and is left alone.
    pub migrated: bool,
    pub v1_flows: Vec<String>,
    pub v2_flows: Vec<String>,
    pub discard: Vec<Discard>,
    /// Files under `docs/plans/` no v1 flow names, kept and listed.
    pub kept_plan_docs: Vec<String>,
    pub renames: Vec<Rename>,
    pub rewrites: Vec<Rewrite>,
    /// Authored values a rewrite would drop, one line each.
    pub losses: Vec<String>,
    /// Old-layout directories a stamped repository still holds, which no
    /// tomlctl reads and this migration, finding the stamp, leaves alone.
    pub stranded: Vec<String>,
    pub blockers: Vec<Blocker>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Discard {
    Path { path: String, why: &'static str },
    RegistryEntry { slug: String },
    Setting { key: String },
    InputRecord { id: String, ledger: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rename {
    pub from: String,
    pub to: String,
    /// `to` exists already and `from`'s entries move into it, none clashing.
    pub merge: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Rewrite {
    pub path: String,
    pub changes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Blocker {
    /// A plan run no verb of the new tomlctl can close in an unmigrated repo.
    OpenRun {
        slug: String,
        step: String,
        started: String,
    },
    UnfinishedReviewRun {
        store: String,
        run: String,
    },
    /// Paths the migration would touch that differ from git's index or HEAD.
    Dirty {
        paths: Vec<String>,
    },
    Integrity {
        path: String,
        error: String,
    },
    Unreadable {
        path: String,
        error: String,
    },
    RenameClash {
        from: String,
        to: String,
    },
    /// `[[checkpoints]]` ids with no `[[milestones]]` row to merge into.
    UnmatchedCheckpoints {
        store: String,
        ids: Vec<String>,
    },
    /// A layout stamp of a version this tomlctl does not read.
    Stamp {
        found: String,
    },
    Git {
        error: String,
    },
}

impl Blocker {
    /// Whether `--apply --abandon-open-runs` clears this blocker.
    pub(crate) fn cleared_by_abandon(&self) -> bool {
        matches!(self, Blocker::OpenRun { .. })
    }
}

impl RepoPlan {
    pub(crate) fn blocked(&self, abandon_open_runs: bool) -> bool {
        self.blockers
            .iter()
            .any(|b| !(abandon_open_runs && b.cleared_by_abandon()))
    }
}

pub(crate) fn classify(root: &Path) -> RepoPlan {
    let mut plan = RepoPlan {
        root: root.to_path_buf(),
        ..RepoPlan::default()
    };
    match stamp_version(root) {
        Some(Ok(version)) if version == LAYOUT_VERSION => {
            plan.migrated = true;
            let old = format!(".claude/{OLD_REVIEW_SCOPE_DIR}");
            if root.join(&old).is_dir() {
                plan.stranded.push(format!("{old}/"));
            }
            return plan;
        }
        Some(Ok(version)) => plan.blockers.push(Blocker::Stamp {
            found: format!("version {version}"),
        }),
        Some(Err(found)) => plan.blockers.push(Blocker::Stamp { found }),
        None => {}
    }

    let (v1, v2) = flows(root);
    plan.v1_flows = v1;
    plan.v2_flows = v2;

    let mut touched: Vec<String> = vec![layout::FLOWS_DIR.to_string()];
    discard_v1(root, &mut plan);
    discard_repo_level(root, &mut plan, &mut touched);
    for slug in plan.v2_flows.clone() {
        v2_flow(root, &slug, &mut plan);
    }
    scope_stores(root, &mut plan, &mut touched);
    run_dirs(root, &mut plan);
    exclude_block(root, &mut plan);
    integrity(root, &mut plan);

    for discard in &plan.discard {
        if let Discard::Path { path, .. } = discard
            && !path.starts_with(&format!("{}/", layout::FLOWS_DIR))
        {
            touched.push(path.trim_end_matches('/').to_string());
        }
    }
    match migrate_support::uncommitted_paths(root, &touched) {
        Ok(paths) if paths.is_empty() => {}
        Ok(paths) => plan.blockers.push(Blocker::Dirty { paths }),
        Err(error) => plan.blockers.push(Blocker::Git {
            error: format!("{error:#}"),
        }),
    }
    plan
}

/// The stamp's version: `None` with no stamp, `Err` with what was found when
/// it holds no integer version.
fn stamp_version(root: &Path) -> Option<Result<i64, String>> {
    let text = fs::read_to_string(root.join(LAYOUT_STAMP)).ok()?;
    Some(
        toml::from_str::<Table>(&text)
            .ok()
            .and_then(|t| t.get("version").and_then(Value::as_integer))
            .ok_or_else(|| format!("{LAYOUT_STAMP} with no integer version")),
    )
}

/// The flow slugs under `.claude/flows/`, sorted, split into v1 and v2: a flow
/// is v2 when its directory holds `plan.toml`.
fn flows(root: &Path) -> (Vec<String>, Vec<String>) {
    let mut v1 = Vec::new();
    let mut v2 = Vec::new();
    let Ok(entries) = fs::read_dir(layout::flows_dir(root)) else {
        return (v1, v2);
    };
    for entry in entries.filter_map(Result::ok) {
        if !entry.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        let slug = entry.file_name().to_string_lossy().into_owned();
        if entry.path().join(layout::PLAN_FILE).is_file() {
            v2.push(slug);
        } else {
            v1.push(slug);
        }
    }
    v1.sort();
    v2.sort();
    (v1, v2)
}

/// Each v1 flow directory, and the plan documents the v1 flows name: each
/// `plan_path` with its `.premerge.md` and `.revised.md` siblings. The rest of
/// `docs/plans/` is listed as kept.
fn discard_v1(root: &Path, plan: &mut RepoPlan) {
    let mut docs = BTreeSet::new();
    for slug in &plan.v1_flows {
        plan.discard.push(Discard::Path {
            path: format!("{}/", layout::flow_rel(slug)),
            why: "v1 flow",
        });
        let context = format!("{}/{}", layout::flow_rel(slug), layout::CONTEXT_FILE);
        let named = match read_toml(root, &context) {
            Ok(Some(doc)) => doc
                .get("plan_path")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            Ok(None) => String::new(),
            Err(error) => {
                plan.losses.push(format!(
                    "{context} does not parse ({error}); the plan document it names is kept"
                ));
                String::new()
            }
        };
        let named = named.replace('\\', "/");
        let named = named.trim_start_matches("./");
        if named.is_empty() {
            continue;
        }
        if !inside(named) {
            plan.losses.push(format!(
                "flow {slug} names plan document {named} outside the repository; it is kept"
            ));
            continue;
        }
        let mut candidates = vec![named.to_string()];
        if let Some(stem) = named.strip_suffix(".md") {
            candidates.push(format!("{stem}.premerge.md"));
            candidates.push(format!("{stem}.revised.md"));
        }
        for doc in candidates {
            if root.join(&doc).is_file() {
                docs.insert(doc);
            }
        }
    }
    for doc in &docs {
        plan.discard.push(Discard::Path {
            path: doc.clone(),
            why: "plan document of a v1 flow",
        });
    }
    let mut kept = Vec::new();
    walk_files(root, "docs/plans", &mut kept);
    kept.retain(|doc| !docs.contains(doc));
    kept.sort();
    plan.kept_plan_docs = kept;
}

/// Whether `rel` is a relative path that stays inside the repository.
fn inside(rel: &str) -> bool {
    Path::new(rel)
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

fn walk_files(root: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(root.join(rel)) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let child = format!("{rel}/{}", entry.file_name().to_string_lossy());
        if kind.is_dir() {
            walk_files(root, &child, out);
        } else if kind.is_file() {
            out.push(child);
        }
    }
}

/// The repo-level v1 ledgers, the registry entries naming no v2 flow, the
/// v1 plan-directory settings and the input records aimed at a v1 ledger.
fn discard_repo_level(root: &Path, plan: &mut RepoPlan, touched: &mut Vec<String>) {
    for dir in V1_LEDGER_DIRS {
        if root.join(".claude").join(dir).is_dir() {
            plan.discard.push(Discard::Path {
                path: format!(".claude/{dir}/"),
                why: "v1 ledger",
            });
        }
    }
    for file in V1_LEDGER_FILES {
        for name in [file.to_string(), sidecar_name(file)] {
            if root.join(".claude").join(&name).is_file() {
                plan.discard.push(Discard::Path {
                    path: format!(".claude/{name}"),
                    why: "v1 ledger",
                });
            }
        }
    }

    let registry = ".claude/active-flow.toml";
    match read_toml(root, registry) {
        Ok(Some(doc)) => {
            let v2: BTreeSet<&str> = plan.v2_flows.iter().map(String::as_str).collect();
            let gone: Vec<String> = array(&doc, "active")
                .filter_map(|entry| entry.get("slug").and_then(Value::as_str))
                .filter(|slug| !v2.contains(slug))
                .map(str::to_string)
                .collect();
            if !gone.is_empty() {
                touched.push(registry.to_string());
                touched.push(sidecar_name(registry));
            }
            for slug in gone {
                plan.discard.push(Discard::RegistryEntry { slug });
            }
        }
        Ok(None) => {}
        Err(error) => plan.blockers.push(Blocker::Unreadable {
            path: registry.to_string(),
            error,
        }),
    }

    let settings = ".claude/settings.json";
    match migrate_support::settings_keys_present(root, &PLANS_DIRECTORY_KEYS) {
        Ok(keys) => {
            if !keys.is_empty() {
                touched.push(settings.to_string());
            }
            for key in keys {
                plan.discard.push(Discard::Setting { key });
            }
        }
        Err(error) => plan.blockers.push(Blocker::Unreadable {
            path: settings.to_string(),
            error: format!("{error:#}"),
        }),
    }

    let inputs = ".claude/inputs.toml";
    match read_toml(root, inputs) {
        Ok(Some(doc)) => {
            let mut any = false;
            for record in array(&doc, "inputs") {
                let ledger = record.get("ledger").and_then(Value::as_str).unwrap_or("");
                if V1_INPUT_LEDGERS.contains(&ledger) {
                    any = true;
                    plan.discard.push(Discard::InputRecord {
                        id: record
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or("?")
                            .to_string(),
                        ledger: ledger.to_string(),
                    });
                }
            }
            if any {
                touched.push(inputs.to_string());
                touched.push(sidecar_name(inputs));
            }
        }
        Ok(None) => {}
        Err(error) => plan.blockers.push(Blocker::Unreadable {
            path: inputs.to_string(),
            error,
        }),
    }
}

/// One v2 flow: its v1 executor files, its review store's rename and
/// rewrite, its tasks store's rewrite, and its open plan runs.
fn v2_flow(root: &Path, slug: &str, plan: &mut RepoPlan) {
    let dir = layout::flow_rel(slug);
    for file in V1_FLOW_FILES {
        if root.join(&dir).join(file).is_file() {
            plan.discard.push(Discard::Path {
                path: format!("{dir}/{file}"),
                why: "v1 execution record",
            });
        }
    }

    let old = format!("{dir}/{OLD_REVIEW_STORE_FILE}");
    if root.join(&old).is_file() {
        let new = format!("{dir}/{}", layout::REVIEW_STORE_FILE);
        if root.join(&new).exists() {
            plan.blockers.push(Blocker::RenameClash {
                from: old.clone(),
                to: new.clone(),
            });
        }
        for (from, to) in [
            (old.clone(), new.clone()),
            (sidecar_name(&old), sidecar_name(&new)),
        ] {
            if root.join(&from).is_file() {
                plan.renames.push(Rename {
                    from,
                    to,
                    merge: false,
                });
            }
        }
        review_store(root, &old, plan);
    }

    let tasks = format!("{dir}/{}", layout::TASKS_FILE);
    if root.join(&tasks).is_file() {
        tasks_store(root, &tasks, plan);
    }

    match migrate_support::open_runs(root, slug) {
        Ok(runs) => {
            for run in runs {
                plan.blockers.push(Blocker::OpenRun {
                    slug: slug.to_string(),
                    step: run.step,
                    started: run.started,
                });
            }
        }
        Err(error) => plan.blockers.push(Blocker::Unreadable {
            path: format!("{dir}/{}", layout::PLAN_FILE),
            error: format!("{error:#}"),
        }),
    }
}

/// The rewrite of the review store at `rel`, and its unfinished runs.
fn review_store(root: &Path, rel: &str, plan: &mut RepoPlan) {
    let doc = match read_toml(root, rel) {
        Ok(Some(doc)) => doc,
        Ok(None) => return,
        Err(error) => {
            plan.blockers.push(Blocker::Unreadable {
                path: rel.to_string(),
                error,
            });
            return;
        }
    };
    let mut changes = vec![version_change(&doc)];
    for (old, new) in COMMAND_RENAMES {
        let count = array(&doc, "runs")
            .filter(|run| run.get("command").and_then(Value::as_str) == Some(old))
            .count();
        if count > 0 {
            changes.push(format!("{count} [[runs]].command `{old}` to `{new}`"));
        }
    }
    let exported = array(&doc, "findings")
        .filter(|finding| EXPORT_FIELDS.iter().any(|f| finding.contains_key(*f)))
        .count();
    if exported > 0 {
        changes.push(format!(
            "{exported} findings drop their {} fields",
            EXPORT_FIELDS.join(", ")
        ));
    }
    for run in array(&doc, "runs") {
        let unfinished = match run.get("finished") {
            None => true,
            Some(Value::String(finished)) => finished.is_empty(),
            Some(_) => false,
        };
        if unfinished {
            plan.blockers.push(Blocker::UnfinishedReviewRun {
                store: rel.to_string(),
                run: run
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("?")
                    .to_string(),
            });
        }
    }
    plan.rewrites.push(Rewrite {
        path: rel.to_string(),
        changes,
    });
}

/// The rewrite of the tasks store at `rel`: finding-link paths, the
/// checkpoint merge, the row key rename and the stripped keys, with each
/// authored value the strip would drop.
fn tasks_store(root: &Path, rel: &str, plan: &mut RepoPlan) {
    let doc = match read_toml(root, rel) {
        Ok(Some(doc)) => doc,
        Ok(None) => return,
        Err(error) => {
            plan.blockers.push(Blocker::Unreadable {
                path: rel.to_string(),
                error,
            });
            return;
        }
    };
    let mut changes = vec![version_change(&doc)];

    let old_scope = format!(".claude/{OLD_REVIEW_SCOPE_DIR}/");
    let old_file = format!("/{OLD_REVIEW_STORE_FILE}");
    let links = array(&doc, "finding_links")
        .filter_map(|link| link.get("store").and_then(Value::as_str))
        .filter(|store| {
            let store = store.replace('\\', "/");
            store.ends_with(&old_file) || store.starts_with(&old_scope)
        })
        .count();
    if links > 0 {
        changes.push(format!(
            "{links} [[finding_links]].store paths to the renamed review store"
        ));
    }

    let checkpoints: Vec<&Table> = array(&doc, OLD_CHECKPOINTS).collect();
    if !checkpoints.is_empty() {
        let milestones: BTreeSet<&str> = array(&doc, "milestones")
            .filter_map(|m| m.get("id").and_then(Value::as_str))
            .collect();
        let unmatched: Vec<String> = checkpoints
            .iter()
            .filter_map(|c| c.get("id").and_then(Value::as_str))
            .filter(|id| !milestones.contains(id))
            .map(str::to_string)
            .collect();
        if !unmatched.is_empty() {
            plan.blockers.push(Blocker::UnmatchedCheckpoints {
                store: rel.to_string(),
                ids: unmatched,
            });
        }
        changes.push(format!(
            "{} [[{OLD_CHECKPOINTS}]] merged into [[milestones]]",
            checkpoints.len()
        ));
    }

    let rows: Vec<&Table> = array(&doc, "items").collect();
    let renamed = rows
        .iter()
        .filter(|row| row.contains_key(OLD_ROW_CHECKPOINT))
        .count();
    if renamed > 0 {
        changes.push(format!(
            "{renamed} rows rename `{OLD_ROW_CHECKPOINT}` to `milestone`"
        ));
    }

    let root_keys: Vec<&str> = STRIPPED_TASKS_KEYS
        .iter()
        .filter(|key| doc.contains_key(**key))
        .copied()
        .collect();
    if !root_keys.is_empty() {
        changes.push(format!("drops {}", root_keys.join(", ")));
    }
    for key in root_keys {
        let value = &doc[key];
        if !value.is_table() && authored(value) {
            plan.losses.push(format!("{rel} drops `{key}` = {value}"));
        }
    }
    for field in STRIPPED_ROW_FIELDS {
        let holding: Vec<&&Table> = rows.iter().filter(|row| row.contains_key(field)).collect();
        if holding.is_empty() {
            continue;
        }
        changes.push(format!("{} rows drop `{field}`", holding.len()));
        for row in holding {
            let value = &row[field];
            if authored(value) {
                let id = row
                    .get("id")
                    .map_or_else(|| "?".to_string(), ToString::to_string);
                plan.losses
                    .push(format!("{rel} row {id} drops `{field}` = {value}"));
            }
        }
    }

    plan.rewrites.push(Rewrite {
        path: rel.to_string(),
        changes,
    });
}

fn version_change(doc: &Table) -> String {
    match doc.get("schema_version").and_then(Value::as_integer) {
        Some(version) => format!("schema_version {version} to this tomlctl's version"),
        None => "no schema_version, written at this tomlctl's version".to_string(),
    }
}

/// Whether a stripped value carries something a person wrote: non-blank text
/// or a non-empty array. Numbers and booleans are structure the v1 importer
/// derived from the plan document's headings.
fn authored(value: &Value) -> bool {
    match value {
        Value::String(s) => !s.trim().is_empty(),
        Value::Array(a) => !a.is_empty(),
        _ => false,
    }
}

/// The flow-less review store directory's rename and each store's rewrite.
fn scope_stores(root: &Path, plan: &mut RepoPlan, touched: &mut Vec<String>) {
    let old = format!(".claude/{OLD_REVIEW_SCOPE_DIR}");
    if !root.join(&old).is_dir() {
        return;
    }
    touched.push(old.clone());
    let new = format!(".claude/{}", layout::REVIEW_SCOPE_DIR);
    directory_rename(root, &old, &new, plan);
    let mut stores = Vec::new();
    walk_files(root, &old, &mut stores);
    stores.retain(|path| path.ends_with(".toml") && !path[old.len() + 1..].contains('/'));
    stores.sort();
    for store in stores {
        review_store(root, &store, plan);
    }
}

/// The repo-root run directories' renames.
fn run_dirs(root: &Path, plan: &mut RepoPlan) {
    for (old, new) in RUN_DIR_RENAMES {
        if root.join(old).is_dir() {
            directory_rename(root, old, new, plan);
        }
    }
}

/// The rename of directory `old` to `new`, or its merge into a `new` already
/// there, blocked by each entry but `.gitignore` that both hold.
fn directory_rename(root: &Path, old: &str, new: &str, plan: &mut RepoPlan) {
    let target = root.join(new);
    let merge = target.exists();
    if merge {
        let clashes: Vec<String> = fs::read_dir(root.join(old))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|name| name != ".gitignore" && target.join(name).exists())
            .collect();
        for name in clashes {
            plan.blockers.push(Blocker::RenameClash {
                from: format!("{old}/{name}"),
                to: format!("{new}/{name}"),
            });
        }
    }
    plan.renames.push(Rename {
        from: format!("{old}/"),
        to: format!("{new}/"),
        merge,
    });
}

/// The local-mode block in `.git/info/exclude`, when it still names an old
/// directory or lacks the layout stamp.
fn exclude_block(root: &Path, plan: &mut RepoPlan) {
    let rel = ".git/info/exclude";
    let Ok(text) = fs::read_to_string(root.join(rel)) else {
        return;
    };
    if !text.contains(EXCLUDE_BLOCK_START) {
        return;
    }
    let old_names = [
        format!("/.claude/{OLD_REVIEW_SCOPE_DIR}/"),
        format!("/{}/", RUN_DIR_RENAMES[0].0),
        format!("/{}/", RUN_DIR_RENAMES[1].0),
    ];
    let stamp = format!("/{LAYOUT_STAMP}");
    let stale = block_patterns(&text)
        .any(|line| old_names.iter().any(|name| line.contains(name.as_str())))
        || !block_patterns(&text).any(|line| line.contains(&stamp));
    if stale {
        plan.rewrites.push(Rewrite {
            path: rel.to_string(),
            changes: vec!["the local-mode block lists the current names".to_string()],
        });
    }
}

/// Every store the migration keeps whose sidecar exists must match it.
fn integrity(root: &Path, plan: &mut RepoPlan) {
    let mut stores = Vec::new();
    for slug in &plan.v2_flows {
        let dir = layout::flow_rel(slug);
        let Ok(entries) = fs::read_dir(root.join(&dir)) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".toml") && !V1_FLOW_FILES.contains(&name.as_str()) {
                stores.push(format!("{dir}/{name}"));
            }
        }
    }
    let mut scoped = Vec::new();
    walk_files(
        root,
        &format!(".claude/{OLD_REVIEW_SCOPE_DIR}"),
        &mut scoped,
    );
    stores.extend(scoped.into_iter().filter(|p| p.ends_with(".toml")));
    stores.extend(layout::REPO_STORES.map(str::to_string));
    stores.sort();
    for store in stores {
        let path = root.join(&store);
        if !path.is_file() || !root.join(sidecar_name(&store)).is_file() {
            continue;
        }
        if let Err(error) = migrate_support::verify_integrity(&path) {
            plan.blockers.push(Blocker::Integrity {
                path: store,
                error: format!("{error:#}"),
            });
        }
    }
}

/// The TOML at `rel` as a table: `None` when there is no such file.
fn read_toml(root: &Path, rel: &str) -> Result<Option<Table>, String> {
    let path = root.join(rel);
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    toml::from_str::<Table>(&text)
        .map(Some)
        .map_err(|e| e.message().to_string())
}

/// The tables of the array of tables `key`, skipping anything else.
fn array<'a>(doc: &'a Table, key: &str) -> impl Iterator<Item = &'a Table> {
    doc.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
}

#[cfg(test)]
mod tests {
    use super::super::EXCLUDE_BLOCK_END;
    use super::*;

    use std::path::PathBuf;
    use std::process::Command;

    fn put(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn git(root: &Path, args: &[&str]) {
        let status = Command::new("git")
            .arg("-C")
            .arg(root)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    /// A git repository whose files `seed` writes are all committed.
    fn repo(seed: impl FnOnce(&Path)) -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        git(&root, &["init", "-q"]);
        fs::create_dir_all(root.join(".claude/flows")).unwrap();
        seed(&root);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "--allow-empty", "-m", "seed"]);
        (tmp, root)
    }

    const PLAN: &str = "schema_version = 9\n";
    const OPEN_PLAN: &str = "schema_version = 9\n\n[[run]]\nstep = \"implement:A\"\n\
        started = 2026-11-06T09:00:00Z\nfinished = \"\"\n";

    fn path_discards(plan: &RepoPlan) -> Vec<&str> {
        plan.discard
            .iter()
            .filter_map(|d| match d {
                Discard::Path { path, .. } => Some(path.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_flow_is_v2_exactly_when_it_holds_a_plan_store() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(root, ".claude/flows/old/context.toml", "slug = \"old\"\n");
        });
        let plan = classify(&root);
        assert_eq!(plan.v2_flows, vec!["new"]);
        assert_eq!(plan.v1_flows, vec!["old"]);
        assert!(path_discards(&plan).contains(&".claude/flows/old/"));
        assert!(!plan.blocked(false), "{:?}", plan.blockers);
    }

    #[test]
    fn a_stamped_repo_is_migrated_and_left_alone() {
        let (_tmp, root) = repo(|root| {
            put(root, LAYOUT_STAMP, tomlctl::layout::LAYOUT_STAMP_CONTENT);
            put(root, ".claude/flows/old/context.toml", "");
        });
        let plan = classify(&root);
        assert!(plan.migrated);
        assert!(plan.discard.is_empty() && plan.v1_flows.is_empty());
        assert!(plan.stranded.is_empty());
    }

    #[test]
    fn a_stamped_repo_still_holding_old_review_scope_stores_reports_them() {
        let (_tmp, root) = repo(|root| {
            put(root, LAYOUT_STAMP, tomlctl::layout::LAYOUT_STAMP_CONTENT);
            put(root, &format!(".claude/{OLD_REVIEW_SCOPE_DIR}/a.toml"), "");
        });
        let plan = classify(&root);
        assert!(plan.migrated);
        assert_eq!(
            plan.stranded,
            vec![format!(".claude/{OLD_REVIEW_SCOPE_DIR}/")]
        );
    }

    #[test]
    fn a_stamp_of_another_version_blocks() {
        let (_tmp, root) = repo(|root| put(root, LAYOUT_STAMP, "version = 99\n"));
        let plan = classify(&root);
        assert!(!plan.migrated);
        assert!(matches!(plan.blockers[..], [Blocker::Stamp { .. }]));
    }

    #[test]
    fn only_the_plan_documents_a_v1_flow_names_are_discarded() {
        let (_tmp, root) = repo(|root| {
            put(
                root,
                ".claude/flows/old/context.toml",
                "plan_path = \"docs/plans/old.md\"\n",
            );
            put(
                root,
                ".claude/flows/escape/context.toml",
                "plan_path = \"../elsewhere.md\"\n",
            );
            for doc in ["old.md", "old.premerge.md", "old.revised.md", "Notes.md"] {
                put(root, &format!("docs/plans/{doc}"), "x\n");
            }
            put(root, "docs/plans/archive/kept.md", "x\n");
        });
        let plan = classify(&root);
        let discarded = path_discards(&plan);
        for doc in ["old.md", "old.premerge.md", "old.revised.md"] {
            assert!(discarded.contains(&format!("docs/plans/{doc}").as_str()));
        }
        assert_eq!(
            plan.kept_plan_docs,
            vec!["docs/plans/Notes.md", "docs/plans/archive/kept.md"]
        );
        assert!(
            plan.losses
                .iter()
                .any(|l| l.contains("outside the repository"))
        );
    }

    #[test]
    fn the_plans_directories_setting_is_found_nested_and_dotted() {
        for settings in [
            "{\"tomlctl\": {\"plansDirectories\": [\"docs/plans\"]}}\n",
            "{\"tomlctl.plansDirectories\": [\"docs/plans\"]}\n",
        ] {
            let (_tmp, root) = repo(|root| {
                put(root, ".claude/flows/new/plan.toml", PLAN);
                put(root, ".claude/settings.json", settings);
            });
            let plan = classify(&root);
            assert!(
                plan.discard.contains(&Discard::Setting {
                    key: "tomlctl.plansDirectories".into()
                }),
                "{settings}: {:?}",
                plan.discard
            );
        }
    }

    #[test]
    fn a_value_naming_the_setting_is_not_the_setting() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(
                root,
                ".claude/settings.json",
                "{\"note\": \"plansDirectory\"}\n",
            );
        });
        let plan = classify(&root);
        assert!(
            !plan
                .discard
                .iter()
                .any(|d| matches!(d, Discard::Setting { .. })),
            "{:?}",
            plan.discard
        );
    }

    #[test]
    fn repo_level_v1_data_registry_settings_and_inputs_are_discarded() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(root, ".claude/reviews/a.toml", "");
            put(root, ".claude/review-ledger.toml", "");
            put(
                root,
                ".claude/active-flow.toml",
                "[[active]]\nslug = \"new\"\n\n[[active]]\nslug = \"gone\"\n",
            );
            put(
                root,
                ".claude/settings.json",
                "{\"plansDirectory\": \"docs/plans\"}\n",
            );
            put(
                root,
                ".claude/inputs.toml",
                "[[inputs]]\nid = \"I1\"\nledger = \"review\"\n\n\
                 [[inputs]]\nid = \"I2\"\nledger = \"plan\"\n",
            );
            put(root, ".claude/flows/new/execution-record.toml", "");
            put(root, ".claude/flows/new/PROGRESS-LOG.md", "");
        });
        let plan = classify(&root);
        let discarded = path_discards(&plan);
        for path in [
            ".claude/reviews/",
            ".claude/review-ledger.toml",
            ".claude/flows/new/execution-record.toml",
            ".claude/flows/new/PROGRESS-LOG.md",
        ] {
            assert!(discarded.contains(&path), "{path}: {discarded:?}");
        }
        assert!(plan.discard.contains(&Discard::RegistryEntry {
            slug: "gone".into()
        }));
        assert!(plan.discard.contains(&Discard::Setting {
            key: "plansDirectory".into()
        }));
        assert!(plan.discard.contains(&Discard::InputRecord {
            id: "I1".into(),
            ledger: "review".into()
        }));
        assert!(!plan.discard.iter().any(|d| matches!(
            d,
            Discard::InputRecord { id, .. } if id == "I2"
        )));
    }

    #[test]
    fn review_stores_rename_and_rewrite_their_commands() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(
                root,
                ".claude/flows/new/review-v2.toml",
                "schema_version = 2\n\n[[runs]]\nid = \"U1\"\ncommand = \"review-v2\"\n\
                 finished = \"2026-01-01T00:00:00Z\"\n\n[[findings]]\nid = \"F1\"\nexported = true\n",
            );
            put(root, ".claude/review-v2/scope.toml", "schema_version = 2\n");
        });
        let plan = classify(&root);
        assert!(plan.renames.contains(&Rename {
            from: ".claude/flows/new/review-v2.toml".into(),
            to: format!(".claude/flows/new/{}", layout::REVIEW_STORE_FILE),
            merge: false,
        }));
        assert!(plan.renames.iter().any(|r| r.from == ".claude/review-v2/"));
        let rewrite = plan
            .rewrites
            .iter()
            .find(|r| r.path == ".claude/flows/new/review-v2.toml")
            .unwrap();
        assert!(rewrite.changes.iter().any(|c| c.contains("`review-v2`")));
        assert!(
            rewrite
                .changes
                .iter()
                .any(|c| c.contains("1 findings drop"))
        );
        assert!(
            plan.rewrites
                .iter()
                .any(|r| r.path == ".claude/review-v2/scope.toml")
        );
        assert!(!plan.blocked(false), "{:?}", plan.blockers);
    }

    #[test]
    fn tasks_stores_report_the_merge_the_strip_and_what_it_loses() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(
                root,
                ".claude/flows/new/tasks.toml",
                "schema_version = 5\nplan_path = \"\"\n\n[policy]\nmax_parallel = 2\n\n\
                 [[checkpoints]]\nid = \"A\"\nrationale = \"r\"\n\n\
                 [[checkpoints]]\nid = \"Z\"\nrationale = \"r\"\n\n\
                 [[milestones]]\nid = \"A\"\n\n\
                 [[items]]\nid = 1\ncheckpoint = \"A\"\ndeps_note = \"after the schema\"\nphase = \"\"\n\n\
                 [[finding_links]]\nstore = \".claude/flows/new/review-v2.toml\"\n",
            );
        });
        let plan = classify(&root);
        let rewrite = plan
            .rewrites
            .iter()
            .find(|r| r.path == ".claude/flows/new/tasks.toml")
            .unwrap();
        let has = |needle: &str| rewrite.changes.iter().any(|c| c.contains(needle));
        assert!(has("1 [[finding_links]]"));
        assert!(has("2 [[checkpoints]] merged"));
        assert!(has("1 rows rename `checkpoint`"));
        assert!(has("drops plan_path, policy"));
        assert!(has("1 rows drop `deps_note`"));
        assert_eq!(plan.losses.len(), 1, "{:?}", plan.losses);
        assert!(plan.losses[0].contains("after the schema"));
        assert!(plan.blockers.contains(&Blocker::UnmatchedCheckpoints {
            store: ".claude/flows/new/tasks.toml".into(),
            ids: vec!["Z".into()],
        }));
    }

    #[test]
    fn an_open_plan_run_blocks_unless_abandoning() {
        let (_tmp, root) = repo(|root| put(root, ".claude/flows/new/plan.toml", OPEN_PLAN));
        let plan = classify(&root);
        assert!(matches!(
            &plan.blockers[..],
            [Blocker::OpenRun { slug, step, .. }] if slug == "new" && step == "implement:A"
        ));
        assert!(plan.blocked(false));
        assert!(!plan.blocked(true));
    }

    #[test]
    fn an_unfinished_review_run_blocks() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(
                root,
                ".claude/flows/new/review-v2.toml",
                "[[runs]]\nid = \"U1\"\nfinished = \"\"\n\n[[runs]]\nid = \"U2\"\n",
            );
        });
        let plan = classify(&root);
        let unfinished: Vec<&str> = plan
            .blockers
            .iter()
            .filter_map(|b| match b {
                Blocker::UnfinishedReviewRun { run, .. } => Some(run.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(unfinished, vec!["U1", "U2"]);
        assert!(plan.blocked(true));
    }

    #[test]
    fn a_dirty_path_the_migration_touches_blocks_and_others_do_not() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(root, "src/lib.rs", "");
        });
        put(&root, "src/lib.rs", "changed\n");
        assert!(!classify(&root).blocked(false));
        put(&root, ".claude/flows/new/notes.md", "untracked\n");
        let plan = classify(&root);
        assert_eq!(
            plan.blockers,
            vec![Blocker::Dirty {
                paths: vec![".claude/flows/new/notes.md".into()]
            }]
        );
    }

    #[test]
    fn a_staged_rename_blocks_and_lists_both_its_paths() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(root, ".claude/flows/new/before.md", "the same text\n");
        });
        git(
            &root,
            &[
                "mv",
                ".claude/flows/new/before.md",
                ".claude/flows/new/after.md",
            ],
        );
        assert_eq!(
            classify(&root).blockers,
            vec![Blocker::Dirty {
                paths: vec![
                    ".claude/flows/new/after.md".into(),
                    ".claude/flows/new/before.md".into(),
                ]
            }]
        );
    }

    #[test]
    fn a_failed_status_read_blocks_with_gits_own_error() {
        let (_tmp, root) = repo(|root| put(root, ".claude/flows/new/plan.toml", PLAN));
        fs::write(root.join(".git/index"), "not an index").unwrap();
        let plan = classify(&root);
        assert!(
            matches!(
                &plan.blockers[..],
                [Blocker::Git { error }] if error.starts_with("git status failed: ")
                    && error.contains("index")
            ),
            "{:?}",
            plan.blockers
        );
    }

    #[test]
    fn a_touched_path_holding_a_pattern_matches_itself_alone() {
        let (_tmp, root) = repo(|root| {
            put(
                root,
                ".claude/flows/old/context.toml",
                "plan_path = \"docs/plans/[ab].md\"\n",
            );
            put(root, "docs/plans/[ab].md", "x\n");
            put(root, "docs/plans/a.md", "x\n");
        });
        put(&root, "docs/plans/a.md", "changed\n");
        assert_eq!(classify(&root).blockers, vec![]);
        put(&root, "docs/plans/[ab].md", "changed\n");
        assert_eq!(
            classify(&root).blockers,
            vec![Blocker::Dirty {
                paths: vec!["docs/plans/[ab].md".into()]
            }]
        );
    }

    /// A `.claude/<name>` whose sidecar holds another digest is the one thing
    /// that blocks the migration.
    fn assert_a_stale_sidecar_blocks(name: &str) {
        let store = format!(".claude/{name}");
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(root, &store, "schema_version = 1\n");
            put(
                root,
                &sidecar_name(&store),
                &format!("{}  {name}\n", "0".repeat(64)),
            );
        });
        let plan = classify(&root);
        assert!(
            matches!(
                &plan.blockers[..],
                [Blocker::Integrity { path, .. }] if *path == store
            ),
            "{:?}",
            plan.blockers
        );
    }

    #[test]
    fn a_store_its_sidecar_disagrees_with_blocks() {
        assert_a_stale_sidecar_blocks("backlog.toml");
    }

    #[test]
    fn a_stale_owner_record_blocks_the_migration() {
        assert_a_stale_sidecar_blocks("owners.toml");
    }

    #[test]
    fn run_directories_rename_or_merge_and_a_clash_blocks() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
        });
        put(&root, ".review-v2-runs/U1/a.md", "");
        put(&root, ".implement-v2-runs/s/a.md", "");
        put(&root, &format!("{}/s/b.md", layout::IMPLEMENT_RUNS_DIR), "");
        let plan = classify(&root);
        assert!(plan.renames.contains(&Rename {
            from: ".review-v2-runs/".into(),
            to: format!("{}/", layout::REVIEW_RUNS_DIR),
            merge: false,
        }));
        assert!(
            plan.renames
                .iter()
                .any(|r| r.from == ".implement-v2-runs/" && r.merge)
        );
        assert!(plan.blockers.contains(&Blocker::RenameClash {
            from: ".implement-v2-runs/s".into(),
            to: format!("{}/s", layout::IMPLEMENT_RUNS_DIR),
        }));
    }

    #[test]
    fn a_stale_local_mode_block_is_rewritten() {
        let (_tmp, root) = repo(|root| put(root, ".claude/flows/new/plan.toml", PLAN));
        let exclude = root.join(".git/info/exclude");
        fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        fs::write(
            &exclude,
            format!(
                "{EXCLUDE_BLOCK_START}\n/.claude/flows/\n/.review-v2-runs/\n{EXCLUDE_BLOCK_END}\n"
            ),
        )
        .unwrap();
        let plan = classify(&root);
        assert!(plan.rewrites.iter().any(|r| r.path == ".git/info/exclude"));
    }
}
