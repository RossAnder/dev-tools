//! `plan close` over a flow `plan open` created: its refusals, the close
//! itself, the warnings it gives and its idempotence.

use crate::common::Command;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

use crate::common;
use common::{assert_sidecar_matches, stdout_json};

const SLUG: &str = "plan-close";

const BINDING: &str = r#"schema_version = 1

[binding]
branch = "feat/retry"
scope = ["src/**"]
"#;

/// A one-milestone task store whose single row has `status` and `commit`.
fn tasks(status: &str, commit: &str) -> String {
    format!(
        r#"schema_version = 8
last_updated = 2026-11-05

[[specs]]
ref = "add-guard"
outcome = "the guard holds"
accept = [{{ behaviour = "a retry waits", check = "cargo test retry", kind = "forward", positive = "", writes_build = false }}]
executor = "lite"

[[milestones]]
id = "A"
rationale = "the store"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""

[[items]]
id = 1
ref = "add-guard"
title = "Add guard"
effort = "S"
status = "{status}"
commit = "{commit}"
milestone = "A"
files = ["src/a.rs"]
"#
    )
}

const FINDINGS: &str = r#"schema_version = 3

[[findings]]
id = "F1"
status = "open"

[[findings]]
id = "F2"
status = "fixed"

[[findings]]
id = "F3"
status = "scheduled"
"#;

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Flow {
    fn open(plan: Option<&str>, tasks: &str) -> Self {
        let (dir, root) = common::sandbox();
        let flow = Self { _dir: dir, root };
        flow.tomlctl(&["plan", "open", "--slug", SLUG])
            .assert()
            .success();
        match plan {
            Some(text) => flow.write("plan.toml", text),
            None => {
                let _ = fs::remove_file(flow.path("plan.toml"));
            }
        }
        flow.write("tasks.toml", tasks);
        flow.tomlctl(&["flow", "active", "add", "--slug", SLUG])
            .assert()
            .success();
        flow
    }

    fn done() -> Self {
        Self::open(Some(BINDING), &tasks("done", "abc1234"))
    }

    fn tomlctl(&self, args: &[&str]) -> Command {
        let mut cmd = Command::cargo_bin("tomlctl").expect("the binary builds");
        cmd.env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args(["--error-format", "json"])
            .args(args)
            .write_stdin("");
        cmd
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root
            .join(".claude")
            .join("flows")
            .join(SLUG)
            .join(name)
    }

    fn write(&self, name: &str, text: &str) {
        fs::write(self.path(name), text).expect("writable");
    }

    fn registry(&self) -> PathBuf {
        self.root.join(".claude").join("active-flow.toml")
    }

    fn close(&self) -> Value {
        let assert = self
            .tomlctl(&["plan", "close", "--slug", SLUG])
            .assert()
            .success();
        stdout_json(&assert)
    }

    /// The refusal's message, having checked it left the flow's context alone.
    fn refused(&self) -> String {
        let before = fs::read(self.path("context.toml")).expect("readable");
        let assert = self
            .tomlctl(&["plan", "close", "--slug", SLUG])
            .assert()
            .failure();
        assert_eq!(
            fs::read(self.path("context.toml")).expect("readable"),
            before,
            "a refusal must write nothing"
        );
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        let error = common::parse_json_error_envelope(&stderr);
        error["message"].as_str().unwrap_or_default().to_string()
    }

    fn context(&self) -> toml::Value {
        toml::from_str(&fs::read_to_string(self.path("context.toml")).expect("readable"))
            .expect("valid TOML")
    }
}

#[test]
fn a_flow_without_plan_toml_is_refused() {
    let flow = Flow::open(None, &tasks("done", "abc1234"));
    assert!(flow.refused().contains("no plan.toml"));
}

#[test]
fn a_milestone_with_a_row_not_done_is_refused_by_name() {
    let flow = Flow::open(Some(BINDING), &tasks("pending", ""));
    let message = flow.refused();
    assert!(message.contains("milestone `A`"), "{message}");
    assert!(message.contains("1 rows not done"), "{message}");
}

#[test]
fn a_dropped_milestone_does_not_hold_the_close() {
    let deferred = "\n[[milestones]]\nid = \"B\"\nrationale = \"later\"\ngates = []\n\
                    elaboration = \"deferred\"\ndefer_reason = \"waits on A\"\n";
    let flow = Flow::open(
        Some(BINDING),
        &format!("{}{deferred}", tasks("done", "abc1234")),
    );
    assert!(flow.refused().contains("milestone `B`"));

    flow.tomlctl(&[
        "plan",
        "milestone",
        "drop",
        "--slug",
        SLUG,
        "--id",
        "B",
        "--reason",
        "not wanted",
    ])
    .assert()
    .success();
    assert_eq!(flow.close()["status"], "complete");
}

#[test]
fn a_done_row_without_a_commit_stamp_is_refused() {
    let flow = Flow::open(Some(BINDING), &tasks("done", ""));
    let message = flow.refused();
    assert!(message.contains("milestone `A`"), "{message}");
    assert!(message.contains("unstamped"), "{message}");
}

#[test]
fn a_finished_flow_closes_and_leaves_the_registry() {
    let flow = Flow::done();
    let registry = fs::read_to_string(flow.registry()).expect("the flow is registered");
    assert!(registry.contains(SLUG), "{registry}");

    let envelope = flow.close();

    assert_eq!(envelope["ok"], true);
    assert_eq!(envelope["status"], "complete");
    assert_eq!(envelope["already_closed"], false);
    assert_eq!(envelope["deregistered"], true);
    assert_eq!(envelope["warnings"], serde_json::json!([]));
    assert_eq!(flow.context()["status"].as_str(), Some("complete"));
    let registry = fs::read_to_string(flow.registry()).expect("readable");
    assert!(!registry.contains(SLUG), "{registry}");
    assert_sidecar_matches(&flow.path("context.toml"));
    assert_sidecar_matches(&flow.registry());
}

#[test]
fn open_findings_and_backlog_claims_warn_and_still_close() {
    let flow = Flow::done();
    flow.write(tomlctl::layout::REVIEW_STORE_FILE, FINDINGS);
    fs::write(
        flow.root.join(".claude").join("backlog.toml"),
        format!(
            "schema_version = 1\nlast_updated = 2026-08-01\n\n[[backlog]]\n\
             id = \"B-0be00001\"\nkind = \"bug\"\nsummary = \"claimed\"\narea = \"\"\n\
             status = \"promoted\"\ncreated = 2026-08-01\nlast_seen = 2026-08-01\n\
             seen_count = 1\npromoted = 2026-08-02\npromoted_to = {SLUG:?}\n"
        ),
    )
    .expect("writable");

    let envelope = flow.close();

    assert_eq!(envelope["ok"], true);
    assert_eq!(flow.context()["status"].as_str(), Some("complete"));
    let warnings = envelope["warnings"].as_array().expect("warnings array");
    let find = |kind: &str, status_key: &str, status: &str| {
        warnings
            .iter()
            .find(|w| w["kind"] == kind && w[status_key] == status)
            .unwrap_or_else(|| panic!("no {kind} {status} warning in {warnings:?}"))
    };
    assert_eq!(find("findings", "status", "open")["ids"][0], "F1");
    assert_eq!(find("findings", "status", "scheduled")["ids"][0], "F3");
    assert_eq!(
        find("backlog", "bucket", "unlinked")["ids"][0],
        "B-0be00001"
    );
    assert_eq!(warnings.len(), 3, "{warnings:?}");
}

#[test]
fn a_second_close_reports_already_closed_and_succeeds() {
    let flow = Flow::done();
    flow.close();

    let again = flow.close();

    assert_eq!(again["ok"], true);
    assert_eq!(again["already_closed"], true);
    assert_eq!(again["deregistered"], false);
    assert_eq!(again["status"], "complete");
}
