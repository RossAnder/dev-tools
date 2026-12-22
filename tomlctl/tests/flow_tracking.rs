//! Integration tests for `tomlctl flow tracking` and the self-ignoring lock
//! directory.

use serde_json::Value;
use std::fs;
use std::path::Path;

use crate::common;
use common::{cli, git_available, git_command, sandbox};

const START: &str = "# >>> tomlctl flow stores (local)";

fn run(root: &Path, args: &[&str]) -> Value {
    let out = cli(root).args(args).output().unwrap();
    assert!(
        out.status.success(),
        "tomlctl {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}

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
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn exclude(root: &Path) -> String {
    fs::read_to_string(root.join(".git/info/exclude")).unwrap_or_default()
}

fn put(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

#[test]
fn an_unconfigured_clone_reads_unset() {
    let (_dir, root) = sandbox();
    let out = run(&root, &["flow", "tracking"]);
    assert_eq!(out["mode"], "unset");
    assert_eq!(out["source"], "unset");
}

#[test]
fn the_legacy_settings_key_reads_as_tracked() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    put(
        &root,
        ".claude/settings.json",
        r#"{"tomlctl":{"flowStoresTracked":true}}"#,
    );
    let out = run(&root, &["flow", "tracking"]);
    assert_eq!(out["mode"], "tracked");
    assert_eq!(out["source"], "settings-legacy");
    // The git config key wins over the legacy key.
    run(&root, &["flow", "tracking", "--set", "local"]);
    let out = run(&root, &["flow", "tracking"]);
    assert_eq!(out["mode"], "local");
    assert_eq!(out["source"], "git-config");
}

#[test]
fn set_local_writes_the_key_and_one_block_however_often_it_runs() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    let first = run(&root, &["flow", "tracking", "--set", "local"]);
    assert_eq!(first["mode"], "local");
    assert_eq!(first["block"], "written");
    let once = exclude(&root);
    let second = run(&root, &["flow", "tracking", "--set", "local"]);
    assert_eq!(second["block"], "unchanged");
    assert_eq!(exclude(&root), once);
    assert_eq!(once.matches(START).count(), 1);
    assert!(once.contains("/.claude/flows/\n"), "{once}");
    assert!(once.contains("/.claude/layout.toml\n"), "{once}");
    assert_eq!(
        git(&root, &["config", "--get", "tomlctl.flowStores"]).trim(),
        "local"
    );
    let read = run(&root, &["flow", "tracking"]);
    assert_eq!(read["mode"], "local");
    assert_eq!(read["source"], "git-config");
}

#[test]
fn set_tracked_removes_the_block() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    let before = exclude(&root);
    run(&root, &["flow", "tracking", "--set", "local"]);
    let out = run(&root, &["flow", "tracking", "--set", "tracked"]);
    assert_eq!(out["mode"], "tracked");
    assert_eq!(out["block"], "removed");
    assert!(!exclude(&root).contains(START));
    if !before.is_empty() {
        assert_eq!(exclude(&root), before);
    }
    assert!(out.get("still_tracked").is_none());
    assert_eq!(run(&root, &["flow", "tracking"])["mode"], "tracked");
}

#[test]
fn untrack_drops_the_stores_from_the_index_and_keeps_the_working_copies() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    put(&root, ".claude/flows/demo/plan.toml", "x = 1\n");
    put(&root, ".claude/backlog.toml", "schema_version = 1\n");
    put(&root, ".claude/backlog.toml.sha256", "0  backlog.toml\n");
    put(&root, "docs/flows/demo/notes/a.md", "note\n");
    put(&root, "src/a.rs", "fn a() {}\n");
    git(
        &root,
        &["add", "-f", ".claude/flows", ".claude/backlog.toml"],
    );
    git(
        &root,
        &["add", "-f", ".claude/backlog.toml.sha256", "docs", "src"],
    );
    git(&root, &["commit", "-q", "-m", "fixture"]);

    let listed = run(&root, &["flow", "tracking", "--set", "local"]);
    let expected = [
        ".claude/backlog.toml",
        ".claude/backlog.toml.sha256",
        ".claude/flows/demo/plan.toml",
        "docs/flows/demo/notes/a.md",
    ];
    assert_eq!(listed["still_tracked"], serde_json::json!(expected));
    assert!(listed.get("untracked").is_none());

    let out = run(&root, &["flow", "tracking", "--set", "local", "--untrack"]);
    assert_eq!(out["untracked"], serde_json::json!(expected));
    assert_eq!(out["still_tracked"], serde_json::json!([]));
    let index = git(&root, &["ls-files"]);
    assert_eq!(index.trim(), "src/a.rs", "{index}");
    for path in expected {
        assert!(root.join(path).is_file(), "{path} was removed from disk");
    }
    // Nothing was committed: the removals sit in the index.
    let staged = git(&root, &["diff", "--cached", "--name-only"]);
    assert_eq!(staged.lines().count(), expected.len(), "{staged}");
}

#[test]
fn untrack_is_refused_without_set_local() {
    let (_dir, root) = sandbox();
    let out = cli(&root)
        .args(["flow", "tracking", "--set", "tracked", "--untrack"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--set local"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let out = cli(&root)
        .args(["flow", "tracking", "--untrack"])
        .output()
        .unwrap();
    assert!(!out.status.success());
}

const OWNERS: &str = ".claude/owners.toml";
const OWNERS_PATTERN: &str = "/.claude/owners.toml*\n";

/// A local-mode clone whose exclude block predates the owner store, with
/// `before` and `after` as the user's own lines around the block.
fn stale_local_clone(before: &str, after: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let (dir, root) = sandbox();
    run(&root, &["flow", "tracking", "--set", "local"]);
    let written = exclude(&root);
    let block = &written[written.find(START).unwrap()..];
    let stale = block.replace(OWNERS_PATTERN, "");
    assert_ne!(stale, block);
    put(
        &root,
        ".git/info/exclude",
        &format!("{before}{stale}{after}"),
    );
    (dir, root)
}

fn add_owner(root: &Path, concern: &str) {
    let row = serde_json::json!({"concern": concern, "owner": "src/a.rs"}).to_string();
    run(root, &["owners", "add", "--json", &row]);
}

#[test]
fn exclude_refresh_hides_the_first_owner_store_of_a_local_clone() {
    if !git_available() {
        return;
    }
    let (_dir, root) = stale_local_clone("# mine\n*.tmp\n\n", "  spaced/ \r\n*.bak\n");
    add_owner(&root, "dates");

    let text = exclude(&root);
    let (user, block) = text.split_at(text.find(START).unwrap());
    assert_eq!(user, "# mine\n*.tmp\n\n  spaced/ \r\n*.bak\n");
    assert!(block.contains(OWNERS_PATTERN), "{block}");
    assert_eq!(text.matches(START).count(), 1);
    for store in [OWNERS, ".claude/owners.toml.sha256"] {
        assert!(root.join(store).is_file(), "{store}");
        let rule = git(&root, &["check-ignore", "-v", store]);
        assert!(rule.contains("info/exclude"), "{rule}");
    }
}

#[test]
fn exclude_refresh_leaves_tracked_and_unset_clones_alone() {
    if !git_available() {
        return;
    }
    for unset in [false, true] {
        let (_dir, root) = stale_local_clone("*.tmp\n", "");
        if unset {
            git(&root, &["config", "--unset", "tomlctl.flowStores"]);
        } else {
            git(&root, &["config", "tomlctl.flowStores", "tracked"]);
        }
        let before = exclude(&root);
        add_owner(&root, "dates");
        assert_eq!(exclude(&root), before, "unset: {unset}");
    }
}

#[test]
fn exclude_refresh_runs_only_for_a_new_store_the_block_covers() {
    if !git_available() {
        return;
    }
    let (_dir, root) = stale_local_clone("*.tmp\n", "");
    let stale = exclude(&root);
    let uncovered = root.join(".claude/data.toml");
    run(&root, &["set", uncovered.to_str().unwrap(), "a", "2"]);
    assert!(uncovered.is_file());
    assert_eq!(exclude(&root), stale, "a path no pattern covers");

    add_owner(&root, "dates");
    assert_ne!(exclude(&root), stale);
    put(&root, ".git/info/exclude", &stale);
    add_owner(&root, "times");
    assert_eq!(exclude(&root), stale, "a store that already exists");
}

#[test]
fn exclude_refresh_that_fails_still_writes_the_store() {
    if !git_available() {
        return;
    }
    let (_dir, root) = stale_local_clone("", "");
    let file = root.join(".git/info/exclude");
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    add_owner(&root, "dates");
    assert!(root.join(OWNERS).is_file());
}

#[cfg(unix)]
#[test]
fn exclude_refresh_keeps_a_symlinked_file_and_its_permissions() {
    use std::os::unix::fs::PermissionsExt as _;
    if !git_available() {
        return;
    }
    let (_dir, root) = stale_local_clone("*.tmp\n", "");
    let link = root.join(".git/info/exclude");
    let target = root.join(".git/my-exclude");
    fs::rename(&link, &target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o664)).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    add_owner(&root, "dates");
    assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
    assert!(exclude(&root).contains(OWNERS_PATTERN));
    let mode = fs::metadata(&target).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o664);
}

#[test]
fn an_existing_lock_directory_gains_a_gitignore() {
    let (_dir, root) = sandbox();
    let locks = root.join(".claude/.locks");
    fs::create_dir_all(&locks).unwrap();
    fs::write(locks.join("old.lock"), "").unwrap();
    let store = root.join(".claude/data.toml");
    fs::write(&store, "a = 1\n").unwrap();
    let out = cli(&root)
        .args(["set", store.to_str().unwrap(), "a", "2"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(fs::read_to_string(locks.join(".gitignore")).unwrap(), "*\n");
    if git_available() {
        let status = git(&root, &["status", "--porcelain", "--", ".claude/.locks"]);
        assert!(status.is_empty(), "the lock directory shows: {status}");
    }
}

#[test]
fn an_existing_gitignore_in_the_lock_directory_is_kept() {
    let (_dir, root) = sandbox();
    let locks = root.join(".claude/.locks");
    fs::create_dir_all(&locks).unwrap();
    fs::write(locks.join(".gitignore"), "*.lock\n").unwrap();
    let store = root.join(".claude/data.toml");
    fs::write(&store, "a = 1\n").unwrap();
    let out = cli(&root)
        .args(["set", store.to_str().unwrap(), "a", "2"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        fs::read_to_string(locks.join(".gitignore")).unwrap(),
        "*.lock\n"
    );
}
