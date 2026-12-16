//! `cargo xtask migrate-transcripts` end to end: each test lays the fixture
//! agents store into a fresh git repository, runs the built binary and reads
//! the report and the store it leaves.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use toml::Value;

const SLUG: &str = "demo";
const STORE: &str = ".claude/flows/demo/agents.toml";

const CLAUDE_ABS: &str = "/home/someone/.claude/projects/-home-someone-dev-tools/\
    1d07c579-a9fb-43d0-9741-afbd4de223f6/subagents/workflows/wf_97a40996-1b6/\
    agent-af3763a7581bc82bd.jsonl";
const CLAUDE_REL: &str = "1d07c579-a9fb-43d0-9741-afbd4de223f6/subagents/workflows/\
    wf_97a40996-1b6/agent-af3763a7581bc82bd.jsonl";
const CODEX_REL: &str =
    "sessions/2026/12/15/rollout-2026-12-15T13-00-00-019a2b3c-0000-7000-8000-000000000001.jsonl";
const ALREADY_REL: &str =
    "5e6f7a8b-1111-4222-8333-944455566677/subagents/agent-a0123456789abcdef.jsonl";
const OTHER_ABS: &str = "/srv/notes/agent-m1.jsonl";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("transcripts")
        .join("agents.toml")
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
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// A fresh repository at `folder/name` holding the fixture store, its line
/// endings folded to LF, committed.
fn repo(folder: &Path, name: &str) -> PathBuf {
    let root = folder.join(name);
    let store = root.join(STORE);
    fs::create_dir_all(store.parent().unwrap()).unwrap();
    let text = fs::read_to_string(fixture()).unwrap().replace("\r\n", "\n");
    fs::write(&store, text).unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A", "--force"]);
    git(&root, &["commit", "-q", "-m", "seed"]);
    root
}

fn run(folder: &Path, flags: &[&str]) -> (Output, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("migrate-transcripts")
        .arg(folder)
        .args(flags)
        // The fixture's Claude paths sit under this home's default `.claude`.
        .env("HOME", "/home/someone")
        .env_remove("USERPROFILE")
        .env_remove("CLAUDE_CONFIG_DIR")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    (output, stdout)
}

fn run_ok(folder: &Path, flags: &[&str]) -> String {
    let (output, stdout) = run(folder, flags);
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

/// Every file under `root` but its git directory, with its bytes.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(&dir).unwrap().map(Result::unwrap) {
            let path = entry.path();
            if entry.file_name() == ".git" {
                continue;
            }
            if path.is_dir() {
                pending.push(path);
            } else {
                out.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    out
}

/// Each row's id with its stored transcript path.
fn paths(root: &Path) -> Vec<(String, String)> {
    let doc: Value = toml::from_str(&fs::read_to_string(root.join(STORE)).unwrap()).unwrap();
    doc["agents"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["id"].as_str().unwrap().to_string(),
                row["transcript_path"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn backups(root: &Path) -> Vec<PathBuf> {
    let dir = root.join(".git").join("migrate-backup");
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries.map(|e| e.unwrap().path()).collect()
}

#[test]
fn a_dry_run_reports_the_rows_it_would_rewrite_and_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo(tmp.path(), "r");
    let before = snapshot(tmp.path());
    let out = run_ok(tmp.path(), &[]);
    assert!(out.contains("2 rows to rewrite"), "{out}");
    assert!(out.contains(STORE), "{out}");
    assert!(
        out.contains(&format!("A1: {CLAUDE_ABS} -> {CLAUDE_REL}")),
        "{out}"
    );
    assert!(out.contains(&format!("-> {CODEX_REL}")), "{out}");
    assert!(!out.contains("A3:") && !out.contains("A4:"), "{out}");
    assert!(!out.contains("applied:"), "{out}");
    assert_eq!(snapshot(tmp.path()), before);
    assert!(backups(&root).is_empty());
}

#[test]
fn apply_rewrites_the_known_shapes_and_a_second_apply_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo(tmp.path(), "r");
    // The folder may be the work tree itself.
    let out = run_ok(&root, &["--apply"]);
    assert!(out.contains("rewrote 2 rows"), "{out}");
    assert_eq!(
        paths(&root),
        [
            ("A1".to_string(), CLAUDE_REL.to_string()),
            ("A2".to_string(), CODEX_REL.to_string()),
            ("A3".to_string(), ALREADY_REL.to_string()),
            ("A4".to_string(), OTHER_ABS.to_string()),
        ]
    );
    let store = root.join(STORE);
    tomlctl::migrate_support::verify_integrity(&store).expect("the sidecar matches");
    let backed_up = backups(&root);
    assert_eq!(backed_up.len(), 1, "{backed_up:?}");
    let saved = fs::read_to_string(backed_up[0].join(STORE)).unwrap();
    assert!(saved.contains(CLAUDE_ABS), "the backup holds the old store");

    let before = snapshot(&root);
    let again = run_ok(&root, &["--apply"]);
    assert!(again.contains("nothing to rewrite"), "{again}");
    assert!(again.contains("nothing written"), "{again}");
    assert_eq!(snapshot(&root), before);
    assert_eq!(backups(&root).len(), 1);
    assert!(
        tomlctl::migrate_support::agents_store_path(&root, SLUG)
            .unwrap()
            .is_file()
    );
}

#[test]
fn an_unknown_flag_is_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let (output, _) = run(tmp.path(), &["--force"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown flag `--force`"), "{stderr}");
}

#[test]
fn an_unreadable_store_is_named_and_fails_the_run() {
    let tmp = tempfile::tempdir().unwrap();
    let root = repo(tmp.path(), "r");
    let bad = root.join(".claude/flows/broken/agents.toml");
    fs::create_dir_all(bad.parent().unwrap()).unwrap();
    fs::write(&bad, "schema_version = [\n").unwrap();
    for flags in [&[][..], &["--apply"][..]] {
        let (output, stdout) = run(tmp.path(), flags);
        assert!(!output.status.success(), "{stdout}");
        assert!(
            stdout.contains(".claude/flows/broken/agents.toml: cannot read, left alone"),
            "{stdout}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("1 agents stores could not be read"),
            "{stderr}"
        );
    }
    assert_eq!(paths(&root)[0].1, CLAUDE_REL);
    assert_eq!(fs::read_to_string(&bad).unwrap(), "schema_version = [\n");
}
