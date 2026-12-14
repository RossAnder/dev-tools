//! Black-box coverage for `tomlctl sweep`.
//!
//! Every case runs the real binary over a sandbox repo, so the patterns use
//! the `(?-u:…)` ASCII forms: they are the fast forms, and a test build
//! unifies a wider regex feature set than the shipped binary compiles.
//! Files are written, never committed — the enumeration lists untracked
//! files too.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{cli, git_available, parse_json_error_envelope, sandbox};

const PATTERN: &str = r"(?-u:\bneedle\b)";

fn write(root: &Path, rel: &str, bytes: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// `src/a.rs` carries `needle` on line 2, `src/b.rs` on line 3.
fn seed_sources(root: &Path) {
    write(root, "src/a.rs", "fn other() {}\nfn needle() {}\n");
    write(root, "src/b.rs", "fn x() {}\n\nneedle();\n");
}

fn run_json(root: &Path, args: &[&str]) -> Value {
    let out = cli(root).args(args).write_stdin("").assert().success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!(
            "`{}` stdout must be JSON: {e}; got: {stdout}",
            args.join(" ")
        )
    })
}

#[test]
fn sweep_reports_each_site_once_with_full_coverage() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    seed_sources(&root);

    let out = run_json(&root, &["sweep", "-e", PATTERN]);

    assert_eq!(
        out["hits"],
        json!([
            { "file": "src/a.rs", "line": 2, "pattern": 0 },
            { "file": "src/b.rs", "line": 3, "pattern": 0 },
        ]),
        "{out}"
    );
    assert_eq!(
        out["skipped"],
        json!({ "binary": 0, "oversize": 0, "unreadable": 0, "unenumerated": 0 })
    );
    assert_eq!(out["truncated"], json!(false));
    assert_eq!(out["coverage_complete"], json!(true));
}

/// A store under `.claude/` quotes the pattern verbatim; the default
/// excludes keep it from surfacing as a site.
#[test]
fn sweep_never_reports_a_site_under_the_claude_dir() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    seed_sources(&root);
    write(
        &root,
        ".claude/review-ledger.toml",
        "schema_version = 1\n\n[[items]]\nid = \"R1\"\nsymbol = \"needle\"\n",
    );

    let out = run_json(&root, &["sweep", "-e", PATTERN]);

    assert_eq!(
        out["hits"],
        json!([
            { "file": "src/a.rs", "line": 2, "pattern": 0 },
            { "file": "src/b.rs", "line": 3, "pattern": 0 },
        ]),
        "{out}"
    );
}

/// The image carries no NUL and a matching line, so only its extension
/// keeps it out of the hits.
#[test]
fn sweep_skips_a_binary_extension_as_binary() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    seed_sources(&root);
    write(&root, "assets/logo.png", "needle\n");

    let out = run_json(&root, &["sweep", "-e", PATTERN]);

    assert_eq!(
        out["hits"],
        json!([
            { "file": "src/a.rs", "line": 2, "pattern": 0 },
            { "file": "src/b.rs", "line": 3, "pattern": 0 },
        ]),
        "{out}"
    );
    assert_eq!(
        out["skipped"],
        json!({ "binary": 1, "oversize": 0, "unreadable": 0, "unenumerated": 0 })
    );
    assert_eq!(out["coverage_complete"], json!(false));
}

#[test]
fn sweep_outside_a_repo_is_a_tagged_error() {
    if !git_available() {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    write(&root, "src/a.rs", "needle\n");

    let out = cli(&root)
        .args(["--error-format", "json", "sweep", "-e", PATTERN])
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    let err = parse_json_error_envelope(&stderr);

    assert_eq!(err["kind"], json!("other"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(
        message.starts_with("git ls-files failed"),
        "message must name the enumeration step, got: {message}"
    );
}
