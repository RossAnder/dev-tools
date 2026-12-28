//! The repo-level layout stamp: a repository holding flow stores without it is
//! refused at every store access, one with no flow data is stamped at its
//! first store, and config reads never refuse.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common::{cli, tasks_context, unstamped_sandbox};
use tomlctl::layout::{LAYOUT_STAMP, LAYOUT_STAMP_CONTENT, REVIEW_SCOPE_DIR, REVIEW_STORE_FILE};

const SLUG: &str = "demo";

fn put(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// A repository holding a flow, a scope review store, a backlog and a
/// registry, written before any stamp existed.
fn unmigrated() -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, root) = unstamped_sandbox();
    let flow = format!(".claude/flows/{SLUG}");
    put(
        &root,
        &format!("{flow}/context.toml"),
        &tasks_context(SLUG, "docs/plans/demo.md"),
    );
    put(&root, &format!("{flow}/tasks.toml"), "schema_version = 1\n");
    put(&root, &format!("{flow}/plan.toml"), "schema_version = 1\n");
    put(
        &root,
        &format!("{flow}/{REVIEW_STORE_FILE}"),
        "schema_version = 1\n",
    );
    put(
        &root,
        &format!(".claude/{REVIEW_SCOPE_DIR}/scope.toml"),
        "schema_version = 1\n",
    );
    put(&root, ".claude/backlog.toml", "schema_version = 1\n");
    put(&root, ".claude/active-flow.toml", "schema_version = 1\n");
    (dir, root)
}

/// Asserts the refusal and hands back its message.
fn refused(root: &Path, args: &[&str]) -> String {
    let out = cli(root).args(args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(!out.status.success(), "tomlctl {args:?} was not refused");
    assert!(
        stderr.contains("cargo xtask migrate"),
        "tomlctl {args:?} failed without naming the migration: {stderr}"
    );
    stderr
}

fn succeeds(root: &Path, args: &[&str]) -> String {
    let out = cli(root).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "tomlctl {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn an_unmigrated_repo_is_refused_at_every_store_verb() {
    let (_dir, root) = unmigrated();
    refused(&root, &["tasks", "list", "--slug", SLUG]);
    refused(&root, &["plan", "stage", "--slug", SLUG]);
    refused(&root, &["review", "list", "--slug", SLUG]);
    refused(&root, &["review", "list", "--scope", "scope"]);
    refused(&root, &["backlog", "list"]);
    refused(&root, &["flow", "active", "list"]);
    refused(&root, &["flow", "list"]);
    refused(&root, &["inputs", "list"]);
    refused(
        &root,
        &["backlog", "add", "--summary", "a thing", "--kind", "bug"],
    );
    assert!(!root.join(LAYOUT_STAMP).exists());
}

/// Every path under `root` but git's own, a file with its bytes and a folder
/// with none.
fn contents(root: &Path) -> BTreeMap<PathBuf, Option<Vec<u8>>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path == root.join(".git") {
                continue;
            }
            if path.is_dir() {
                found.insert(path.clone(), None);
                pending.push(path);
            } else {
                let bytes = fs::read(&path).unwrap();
                found.insert(path, Some(bytes));
            }
        }
    }
    found
}

fn refused_untouched(root: &Path, args: &[&str]) -> String {
    let before = contents(root);
    let message = refused(root, args);
    assert_eq!(contents(root), before, "tomlctl {args:?} changed the tree");
    message
}

#[test]
fn an_unmigrated_repo_is_left_untouched_by_the_registry_verbs() {
    let (_dir, root) = unmigrated();
    let registry = root.join(".claude/active-flow.toml");
    for registered in [true, false] {
        if !registered {
            fs::remove_file(&registry).unwrap();
        }
        for verb in ["add", "remove", "touch"] {
            let live = refused_untouched(&root, &["flow", "active", verb, "--slug", SLUG]);
            let dry = refused_untouched(
                &root,
                &["flow", "active", verb, "--slug", SLUG, "--dry-run"],
            );
            assert_eq!(dry, live, "`{verb} --dry-run` is refused in other words");
        }
    }
}

#[test]
fn an_unmigrated_repo_is_left_untouched_by_plan_open() {
    let (_dir, root) = unmigrated();
    refused_untouched(&root, &["plan", "open", "--slug", "other"]);
    refused_untouched(&root, &["plan", "open", "--slug", SLUG]);
}

/// The fixture's stores have no sidecars and the registry a row whose flow is
/// gone, so a doctor that went ahead would have both to repair.
#[test]
fn an_unmigrated_repo_is_left_untouched_by_doctor_fix() {
    let (_dir, root) = unmigrated();
    put(
        &root,
        ".claude/active-flow.toml",
        "schema_version = 1\n\n[[active]]\nslug = \"gone\"\nlast_used = \"2026-05-08T14:32:00Z\"\n",
    );
    refused_untouched(&root, &["flow", "doctor", "--fix"]);
    refused_untouched(&root, &["flow", "doctor", "--fix", "--dry-run"]);
}

#[test]
fn a_repo_with_no_flow_data_is_stamped_by_plan_open_and_active_add() {
    for args in [
        ["plan", "open", "--slug", SLUG].as_slice(),
        &["flow", "active", "add", "--slug", SLUG],
    ] {
        let (_dir, root) = unstamped_sandbox();
        succeeds(&root, args);
        assert_eq!(
            fs::read_to_string(root.join(LAYOUT_STAMP)).unwrap(),
            LAYOUT_STAMP_CONTENT
        );
        assert!(root.join(".claude/active-flow.toml").is_file());
    }
}

#[test]
fn a_repo_with_no_flow_data_previews_the_registry_verbs_and_stays_unstamped() {
    let (_dir, root) = unstamped_sandbox();
    let before = contents(&root);
    for verb in ["add", "remove", "touch"] {
        succeeds(
            &root,
            &["flow", "active", verb, "--slug", SLUG, "--dry-run"],
        );
        assert_eq!(contents(&root), before, "`{verb} --dry-run` wrote");
    }
}

#[test]
fn an_unmigrated_repo_still_reads_config_and_capabilities() {
    let (_dir, root) = unmigrated();
    put(&root, ".claude/gates.toml", "version = 3\n");
    succeeds(&root, &["capabilities"]);
    let gates = root.join(".claude/gates.toml");
    let out = succeeds(&root, &["get", gates.to_str().unwrap(), "version"]);
    assert_eq!(out.trim(), "3");
}

#[test]
fn a_repo_with_no_flow_data_is_stamped_at_its_first_store() {
    let (_dir, root) = unstamped_sandbox();
    assert!(!root.join(LAYOUT_STAMP).exists());
    succeeds(
        &root,
        &["backlog", "add", "--summary", "a thing", "--kind", "bug"],
    );
    assert_eq!(
        fs::read_to_string(root.join(LAYOUT_STAMP)).unwrap(),
        LAYOUT_STAMP_CONTENT
    );
    succeeds(&root, &["backlog", "list"]);
}

#[test]
fn a_stamped_repo_opens() {
    let (_dir, root) = unmigrated();
    put(&root, LAYOUT_STAMP, LAYOUT_STAMP_CONTENT);
    let context = root.join(format!(".claude/flows/{SLUG}/context.toml"));
    let out = succeeds(&root, &["get", context.to_str().unwrap(), "slug"]);
    assert_eq!(out.trim(), format!("\"{SLUG}\""));
}

#[test]
fn a_stamp_of_another_version_is_refused() {
    let (_dir, root) = unmigrated();
    put(&root, LAYOUT_STAMP, "version = 2\n");
    refused(&root, &["backlog", "list"]);
}
