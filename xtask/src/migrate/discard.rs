//! Carrying out a repository's discard set: deleting the v1 flows, the plan
//! documents they name, the repo-level v1 ledgers and the v1 executor files,
//! and pruning the registry, the plan-directory settings and the input
//! records aimed at a v1 ledger through `tomlctl::migrate_support`.

use std::fs;
use std::io;
use std::path::{Component, Path};

use tomlctl::layout::{INPUTS_STORE, SETTINGS_FILE};
use tomlctl::migrate_support;

use super::classify::Discard;

/// Applies `discard` under `root`, returning one line per thing removed. A
/// path already gone is passed over, so a second run removes nothing.
pub(crate) fn apply(root: &Path, discard: &[Discard]) -> Result<Vec<String>, String> {
    let mut done = Vec::new();
    let mut slugs = Vec::new();
    let mut keys = Vec::new();
    let mut ids = Vec::new();
    for item in discard {
        match item {
            Discard::Path { path, .. } => {
                if remove_path(root, path)? {
                    done.push(format!("removed {path}"));
                }
            }
            Discard::RegistryEntry { slug } => slugs.push(slug.clone()),
            Discard::Setting { key } => keys.push(key.clone()),
            Discard::InputRecord { id, .. } => ids.push(id.clone()),
        }
    }
    if !slugs.is_empty() {
        let pruned = migrate_support::prune_registry(root, &slugs)
            .map_err(|e| format!("pruning the flow registry: {e:#}"))?;
        done.extend(
            pruned
                .into_iter()
                .map(|slug| format!("dropped registry entry `{slug}`")),
        );
    }
    if !keys.is_empty() {
        let removed = migrate_support::remove_settings_keys(root, &keys)
            .map_err(|e| format!("pruning {SETTINGS_FILE}: {e:#}"))?;
        done.extend(
            removed
                .into_iter()
                .map(|key| format!("dropped setting `{key}`")),
        );
    }
    if !ids.is_empty() {
        let removed = migrate_support::remove_input_records(root, &ids)
            .map_err(|e| format!("pruning {INPUTS_STORE}: {e:#}"))?;
        done.extend(
            removed
                .into_iter()
                .map(|id| format!("dropped input record {id}")),
        );
    }
    Ok(done)
}

/// Removes the file, or with a trailing `/` the directory, `rel` names under
/// `root`. Returns whether anything was there.
fn remove_path(root: &Path, rel: &str) -> Result<bool, String> {
    let bare = rel.trim_end_matches('/');
    if !plain_relative(bare) {
        return Err(format!(
            "refusing to remove `{rel}`, which is not inside the repository"
        ));
    }
    let path = root.join(bare);
    let removed = if rel.ends_with('/') {
        fs::remove_dir_all(&path)
    } else {
        fs::remove_file(&path)
    };
    match removed {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(format!("removing {rel}: {e}")),
    }
}

/// Whether `rel` is a non-empty relative path of plain components only.
pub(crate) fn plain_relative(rel: &str) -> bool {
    !rel.is_empty()
        && Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "x\n").unwrap();
    }

    fn path(rel: &str) -> Discard {
        Discard::Path {
            path: rel.to_string(),
            why: "test",
        }
    }

    #[test]
    fn paths_are_removed_once_and_a_second_run_removes_nothing() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        put(root, ".claude/flows/old/context.toml");
        put(root, "docs/plans/old.md");
        put(root, "docs/plans/Notes.md");
        let discard = [path(".claude/flows/old/"), path("docs/plans/old.md")];
        let done = apply(root, &discard).unwrap();
        assert_eq!(done.len(), 2, "{done:?}");
        assert!(!root.join(".claude/flows/old").exists());
        assert!(!root.join("docs/plans/old.md").exists());
        assert!(root.join("docs/plans/Notes.md").exists());
        assert!(apply(root, &discard).unwrap().is_empty());
    }

    #[test]
    fn a_path_leaving_the_repository_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        for rel in ["../outside.md", "/abs.md", "a/../../b", ""] {
            assert!(apply(tmp.path(), &[path(rel)]).is_err(), "{rel:?}");
        }
    }
}
