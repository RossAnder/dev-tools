//! Black-box coverage for an old-format backlog store: what a read shows, what
//! the first write persists and reports, and where the original bytes go.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SLUG, assert_sidecar_matches, backlog, cli, parse_json_error_envelope, refresh_sidecar,
    sandbox, seed_tasks, store_path, tasks_store_head, tasks_store_row,
};

/// Comments and key order a re-serialised document would not reproduce, so a
/// byte comparison tells the original from a rewrite.
const OLD_STORE: &str = r#"# captured by an older tomlctl
schema_version = 1
last_updated = 2026-01-02

[[backlog]]
id = "B-11111111"
kind = "flaky-test"
summary = "the probe flakes on slow CI"
area = "src/pty.rs"
status = "open"
tags = ["ci"]
dedup_id = "1111111111111111"
context = "Only under load."
created = 2026-01-01
last_seen = 2026-01-01
seen_count = 1

[[backlog]]
id = "B-22222222"
kind = "debt"
summary = "the walk is repeated"
area = "src"
status = "open"
tags = []
dedup_id = "2222222222222222"

[[backlog]]
id = "B-33333333"
kind = "bug"
summary = "the rename loses"
area = "src"
status = "resolved"
tags = []
dedup_id = "3333333333333333"
resolved = 2020-01-02
resolution = "fixed"

[[compacted]]
id = "B-44444444"
dedup_id = "4444444444444444"
summary = "an old annoyance"
kind = "annoyance"
area = "src"
status = "dismissed"
terminal_date = 2020-01-01
terminal_reason = "no longer true"
context = ""
compacted_on = 2020-06-01
"#;

fn seed(root: &Path) -> PathBuf {
    let path = store_path(root);
    fs::write(&path, OLD_STORE).unwrap();
    refresh_sidecar(&path);
    path
}

fn read_store(root: &Path) -> toml::Value {
    toml::from_str(&fs::read_to_string(store_path(root)).unwrap()).unwrap()
}

/// Every file under the two places a backup may go.
fn backups(root: &Path) -> Vec<PathBuf> {
    [".git/backlog-backup", ".claude/backlog-backup"]
        .iter()
        .filter_map(|dir| fs::read_dir(root.join(dir)).ok())
        .flatten()
        .map(|entry| entry.unwrap().path())
        .collect()
}

/// `args` is a write that lands on the old store: its envelope reports the
/// conversion and the backup holds the original bytes.
fn assert_converts(args: &[&str]) {
    let (_tmp, root) = sandbox();
    let path = seed(&root);
    let out = backlog(&root, args);
    assert_eq!(out["converted"]["rows"], json!(4), "{args:?}: {out}");
    assert_eq!(out["converted"]["unsorted"], json!(2), "{args:?}: {out}");
    assert_eq!(backups(&root).len(), 1, "{args:?}");
    let backup = root.join(out["converted"]["backup"].as_str().unwrap());
    assert_eq!(fs::read_to_string(backup).unwrap(), OLD_STORE, "{args:?}");
    assert_eq!(read_store(&root)["schema_version"].as_integer(), Some(2));
    assert_sidecar_matches(&path);
}

#[test]
fn a_write_converts_and_backs_up() {
    let (_tmp, root) = sandbox();
    let path = seed(&root);

    let out = backlog(&root, &["add", "--summary", "a new one", "--kind", "debt"]);
    assert_eq!(out["converted"]["rows"], json!(4), "{out}");
    assert_eq!(out["converted"]["unsorted"], json!(2), "{out}");
    let shown = out["converted"]["backup"].as_str().unwrap();
    assert!(
        shown.starts_with(".git/backlog-backup/backlog.v1.") && shown.ends_with("Z.toml"),
        "{shown}"
    );
    assert_eq!(fs::read_to_string(root.join(shown)).unwrap(), OLD_STORE);

    let doc = read_store(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(2));
    let rows = doc["backlog"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["id"].as_str(), Some("B-11111111"));
    assert_eq!(rows[0]["kind"].as_str(), Some("defect"));
    assert_eq!(rows[0]["problem"].as_str(), Some("Only under load."));
    assert_eq!(doc["compacted"][0]["kind"].as_str(), Some("unsorted"));
    for row in rows.iter().chain(doc["compacted"].as_array().unwrap()) {
        assert!(row.get("dedup_id").is_none(), "{row}");
        assert!(row.get("context").is_none(), "{row}");
        assert_eq!(row["fingerprints"].as_array().unwrap().len(), 1, "{row}");
    }
    assert_sidecar_matches(&path);

    let again = backlog(
        &root,
        &["add", "--summary", "another one", "--kind", "debt"],
    );
    assert!(again.get("converted").is_none(), "{again}");
    assert_eq!(backups(&root).len(), 1, "a current store is not backed up");
}

/// The old format kept `kind` in an item's identity, so one wording could be
/// decided under one kind and open under another.
#[test]
fn a_capture_bumps_the_open_row_of_a_converted_pair() {
    let (_tmp, root) = sandbox();
    let path = store_path(&root);
    let store = r#"schema_version = 1

[[backlog]]
id = "B-11111111"
kind = "bug"
summary = "lock is slow"
area = "src"
status = "dismissed"
tags = []
dedup_id = "1111111111111111"
dismissed = 2026-01-02
dismiss_reason = "not ours"

[[backlog]]
id = "B-22222222"
kind = "debt"
summary = "lock is slow"
area = "src"
status = "open"
tags = []
dedup_id = "2222222222222222"
"#;
    fs::write(&path, store).unwrap();
    refresh_sidecar(&path);

    let out = backlog(
        &root,
        &["add", "--summary", "lock is slow", "--area", "src"],
    );
    assert_eq!(out["action"], json!("bumped"), "{out}");
    assert_eq!(out["id"], json!("B-22222222"), "{out}");
    let doc = read_store(&root);
    assert!(doc["backlog"][0].get("last_seen").is_none(), "{doc}");
    assert_eq!(doc["backlog"][1]["seen_count"].as_integer(), Some(2));
}

#[test]
fn every_writing_verb_converts_and_reports_it() {
    let edits = r#"{"id":"B-22222222","origin":"review"}"#;
    let moves = r#"{"id":"B-22222222","dismiss":"not ours"}"#;
    let adds = r#"{"summary":"a batch capture","kind":"debt"}"#;
    let (_tmp, staged) = sandbox();
    let [edits, moves, adds] = [("e", edits), ("m", moves), ("a", adds)].map(|(name, text)| {
        let path = staged.join(format!("{name}.ndjson"));
        fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_string()
    });
    for args in [
        &["add-many", "--ndjson", &adds][..],
        &["edit", "B-22222222", "--origin", "review"],
        &["edit", "--ndjson", &edits],
        &["focus", "B-22222222"],
        &["triage", "B-22222222", "--dismiss", "--reason", "not ours"],
        &["triage", "--ndjson", &moves],
        &[
            "relate",
            "B-11111111",
            "--to",
            "B-22222222",
            "--as",
            "relates-to",
        ],
        &["compact", "--older-than", "90d"],
    ] {
        assert_converts(args);
    }
}

#[test]
fn reconcile_apply_converts_and_reports_it() {
    let (_tmp, root) = sandbox();
    let store = format!(
        "{}\n[[backlog_links]]\nref = \"task-1\"\ncloses = [\"B-22222222\"]\nrefs = []\n{}",
        tasks_store_head(&["A"]),
        tasks_store_row(1, "A").replace("status = \"pending\"", "status = \"done\""),
    );
    seed_tasks(&root, &store);
    let claimed = OLD_STORE.replace(
        "status = \"open\"\ntags = []",
        &format!(
            "status = \"promoted\"\npromoted = 2026-01-02\npromoted_to = \"{TASKS_SLUG}\"\ntags = []"
        ),
    );
    fs::write(store_path(&root), &claimed).unwrap();

    let out = backlog(&root, &["reconcile", "--apply"]);
    assert_eq!(out["applied"], json!(["B-22222222"]), "{out}");
    assert_eq!(out["converted"]["rows"], json!(4), "{out}");
    let backup = root.join(out["converted"]["backup"].as_str().unwrap());
    assert_eq!(fs::read_to_string(backup).unwrap(), claimed);
}

#[test]
fn a_read_converts_in_memory() {
    let (_tmp, root) = sandbox();
    let path = seed(&root);
    let sidecar = path.with_file_name("backlog.toml.sha256");
    let before = (fs::read(&path).unwrap(), fs::read(&sidecar).unwrap());

    let shown = |args: &[&str]| -> Value {
        let out = cli(&root)
            .arg("backlog")
            .args(args)
            .write_stdin("")
            .assert()
            .success();
        let out = out.get_output();
        assert_eq!(String::from_utf8_lossy(&out.stderr), "", "{args:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let rows = shown(&["next", "--fill"]);
    let row = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "B-11111111")
        .unwrap_or_else(|| panic!("B-11111111 is open: {rows}"));
    assert_eq!(row["kind"], json!("defect"));
    assert_eq!(row["tags"], json!(["ci", "flaky-test"]));
    assert_eq!(row["problem"], json!("Only under load."));
    assert!(row.get("need").is_none(), "{row}");
    assert!(row.get("context").is_none() && row.get("dedup_id").is_none());

    // A preview, and a write that changes nothing, are reads too.
    let preview = shown(&["add", "--summary", "unwritten", "--dry-run"]);
    assert!(preview.get("converted").is_none(), "{preview}");
    shown(&["compact", "--older-than", "90d", "--dry-run"]);
    let unchanged = shown(&["edit", "B-11111111", "--add-tag", "ci"]);
    assert_eq!(unchanged["rows"][0]["changed"], json!(false));
    assert!(unchanged.get("converted").is_none(), "{unchanged}");

    assert_eq!(
        (fs::read(&path).unwrap(), fs::read(&sidecar).unwrap()),
        before
    );
    assert!(backups(&root).is_empty());
}

#[test]
fn a_failed_backup_refuses_the_write() {
    let (_tmp, root) = sandbox();
    let path = seed(&root);
    let sidecar = path.with_file_name("backlog.toml.sha256");
    let before = (fs::read(&path).unwrap(), fs::read(&sidecar).unwrap());
    // A file where the backup directory belongs, wherever it belongs.
    for dir in [".git", ".claude"] {
        if root.join(dir).is_dir() {
            fs::write(root.join(dir).join("backlog-backup"), "in the way").unwrap();
        }
    }

    let out = cli(&root)
        .args(["--error-format", "json", "backlog", "add"])
        .args(["--summary", "a new one", "--kind", "debt"])
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    assert_eq!(err["kind"], json!("io"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("nothing was written"), "{message}");
    assert_eq!(
        (fs::read(&path).unwrap(), fs::read(&sidecar).unwrap()),
        before
    );
}

#[test]
fn outside_a_repository_the_backup_goes_under_dot_claude() {
    let (_tmp, root) = sandbox();
    seed(&root);
    if root.join(".git").exists() {
        fs::remove_dir_all(root.join(".git")).unwrap();
    }
    let out = backlog(&root, &["edit", "B-22222222", "--origin", "review"]);
    let backup = out["converted"]["backup"].as_str().unwrap();
    assert!(backup.starts_with(".claude/backlog-backup/"), "{backup}");
    assert_eq!(fs::read_to_string(root.join(backup)).unwrap(), OLD_STORE);
}

#[test]
fn a_store_from_a_later_tomlctl_is_refused_by_reads_and_writes() {
    let (_tmp, root) = sandbox();
    let path = store_path(&root);
    let later = "schema_version = 3\n";
    fs::write(&path, later).unwrap();
    for args in [
        &["list"][..],
        &["add", "--summary", "a new one", "--kind", "debt"],
        &["compact", "--older-than", "90d", "--dry-run"],
    ] {
        let out = cli(&root)
            .arg("backlog")
            .args(args)
            .write_stdin("")
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(
            stderr.contains("cargo xtask install tomlctl"),
            "{args:?}: {stderr}"
        );
    }
    assert_eq!(fs::read_to_string(&path).unwrap(), later);
    assert!(backups(&root).is_empty());
}
