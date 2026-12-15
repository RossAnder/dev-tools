//! The tasks group carries no markdown-plan verb: `import-plan`, `render`,
//! `batches`, `train` and `check --plan` are usage errors on any flow.

use crate::common::Command;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{stage_tasks_flow, stamp_layout};

const SLUG: &str = "open-flow";
const PLAN_REL: &str = "docs/plans/open-flow.md";
const STORE: &str = "schema_version = 8\nlast_updated = 2026-09-07\n";

fn stage() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().canonicalize().expect("canonical root");
    stamp_layout(&root);
    let store = stage_tasks_flow(&root, SLUG, PLAN_REL, Some(STORE));
    fs::write(store.parent().expect("flow dir").join("plan.toml"), "").expect("plan.toml");
    (dir, root)
}

fn run(root: &Path, args: &[&str]) -> assert_cmd::assert::Assert {
    Command::cargo_bin("tomlctl")
        .expect("the binary builds")
        .env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .args(["tasks"])
        .args(args)
        .args(["--slug", SLUG])
        .write_stdin("")
        .assert()
}

#[test]
fn the_markdown_plan_verbs_are_unknown_subcommands() {
    let (_dir, root) = stage();
    for verb in ["import-plan", "render", "batches", "train"] {
        let assert = run(&root, &[verb]).code(2);
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(
            stderr.contains("unrecognized subcommand"),
            "{verb}: {stderr}"
        );
    }
}

#[test]
fn check_takes_no_plan_flag() {
    let (_dir, root) = stage();
    let assert = run(&root, &["check", "--plan"]).code(2);
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert!(stderr.contains("--plan"), "{stderr}");
    run(&root, &["check"]).success();
}
