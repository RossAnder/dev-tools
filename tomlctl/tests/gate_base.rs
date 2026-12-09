//! `gate base add` and `gate base remove` against a real repository: the
//! links, copies and overlays `add` makes, its pre-flight refusals, its LF
//! checkout, the default tree under the user cache directory and its reuse,
//! and `remove` taking the whole tree away while leaving every link's target
//! alone.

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

/// A repo whose commit holds `.gitignore` (`*.log`, `build/`, `target/`),
/// `samples/a/t.txt` and `src/lib.rs`, with ignored and unignored untracked
/// files under `samples/` in the main tree; `None` without git.
fn samples_repo() -> Option<(tempfile::TempDir, PathBuf)> {
    if !git_available() {
        return None;
    }
    let (dir, root) = sandbox();
    fs::write(root.join(".gitignore"), "*.log\nbuild/\ntarget/\n").unwrap();
    fs::create_dir_all(root.join("samples/a")).unwrap();
    fs::write(root.join("samples/a/t.txt"), "tracked\n").unwrap();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "one\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    for (path, body) in [
        ("samples/a/build/x/o.bin", "built\n"),
        ("samples/a/run.log", "log\n"),
        ("samples/a/untracked.txt", "new work\n"),
        ("samples/new/keep.txt", "new work\n"),
        ("samples/new/out.log", "log\n"),
        ("samples/b/build/z.bin", "built\n"),
    ] {
        let file = root.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, body).unwrap();
    }
    Some((dir, root))
}

fn same_dir(a: &Path, b: &Path) -> bool {
    fs::canonicalize(a).unwrap() == fs::canonicalize(b).unwrap()
}

#[test]
fn overlay_brings_ignored_files_and_leaves_untracked_ones_out() {
    let Some((_dir, root)) = samples_repo() else {
        return;
    };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    let out = gate(
        &root,
        &["add", "--at", &at_arg(&at), "--overlay", "samples"],
    );
    assert_eq!(
        out["overlaid"],
        json!([
            "samples/a/build/",
            "samples/a/run.log",
            "samples/b/build/",
            "samples/new/out.log"
        ]),
        "{out}"
    );
    assert_eq!(out["reused"], json!(false), "{out}");

    assert!(same_dir(
        &at.join("samples/a/build"),
        &root.join("samples/a/build")
    ));
    assert_eq!(
        fs::read(at.join("samples/a/build/x/o.bin")).unwrap(),
        b"built\n"
    );
    assert_eq!(fs::read(at.join("samples/a/run.log")).unwrap(), b"log\n");
    assert_eq!(fs::read(at.join("samples/new/out.log")).unwrap(), b"log\n");
    assert_eq!(
        fs::read(at.join("samples/b/build/z.bin")).unwrap(),
        b"built\n"
    );
    assert!(
        !same_dir(&at.join("samples/b"), &root.join("samples/b")),
        "a directory git does not ignore itself must not be linked"
    );
    assert!(
        fs::symlink_metadata(at.join("samples/a/run.log"))
            .unwrap()
            .file_type()
            .is_file()
    );
    for unignored in ["samples/a/untracked.txt", "samples/new/keep.txt"] {
        assert!(
            !at.join(unignored).exists(),
            "{unignored} is untracked and not ignored, so it must stay out"
        );
    }

    let removed = gate(&root, &["remove", "--at", &at_arg(&at)]);
    assert_eq!(removed["removed"], json!(true), "{removed}");
    assert!(!at.exists());
    assert_eq!(worktree_count(&root), 1);
    assert!(root.join("samples/a/build/x/o.bin").exists());
    assert!(root.join("samples/a/run.log").exists());
}

#[test]
fn preflight_refuses_a_link_the_revision_holds_naming_overlay() {
    let Some((_dir, root)) = samples_repo() else {
        return;
    };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    let err = failed_stderr(&root, &["add", "--at", &at_arg(&at), "--link", "samples"]);
    assert!(err.contains("--overlay samples"), "{err}");
    assert!(err.contains("is already a path of the checkout"), "{err}");
    assert!(!at.exists(), "a refusal must create no tree");
    assert_eq!(worktree_count(&root), 1, "a refusal must add no worktree");
}

#[test]
fn preflight_refuses_an_overlay_the_revision_lacks_naming_link() {
    let Some((_dir, root)) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    let err = failed_stderr(
        &root,
        &["add", "--at", &at_arg(&at), "--overlay", "node_modules"],
    );
    assert!(err.contains("--link node_modules"), "{err}");
    assert!(!at.exists());
    assert_eq!(worktree_count(&root), 1);
}

#[test]
fn preflight_dry_run_reports_the_refusal_and_creates_nothing() {
    let Some((_dir, root)) = samples_repo() else {
        return;
    };
    let outside = tempfile::tempdir().unwrap();
    let at = outside.path().join("base");
    let out = cli(&root)
        .args(["gate", "base", "add", "--dry-run", "--at"])
        .arg(&at)
        .args([
            "--link",
            "samples",
            "--overlay",
            "samples",
            "--copy",
            "absent.env",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "a refusal must exit 1");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["refused"][0]["arg"], json!("link"), "{report}");
    assert_eq!(report["refused"][0]["path"], json!("samples"), "{report}");
    assert!(
        report["refused"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("--overlay"),
        "{report}"
    );
    assert_eq!(report["missing"], json!(["absent.env"]), "{report}");
    assert_eq!(report["overlaid"].as_array().unwrap().len(), 4, "{report}");
    assert!(!at.exists(), "a dry run must create nothing");
    assert_eq!(worktree_count(&root), 1);
}

#[test]
fn preflight_dry_run_without_a_refusal_exits_0() {
    let Some((_dir, root)) = samples_repo() else {
        return;
    };
    let out = gate(&root, &["add", "--dry-run", "--overlay", "samples"]);
    assert_eq!(out["refused"], json!([]), "{out}");
    assert_eq!(out["linked"], json!([]), "{out}");
    assert_eq!(worktree_count(&root), 1);
}

/// `gate base` with the user cache directory pointed at `cache`.
fn gate_cached(root: &Path, cache: &Path, args: &[&str]) -> Value {
    let out = cli(root)
        .env("XDG_CACHE_HOME", cache)
        .env("LOCALAPPDATA", cache)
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

fn default_root(root: &Path, cache: &Path) -> PathBuf {
    use sha2::{Digest, Sha256};
    let canonical = fs::canonicalize(root).unwrap();
    let canonical = canonical.to_string_lossy();
    let canonical = canonical.strip_prefix(r"\\?\").unwrap_or(&canonical);
    let digest = Sha256::digest(canonical.as_bytes());
    let hex: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    cache.join("tomlctl").join("base").join(hex)
}

#[test]
fn default_root_places_the_tree_under_the_user_cache_directory() {
    let Some((_dir, root)) = repo() else { return };
    let cache = tempfile::tempdir().unwrap();
    let out = gate_cached(&root, cache.path(), &["add"]);
    let expected = default_root(&root, cache.path()).join("base");
    assert_eq!(
        out["at"],
        json!(at_arg(&expected).replace('\\', "/")),
        "{out}"
    );
    assert_eq!(out["reused"], json!(false), "{out}");
    assert_eq!(
        fs::read(expected.join("src/lib.rs")).unwrap(),
        b"one\ntwo\n"
    );

    let named = gate_cached(&root, cache.path(), &["add", "--name", "other"]);
    let other = default_root(&root, cache.path()).join("other");
    assert_eq!(
        named["at"],
        json!(at_arg(&other).replace('\\', "/")),
        "{named}"
    );
    assert_eq!(worktree_count(&root), 3);

    gate_cached(&root, cache.path(), &["remove"]);
    gate_cached(&root, cache.path(), &["remove", "--name", "other"]);
}

#[test]
fn default_root_remove_without_at_takes_the_default_tree_away() {
    let Some((_dir, root)) = repo() else { return };
    let cache = tempfile::tempdir().unwrap();
    let made = gate_cached(&root, cache.path(), &["add", "--link", "node_modules"]);
    let removed = gate_cached(&root, cache.path(), &["remove"]);
    assert_eq!(removed["at"], made["at"], "{removed}");
    assert_eq!(removed["removed"], json!(true), "{removed}");
    assert!(!default_root(&root, cache.path()).join("base").exists());
    assert_eq!(worktree_count(&root), 1);
    assert!(root.join("node_modules/pkg/index.js").exists());
}

#[test]
fn default_root_refuses_a_name_that_is_not_one_segment() {
    let Some((_dir, root)) = repo() else { return };
    let err = failed_stderr(&root, &["add", "--name", "../escape"]);
    assert!(err.contains("--name"), "{err}");
    assert_eq!(worktree_count(&root), 1);
}

#[test]
fn reuse_moves_the_revision_and_keeps_ignored_output() {
    let Some((_dir, root)) = samples_repo() else {
        return;
    };
    let cache = tempfile::tempdir().unwrap();
    let first = gate_cached(&root, cache.path(), &["add", "--overlay", "samples"]);
    let at = default_root(&root, cache.path()).join("base");
    fs::create_dir_all(at.join("target/debug")).unwrap();
    fs::write(at.join("target/debug/out.bin"), "incremental\n").unwrap();

    fs::write(root.join("src/lib.rs"), "two\n").unwrap();
    git(&root, &["commit", "-q", "-a", "-m", "next"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_ne!(first["rev"], json!(head));

    let second = gate_cached(&root, cache.path(), &["add", "--overlay", "samples"]);
    assert_eq!(second["reused"], json!(true), "{second}");
    assert_eq!(second["rev"], json!(head), "{second}");
    assert_eq!(second["at"], first["at"], "{second}");
    assert_eq!(fs::read(at.join("src/lib.rs")).unwrap(), b"two\n");
    assert_eq!(
        git(&at, &["rev-parse", "HEAD"]),
        head,
        "the tree must be moved to the revision"
    );
    assert_eq!(
        fs::read(at.join("target/debug/out.bin")).unwrap(),
        b"incremental\n",
        "ignored build output must survive a reuse"
    );
    assert!(
        same_dir(&at.join("samples/a/build"), &root.join("samples/a/build")),
        "the overlay must be made again"
    );
    gate_cached(&root, cache.path(), &["remove"]);
    assert_eq!(worktree_count(&root), 1);
}

#[test]
fn reuse_discards_tracked_changes_and_unignored_leftovers() {
    let Some((_dir, root)) = repo() else { return };
    let cache = tempfile::tempdir().unwrap();
    gate_cached(&root, cache.path(), &["add", "--link", "node_modules"]);
    let at = default_root(&root, cache.path()).join("base");
    fs::write(at.join("src/lib.rs"), "edited\n").unwrap();
    fs::write(at.join("stray.txt"), "left over\n").unwrap();
    fs::create_dir_all(at.join("src/stray")).unwrap();
    fs::write(at.join("src/stray/x.rs"), "left over\n").unwrap();

    let again = gate_cached(&root, cache.path(), &["add", "--link", "node_modules"]);
    assert_eq!(again["reused"], json!(true), "{again}");
    assert_eq!(again["linked"], json!(["node_modules"]), "{again}");
    assert_eq!(fs::read(at.join("src/lib.rs")).unwrap(), b"one\ntwo\n");
    assert!(
        !at.join("stray.txt").exists(),
        "an unignored leftover must go"
    );
    assert!(
        !at.join("src/stray").exists(),
        "an unignored directory must go"
    );
    assert!(same_dir(
        &at.join("node_modules"),
        &root.join("node_modules")
    ));
    assert!(root.join("node_modules/pkg/index.js").exists());
    gate_cached(&root, cache.path(), &["remove"]);
}

#[test]
fn reuse_fresh_recreates_the_tree() {
    let Some((_dir, root)) = samples_repo() else {
        return;
    };
    let cache = tempfile::tempdir().unwrap();
    gate_cached(&root, cache.path(), &["add"]);
    let at = default_root(&root, cache.path()).join("base");
    fs::create_dir_all(at.join("target")).unwrap();
    fs::write(at.join("target/out.bin"), "old\n").unwrap();

    let fresh = gate_cached(&root, cache.path(), &["add", "--fresh"]);
    assert_eq!(fresh["reused"], json!(false), "{fresh}");
    assert!(
        !at.join("target").exists(),
        "--fresh must start from nothing"
    );
    assert_eq!(fs::read(at.join("src/lib.rs")).unwrap(), b"one\n");
    assert_eq!(worktree_count(&root), 2);
    gate_cached(&root, cache.path(), &["remove"]);
    assert_eq!(worktree_count(&root), 1);
}

fn write(root: &Path, rel: &str, body: &str) {
    let file = root.join(rel);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, body).unwrap();
}

fn is_real_dir(path: &Path) -> bool {
    let meta = fs::symlink_metadata(path).unwrap();
    meta.is_dir() && !meta.file_type().is_symlink()
}

/// A bun-style workspace: `packages/plugin` and `packages/app` committed,
/// `node_modules/` ignored, and in the main tree a root `node_modules`
/// linking `@ws/plugin` and `app` to their packages beside a registry
/// package, a scoped registry package and a lockfile, plus
/// `packages/app/node_modules/@ws/plugin` linking the workspace package.
fn workspace_repo() -> Option<(tempfile::TempDir, PathBuf)> {
    if !git_available() {
        return None;
    }
    let (dir, root) = sandbox();
    write(&root, ".gitignore", "node_modules/\n");
    write(&root, "packages/plugin/index.js", "base\n");
    write(&root, "packages/app/index.js", "app\n");
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    write(&root, "packages/plugin/index.js", "main edit\n");
    write(&root, "node_modules/left-pad/index.js", "registry\n");
    write(
        &root,
        "node_modules/@ws/other/index.js",
        "scoped registry\n",
    );
    write(&root, "node_modules/.package-lock.json", "{}\n");
    make_dir_link(
        &root.join("node_modules/@ws/plugin"),
        &root.join("packages/plugin"),
    );
    make_dir_link(&root.join("node_modules/app"), &root.join("packages/app"));
    fs::create_dir_all(root.join("packages/app/node_modules/@ws")).unwrap();
    make_dir_link(
        &root.join("packages/app/node_modules/@ws/plugin"),
        &root.join("packages/plugin"),
    );
    Some((dir, root))
}

fn assert_workspace_relinked(root: &Path, at: &Path, plugin: &str) {
    assert!(is_real_dir(&at.join("node_modules")), "{}", at.display());
    assert!(is_real_dir(&at.join("node_modules/@ws")));
    assert!(same_dir(
        &at.join("node_modules/@ws/plugin"),
        &at.join("packages/plugin")
    ));
    assert_eq!(
        fs::read_to_string(at.join("node_modules/@ws/plugin/index.js")).unwrap(),
        plugin,
        "a scoped workspace link must resolve into the base tree"
    );
    assert!(same_dir(
        &at.join("node_modules/app"),
        &at.join("packages/app")
    ));
    assert!(same_dir(
        &at.join("packages/app/node_modules/@ws/plugin"),
        &at.join("packages/plugin")
    ));
    assert!(same_dir(
        &at.join("node_modules/left-pad"),
        &root.join("node_modules/left-pad")
    ));
    assert!(same_dir(
        &at.join("node_modules/@ws/other"),
        &root.join("node_modules/@ws/other")
    ));
    assert_eq!(
        fs::read(at.join("node_modules/.package-lock.json")).unwrap(),
        b"{}\n"
    );
    assert!(same_dir(
        &root.join("node_modules/@ws/plugin"),
        &root.join("packages/plugin")
    ));
}

#[test]
fn workspace_links_resolve_into_the_base_tree_and_registry_packages_into_the_main_tree() {
    let Some((_dir, root)) = workspace_repo() else {
        return;
    };
    let cache = tempfile::tempdir().unwrap();
    let args = ["add", "--link", "node_modules", "--overlay", "packages"];
    let first = gate_cached(&root, cache.path(), &args);
    assert_eq!(first["reused"], json!(false), "{first}");
    assert_eq!(
        first["overlaid"],
        json!(["packages/app/node_modules/"]),
        "{first}"
    );
    let at = default_root(&root, cache.path()).join("base");
    assert_workspace_relinked(&root, &at, "base\n");

    write(&root, "packages/plugin/index.js", "next\n");
    git(&root, &["commit", "-q", "-a", "-m", "next"]);
    write(&root, "packages/plugin/index.js", "main edit\n");
    let second = gate_cached(&root, cache.path(), &args);
    assert_eq!(second["reused"], json!(true), "{second}");
    assert_workspace_relinked(&root, &at, "next\n");

    gate_cached(&root, cache.path(), &["remove"]);
    assert_eq!(worktree_count(&root), 1);
    assert_eq!(
        fs::read_to_string(root.join("node_modules/left-pad/index.js")).unwrap(),
        "registry\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("packages/plugin/index.js")).unwrap(),
        "main edit\n"
    );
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
