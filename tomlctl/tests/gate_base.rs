//! `gate base add` and `gate base remove` against a real repository: the
//! links and copies `add` makes, its LF checkout, and `remove` taking the
//! whole tree away while leaving every link's target alone.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::common::{cli, git_available, git_command, sandbox};

fn git(root: &Path, args: &[&str]) -> String {
    let out = git_command(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A repo with one commit holding `src/lib.rs` with LF endings, plus an
/// untracked `node_modules/pkg/index.js` and `.env`; `None` without git.
fn repo() -> Option<(tempfile::TempDir, PathBuf)> {
    if !git_available() {
        return None;
    }
    let (dir, root) = sandbox();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "one\ntwo\n").unwrap();
    git(&root, &["add", "src"]);
    git(&root, &["commit", "-q", "-m", "base"]);
    fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
    fs::write(
        root.join("node_modules/pkg/index.js"),
        "module.exports = 1;\n",
    )
    .unwrap();
    fs::write(root.join(".env"), "KEY=value\n").unwrap();
    Some((dir, root))
}

fn gate(root: &Path, args: &[&str]) -> Value {
    let out = cli(root)
        .args(["gate", "base"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "gate base {args:?} exited {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

fn at_arg(at: &Path) -> String {
    at.to_string_lossy().into_owned()
}

fn worktree_count(root: &Path) -> usize {
    git(root, &["worktree", "list", "--porcelain"])
        .lines()
        .filter(|line| line.starts_with("worktree "))
        .count()
}

#[cfg(windows)]
fn make_dir_link(link: &Path, target: &Path) {
    let out = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap();
    assert!(out.status.success(), "mklink /J failed: {out:?}");
}

#[cfg(not(windows))]
fn make_dir_link(link: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn add_links_copies_and_reports_missing_paths() {
    let Some((_dir, root)) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    let out = gate(
        &root,
        &[
            "add",
            "--at",
            &at_arg(&at),
            "--link",
            "node_modules",
            "--link",
            "vendor/absent",
            "--copy",
            ".env",
            "--copy",
            "missing.env",
        ],
    );
    assert_eq!(out["linked"], json!(["node_modules"]), "{out}");
    assert_eq!(out["copied"], json!([".env"]), "{out}");
    assert_eq!(
        out["missing"],
        json!(["vendor/absent", "missing.env"]),
        "{out}"
    );
    assert_eq!(
        out["rev"],
        json!(git(&root, &["rev-parse", "HEAD"])),
        "{out}"
    );

    assert_eq!(
        fs::canonicalize(at.join("node_modules")).unwrap(),
        fs::canonicalize(root.join("node_modules")).unwrap(),
        "the link must resolve to the main tree's directory"
    );
    assert_eq!(
        fs::read_to_string(at.join("node_modules/pkg/index.js")).unwrap(),
        "module.exports = 1;\n"
    );
    assert_eq!(fs::read(at.join(".env")).unwrap(), b"KEY=value\n");
    assert_eq!(fs::read(at.join("src/lib.rs")).unwrap(), b"one\ntwo\n");

    gate(&root, &["remove", "--at", &at_arg(&at)]);
}

#[test]
fn add_checks_out_lf_where_the_repo_sets_autocrlf() {
    let Some((_dir, root)) = repo() else { return };
    git(&root, &["config", "core.autocrlf", "true"]);
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    gate(&root, &["add", "--at", &at_arg(&at)]);
    let bytes = fs::read(at.join("src/lib.rs")).unwrap();
    assert_eq!(bytes, b"one\ntwo\n", "the base checkout must keep LF");
    gate(&root, &["remove", "--at", &at_arg(&at)]);
}

#[test]
fn remove_leaves_no_worktree_and_keeps_the_linked_contents() {
    let Some((_dir, root)) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    gate(
        &root,
        &["add", "--at", &at_arg(&at), "--link", "node_modules"],
    );
    assert_eq!(worktree_count(&root), 2);

    let out = gate(&root, &["remove", "--at", &at_arg(&at)]);
    assert_eq!(out["removed"], json!(true), "{out}");
    assert!(!at.exists(), "the base tree must be gone");
    assert_eq!(worktree_count(&root), 1, "no worktree may stay registered");
    assert_eq!(
        fs::read_to_string(root.join("node_modules/pkg/index.js")).unwrap(),
        "module.exports = 1;\n",
        "the linked directory's contents must survive"
    );
}

#[test]
fn remove_clears_a_link_add_did_not_make() {
    let Some((_dir, root)) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let keep = tempfile::tempdir().unwrap();
    fs::write(keep.path().join("data.txt"), "kept\n").unwrap();
    let at = outside.path().join("base");
    gate(&root, &["add", "--at", &at_arg(&at)]);
    make_dir_link(&at.join("src").join("stray"), keep.path());

    gate(&root, &["remove", "--at", &at_arg(&at)]);
    assert!(!at.exists(), "no part of the base tree may be left");
    assert_eq!(
        fs::read_to_string(keep.path().join("data.txt")).unwrap(),
        "kept\n"
    );
    assert_eq!(worktree_count(&root), 1);
}

#[test]
fn remove_twice_succeeds() {
    let Some((_dir, root)) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    gate(&root, &["add", "--at", &at_arg(&at)]);
    let first = gate(&root, &["remove", "--at", &at_arg(&at)]);
    let second = gate(&root, &["remove", "--at", &at_arg(&at)]);
    assert_eq!(first["removed"], json!(true), "{first}");
    assert_eq!(second["removed"], json!(false), "{second}");
}

#[test]
fn remove_refuses_the_main_tree() {
    let Some((_dir, root)) = repo() else { return };
    let out = cli(&root)
        .args(["gate", "base", "remove", "--at"])
        .arg(&root)
        .output()
        .unwrap();
    assert!(!out.status.success(), "removing the main tree must refuse");
    assert!(root.join("src/lib.rs").exists());
    assert!(root.join("node_modules/pkg/index.js").exists());
}

fn failed_stderr(root: &Path, args: &[&str]) -> String {
    let out = cli(root)
        .args(["gate", "base"])
        .args(args)
        .output()
        .unwrap();
    assert!(!out.status.success(), "gate base {args:?} must fail");
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn remove_refuses_a_directory_holding_another_repository() {
    let Some((_dir, root)) = repo() else { return };
    let other = tempfile::tempdir().unwrap();
    fs::create_dir_all(other.path().join(".git")).unwrap();
    fs::write(other.path().join("keep.txt"), "kept\n").unwrap();
    failed_stderr(&root, &["remove", "--at", &at_arg(other.path())]);
    assert!(other.path().join("keep.txt").exists());
    assert!(other.path().join(".git").is_dir());
}

#[test]
fn remove_refuses_a_tracked_directory_of_the_main_tree() {
    let Some((_dir, root)) = repo() else { return };
    failed_stderr(&root, &["remove", "--at", "src"]);
    assert!(root.join("src/lib.rs").exists());
}

#[test]
fn add_refuses_copy_and_link_paths_outside_the_repo() {
    let Some((_dir, root)) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let abs = at_arg(&outside.path().join("abs"));
    for (flag, value) in [
        ("--copy", "../outside.env"),
        ("--link", abs.as_str()),
        ("--link", "../outside"),
    ] {
        let at = outside.path().join("base");
        let err = failed_stderr(&root, &["add", "--at", &at_arg(&at), flag, value]);
        assert!(err.contains(flag), "{flag} {value}: {err}");
        assert!(
            !at.exists(),
            "no base tree may be created for {flag} {value}"
        );
        assert_eq!(worktree_count(&root), 1, "{flag} {value}");
    }
}

#[test]
fn add_refuses_a_non_empty_target() {
    let Some((_dir, root)) = repo() else { return };
    let occupied = tempfile::tempdir().unwrap();
    fs::write(occupied.path().join("x.txt"), "x\n").unwrap();
    let err = failed_stderr(&root, &["add", "--at", &at_arg(occupied.path())]);
    assert!(err.contains("gate base remove"), "{err}");
    assert!(occupied.path().join("x.txt").exists());
    assert_eq!(worktree_count(&root), 1);
}

#[cfg(windows)]
#[test]
fn a_path_past_260_characters_is_checked_out_and_removed() {
    let Some((_dir, root)) = repo() else { return };
    let rel: PathBuf = (0..4)
        .map(|i| format!("{i}{}", "d".repeat(60)))
        .chain(std::iter::once(format!("{}.txt", "f".repeat(40))))
        .collect();
    assert!(rel.to_string_lossy().len() > 260);
    let file = root.join(&rel);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "deep\n").unwrap();
    let top = rel.iter().next().unwrap().to_string_lossy().into_owned();
    git(&root, &["-c", "core.longpaths=true", "add", "--", &top]);
    git(&root, &["commit", "-q", "-m", "deep"]);

    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    gate(&root, &["add", "--at", &at_arg(&at)]);
    assert_eq!(fs::read(at.join(&rel)).unwrap(), b"deep\n");

    gate(&root, &["remove", "--at", &at_arg(&at)]);
    assert!(!at.exists(), "the long-path tree must be gone from disk");
    assert_eq!(worktree_count(&root), 1, "no worktree may stay registered");
}
