//! Integration tests for `tomlctl flow resolve`.
//!
//! Each test materialises a `tempfile::tempdir()` and points `TOMLCTL_ROOT`
//! at it. Fixtures are synthesised in-test rather than read from the live
//! `.claude/flows/`, which changes out of band.
//!
//! Source-path coverage (one fixture per path):
//!   1. explicit-flag
//!   2. scope-glob (and scope-glob tie)
//!   3. active-binding
//!   4. active-latest
//!   5. branch-match (with `complete` filter and tie reporting)
//!   6. none

use crate::common::Command;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;

// ---------------------------------------------------------------------------
// Fixture builders
// ---------------------------------------------------------------------------

fn fresh_root() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    common::stamp_layout(dir.path());
    (dir, claude)
}

/// Materialise `<root>/.claude/flows/<slug>/context.toml` carrying `body`.
fn seed_flow_context(root: &Path, slug: &str, body: &str) -> PathBuf {
    let dir = root.join(".claude").join("flows").join(slug);
    fs::create_dir_all(&dir).unwrap();
    let ctx = dir.join("context.toml");
    fs::write(&ctx, body).unwrap();
    ctx
}

/// Write `.claude/active-flow.toml` with the supplied body.
fn seed_active_registry(root: &Path, body: &str) {
    let claude = root.join(".claude");
    fs::create_dir_all(&claude).unwrap();
    fs::write(claude.join("active-flow.toml"), body).unwrap();
}

/// Today's UTC date as `YYYY-MM-DD`.
fn today_iso() -> String {
    use jiff::Timestamp;
    Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .strftime("%Y-%m-%d")
        .to_string()
}

/// Run `tomlctl flow resolve <args...>` against `dir` and return the
/// successful invocation's parsed JSON stdout.
fn run_resolve(dir: &tempfile::TempDir, args: &[&str]) -> serde_json::Value {
    let mut cmd = Command::cargo_bin("tomlctl").unwrap();
    cmd.env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("flow")
        .arg("resolve");
    for a in args {
        cmd.arg(a);
    }
    let out = cmd.write_stdin("").assert().success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"))
}

/// A `context.toml` body as `plan open` writes one, with the given status,
/// branch and scope globs.
fn make_context(slug: &str, status: &str, branch: Option<&str>, scope: &[&str]) -> String {
    let scope_arr = scope
        .iter()
        .map(|s| format!("\"{s}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let branch_line = branch
        .map(|b| format!("branch = \"{b}\"\n"))
        .unwrap_or_default();
    format!(
        r#"slug = "{slug}"
plan_path = "docs/flows/{slug}/brief.md"
status = "{status}"
created = {today}
updated = {today}
{branch_line}scope = [{scope_arr}]
"#,
        today = today_iso()
    )
}

// ---------------------------------------------------------------------------
// 1. explicit-flag
// ---------------------------------------------------------------------------

/// `--flow <slug>` short-circuits when the named flow's context.toml exists.
#[test]
fn explicit_flag_resolves_the_named_flow() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &["src/foo/**"]),
    );

    let v = run_resolve(&dir, &["--flow", "feature-x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("explicit-flag"));
    assert_eq!(v["slug"], serde_json::json!("feature-x"));
    assert_eq!(v["branch"], serde_json::json!("feat/x"));
    assert_eq!(v["status"], serde_json::json!("in-progress"));
    assert_eq!(v["scope"], serde_json::json!(["src/foo/**"]));
    assert_eq!(
        v["context_path"],
        serde_json::json!(".claude/flows/feature-x/context.toml")
    );
    assert_eq!(v["ties_broken"], serde_json::json!(false));
    assert_eq!(v["tie_candidates"], serde_json::json!([]));
    let warnings = v["warnings"].as_array().unwrap();
    assert!(
        warnings.is_empty(),
        "expected no warnings on the happy path, got: {warnings:?}"
    );
}

/// `--flow <missing>` is a `kind=not_found` error without `--strict-read`,
/// even when a `--branch` would let a later step bind another flow: the
/// caller would otherwise write that flow's stores as its own.
#[test]
fn explicit_flag_missing_errors_with_not_found() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &[]),
    );

    let mut cmd = Command::cargo_bin("tomlctl").unwrap();
    cmd.env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .args(["--error-format", "json", "flow", "resolve"])
        .args(["--flow", "ghost", "--branch", "feat/x"]);
    let out = cmd.write_stdin("").assert().failure().code(1);
    let output = out.get_output();
    assert!(
        output.stdout.is_empty(),
        "a missing explicit flow must print no envelope, got: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let err = common::parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("not_found"));
}

/// `--strict-read` keeps the same `kind=not_found` error.
#[test]
fn explicit_flag_missing_strict_read_errors_with_not_found() {
    let (dir, _claude) = fresh_root();
    let mut cmd = Command::cargo_bin("tomlctl").unwrap();
    cmd.env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("--error-format")
        .arg("json")
        .arg("flow")
        .arg("resolve")
        .arg("--flow")
        .arg("ghost")
        .arg("--strict-read");
    let out = cmd.write_stdin("").assert().failure().code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = common::parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("not_found"));
}

/// The cut flags are refused rather than silently ignored.
#[test]
fn the_cut_resolve_flags_are_refused() {
    let (dir, _claude) = fresh_root();
    for flag in ["--worktree", "--with-staleness", "--json"] {
        Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", dir.path())
            .args(["flow", "resolve", flag])
            .write_stdin("")
            .assert()
            .failure();
    }
}

// ---------------------------------------------------------------------------
// 2. scope-glob
// ---------------------------------------------------------------------------

/// `--path src/foo/bar.rs` resolves the only flow whose `scope` glob matches.
#[test]
fn scope_glob_unique_match_resolves_with_scope_glob_source() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &["src/foo/**"]),
    );
    seed_flow_context(
        dir.path(),
        "feature-y",
        &make_context("feature-y", "in-progress", Some("feat/y"), &["src/bar/**"]),
    );

    let v = run_resolve(&dir, &["--path", "src/foo/bar.rs"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("scope-glob"));
    assert_eq!(v["slug"], serde_json::json!("feature-x"));
}

/// Multiple flows match the same path → an unresolved envelope with
/// `tie_candidates` populated.
#[test]
fn scope_glob_multiple_matches_surface_tie_candidates() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "alpha",
        &make_context("alpha", "in-progress", Some("feat/a"), &["src/foo/**"]),
    );
    seed_flow_context(
        dir.path(),
        "beta",
        &make_context("beta", "in-progress", Some("feat/b"), &["src/**"]),
    );

    let v = run_resolve(&dir, &["--path", "src/foo/bar.rs"]);
    assert_eq!(v["resolved"], serde_json::json!(false));
    assert_eq!(v["source"], serde_json::json!("scope-glob"));
    assert_eq!(v["ties_broken"], serde_json::json!(true));
    let ties = v["tie_candidates"].as_array().unwrap();
    let mut slugs: Vec<String> = ties
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect();
    slugs.sort();
    assert_eq!(slugs, vec!["alpha", "beta"]);
}

/// `complete` flows are excluded from scope-glob candidates.
#[test]
fn scope_glob_excludes_complete_status_flows() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "old",
        &make_context("old", "complete", Some("feat/old"), &["src/foo/**"]),
    );
    seed_flow_context(
        dir.path(),
        "active",
        &make_context("active", "in-progress", Some("feat/a"), &["src/foo/**"]),
    );

    let v = run_resolve(&dir, &["--path", "src/foo/bar.rs"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["slug"], serde_json::json!("active"));
}

/// A `--path` equal to a flow's recorded `plan_path` gets no special
/// treatment: with no scope glob matching it, resolution falls through.
#[test]
fn a_path_equal_to_a_plan_path_is_only_a_scope_glob_query() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "alpha",
        &make_context("alpha", "in-progress", None, &["src/**"]),
    );

    let v = run_resolve(&dir, &["--path", "docs/flows/alpha/brief.md"]);
    assert_eq!(v["resolved"], serde_json::json!(false), "{v}");
    assert_eq!(v["source"], serde_json::json!("none"));
}

// ---------------------------------------------------------------------------
// 3. active-binding
// ---------------------------------------------------------------------------

/// The registry entry whose `binding.branch` matches `--branch` wins.
#[test]
fn active_binding_branch_match_resolves_with_active_binding() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &[]),
    );
    seed_flow_context(
        dir.path(),
        "feature-y",
        &make_context("feature-y", "in-progress", Some("feat/y"), &[]),
    );

    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "feature-x"
last_used = "2026-05-08T10:00:00Z"
[active.binding]
branch = "feat/x"

[[active]]
slug = "feature-y"
last_used = "2026-05-08T11:00:00Z"
[active.binding]
branch = "feat/y"
"#,
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("active-binding"));
    assert_eq!(v["slug"], serde_json::json!("feature-x"));
}

// ---------------------------------------------------------------------------
// 4. active-latest
// ---------------------------------------------------------------------------

/// With no `--branch` to bind on, the entry with the most recent
/// `last_used` wins.
#[test]
fn active_latest_fallback_picks_most_recent_last_used() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &[]),
    );
    seed_flow_context(
        dir.path(),
        "feature-y",
        &make_context("feature-y", "in-progress", Some("feat/y"), &[]),
    );

    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "feature-x"
last_used = "2026-05-08T10:00:00Z"

[[active]]
slug = "feature-y"
last_used = "2026-05-09T12:00:00Z"
"#,
    );

    let v = run_resolve(&dir, &[]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("active-latest"));
    assert_eq!(v["slug"], serde_json::json!("feature-y"));
    let warnings = v["warnings"].as_array().unwrap();
    assert!(
        warnings.contains(&serde_json::json!(
            "step-3 binding-match skipped: no --branch provided"
        )),
        "got: {warnings:?}"
    );
}

#[test]
fn active_latest_skips_a_complete_flow_newest_in_the_registry() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "open",
        &make_context("open", "in-progress", None, &[]),
    );
    seed_flow_context(
        dir.path(),
        "closed",
        &make_context("closed", "complete", None, &[]),
    );
    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "open"
last_used = "2026-05-08T10:00:00Z"

[[active]]
slug = "closed"
last_used = "2026-05-09T12:00:00Z"
"#,
    );

    let v = run_resolve(&dir, &[]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("active-latest"));
    assert_eq!(v["slug"], serde_json::json!("open"));
}

#[test]
fn active_binding_skips_a_complete_flow_so_the_next_entry_wins() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "open",
        &make_context("open", "in-progress", Some("feat/x"), &[]),
    );
    seed_flow_context(
        dir.path(),
        "closed",
        &make_context("closed", "complete", Some("feat/x"), &[]),
    );
    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "open"
last_used = "2026-05-08T10:00:00Z"
[active.binding]
branch = "feat/x"

[[active]]
slug = "closed"
last_used = "2026-05-09T12:00:00Z"
[active.binding]
branch = "feat/x"
"#,
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["source"], serde_json::json!("active-binding"), "{v}");
    assert_eq!(v["slug"], serde_json::json!("open"));
}

#[test]
fn explicit_flag_still_resolves_a_complete_flow() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "closed",
        &make_context("closed", "complete", None, &[]),
    );
    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "closed"
last_used = "2026-05-09T12:00:00Z"
"#,
    );

    let v = run_resolve(&dir, &["--flow", "closed"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("explicit-flag"));
    assert_eq!(v["slug"], serde_json::json!("closed"));
}

/// A registry entry whose flow directory is gone falls through, and the
/// warning names the missing `context.toml` repo-relative.
#[test]
fn active_latest_candidate_without_a_context_warns_with_a_relative_path() {
    let (dir, _claude) = fresh_root();
    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "ghost"
last_used = "2026-05-09T12:00:00Z"
"#,
    );

    let v = run_resolve(&dir, &[]);
    assert_eq!(v["resolved"], serde_json::json!(false));
    let warnings = v["warnings"].as_array().expect("warnings must be an array");
    assert!(
        warnings.contains(&serde_json::json!(
            "active-latest candidate ghost has no context.toml at .claude/flows/ghost/context.toml; falling through"
        )),
        "got: {warnings:?}"
    );
}

// ---------------------------------------------------------------------------
// 5. branch-match (registry empty)
// ---------------------------------------------------------------------------

/// With no registry, on-disk flows are filtered by `--branch`; the
/// `complete` flow is excluded.
#[test]
fn branch_match_picks_in_progress_flow_excluding_complete() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "old-feat",
        &make_context("old-feat", "complete", Some("feat/x"), &[]),
    );
    seed_flow_context(
        dir.path(),
        "current-feat",
        &make_context("current-feat", "in-progress", Some("feat/x"), &[]),
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("branch-match"));
    assert_eq!(v["slug"], serde_json::json!("current-feat"));
}

/// Two in-progress flows on one branch with one `updated` value: the tie is
/// reported in `tie_candidates` and one of them is still chosen.
#[test]
fn branch_match_surfaces_tie_candidates_on_equal_updated() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "alpha",
        &make_context("alpha", "in-progress", Some("feat/x"), &[]),
    );
    seed_flow_context(
        dir.path(),
        "beta",
        &make_context("beta", "in-progress", Some("feat/x"), &[]),
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("branch-match"));
    assert_eq!(v["ties_broken"], serde_json::json!(true));
    let ties = v["tie_candidates"].as_array().unwrap();
    let mut slugs: Vec<String> = ties
        .iter()
        .map(|s| s.as_str().unwrap().to_string())
        .collect();
    slugs.sort();
    assert_eq!(slugs, vec!["alpha", "beta"]);
}

// ---------------------------------------------------------------------------
// 6. none (no flow resolves)
// ---------------------------------------------------------------------------

#[test]
fn none_path_returns_unresolved_with_prompt_warning() {
    let (dir, _claude) = fresh_root();
    let v = run_resolve(&dir, &[]);
    assert_eq!(v["resolved"], serde_json::json!(false));
    assert_eq!(v["source"], serde_json::json!("none"));
    assert_eq!(v["ties_broken"], serde_json::json!(false));
    let warnings = v["warnings"].as_array().unwrap();
    assert!(
        warnings.iter().any(|w| w
            .as_str()
            .map(|s| s.contains("user prompt required"))
            .unwrap_or(false)),
        "expected the prompt-required warning, got: {warnings:?}"
    );
}

/// A malformed `.claude/active-flow.toml` is read as an empty registry, with
/// a breadcrumb on `warnings`, rather than failing the resolve.
#[test]
fn corrupt_active_flow_toml_falls_through_to_none() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".claude")).unwrap();
    let body = r#"schema_version = 1
[[active
slug = "broken"
"#;
    seed_active_registry(root, body);

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("flow")
        .arg("resolve")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must parse as JSON");
    assert_eq!(v["resolved"], serde_json::json!(false));
    assert_eq!(v["source"], serde_json::json!("none"));
    // The breadcrumb rides `warnings`, where a piped caller reads it — a
    // captured stderr carries the error envelope and nothing else.
    let warnings = v["warnings"].as_array().expect("warnings must be present");
    assert!(
        warnings
            .iter()
            .filter_map(serde_json::Value::as_str)
            .any(|w| w.contains("active-flow.toml unreadable")),
        "the envelope must surface the registry-unreadable warning: {v}"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.get_output().stderr),
        "",
        "the breadcrumb must not reach a captured stderr"
    );
}

/// `flow doctor` reads a malformed registry as holding no stale entries, so
/// its registry check passes rather than failing the run.
#[test]
fn doctor_corrupt_active_flow_toml_silent_passes_stale_check() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join(".claude")).unwrap();
    let body = r#"schema_version = 1
[[active
slug = "broken"
"#;
    seed_active_registry(root, body);

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("flow")
        .arg("doctor")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value =
        serde_json::from_str(stdout.trim()).expect("stdout must parse as JSON");
    let checks = v["checks"].as_array().expect("checks array");
    let registry_check = checks
        .iter()
        .find(|c| c["name"].as_str() == Some("active-flow-registry"))
        .expect("active-flow-registry check present");
    assert_eq!(
        registry_check["ok"],
        serde_json::json!(true),
        "malformed registry must silent-pass the stale check; got: {registry_check}"
    );
}

// ---------------------------------------------------------------------------
// step-3 tie → step-4 active-latest fallthrough
// ---------------------------------------------------------------------------

/// Two registry entries binding the caller's `--branch` tie at step 3, so
/// step 4 picks the most recent of them.
#[test]
fn step_3_binding_tie_falls_through_to_active_latest() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &[]),
    );
    seed_flow_context(
        dir.path(),
        "feature-y",
        &make_context("feature-y", "in-progress", Some("feat/x"), &[]),
    );

    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "feature-x"
last_used = "2026-05-08T10:00:00Z"
[active.binding]
branch = "feat/x"

[[active]]
slug = "feature-y"
last_used = "2026-05-09T12:00:00Z"
[active.binding]
branch = "feat/x"
"#,
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(
        v["source"],
        serde_json::json!("active-latest"),
        "step-3 tie must fall through to step-4 active-latest; got: {v}"
    );
    assert_eq!(v["slug"], serde_json::json!("feature-y"));
}

// ---------------------------------------------------------------------------
// envelope shape pins
// ---------------------------------------------------------------------------

/// The unresolved-with-ties envelope carries exactly these keys.
#[test]
fn tie_resolution_envelope_carries_canonical_5_keys() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "alpha",
        &make_context("alpha", "in-progress", Some("feat/a"), &["src/foo/**"]),
    );
    seed_flow_context(
        dir.path(),
        "beta",
        &make_context("beta", "in-progress", Some("feat/b"), &["src/**"]),
    );

    let v = run_resolve(&dir, &["--path", "src/foo/bar.rs"]);
    assert_eq!(v["resolved"], serde_json::json!(false));
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|s| s.as_str()).collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![
            "resolved",
            "source",
            "tie_candidates",
            "ties_broken",
            "warnings",
        ],
        "tie-resolution envelope must carry exactly the 5 canonical keys; got: {v}"
    );
}

/// The resolved envelope's key set, sorted lexically.
const RESOLVED_ENVELOPE_KEYS: &[&str] = &[
    "branch",
    "context_path",
    "resolved",
    "scope",
    "slug",
    "source",
    "status",
    "tie_candidates",
    "ties_broken",
    "warnings",
];

fn assert_resolved_keys(v: &serde_json::Value, source_label: &str) {
    let mut keys: Vec<&str> = v.as_object().unwrap().keys().map(|s| s.as_str()).collect();
    keys.sort();
    assert_eq!(
        keys, RESOLVED_ENVELOPE_KEYS,
        "{source_label}: resolved envelope key set drifted; got: {v}"
    );
}

#[test]
fn resolved_envelope_keys_via_explicit_flag() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &["src/foo/**"]),
    );

    let v = run_resolve(&dir, &["--flow", "feature-x"]);
    assert_resolved_keys(&v, "explicit-flag");
}

#[test]
fn resolved_envelope_keys_via_scope_glob() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &["src/foo/**"]),
    );

    let v = run_resolve(&dir, &["--path", "src/foo/bar.rs"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("scope-glob"));
    assert_resolved_keys(&v, "scope-glob");
}

#[test]
fn resolved_envelope_keys_via_active_binding() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &[]),
    );
    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "feature-x"
last_used = "2026-05-08T10:00:00Z"
[active.binding]
branch = "feat/x"
"#,
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("active-binding"));
    assert_resolved_keys(&v, "active-binding");
}

#[test]
fn resolved_envelope_keys_via_active_latest() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "feature-x",
        &make_context("feature-x", "in-progress", Some("feat/x"), &[]),
    );
    seed_active_registry(
        dir.path(),
        r#"schema_version = 1

[[active]]
slug = "feature-x"
last_used = "2026-05-08T10:00:00Z"
"#,
    );

    let v = run_resolve(&dir, &[]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("active-latest"));
    assert_resolved_keys(&v, "active-latest");
}

#[test]
fn resolved_envelope_keys_via_branch_match() {
    let (dir, _claude) = fresh_root();
    seed_flow_context(
        dir.path(),
        "current-feat",
        &make_context("current-feat", "in-progress", Some("feat/x"), &[]),
    );

    let v = run_resolve(&dir, &["--branch", "feat/x"]);
    assert_eq!(v["resolved"], serde_json::json!(true));
    assert_eq!(v["source"], serde_json::json!("branch-match"));
    assert_resolved_keys(&v, "branch-match");
}
