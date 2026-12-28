//! Finding the flow-using repositories under a folder.
//!
//! A repository is flow-using when it is a git work tree whose `.git` is a
//! directory and which holds flow data as tomlctl's own refusal judges it, a
//! `.claude/flows/` directory even when empty, or the flow-less review stores
//! under their old directory, which tomlctl never names and so cannot itself
//! detect. A linked worktree, whose `.git` is a file, shares its stores'
//! history with its main work tree and is reported, never migrated. The walk
//! never enters a work tree it found, a symbolic link, a hidden directory or a
//! build or dependency directory.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use tomlctl::layout;

const SKIPPED_DIRS: [&str; 2] = ["node_modules", "target"];

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    /// Flow-using work trees, sorted.
    pub repos: Vec<PathBuf>,
    /// Flow-using linked worktrees, sorted.
    pub linked_worktrees: Vec<PathBuf>,
}

/// Walks `folder`, which may itself be a work tree. Fails only when `folder`
/// cannot be read; an unreadable directory below it is passed over.
pub(crate) fn repos(folder: &Path) -> io::Result<Found> {
    let mut found = Found::default();
    fs::read_dir(folder)?;
    let mut pending = vec![folder.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let git = dir.join(".git");
        if git.is_dir() || git.is_file() {
            if flow_using(&dir) {
                if git.is_dir() {
                    found.repos.push(dir);
                } else {
                    found.linked_worktrees.push(dir);
                }
            }
            continue;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_dir() {
                continue;
            }
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || SKIPPED_DIRS.contains(&name.as_ref()) {
                continue;
            }
            pending.push(entry.path());
        }
    }
    found.repos.sort();
    found.linked_worktrees.sort();
    Ok(found)
}

/// Whether `dir` holds flow data, so that every repository
/// [`layout::require_migrated`] can refuse is found, or `.claude/flows/` or
/// the old flow-less review store directory, either of them even when empty.
fn flow_using(dir: &Path) -> bool {
    layout::holds_flow_data(dir)
        || layout::flows_dir(dir).is_dir()
        || dir
            .join(".claude")
            .join(super::OLD_REVIEW_SCOPE_DIR)
            .is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mkdir(root: &Path, rel: &str) {
        fs::create_dir_all(root.join(rel)).unwrap();
    }

    #[test]
    fn a_work_tree_holding_only_old_review_scope_stores_is_found() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        mkdir(root, "a/.git");
        mkdir(
            root,
            &format!("a/.claude/{}", super::super::OLD_REVIEW_SCOPE_DIR),
        );
        mkdir(root, "b/.git");
        mkdir(root, "b/.claude/review");
        let found = repos(root).unwrap();
        assert_eq!(found.repos, vec![root.join("a")]);
    }

    #[test]
    fn a_work_tree_holding_only_a_repo_level_or_scope_store_is_found() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for (repo, store) in [
            ("a", ".claude/backlog.toml"),
            ("b", ".claude/review/scope.toml"),
        ] {
            mkdir(root, &format!("{repo}/.git"));
            mkdir(root, &format!("{repo}/.claude/review"));
            fs::write(root.join(repo).join(store), "").unwrap();
            assert!(layout::require_migrated(&root.join(repo)).is_err());
        }
        let found = repos(root).unwrap();
        assert_eq!(found.repos, vec![root.join("a"), root.join("b")]);
    }

    #[test]
    fn only_work_trees_holding_flows_are_found() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        mkdir(root, "a/.git");
        mkdir(root, "a/.claude/flows");
        mkdir(root, "b/.git");
        mkdir(root, "b/.claude/plans");
        mkdir(root, "nested/deeper/c/.git");
        mkdir(root, "nested/deeper/c/.claude/flows");
        mkdir(root, "no-git/.claude/flows");
        let found = repos(root).unwrap();
        assert_eq!(
            found.repos,
            vec![root.join("a"), root.join("nested/deeper/c")]
        );
        assert!(found.linked_worktrees.is_empty());
    }

    #[test]
    fn a_linked_worktree_is_reported_apart() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        mkdir(root, "wt/.claude/flows");
        fs::write(root.join("wt/.git"), "gitdir: /elsewhere\n").unwrap();
        let found = repos(root).unwrap();
        assert!(found.repos.is_empty());
        assert_eq!(found.linked_worktrees, vec![root.join("wt")]);
    }

    #[test]
    fn the_folder_itself_may_be_the_repo_and_is_not_entered() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        mkdir(root, ".git");
        mkdir(root, ".claude/flows");
        mkdir(root, "inner/.git");
        mkdir(root, "inner/.claude/flows");
        let found = repos(root).unwrap();
        assert_eq!(found.repos, vec![root.to_path_buf()]);
    }

    #[test]
    fn hidden_build_and_dependency_directories_are_skipped() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        for dir in [".cache/r", "target/r", "node_modules/r"] {
            mkdir(root, &format!("{dir}/.git"));
            mkdir(root, &format!("{dir}/.claude/flows"));
        }
        assert_eq!(repos(root).unwrap(), Found::default());
    }

    #[test]
    fn an_unreadable_folder_fails() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(repos(&tmp.path().join("missing")).is_err());
    }
}
