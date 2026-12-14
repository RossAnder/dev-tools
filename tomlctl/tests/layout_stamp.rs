//! The repo-level layout stamp: a repository holding flow stores without it is
//! refused at every store access, one with no flow data is stamped at its
//! first store, and config reads never refuse.

use std::fs;
use std::path::Path;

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

fn refused(root: &Path, args: &[&str]) {
    let out = cli(root).args(args).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "tomlctl {args:?} was not refused");
    assert!(
        stderr.contains("cargo xtask migrate"),
        "tomlctl {args:?} failed without naming the migration: {stderr}"
    );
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
