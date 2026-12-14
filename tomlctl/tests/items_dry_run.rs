//! Integration tests for `--dry-run` on the document writers `set` and
//! `set-json`. A dry run emits
//! `{"ok":true,"dry_run":true,"would_change":{"kind":"scalar",...}}` and
//! leaves the file and its `.sha256` sidecar byte-identical; against a
//! missing file it errors `kind=not_found` and creates nothing.

use crate::common::Command;
use std::fs;
use std::path::PathBuf;

use crate::common;
use common::seed_ledger;

/// The `<file>.sha256` sidecar path, named the way the live writers name it.
fn sidecar_for(ledger: &std::path::Path) -> PathBuf {
    let mut s = ledger.as_os_str().to_os_string();
    s.push(".sha256");
    PathBuf::from(s)
}

/// `set <file> <path> <value> --dry-run` emits the scalar
/// envelope (`would_change.{path,old,new}`) and leaves file + sidecar
/// byte-identical.
#[test]
fn set_dry_run_emits_scalar_envelope_and_leaves_file_unchanged() {
    let (dir, ledger) = seed_ledger("schema_version = 1\nstatus = \"open\"\n");
    // Prime the sidecar via a real `set` write (no-op semantically — same
    // value).
    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set")
        .arg(&ledger)
        .arg("status")
        .arg("open")
        .write_stdin("")
        .assert()
        .success();
    let sidecar = sidecar_for(&ledger);
    assert!(sidecar.exists(), "sidecar must exist after priming write");

    let before_bytes = fs::read(&ledger).unwrap();
    let before_sidecar = fs::read(&sidecar).unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set")
        .arg(&ledger)
        .arg("status")
        .arg("fixed")
        .arg("--dry-run")
        .write_stdin("")
        .assert()
        .success();

    let after_bytes = fs::read(&ledger).unwrap();
    let after_sidecar = fs::read(&sidecar).unwrap();
    assert_eq!(
        before_bytes, after_bytes,
        "ledger bytes must be unchanged after set --dry-run"
    );
    assert_eq!(
        before_sidecar, after_sidecar,
        "sidecar bytes must be unchanged after set --dry-run"
    );

    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("dry-run stdout must be JSON: {e}; stdout:\n{stdout}"));
    assert_eq!(v["ok"], serde_json::json!(true));
    assert_eq!(v["dry_run"], serde_json::json!(true));
    let wc = &v["would_change"];
    // scalar-shape envelopes carry kind:"scalar" as the discriminator.
    assert_eq!(wc["kind"], serde_json::json!("scalar"));
    assert_eq!(wc["path"], serde_json::json!("status"));
    assert_eq!(wc["old"], serde_json::json!("open"));
    assert_eq!(wc["new"], serde_json::json!("fixed"));
}

/// `set-json <file> <path> --json '{"k":"v"}' --dry-run`
/// emits the scalar envelope and leaves file + sidecar byte-identical.
/// `new` echoes the parsed JSON payload as-is (the live writer would
/// `maybe_date_coerce` only on DATE_KEYS at the leaf — non-date payloads
/// round-trip through `new_value` unchanged, per `compute_set_json_mutation`).
#[test]
fn set_json_dry_run_emits_scalar_envelope_and_leaves_file_unchanged() {
    let (dir, ledger) = seed_ledger("schema_version = 1\n");
    // Prime sidecar via a real set-json write.
    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set-json")
        .arg(&ledger)
        .arg("meta")
        .arg("--json")
        .arg(r#"{"phase":"one"}"#)
        .write_stdin("")
        .assert()
        .success();
    let sidecar = sidecar_for(&ledger);

    let before_bytes = fs::read(&ledger).unwrap();
    let before_sidecar = fs::read(&sidecar).unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set-json")
        .arg(&ledger)
        .arg("meta")
        .arg("--json")
        .arg(r#"{"phase":"two"}"#)
        .arg("--dry-run")
        .write_stdin("")
        .assert()
        .success();

    let after_bytes = fs::read(&ledger).unwrap();
    let after_sidecar = fs::read(&sidecar).unwrap();
    assert_eq!(
        before_bytes, after_bytes,
        "ledger bytes must be unchanged after set-json --dry-run"
    );
    assert_eq!(
        before_sidecar, after_sidecar,
        "sidecar bytes must be unchanged after set-json --dry-run"
    );

    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("dry-run stdout must be JSON: {e}; stdout:\n{stdout}"));
    assert_eq!(v["ok"], serde_json::json!(true));
    assert_eq!(v["dry_run"], serde_json::json!(true));
    let wc = &v["would_change"];
    // scalar-shape envelopes carry kind:"scalar" as the discriminator.
    assert_eq!(wc["kind"], serde_json::json!("scalar"));
    assert_eq!(wc["path"], serde_json::json!("meta"));
    assert_eq!(wc["old"], serde_json::json!({"phase":"one"}));
    assert_eq!(wc["new"], serde_json::json!({"phase":"two"}));
}

/// A dry run against a missing file errors `kind=not_found` and bootstraps
/// neither the file nor its sidecar, where a live write would create both.
#[test]
fn set_dry_run_against_missing_file_errors_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let ledger = claude.join("missing.toml");

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("--error-format")
        .arg("json")
        .arg("set")
        .arg(&ledger)
        .arg("status")
        .arg("open")
        .arg("--dry-run")
        .write_stdin("")
        .assert()
        .failure();

    assert!(
        !ledger.exists(),
        "dry-run must never create the target file on disk"
    );
    assert!(
        !sidecar_for(&ledger).exists(),
        "dry-run must never create the sidecar on disk"
    );

    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let v: serde_json::Value = serde_json::from_str(stderr.trim())
        .unwrap_or_else(|e| panic!("json error stderr must parse: {e}; stderr:\n{stderr}"));
    assert_eq!(v["error"]["kind"], serde_json::json!("not_found"));
}
