//! Integration tests for `tomlctl flow doctor`.
//!
//! Each test materialises a tempdir-rooted fake repo, synthesises one or
//! more flows under `<tmp>/.claude/flows/<slug>/`, and runs the built
//! `tomlctl` binary via `assert_cmd` with `TOMLCTL_ROOT` pointed at the
//! tempdir. Mirrors the sandbox strategy used in `tests/flow_active.rs`.

use crate::common::Command;
use serde_json::Value as JsonValue;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;

/// Build `<tmp>/.claude/` and return `(tempdir, root)`. Tests drive flow
/// creation off this base.
fn fresh_root() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    fs::create_dir_all(root.join(".claude")).unwrap();
    common::stamp_layout(&root);
    (dir, root)
}

/// `<file>.sha256`. Local helper — mirrors `integrity::sidecar_path`.
fn sidecar_path(file: &Path) -> PathBuf {
    let mut s = file.as_os_str().to_os_string();
    s.push(".sha256");
    PathBuf::from(s)
}

/// Write the artifact and a matching `<file>.sha256` sidecar in the
/// canonical `<hex>  <basename>\n` format.
fn write_artifact_with_sidecar(path: &Path, body: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, body).unwrap();
    let digest = Sha256::digest(body.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in digest.iter() {
        use std::fmt::Write;
        let _ = write!(hex, "{:02x}", b);
    }
    let basename = path.file_name().unwrap().to_string_lossy();
    fs::write(sidecar_path(path), format!("{hex}  {basename}\n")).unwrap();
}

/// A minimal store body for tests that only need a file with a sidecar.
const EMPTY_STORE: &str = "schema_version = 8\nlast_updated = 2026-05-08\n";

/// Seed a clean flow: a `context.toml` as `plan open` writes one, with its
/// sidecar, so the doctor reports neither a failure nor an advisory.
fn seed_clean_flow(root: &Path, slug: &str) {
    let context_body = format!(
        r#"slug = "{slug}"
plan_path = "docs/flows/{slug}/brief.md"
status = "in-progress"
created = 2026-05-08
updated = 2026-05-08
scope = []
"#
    );
    write_artifact_with_sidecar(&context_path(root, slug), &context_body);
}

/// Seed an `active-flow.toml` registry pointing at the listed slugs (in
/// insertion order). All bindings are minimal — only `slug` + `last_used`
/// are populated.
fn seed_active_flow_registry(root: &Path, slugs: &[&str]) {
    let claude = root.join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let registry = claude.join("active-flow.toml");
    let mut body = String::from("schema_version = 1\n");
    for slug in slugs {
        body.push_str(&format!(
            "\n[[active]]\nslug = \"{slug}\"\nlast_used = \"2026-05-08T12:00:00Z\"\n"
        ));
    }
    write_artifact_with_sidecar(&registry, &body);
}

/// Run `tomlctl flow doctor <args>` against `root` and parse stdout as JSON.
/// Asserts process success.
fn run_doctor(root: &Path, args: &[&str]) -> JsonValue {
    let mut cmd = Command::cargo_bin("tomlctl").unwrap();
    cmd.env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("flow")
        .arg("doctor");
    for a in args {
        cmd.arg(a);
    }
    let out = cmd.write_stdin("").assert().success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON; err={e}; stdout:\n{stdout}"))
}

/// Find the first check entry with the given `name` (and matching `scope` if
/// provided). Panics if not found.
fn find_check<'a>(v: &'a JsonValue, name: &str, scope: Option<&str>) -> &'a JsonValue {
    let arr = v["checks"].as_array().expect("checks must be array");
    arr.iter()
        .find(|c| {
            c["name"].as_str() == Some(name) && scope.is_none_or(|s| c["scope"].as_str() == Some(s))
        })
        .unwrap_or_else(|| {
            panic!(
                "no check with name={name} scope={:?} in {}",
                scope,
                serde_json::to_string_pretty(arr).unwrap()
            )
        })
}

// ---------------------------------------------------------------------------
// Acceptance: clean flow returns ok=true with all checks passing.
// ---------------------------------------------------------------------------

/// Clean flow on a clean root: every check passes, `ok=true`, no fixes
/// applied, no warnings.
#[test]
fn clean_flow_returns_ok_true_with_all_checks_passing() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);

    let v = run_doctor(&root, &["--slug", "feature-x"]);
    assert_eq!(
        v["ok"],
        JsonValue::Bool(true),
        "clean flow must return ok=true; got: {v}"
    );
    assert!(v["fixes_applied"].as_array().unwrap().is_empty());
    assert!(v["warnings"].as_array().unwrap().is_empty());

    // Every check is ok=true.
    let checks = v["checks"].as_array().unwrap();
    for c in checks {
        assert_eq!(
            c["ok"],
            JsonValue::Bool(true),
            "check must pass: {}",
            serde_json::to_string(c).unwrap()
        );
    }

    // Coverage pin: each named check is present at least once.
    let names: Vec<&str> = checks.iter().filter_map(|c| c["name"].as_str()).collect();
    assert_eq!(
        names,
        [
            "context-exists",
            "context-parses",
            "context-sidecar",
            "tasks-sidecar",
            "active-flow-registry",
            "gitignore-claude",
        ],
        "{v}"
    );
}

/// The checks of the plan-document era are gone: doctor reads no
/// `[artifacts]`, `plan_path` or `[tasks]` counters, so a context carrying
/// stale values in all three is still healthy.
#[test]
fn a_context_with_v1_tables_reports_no_v1_check() {
    let (_g, root) = fresh_root();
    let slug = "legacy";
    let body = format!(
        "slug = \"{slug}\"\nplan_path = \"docs/plans/gone.md\"\nstatus = \"in-progress\"\n\
         [tasks]\ntotal = 1\ncompleted = 5\n[artifacts]\nreview_ledger = \"elsewhere.toml\"\n"
    );
    write_artifact_with_sidecar(&context_path(&root, slug), &body);

    let v = run_doctor(&root, &["--slug", slug, "--fix"]);
    assert_eq!(v["ok"], JsonValue::Bool(true), "{v}");
    assert!(v["warnings"].as_array().unwrap().is_empty(), "{v}");
    assert!(v["fixes_applied"].as_array().unwrap().is_empty(), "{v}");
    assert_eq!(
        fs::read_to_string(context_path(&root, slug)).unwrap(),
        body,
        "doctor --fix must not rewrite context.toml"
    );
}

/// A `context.toml` that does not parse fails `context-parses`.
#[test]
fn an_unparseable_context_fails_its_parse_check() {
    let (_g, root) = fresh_root();
    write_artifact_with_sidecar(&context_path(&root, "broken"), "not = [valid\n");

    let v = run_doctor(&root, &["--slug", "broken"]);
    assert_eq!(v["ok"], JsonValue::Bool(false), "{v}");
    let chk = find_check(&v, "context-parses", Some("broken"));
    assert_eq!(chk["ok"], JsonValue::Bool(false), "{chk}");
    assert!(
        chk["detail"]
            .as_str()
            .unwrap_or("")
            .contains("parsing context.toml"),
        "{chk}"
    );
}

/// `<root>/.claude/flows/<slug>/context.toml`.
fn context_path(root: &Path, slug: &str) -> PathBuf {
    root.join(".claude")
        .join("flows")
        .join(slug)
        .join("context.toml")
}

/// `<root>/.claude/flows/<slug>/tasks.toml`.
fn tasks_store_path(root: &Path, slug: &str) -> PathBuf {
    root.join(".claude")
        .join("flows")
        .join(slug)
        .join("tasks.toml")
}

/// An absent task store reports its sidecar check structurally, keeping the
/// per-flow check count stable, with the reason it did not look. An `ok=true`
/// with no detail would be indistinguishable from a store that was there.
#[test]
fn the_task_store_sidecar_check_skips_an_absent_store() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "prose-only");
    seed_active_flow_registry(&root, &["prose-only"]);

    let v = run_doctor(&root, &["--slug", "prose-only"]);
    assert_eq!(v["ok"], JsonValue::Bool(true), "got: {v}");

    let sidecar = find_check(&v, "tasks-sidecar", Some("prose-only"));
    assert_eq!(sidecar["ok"], JsonValue::Bool(true), "got: {sidecar}");
    assert!(
        sidecar["detail"]
            .as_str()
            .unwrap_or("")
            .contains("tasks.toml"),
        "tasks-sidecar must name the artifact it skipped; got: {sidecar}"
    );

    assert!(v["warnings"].as_array().unwrap().is_empty(), "got: {v}");
    assert!(
        !tasks_store_path(&root, "prose-only").exists(),
        "doctor must NOT create a missing task store"
    );
}

/// A mismatched task-store digest fails the run, repairs nothing on a
/// report-only pass, and is regenerated under `--fix` like any other sidecar.
#[test]
fn a_tampered_task_store_sidecar_fails_and_is_regenerated_under_fix() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "stored");
    seed_active_flow_registry(&root, &["stored"]);

    let store = tasks_store_path(&root, "stored");
    write_artifact_with_sidecar(&store, EMPTY_STORE);
    let bogus = format!(
        "{}  {}\n",
        "0".repeat(64),
        store.file_name().unwrap().to_string_lossy()
    );
    fs::write(sidecar_path(&store), &bogus).unwrap();

    let v = run_doctor(&root, &["--slug", "stored"]);
    assert_eq!(v["ok"], JsonValue::Bool(false), "got: {v}");
    let chk = find_check(&v, "tasks-sidecar", Some("stored"));
    assert_eq!(chk["ok"], JsonValue::Bool(false), "got: {chk}");
    assert!(
        chk["detail"].as_str().unwrap_or("").contains("mismatch"),
        "detail must surface the mismatch reason; got: {chk}"
    );
    assert_eq!(
        fs::read_to_string(sidecar_path(&store)).unwrap(),
        bogus,
        "a report-only run must repair nothing"
    );

    let fixed = run_doctor(&root, &["--slug", "stored", "--fix"]);
    let fixes = fixed["fixes_applied"]
        .as_array()
        .expect("fixes_applied must be array");
    assert!(
        fixes.iter().any(
            |f| f["name"] == JsonValue::String("sidecar-refresh".to_string())
                && f["scope"] == JsonValue::String("stored".to_string())
                && f["ok"] == JsonValue::Bool(true)
        ),
        "fixes_applied must include a sidecar-refresh for the task store; got: {fixed}"
    );
    assert_ne!(fs::read_to_string(sidecar_path(&store)).unwrap(), bogus);
    assert_eq!(
        run_doctor(&root, &["--slug", "stored"])["ok"],
        JsonValue::Bool(true),
        "the regenerated digest must clear the check"
    );
}

// ---------------------------------------------------------------------------
// Acceptance: tampered sidecar reports + fixes under --fix.
// ---------------------------------------------------------------------------

/// Tampered sidecar (digest mismatch on context.toml) reports as a check
/// failure without mutating disk.
#[test]
fn tampered_context_sidecar_reports_check_failure_no_repair() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);

    // Overwrite the context.toml sidecar with a wrong-digest line.
    let context = root
        .join(".claude")
        .join("flows")
        .join("feature-x")
        .join("context.toml");
    let bogus_sidecar = format!(
        "{}  {}\n",
        "0".repeat(64),
        context.file_name().unwrap().to_string_lossy()
    );
    fs::write(sidecar_path(&context), &bogus_sidecar).unwrap();

    let v = run_doctor(&root, &["--slug", "feature-x"]);
    assert_eq!(v["ok"], JsonValue::Bool(false));
    let chk = find_check(&v, "context-sidecar", Some("feature-x"));
    assert_eq!(chk["ok"], JsonValue::Bool(false));
    let detail = chk["detail"].as_str().expect("detail must be present");
    assert!(
        detail.contains("mismatch"),
        "detail must surface mismatch reason; got: {detail}"
    );

    // No fixes applied (we didn't pass --fix).
    assert!(v["fixes_applied"].as_array().unwrap().is_empty());

    // Sidecar bytes unchanged from the bogus state.
    assert_eq!(
        fs::read_to_string(sidecar_path(&context)).unwrap(),
        bogus_sidecar
    );
}

/// `--fix` regenerates the tampered sidecar. The sidecar bytes must change
/// to a digest matching the file's actual contents, and `fixes_applied`
/// must surface the regen action.
#[test]
fn tampered_sidecar_regenerated_under_fix() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);

    let context = root
        .join(".claude")
        .join("flows")
        .join("feature-x")
        .join("context.toml");
    fs::write(
        sidecar_path(&context),
        format!(
            "{}  {}\n",
            "f".repeat(64),
            context.file_name().unwrap().to_string_lossy()
        ),
    )
    .unwrap();

    let v = run_doctor(&root, &["--slug", "feature-x", "--fix"]);
    let fixes = v["fixes_applied"]
        .as_array()
        .expect("fixes_applied must be array");
    assert!(
        fixes.iter().any(
            |f| f["name"] == JsonValue::String("sidecar-refresh".to_string())
                && f["ok"] == JsonValue::Bool(true)
        ),
        "fixes_applied must include a sidecar-refresh ok=true entry; got: {v}"
    );
    assert!(
        fixes.iter().any(|f| f["action"]
            == JsonValue::String(
                "refreshed sidecar for .claude/flows/feature-x/context.toml".to_string()
            )),
        "the refresh must name the file repo-relative; got: {v}"
    );

    // Sidecar now matches the file.
    let live_bytes = fs::read(&context).unwrap();
    let want = Sha256::digest(&live_bytes);
    let mut want_hex = String::with_capacity(64);
    for b in want.iter() {
        use std::fmt::Write;
        let _ = write!(want_hex, "{:02x}", b);
    }
    let on_disk = fs::read_to_string(sidecar_path(&context)).unwrap();
    let got_hex = on_disk.split_whitespace().next().unwrap();
    assert_eq!(
        got_hex.to_ascii_lowercase(),
        want_hex,
        "sidecar must match file after --fix"
    );
}

// ---------------------------------------------------------------------------
// Acceptance: a CRLF working copy is reported and never stamped.
// ---------------------------------------------------------------------------

/// Rewrite `file` with CRLF line endings while its sidecar keeps the LF digest,
/// the state a CRLF checkout of an LF-stamped commit leaves behind.
fn convert_to_crlf(file: &Path) {
    let lf = fs::read_to_string(file).unwrap();
    fs::write(file, lf.replace('\n', "\r\n")).unwrap();
}

#[test]
fn a_crlf_store_matching_once_folded_names_line_endings_in_the_detail() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);
    convert_to_crlf(&context_path(&root, "feature-x"));

    let v = run_doctor(&root, &["--slug", "feature-x"]);
    let chk = find_check(&v, "context-sidecar", Some("feature-x"));
    assert_eq!(chk["ok"], JsonValue::Bool(false), "{chk}");
    let detail = chk["detail"].as_str().unwrap();
    assert!(detail.starts_with("sidecar digest mismatch"), "{detail}");
    assert!(detail.contains("line endings"), "{detail}");
    assert!(detail.contains(".gitattributes"), "{detail}");
    assert!(!detail.contains('\n'), "{detail}");

    // Control: an LF store with a wrong digest is the same failure with no clause.
    let tasks = tasks_store_path(&root, "feature-x");
    write_artifact_with_sidecar(&tasks, EMPTY_STORE);
    fs::write(
        sidecar_path(&tasks),
        format!("{}  tasks.toml\n", "0".repeat(64)),
    )
    .unwrap();
    let v = run_doctor(&root, &["--slug", "feature-x"]);
    let chk = find_check(&v, "tasks-sidecar", Some("feature-x"));
    assert!(
        !chk["detail"].as_str().unwrap().contains("line endings"),
        "{chk}"
    );
}

/// The refused store's fix fails alone: the next stale store is still repaired,
/// and the process still exits 0 with its envelope.
#[test]
fn fix_reports_the_refused_crlf_store_and_continues_to_the_next() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);

    let context = context_path(&root, "feature-x");
    convert_to_crlf(&context);
    let context_sidecar = fs::read(sidecar_path(&context)).unwrap();
    let tasks = tasks_store_path(&root, "feature-x");
    write_artifact_with_sidecar(&tasks, EMPTY_STORE);
    fs::remove_file(sidecar_path(&tasks)).unwrap();

    let v = run_doctor(&root, &["--slug", "feature-x", "--fix"]);
    let fixes = v["fixes_applied"].as_array().expect("fixes must be array");
    let about = |name: &str| {
        fixes
            .iter()
            .find(|f| f["action"].as_str().unwrap_or("").contains(name))
            .unwrap_or_else(|| panic!("no fix about {name}: {v}"))
    };

    let refused = about("context.toml");
    assert_eq!(refused["ok"], JsonValue::Bool(false), "{refused}");
    let action = refused["action"].as_str().unwrap();
    assert!(action.contains(".gitattributes"), "{action}");
    assert!(action.contains("git checkout"), "{action}");
    assert_eq!(
        fs::read(sidecar_path(&context)).unwrap(),
        context_sidecar,
        "a refused fix must leave the sidecar as it was"
    );

    assert_eq!(about("tasks.toml")["ok"], JsonValue::Bool(true), "{v}");
    assert!(sidecar_path(&tasks).exists());
}

#[test]
fn fix_dry_run_previews_the_crlf_refusal_without_writing() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);
    let context = context_path(&root, "feature-x");
    convert_to_crlf(&context);
    let before = fs::read(sidecar_path(&context)).unwrap();

    let v = run_doctor(&root, &["--slug", "feature-x", "--fix", "--dry-run"]);
    let fixes = v["fixes_applied"].as_array().expect("fixes must be array");
    assert_eq!(fixes.len(), 1, "{v}");
    assert_eq!(fixes[0]["ok"], JsonValue::Bool(false), "{v}");
    assert!(
        fixes[0]["action"]
            .as_str()
            .unwrap()
            .starts_with("would fail to refresh"),
        "{v}"
    );
    assert_eq!(fs::read(sidecar_path(&context)).unwrap(), before);
}

// ---------------------------------------------------------------------------
// Acceptance: a flow holding plan.toml.
// ---------------------------------------------------------------------------

const PLAN_STORE: &str = "schema_version = 1\n";

fn plan_store_path(root: &Path, slug: &str) -> PathBuf {
    root.join(".claude")
        .join("flows")
        .join(slug)
        .join("plan.toml")
}

#[test]
fn the_plan_sidecar_check_appears_only_for_a_flow_holding_plan_toml() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "planless-flow");
    seed_clean_flow(&root, "planned-flow");
    write_artifact_with_sidecar(&plan_store_path(&root, "planned-flow"), PLAN_STORE);
    seed_active_flow_registry(&root, &["planless-flow", "planned-flow"]);

    let v = run_doctor(&root, &[]);
    assert_eq!(v["ok"], JsonValue::Bool(true), "{v}");
    let scopes: Vec<&str> = v["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["name"] == "plan-sidecar")
        .filter_map(|c| c["scope"].as_str())
        .collect();
    assert_eq!(scopes, vec!["planned-flow"], "{v}");
}

#[test]
fn a_tampered_plan_store_sidecar_fails_and_is_regenerated_under_fix() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "planned-flow");
    seed_active_flow_registry(&root, &["planned-flow"]);
    let plan = plan_store_path(&root, "planned-flow");
    write_artifact_with_sidecar(&plan, PLAN_STORE);
    fs::write(
        sidecar_path(&plan),
        format!("{}  plan.toml\n", "0".repeat(64)),
    )
    .unwrap();

    let v = run_doctor(&root, &["--slug", "planned-flow"]);
    assert_eq!(v["ok"], JsonValue::Bool(false), "{v}");
    let chk = find_check(&v, "plan-sidecar", Some("planned-flow"));
    assert_eq!(chk["ok"], JsonValue::Bool(false), "{chk}");

    let fixed = run_doctor(&root, &["--slug", "planned-flow", "--fix"]);
    assert!(
        fixed["fixes_applied"].as_array().unwrap().iter().any(|f| {
            f["ok"] == JsonValue::Bool(true)
                && f["action"].as_str().unwrap_or("").contains("plan.toml")
        }),
        "{fixed}"
    );
    assert_eq!(
        run_doctor(&root, &["--slug", "planned-flow"])["ok"],
        JsonValue::Bool(true)
    );
}

// ---------------------------------------------------------------------------
// Acceptance: missing artifact reports without fixing.
// ---------------------------------------------------------------------------

/// A missing `context.toml` (e.g. half-bootstrapped flow dir) reports as a
/// failing check; doctor never creates the file even with `--fix`.
#[test]
fn missing_context_reports_without_creation_under_fix() {
    let (_g, root) = fresh_root();
    let flow_dir = root.join(".claude").join("flows").join("ghost");
    fs::create_dir_all(&flow_dir).unwrap();
    // No context.toml. Empty flow dir.

    let v = run_doctor(&root, &["--slug", "ghost", "--fix"]);
    assert_eq!(v["ok"], JsonValue::Bool(false));

    let chk = find_check(&v, "context-exists", Some("ghost"));
    assert_eq!(chk["ok"], JsonValue::Bool(false));
    let detail = chk["detail"].as_str().expect("detail must be present");
    assert!(
        detail.contains("missing"),
        "detail must surface missing reason; got: {detail}"
    );

    // Doctor must NEVER create missing artifacts (that's `plan open`'s job).
    assert!(
        !flow_dir.join("context.toml").exists(),
        "doctor --fix must NOT create missing context.toml"
    );

    // The fixes_applied list never carries a "create" action. The allowlist is
    // the whole fix vocabulary, so a name added later fails here.
    let fixes = v["fixes_applied"].as_array().unwrap();
    for f in fixes {
        let name = f["name"].as_str().unwrap_or("");
        assert!(
            matches!(
                name,
                "sidecar-refresh" | "active-prune" | "active-worktree-relative"
            ),
            "doctor must never emit a create-action fix; got: {f}"
        );
    }
}

// ---------------------------------------------------------------------------
// Acceptance: stale active-flow registry entry pruned under --fix.
// ---------------------------------------------------------------------------

/// Without `--fix`, a stale registry entry is reported but not pruned.
#[test]
fn stale_active_flow_entry_reported_without_fix() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "real");
    // Registry references both `real` AND a deleted slug `gone`.
    seed_active_flow_registry(&root, &["real", "gone"]);

    let v = run_doctor(&root, &[]);
    assert_eq!(v["ok"], JsonValue::Bool(false));

    let chk = find_check(&v, "active-flow-registry", Some("global"));
    assert_eq!(chk["ok"], JsonValue::Bool(false));
    let detail = chk["detail"].as_str().expect("detail must be present");
    assert!(
        detail.contains("gone"),
        "detail must name the stale slug; got: {detail}"
    );

    // Registry bytes unchanged — `gone` survives (no --fix).
    let raw = fs::read_to_string(root.join(".claude").join("active-flow.toml")).unwrap();
    assert!(raw.contains("\"gone\""));
}

/// `--fix` prunes the stale registry entry; `real` survives, `gone` does not.
#[test]
fn stale_active_flow_entry_pruned_under_fix() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "real");
    seed_active_flow_registry(&root, &["real", "gone"]);

    let v = run_doctor(&root, &["--fix"]);
    let fixes = v["fixes_applied"].as_array().expect("fixes must be array");
    assert!(
        fixes.iter().any(
            |f| f["name"] == JsonValue::String("active-prune".to_string())
                && f["scope"] == JsonValue::String("gone".to_string())
                && f["ok"] == JsonValue::Bool(true)
        ),
        "fixes_applied must include an active-prune entry for `gone`; got: {v}"
    );

    let raw = fs::read_to_string(root.join(".claude").join("active-flow.toml")).unwrap();
    assert!(
        !raw.contains("\"gone\""),
        "active-flow.toml must NOT contain `gone` after --fix; got:\n{raw}"
    );
    assert!(
        raw.contains("\"real\""),
        "active-flow.toml MUST still contain `real` after --fix; got:\n{raw}"
    );
}

// ---------------------------------------------------------------------------
// Machine-local worktrees in the tracked registry
// ---------------------------------------------------------------------------

/// `--fix` rewrites what resolves under the root and leaves a value from
/// another machine readable; `--dry-run` previews the same rows and writes
/// nothing.
#[test]
fn fix_rewrites_worktrees_under_the_root_and_leaves_foreign_ones() {
    let (_g, root) = fresh_root();
    for slug in ["primary", "nested", "foreign", "settled"] {
        seed_clean_flow(&root, slug);
    }
    let abs = root.canonicalize().unwrap();
    let abs = abs.to_string_lossy().replace('\\', "/");
    let foreign = if cfg!(windows) {
        "/home/someone/repo"
    } else {
        "C:/Users/someone/repo"
    };
    let registry = root.join(".claude").join("active-flow.toml");
    let row = |slug: &str, worktree: &str| {
        format!(
            "\n[[active]]\nslug = \"{slug}\"\nlast_used = \"2026-05-08T12:00:00Z\"\n\
             [active.binding]\nworktree = \"{worktree}\"\n"
        )
    };
    let body = format!(
        "schema_version = 1\n{}{}{}{}",
        row("primary", &abs),
        row("nested", &format!("{abs}/.claude/worktrees/x")),
        row("foreign", foreign),
        row("settled", "."),
    );
    write_artifact_with_sidecar(&registry, &body);

    let preview = run_doctor(&root, &["--fix", "--dry-run"]);
    let scopes = |v: &JsonValue| -> Vec<String> {
        v["fixes_applied"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|f| f["name"] == "active-worktree-relative")
            .map(|f| f["scope"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(scopes(&preview), ["primary", "nested"], "{preview}");
    assert_eq!(fs::read_to_string(&registry).unwrap(), body);
    let machine_local = |v: &JsonValue| -> Vec<String> {
        v["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(JsonValue::as_str)
            .filter(|line| line.contains("machine-local"))
            .map(str::to_string)
            .collect()
    };
    let plain = run_doctor(&root, &[]);
    let lines = machine_local(&plain);
    assert_eq!(lines.len(), 1, "{plain}");
    assert!(
        lines[0].contains("`primary` and 2 more"),
        "aggregates the three absolute rows: {plain}"
    );

    let applied = run_doctor(&root, &["--fix"]);
    assert_eq!(scopes(&applied), ["primary", "nested"], "{applied}");
    common::assert_sidecar_matches(&registry);

    let doc: toml::Value = toml::from_str(&fs::read_to_string(&registry).unwrap()).unwrap();
    let stored: Vec<&str> = doc["active"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["binding"]["worktree"].as_str().unwrap())
        .collect();
    assert_eq!(stored, [".", ".claude/worktrees/x", foreign, "."]);

    let lines = machine_local(&applied);
    assert_eq!(lines.len(), 1, "{applied}");
    assert!(
        lines[0].contains("`foreign`;"),
        "only what --fix left: {applied}"
    );

    let body = "schema_version = 1\n\n[[active]]\nslug = \"settled\"\n\
                last_used = \"2026-05-08T12:00:00Z\"\n[active.binding]\nworktree = \".\"\n";
    write_artifact_with_sidecar(&registry, body);
    let clean = run_doctor(&root, &[]);
    assert!(machine_local(&clean).is_empty(), "{clean}");
}

#[test]
fn fix_refuses_verify_integrity_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    fs::create_dir_all(root.join(".claude")).unwrap();
    let registry = root.join(".claude").join("active-flow.toml");
    let body = "schema_version = 1\n";
    fs::write(&registry, body).unwrap();

    for extra in [&[][..], &["--dry-run"][..]] {
        let out = Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", &root)
            .args([
                "--error-format",
                "json",
                "flow",
                "doctor",
                "--fix",
                "--verify-integrity",
            ])
            .args(extra)
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
        assert!(stderr.contains("validation"), "{stderr}");
    }
    assert_eq!(fs::read_to_string(&registry).unwrap(), body);
    assert!(!sidecar_path(&registry).exists());
}

// ---------------------------------------------------------------------------
// Acceptance: gitignored-`.claude` warning fires when matched.
// ---------------------------------------------------------------------------

/// `.gitignore` listing `.claude/` or `.claude` triggers a warning while the
/// `gitignore-claude` check stays `ok=true`.
#[test]
fn gitignored_claude_emits_warning() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "feature-x");
    seed_active_flow_registry(&root, &["feature-x"]);
    fs::write(root.join(".gitignore"), ".claude/\n").unwrap();

    let v = run_doctor(&root, &["--slug", "feature-x"]);
    let warnings = v["warnings"].as_array().expect("warnings must be array");
    assert!(
        warnings
            .iter()
            .any(|w| w.as_str().unwrap_or("").contains(".gitignore")),
        "warnings must include a gitignore line; got: {warnings:?}"
    );
    let chk = find_check(&v, "gitignore-claude", Some("global"));
    assert_eq!(
        chk["ok"],
        JsonValue::Bool(true),
        "gitignore-claude is a non-failing check — the warning is the actionable surface, the check entry stays ok=true so envelope.ok is not flipped"
    );

    // Plain `.claude` (no trailing slash) also matches.
    fs::write(root.join(".gitignore"), ".claude\n").unwrap();
    let v2 = run_doctor(&root, &["--slug", "feature-x"]);
    assert_eq!(
        find_check(&v2, "gitignore-claude", Some("global"))["ok"],
        JsonValue::Bool(true),
        "gitignore-claude check is non-failing"
    );
    let warnings2 = v2["warnings"].as_array().expect("warnings must be array");
    assert!(
        warnings2
            .iter()
            .any(|w| w.as_str().unwrap_or("").contains(".gitignore")),
        "plain `.claude` (no trailing slash) must still fire the warning entry"
    );

    // Comments and blank lines are NOT matches.
    fs::write(root.join(".gitignore"), "# .claude/\n\nnode_modules/\n").unwrap();
    let v3 = run_doctor(&root, &["--slug", "feature-x"]);
    let warnings3 = v3["warnings"].as_array().expect("warnings must be array");
    assert!(
        !warnings3
            .iter()
            .any(|w| w.as_str().unwrap_or("").contains(".gitignore")),
        "comments / unrelated entries must NOT fire the warning; got: {warnings3:?}"
    );
}

// ---------------------------------------------------------------------------
// Acceptance: --fix --dry-run emits plan without writing.
// ---------------------------------------------------------------------------

/// `--fix --dry-run` emits the would-be fixes plan but never touches the
/// filesystem.
#[test]
fn fix_dry_run_emits_plan_without_writing() {
    let (_g, root) = fresh_root();
    seed_clean_flow(&root, "real");
    seed_active_flow_registry(&root, &["real", "gone"]);

    // Tamper context.toml sidecar to also stage a sidecar-refresh fix.
    let context = root
        .join(".claude")
        .join("flows")
        .join("real")
        .join("context.toml");
    let pre_sidecar_bytes = fs::read(sidecar_path(&context)).unwrap();
    fs::write(
        sidecar_path(&context),
        format!(
            "{}  {}\n",
            "0".repeat(64),
            context.file_name().unwrap().to_string_lossy()
        ),
    )
    .unwrap();
    let staged_sidecar_bytes = fs::read(sidecar_path(&context)).unwrap();

    let pre_registry = fs::read_to_string(root.join(".claude").join("active-flow.toml")).unwrap();

    let v = run_doctor(&root, &["--fix", "--dry-run"]);
    assert_eq!(v["dry_run"], JsonValue::Bool(true));
    let fixes = v["fixes_applied"].as_array().expect("fixes must be array");
    assert!(
        fixes.iter().any(
            |f| f["name"] == JsonValue::String("active-prune".to_string())
                && f["action"].as_str().unwrap_or("").contains("would prune")
        ),
        "dry-run plan must include `would prune` action; got: {fixes:?}"
    );
    assert!(
        fixes.iter().any(
            |f| f["name"] == JsonValue::String("sidecar-refresh".to_string())
                && f["action"].as_str().unwrap_or("").contains("would refresh")
        ),
        "dry-run plan must include `would refresh` action; got: {fixes:?}"
    );
    assert!(
        fixes.iter().any(|f| f["action"]
            == JsonValue::String(
                "would refresh sidecar for .claude/flows/real/context.toml".to_string()
            )),
        "the planned refresh must name the file repo-relative; got: {fixes:?}"
    );

    // Filesystem unchanged: registry still has `gone`; sidecar bytes are
    // the bogus ones we staged, not the originals (we tampered) and not a
    // freshly-refreshed digest.
    assert_eq!(
        fs::read_to_string(root.join(".claude").join("active-flow.toml")).unwrap(),
        pre_registry,
        "dry-run must not mutate the registry"
    );
    assert_eq!(
        fs::read(sidecar_path(&context)).unwrap(),
        staged_sidecar_bytes,
        "dry-run must not regenerate the sidecar"
    );
    // Sanity: the staged bogus bytes aren't the originals — the tamper
    // worked, so a subsequent live --fix WOULD change them.
    assert_ne!(
        staged_sidecar_bytes, pre_sidecar_bytes,
        "test setup precondition: tamper must change sidecar bytes"
    );
}
