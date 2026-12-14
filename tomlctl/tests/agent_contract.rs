//! The agent-facing I/O contract: the `@<path>` payload form on every
//! JSON-accepting flag, the single-line pipe idiom for `--ndjson -`, the one
//! stdin read per call, and the `--select` + `--ndjson` output composition.
//! Each is documented in `claude/skills/tomlctl/references/`; these pin the
//! behaviour those references promise.

use crate::common;

use crate::common::Command;
use common::{TASKS_SLUG, seed_tasks};
use std::fs;
use std::path::{Path, PathBuf};

fn seeded_ledger(dir: &Path) -> PathBuf {
    let claude = dir.join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let ledger = claude.join("ledger.toml");
    fs::write(
        &ledger,
        r#"schema_version = 1

[[items]]
id = "R1"
summary = "seed"
status = "open"
"#,
    )
    .unwrap();
    ledger
}

fn tomlctl(root: &Path) -> Command {
    let mut cmd = Command::cargo_bin("tomlctl").unwrap();
    cmd.env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5");
    cmd
}

const EMPTY_TASKS: &str = "schema_version = 8\nlast_updated = 2026-09-07\n";

#[test]
fn set_json_reads_its_value_from_at_file() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = seeded_ledger(dir.path());
    let value = dir.path().join("value.json");
    fs::write(&value, r#"{"phase":"set via @file"}"#).unwrap();

    tomlctl(dir.path())
        .arg("set-json")
        .arg(&ledger)
        .arg("meta")
        .arg("--json")
        .arg(format!("@{}", value.display()))
        .assert()
        .success();

    let out = fs::read_to_string(&ledger).unwrap();
    assert!(out.contains("set via @file"), "got:\n{out}");
}

#[test]
fn tasks_add_many_takes_single_line_rows_on_stdin() {
    let dir = tempfile::tempdir().unwrap();
    common::stamp_layout(dir.path());
    let store = seed_tasks(dir.path(), EMPTY_TASKS);

    tomlctl(dir.path())
        .args(["tasks", "add-many", "--slug", TASKS_SLUG, "--ndjson", "-"])
        .write_stdin(
            "{\"title\":\"a|b\",\"effort\":\"S\"}\n{\"title\":\"tab\\there\",\"effort\":\"S\"}\n",
        )
        .assert()
        .success()
        .stdout(predicates::str::contains(r#""added":2"#));

    let doc: toml::Value = toml::from_str(&fs::read_to_string(&store).unwrap()).unwrap();
    let titles: Vec<&str> = doc["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["a|b", "tab\there"]);
}

#[test]
fn tasks_add_many_accepts_at_prefixed_ndjson_path() {
    let dir = tempfile::tempdir().unwrap();
    common::stamp_layout(dir.path());
    let store = seed_tasks(dir.path(), EMPTY_TASKS);
    let rows = dir.path().join("rows.ndjson");
    fs::write(&rows, "{\"title\":\"from @path\",\"effort\":\"S\"}\n").unwrap();

    tomlctl(dir.path())
        .args(["tasks", "add-many", "--slug", TASKS_SLUG, "--ndjson"])
        .arg(format!("@{}", rows.display()))
        .assert()
        .success();

    assert!(fs::read_to_string(&store).unwrap().contains("from @path"));
}

#[test]
fn at_file_missing_names_the_path_and_leaves_the_file_alone() {
    let dir = tempfile::tempdir().unwrap();
    let ledger = seeded_ledger(dir.path());
    let before = fs::read_to_string(&ledger).unwrap();

    tomlctl(dir.path())
        .arg("set-json")
        .arg(&ledger)
        .args(["meta", "--json", "@no-such-value.json"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("@no-such-value.json"));

    assert_eq!(fs::read_to_string(&ledger).unwrap(), before);
}

#[test]
fn second_stdin_sentinel_points_at_the_at_form() {
    let dir = tempfile::tempdir().unwrap();
    common::stamp_layout(dir.path());
    let store = common::scope_review_store_path(dir.path(), "t");
    fs::create_dir_all(store.parent().unwrap()).unwrap();
    fs::write(
        &store,
        "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review\"\nfamily = \"code\"\n\
         depth = \"quick\"\nstarted = \"2026-10-12T10:00:00Z\"\nbase = \"abc\"\nscope = [\"src/**\"]\n",
    )
    .unwrap();
    let before = fs::read(&store).unwrap();

    tomlctl(dir.path())
        .args(["review", "run", "update", "U1", "--scope", "t"])
        .args([
            "--set-file",
            "baselines.fmt=-",
            "--set-file",
            "baselines.lint=-",
        ])
        .write_stdin("logs/fmt.txt\n")
        .assert()
        .failure()
        .stderr(predicates::str::contains("already consumed"))
        .stderr(predicates::str::contains("@<path>"));

    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn items_list_select_composes_with_ndjson() {
    let stdout = common::run_list_query(&["--status", "open", "--select", "id,status", "--ndjson"]);
    let lines: Vec<&str> = stdout.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(
        lines.len(),
        4,
        "one projected object per open item:\n{stdout}"
    );
    for line in &lines {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        let keys: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            ["id", "status"],
            "projection must apply per line:\n{line}"
        );
    }
}

#[test]
fn items_list_exclude_composes_with_ndjson() {
    let stdout = common::run_list_query(&["--status", "open", "--exclude", "status", "--ndjson"]);
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        assert!(v.get("status").is_none(), "excluded field leaked:\n{line}");
        assert!(v.get("id").is_some());
    }
}
