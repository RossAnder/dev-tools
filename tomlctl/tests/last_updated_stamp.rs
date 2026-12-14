//! CLI writes refresh an existing root `last_updated` to today (UTC) when they
//! change the document; `--no-stamp` opts out, a no-op write stays a no-op,
//! and a file without the key never gains one.

use std::fs;
use std::path::Path;

use crate::common;
use common::{TASKS_SLUG, cli, refresh_sidecar, seed_ledger, seed_tasks};

const OLD: &str = "2026-01-01";

fn seeded() -> (tempfile::TempDir, std::path::PathBuf) {
    seed_ledger(&format!(
        "schema_version = 1\nlast_updated = {OLD}\n\n[[items]]\nid = \"R1\"\nstatus = \"open\"\n"
    ))
}

fn run(root: &Path, args: &[&str]) {
    let out = cli(root).args(args).write_stdin("").output().unwrap();
    assert!(
        out.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn last_updated(file: &Path) -> Option<String> {
    let doc: toml::Value = toml::from_str(&fs::read_to_string(file).unwrap()).unwrap();
    doc.get("last_updated").map(|v| match v {
        toml::Value::String(s) => s.clone(),
        other => other.to_string(),
    })
}

fn today_iso() -> String {
    jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .strftime("%Y-%m-%d")
        .to_string()
}

/// Asserts the stamp equals a day read before or after the run, so a UTC
/// midnight crossing mid-test cannot fail it.
fn assert_stamped_today(ledger: &Path, before: &str) {
    let after = today_iso();
    let got = last_updated(ledger);
    assert!(
        got.as_deref() == Some(before) || got.as_deref() == Some(after.as_str()),
        "last_updated {got:?} is neither {before} nor {after}"
    );
}

#[test]
fn set_json_stamps_today() {
    let (dir, ledger) = seeded();
    let l = ledger.to_str().unwrap();
    let before = today_iso();
    run(dir.path(), &["set-json", l, "meta", "--json", r#"{"k":1}"#]);
    assert_stamped_today(&ledger, &before);
}

#[test]
fn a_task_store_write_stamps_today() {
    let dir = tempfile::tempdir().unwrap();
    common::stamp_layout(dir.path());
    let store = seed_tasks(
        dir.path(),
        &format!("schema_version = 8\nlast_updated = {OLD}\n"),
    );
    let before = today_iso();
    run(
        dir.path(),
        &[
            "tasks", "add", "--slug", TASKS_SLUG, "--title", "Added", "--effort", "S",
        ],
    );
    assert_stamped_today(&store, &before);
}

#[test]
fn no_stamp_keeps_the_old_date() {
    let (dir, ledger) = seeded();
    let l = ledger.to_str().unwrap();
    run(dir.path(), &["set", l, "scope", "x", "--no-stamp"]);
    assert_eq!(last_updated(&ledger).as_deref(), Some(OLD));
}

#[test]
fn set_of_another_key_stamps_today() {
    let (dir, ledger) = seeded();
    let l = ledger.to_str().unwrap();
    let before = today_iso();
    run(dir.path(), &["set", l, "scope", "x"]);
    assert_stamped_today(&ledger, &before);
}

#[test]
fn noop_set_leaves_bytes_and_sidecar_unchanged() {
    let (dir, ledger) = seed_ledger(&format!(
        "schema_version = 1\nlast_updated = {OLD}\nstatus = \"open\"\n"
    ));
    let l = ledger.to_str().unwrap();
    refresh_sidecar(&ledger);
    let sidecar = ledger.with_extension("toml.sha256");
    let bytes = fs::read(&ledger).unwrap();
    let digest = fs::read(&sidecar).unwrap();
    run(dir.path(), &["set", l, "status", "open"]);
    assert_eq!(fs::read(&ledger).unwrap(), bytes);
    assert_eq!(fs::read(&sidecar).unwrap(), digest);
}

#[test]
fn file_without_the_key_gains_none() {
    let (dir, ledger) = seed_ledger("schema_version = 1\n");
    let l = ledger.to_str().unwrap();
    run(dir.path(), &["set-json", l, "meta", "--json", r#"{"k":1}"#]);
    assert_eq!(last_updated(&ledger), None);
}

#[test]
fn explicit_set_of_last_updated_wins() {
    let (dir, ledger) = seeded();
    let l = ledger.to_str().unwrap();
    run(
        dir.path(),
        &["set", l, "last_updated", "2026-03-03", "--type", "date"],
    );
    assert_eq!(last_updated(&ledger).as_deref(), Some("2026-03-03"));
}
