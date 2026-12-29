//! `plan check` over flows seeded directly on disk, starting from one that
//! raises nothing, so each case's mutation is the only reason for its class.

use crate::common::Command;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

use crate::common;
use common::{hex_digest, stage_tasks_flow, stamp_layout};

const SLUG: &str = "plan-check";

const BRIEF: &str = "## Intent\nStop the retry storm.\n\n## Non-goals\nNo new helper.\n\n\
                     ## Scope budget\nTwo files.\n\n## Success criteria\n- S1: A retry waits.\n\n\
                     ## Background\n\n## Unknowns\n";

const DESIGN: &str = "# Store\n\n## Locking\nOuter first.\n\n## Sidecars\nLater.\n";

const PLAN: &str = r#"schema_version = 1

[[decision]]
id = "D1"
decision = "Use the helper."
provenance = "agent-assumed"
door = "two-way"
binds = ["1", "src/a.rs"]

[[contract]]
id = "C1"
kind = "invariant"
claim = "Both sides agree."
check = "cargo test join"
tasks = [1]
"#;

const TASKS: &str = r#"schema_version = 8
last_updated = 2026-11-05

[[specs]]
ref = "add-guard"
outcome = "the guard holds"
accept = [{ behaviour = "a retry waits", check = "cargo test retry", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } }]
means = [{ text = "use the helper", binding = "required", detail = "it exists" }]
design = ["design/store.md#locking"]

[[milestones]]
id = "A"
rationale = "the store"
serves = ["S1"]
gates = ["cargo nextest run --no-fail-fast"]
elaboration = "upfront"
defer_reason = ""

[[items]]
id = 1
ref = "add-guard"
title = "Add guard"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/a.rs"]
"#;

const PROBE: &str = r#", probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" }"#;

/// Fails on a needle the base fixture lacks, or a mutation that stopped applying
/// would leave its case passing against the clean fixture.
fn swap(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "the fixture has no `{from}`");
    text.replace(from, to)
}

fn approval(digest: &str, commit: &str) -> String {
    format!(
        "\n[[approval]]\ncommit = \"{commit}\"\nat = 2026-11-05T12:00:00Z\n\
         brief_sha256 = \"{digest}\"\nby = \"user\"\nreview = \"ran\"\n"
    )
}

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
    flow: PathBuf,
    authored: PathBuf,
}

impl Flow {
    fn seeded(tasks: &str, plan: &str, brief: &[u8]) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir
            .path()
            .canonicalize()
            .expect("canonical root")
            .join("repo");
        let store = stage_tasks_flow(&root, SLUG, "docs/flows/plan-check/brief.md", Some(tasks));
        stamp_layout(&root);
        let flow = store.parent().expect("flow dir").to_path_buf();
        fs::write(flow.join("plan.toml"), plan).expect("plan.toml");
        let authored = root.join("docs").join("flows").join(SLUG);
        fs::create_dir_all(authored.join("design")).expect("design dir");
        fs::write(authored.join("brief.md"), brief).expect("brief.md");
        fs::write(authored.join("design").join("store.md"), DESIGN).expect("design doc");
        Self {
            _dir: dir,
            root,
            flow,
            authored,
        }
    }

    fn with_tasks(tasks: &str) -> Self {
        Self::seeded(tasks, PLAN, BRIEF.as_bytes())
    }

    fn with_plan(plan: &str) -> Self {
        Self::seeded(TASKS, plan, BRIEF.as_bytes())
    }

    fn with_brief(brief: &str) -> Self {
        Self::seeded(TASKS, PLAN, brief.as_bytes())
    }

    fn run(&self) -> (Option<i32>, Value) {
        self.run_with(&[])
    }

    fn run_with(&self, extra: &[&str]) -> (Option<i32>, Value) {
        let output = Command::cargo_bin("tomlctl")
            .expect("the binary builds")
            .env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .args(["plan", "check", "--slug", SLUG])
            .args(extra)
            .write_stdin("")
            .output()
            .expect("the binary runs");
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let report = serde_json::from_str(&stdout).unwrap_or_else(|e| {
            panic!("expected a report: {e}; stdout: {stdout}; stderr: {stderr}")
        });
        (output.status.code(), report)
    }

    /// The sections `plan view --for digest` names as empty.
    fn empty_sections(&self) -> Value {
        let output = Command::cargo_bin("tomlctl")
            .expect("the binary builds")
            .env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .args(["plan", "view", "--slug", SLUG, "--for", "digest"])
            .write_stdin("")
            .assert()
            .success();
        let digest: Value =
            serde_json::from_slice(&output.get_output().stdout).expect("a JSON digest");
        digest["stage_inputs"]["brief"]["empty_sections"].clone()
    }

    /// `(class, severity)` per finding.
    fn classes(&self) -> Vec<(String, String)> {
        let (_, report) = self.run();
        report["findings"]
            .as_array()
            .expect("a findings array")
            .iter()
            .map(|finding| {
                (
                    finding["class"].as_str().expect("a class").to_string(),
                    finding["severity"]
                        .as_str()
                        .expect("a severity")
                        .to_string(),
                )
            })
            .collect()
    }

    fn class_names(&self) -> Vec<String> {
        self.classes().into_iter().map(|(class, _)| class).collect()
    }
}

fn only(class: &str, severity: &str) -> Vec<(String, String)> {
    vec![(class.to_string(), severity.to_string())]
}

fn assert_reports_error(flow: &Flow, class: &str) {
    assert_eq!(flow.classes(), only(class, "error"));
    let (code, report) = flow.run();
    assert_eq!(code, Some(1), "{report}");
    assert_eq!(report["ok"], false, "{report}");
}

fn assert_reports_warning(flow: &Flow, class: &str) {
    assert_eq!(flow.classes(), only(class, "warning"));
    let (code, report) = flow.run();
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["ok"], true, "{report}");
}

fn assert_clean(flow: &Flow) {
    let (code, report) = flow.run();
    assert_eq!(report["findings"], serde_json::json!([]), "{report}");
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["ok"], true, "{report}");
}

#[test]
fn a_complete_plan_reports_nothing_and_exits_zero() {
    assert_clean(&Flow::with_tasks(TASKS));
}

#[test]
fn the_task_store_engine_runs_too() {
    let tasks = format!("{TASKS}needs = [99]\n");
    let flow = Flow::with_tasks(&tasks);
    assert_reports_error(&flow, "dag/dangling-ref");
}

#[test]
fn a_linked_backlog_item_is_checked_too() {
    let tasks = swap(
        TASKS,
        "[[specs]]",
        "[[backlog_links]]\nref = \"add-guard\"\ncloses = [\"B-m1ss1ng1\"]\nrefs = []\n\n[[specs]]",
    );
    let flow = Flow::with_tasks(&tasks);
    assert_reports_error(&flow, "backlog/unknown-id");
}

#[test]
fn a_flow_with_no_plan_store_is_refused() {
    let flow = Flow::with_tasks(TASKS);
    fs::remove_file(flow.flow.join("plan.toml")).expect("removed");
    Command::cargo_bin("tomlctl")
        .expect("the binary builds")
        .env("TOMLCTL_ROOT", &flow.root)
        .args(["plan", "check", "--slug", SLUG])
        .write_stdin("")
        .assert()
        .failure();
}

#[test]
fn a_missing_brief_is_reported_alone() {
    let flow = Flow::with_tasks(TASKS);
    fs::remove_file(flow.authored.join("brief.md")).expect("removed");
    assert_reports_error(&flow, "plan/brief-missing");
}

#[cfg(unix)]
#[test]
fn a_brief_link_leaving_the_authored_directory_is_missing() {
    let flow = Flow::with_tasks(TASKS);
    let brief = flow.authored.join("brief.md");
    let beside = flow.root.join("elsewhere.md");
    fs::rename(&brief, &beside).expect("moved");
    std::os::unix::fs::symlink(&beside, &brief).expect("link");
    assert_reports_error(&flow, "plan/brief-missing");
}

#[cfg(unix)]
#[test]
fn a_brief_under_an_authored_directory_linked_elsewhere_is_missing() {
    let flow = Flow::with_tasks(TASKS);
    let moved = flow.root.join("elsewhere");
    fs::rename(&flow.authored, &moved).expect("moved");
    std::os::unix::fs::symlink(&moved, &flow.authored).expect("link");
    let classes = flow.class_names();
    assert!(
        classes.contains(&"plan/brief-missing".to_string()),
        "{classes:?}"
    );
}

#[cfg(unix)]
#[test]
fn a_brief_link_staying_in_the_authored_directory_reads() {
    let flow = Flow::with_tasks(TASKS);
    let brief = flow.authored.join("brief.md");
    fs::rename(&brief, flow.authored.join("kept.md")).expect("moved");
    std::os::unix::fs::symlink("kept.md", &brief).expect("link");
    assert_clean(&flow);
}

#[test]
fn each_required_section_is_needed_and_the_others_are_not() {
    for (body, heading) in [
        ("Stop the retry storm.", "## Intent"),
        ("No new helper.", "## Non-goals"),
        ("Two files.", "## Scope budget"),
        ("- S1: A retry waits.", "## Success criteria"),
    ] {
        let emptied = Flow::with_brief(&swap(BRIEF, body, ""));
        assert_reports_error(&emptied, "plan/brief-section-empty");
        let (_, report) = emptied.run();
        let title = heading.trim_start_matches("## ");
        assert!(
            report["findings"][0]["detail"]
                .as_str()
                .is_some_and(|detail| detail.contains(title)),
            "{report}"
        );

        let placeholder = Flow::with_brief(&swap(BRIEF, body, "<!-- fill this in -->"));
        assert_reports_error(&placeholder, "plan/brief-section-empty");

        let absent = Flow::with_brief(&swap(BRIEF, heading, "## Renamed"));
        assert_reports_error(&absent, "plan/brief-section-empty");
    }
}

#[test]
fn a_request_section_is_reported_only_when_its_heading_stands_empty() {
    let older = Flow::with_brief(BRIEF);
    assert_clean(&older);
    assert_eq!(older.empty_sections(), serde_json::json!([]));

    let filled = Flow::with_brief(&format!("## Request\nAdd a retry.\n\n{BRIEF}"));
    assert_clean(&filled);
    assert_eq!(filled.empty_sections(), serde_json::json!([]));

    let empty = Flow::with_brief(&format!("## Request\n\n{BRIEF}"));
    assert_reports_error(&empty, "plan/brief-section-empty");
    assert_eq!(empty.empty_sections(), serde_json::json!(["Request"]));
}

#[test]
fn a_heading_in_the_users_request_opens_no_section() {
    let asked =
        |request: &str, brief: &str| Flow::with_brief(&format!("## Request\n{request}\n\n{brief}"));
    assert_clean(&asked("## Goals\nAdd a retry.", BRIEF));

    let own = "## Intent\nLess load.\n\n## Success criteria\nIt is quick.";
    assert_clean(&asked(own, BRIEF));

    let unfilled = asked(own, &swap(BRIEF, "- S1: A retry waits.", ""));
    assert_reports_error(&unfilled, "plan/brief-section-empty");
    assert_eq!(
        unfilled.empty_sections(),
        serde_json::json!(["Success criteria"])
    );
}

#[test]
fn a_deeper_intent_heading_after_the_request_empties_no_section() {
    let nested = swap(
        BRIEF,
        "## Background\n",
        "## Background\n\n### Intent\nAn older aim.\n",
    );
    let flow = Flow::with_brief(&format!("## Request\nAdd a retry.\n\n{nested}"));
    assert_clean(&flow);
    assert_eq!(flow.empty_sections(), serde_json::json!([]));
}

#[test]
fn a_section_filled_under_another_heading_level_counts() {
    let brief = BRIEF.replace("## ", "# ");
    assert_clean(&Flow::with_brief(&brief));
}

/// The stamp is computed here rather than through the binary, so a digest that
/// went back to hashing raw bytes disagrees with it on the CRLF copy.
#[test]
fn line_endings_alone_are_no_change_to_an_approved_brief_but_an_edit_is() {
    let approved = format!(
        "{PLAN}{}",
        approval(&hex_digest(BRIEF.as_bytes()), "abc1234")
    );

    assert_clean(&Flow::seeded(TASKS, &approved, BRIEF.as_bytes()));

    let crlf = BRIEF.replace('\n', "\r\n");
    assert_clean(&Flow::seeded(TASKS, &approved, crlf.as_bytes()));

    let edited = swap(BRIEF, "Stop the retry storm.", "Start the retry storm.");
    let flow = Flow::seeded(TASKS, &approved, edited.as_bytes());
    assert_reports_error(&flow, "plan/brief-changed");

    let edited_crlf = edited.replace('\n', "\r\n");
    let flow = Flow::seeded(TASKS, &approved, edited_crlf.as_bytes());
    assert_reports_error(&flow, "plan/brief-changed");
}

#[test]
fn only_the_newest_approval_stamp_is_in_force() {
    let edited = swap(BRIEF, "Stop the retry storm.", "Start the retry storm.");
    let old = approval(&hex_digest(BRIEF.as_bytes()), "abc1234");
    let new = approval(&hex_digest(edited.as_bytes()), "def5678");

    let amended = format!("{PLAN}{old}{new}");
    assert_clean(&Flow::seeded(TASKS, &amended, edited.as_bytes()));

    let reverted = Flow::seeded(TASKS, &amended, BRIEF.as_bytes());
    assert_reports_error(&reverted, "plan/brief-changed");
}

#[test]
fn a_citation_that_resolves_to_no_section_is_a_dead_anchor() {
    for citation in [
        "design/store.md#unlocking",
        "design/missing.md#locking",
        "design/store.md",
        "design/../brief.md#intent",
        "brief.md#intent",
    ] {
        let tasks = swap(TASKS, "design/store.md#locking", citation);
        assert_reports_error(&Flow::with_tasks(&tasks), "plan/design-anchor-dead");
    }
}

#[test]
fn a_design_citation_reads_the_authored_directory_and_not_the_flow_directory() {
    let flow = Flow::with_tasks(TASKS);
    assert_clean(&flow);
    let design = flow.authored.join("design");
    fs::create_dir_all(flow.flow.join("design")).expect("design dir");
    fs::rename(
        design.join("store.md"),
        flow.flow.join("design").join("store.md"),
    )
    .expect("moved");
    assert_reports_error(&flow, "plan/design-anchor-dead");
}

#[test]
fn a_citation_climbing_out_of_the_authored_design_directory_is_dead() {
    let tasks = swap(
        TASKS,
        "design/store.md#locking",
        "design/../../other/design/store.md#locking",
    );
    let flow = Flow::with_tasks(&tasks);
    let other = flow.root.join("docs").join("flows").join("other");
    fs::create_dir_all(other.join("design")).expect("design dir");
    fs::write(other.join("design").join("store.md"), DESIGN).expect("design doc");
    assert_reports_error(&flow, "plan/design-anchor-dead");

    let tasks = swap(TASKS, "design/store.md#locking", "store.md#locking");
    let flow = Flow::with_tasks(&tasks);
    fs::write(flow.authored.join("store.md"), DESIGN).expect("beside the design directory");
    assert_reports_error(&flow, "plan/design-anchor-dead");
}

#[cfg(unix)]
#[test]
fn a_design_link_leaving_the_authored_design_directory_is_dead() {
    let flow = Flow::with_tasks(TASKS);
    let design = flow.authored.join("design");
    let beside = flow.authored.join("store.md");
    fs::rename(design.join("store.md"), &beside).expect("moved");
    std::os::unix::fs::symlink(&beside, design.join("store.md")).expect("link");
    assert_reports_error(&flow, "plan/design-anchor-dead");
}

#[cfg(unix)]
#[test]
fn a_design_directory_linked_elsewhere_is_dead() {
    let flow = Flow::with_tasks(TASKS);
    let design = flow.authored.join("design");
    let moved = flow.authored.join("elsewhere");
    fs::rename(&design, &moved).expect("moved");
    std::os::unix::fs::symlink(&moved, &design).expect("link");
    assert_reports_error(&flow, "plan/design-anchor-dead");
}

#[test]
fn a_contract_with_no_check_is_an_error() {
    let plan = swap(PLAN, "check = \"cargo test join\"", "check = \"  \"");
    assert_reports_error(&Flow::with_plan(&plan), "plan/contract-no-check");
}

#[test]
fn a_contract_naming_an_absent_task_is_an_error() {
    let plan = swap(PLAN, "tasks = [1]", "tasks = [1, 7]");
    let flow = Flow::with_plan(&plan);
    assert_reports_error(&flow, "plan/contract-task-unknown");
    let (_, report) = flow.run();
    assert_eq!(report["findings"][0]["ids"], serde_json::json!([7]));
}

#[test]
fn a_handover_naming_an_absent_task_is_an_error() {
    let handover = |task: u32| {
        format!(
            "{PLAN}\n{}source_task = {task}\ndone = false\n",
            HANDOVER_HEAD
        )
    };
    assert_clean(&Flow::with_plan(&handover(1)));

    let flow = Flow::with_plan(&handover(7));
    assert_reports_error(&flow, "plan/handover-task-unknown");
    let (_, report) = flow.run();
    assert_eq!(report["findings"][0]["ids"], serde_json::json!([7]));
}

#[test]
fn a_done_handover_may_name_an_absent_task() {
    let plan = format!("{PLAN}\n{HANDOVER_HEAD}source_task = 7\ndone = true\n");
    assert_clean(&Flow::with_plan(&plan));
}

const HANDOVER_HEAD: &str = "[[handover]]\nid = \"H1\"\nreason = \"restart\"\n\
    action = \"Restart the session.\"\nwhen = \"after merge\"\n\
    done_when = \"the new tools are listed\"\n";

fn incomplete_detail(flow: &Flow) -> String {
    let (_, report) = flow.run();
    report["findings"][0]["detail"]
        .as_str()
        .expect("a detail")
        .to_string()
}

#[test]
fn an_undone_handover_missing_when_is_incomplete() {
    let plan = format!(
        "{PLAN}\n[[handover]]\nid = \"H1\"\nreason = \"restart\"\n\
         action = \"Restart the session.\"\ndone_when = \"the new tools are listed\"\n\
         source_task = 1\ndone = false\n"
    );
    let flow = Flow::with_plan(&plan);
    assert_reports_error(&flow, "plan/handover-incomplete");
    let detail = incomplete_detail(&flow);
    assert!(
        detail.contains("when") && !detail.contains("action"),
        "{detail}"
    );
}

#[test]
fn an_undone_handover_missing_every_field_names_all_four() {
    let plan = format!("{PLAN}\n[[handover]]\nid = \"H1\"\nsource_task = 1\ndone = false\n");
    let flow = Flow::with_plan(&plan);
    assert_reports_error(&flow, "plan/handover-incomplete");
    let detail = incomplete_detail(&flow);
    for key in ["reason", "action", "when", "done_when"] {
        assert!(detail.contains(key), "{detail}");
    }
}

#[test]
fn a_done_handover_missing_fields_reports_nothing() {
    let plan = format!("{PLAN}\n[[handover]]\nid = \"H1\"\nsource_task = 1\ndone = true\n");
    assert_clean(&Flow::with_plan(&plan));
}

#[test]
fn a_premise_after_an_absent_task_is_an_error() {
    let premise = |at: &str| {
        swap(
            TASKS,
            "design = [",
            &format!(
                "premises = [{{ claim = \"c\", check = \"true\", at = \"{at}\" }}]\ndesign = ["
            ),
        )
    };
    assert_clean(&Flow::with_tasks(&premise("base")));
    assert_clean(&Flow::with_tasks(&premise("after:1")));

    let flow = Flow::with_tasks(&premise("after:7"));
    assert_reports_error(&flow, "plan/premise-task-unknown");
    let (_, report) = flow.run();
    assert_eq!(report["findings"][0]["ids"], serde_json::json!([7]));

    for at in ["after:01", "after:x", "after:"] {
        let flow = Flow::with_tasks(&premise(at));
        assert_reports_error(&flow, "plan/premise-task-unknown");
        let (_, report) = flow.run();
        assert_eq!(report["findings"][0]["ids"], serde_json::json!([]));
    }
}

#[test]
fn a_row_and_a_bind_naming_one_path_differently_agree() {
    let tasks = swap(
        TASKS,
        r#"files = ["src/a.rs"]"#,
        r#"files = ["./src\\a.rs"]"#,
    );
    assert_clean(&Flow::seeded(&tasks, PLAN, BRIEF.as_bytes()));
}

#[test]
fn a_bind_must_name_a_row_a_claimed_path_or_a_path_under_the_root() {
    let binds = |list: &str| {
        swap(
            PLAN,
            r#"binds = ["1", "src/a.rs"]"#,
            &format!("binds = [{list}]"),
        )
    };

    for unknown in [
        r#""7""#,
        r#""99999999999""#,
        r#""src/missing.rs""#,
        r#""""#,
        r#""../outside.txt""#,
    ] {
        let flow = Flow::with_plan(&binds(unknown));
        fs::write(flow.root.join("../outside.txt"), "exists").expect("outside file");
        assert_reports_error(&flow, "plan/decision-bind-unknown");
    }

    let flow = Flow::with_plan(&binds(r#""docs/on-disk.md", "./src/a.rs", "src\\a.rs""#));
    fs::create_dir_all(flow.root.join("docs")).expect("docs");
    fs::write(flow.root.join("docs/on-disk.md"), "exists").expect("doc");
    assert_clean(&flow);
}

#[test]
fn an_all_digit_bind_names_a_task_even_when_a_file_has_that_name() {
    let plan = swap(PLAN, r#"binds = ["1", "src/a.rs"]"#, r#"binds = ["7"]"#);
    let flow = Flow::with_plan(&plan);
    fs::write(flow.root.join("7"), "a file").expect("file");
    assert_reports_error(&flow, "plan/decision-bind-unknown");
}

#[test]
fn a_row_with_no_spec_and_a_spec_with_no_row_are_both_errors() {
    let extra = format!(
        "{TASKS}\n[[items]]\nid = 2\nref = \"second\"\ntitle = \"Second\"\neffort = \"S\"\n\
         milestone = \"A\"\nfiles = [\"src/b.rs\"]\n"
    );
    assert_reports_error(&Flow::with_tasks(&extra), "plan/task-no-spec");

    let orphan = swap(
        TASKS,
        "[[milestones]]",
        "[[specs]]\nref = \"gone\"\noutcome = \"x\"\n\n[[milestones]]",
    );
    assert_reports_error(&Flow::with_tasks(&orphan), "plan/spec-orphan");
}

#[test]
fn a_row_with_no_files_is_an_error_until_it_is_committed() {
    // The decision binds `src/a.rs` through the row's files; bind the task alone
    // so the emptied list raises nothing else.
    let plan = swap(PLAN, r#"binds = ["1", "src/a.rs"]"#, r#"binds = ["1"]"#);
    let bare = swap(TASKS, r#"files = ["src/a.rs"]"#, "files = []");
    let flow = Flow::seeded(&bare, &plan, BRIEF.as_bytes());
    assert_reports_error(&flow, "plan/task-no-files");

    let committed = swap(
        &bare,
        "status = \"pending\"",
        "status = \"done\"\ncommit = \"abc1234\"",
    );
    assert_clean(&Flow::seeded(&committed, &plan, BRIEF.as_bytes()));
}

#[test]
fn a_spec_needs_an_outcome_and_an_accept() {
    let tasks = swap(TASKS, "outcome = \"the guard holds\"", "outcome = \" \"");
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/spec-no-outcome");

    let start = TASKS.find("accept = [").expect("the fixture has an accept");
    let end = start + TASKS[start..].find('\n').expect("a line end");
    let tasks = format!("{}accept = []{}", &TASKS[..start], &TASKS[end..]);
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/spec-no-accept");
}

#[test]
fn an_accept_with_no_check_is_an_error_only_on_an_upfront_milestone() {
    let unchecked = swap(TASKS, "check = \"cargo test retry\"", "check = \"\"");
    assert_reports_error(&Flow::with_tasks(&unchecked), "plan/accept-no-check");

    let deferred = swap(
        &swap(
            &unchecked,
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the store\"",
    );
    assert_clean(&Flow::with_tasks(&deferred));

    let unrecognised = swap(
        &unchecked,
        "elaboration = \"upfront\"",
        "elaboration = \"later\"",
    );
    assert_reports_error(&Flow::with_tasks(&unrecognised), "plan/accept-no-check");
}

#[test]
fn a_required_means_needs_its_reason_and_an_optional_one_does_not() {
    let tasks = swap(TASKS, "detail = \"it exists\"", "detail = \"\"");
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/means-required-no-reason");

    let optional = swap(&tasks, "binding = \"required\"", "binding = \"advisory\"");
    assert_clean(&Flow::with_tasks(&optional));
}

#[test]
fn a_deferred_milestone_needs_its_reason() {
    let tasks = swap(
        TASKS,
        "elaboration = \"upfront\"",
        "elaboration = \"deferred\"",
    );
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/deferred-no-reason");
}

#[test]
fn a_milestone_with_no_gate_only_warns() {
    let empty = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = []",
    );
    assert_reports_warning(&Flow::with_tasks(&empty), "plan/milestone-no-gate");

    let blank = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = [\" \"]",
    );
    assert_reports_warning(&Flow::with_tasks(&blank), "plan/milestone-no-gate");

    let start = TASKS
        .find("[[milestones]]")
        .expect("the fixture has a milestone");
    let end = TASKS.find("[[items]]").expect("the fixture has a row");
    let bare = format!(
        "{}[[milestones]]\nid = \"A\"\nrationale = \"the store\"\nserves = [\"S1\"]\n\n{}",
        &TASKS[..start],
        &TASKS[end..]
    );
    assert_reports_warning(&Flow::with_tasks(&bare), "plan/milestone-no-gate");
}

#[test]
fn any_recorded_verdict_but_healthy_is_unhealthy() {
    for verdict in [
        "vacuous",
        "unsatisfiable",
        "permanently-green",
        "broken",
        "guard-alone",
        "",
    ] {
        let tasks = swap(
            TASKS,
            "verdict = \"healthy\"",
            &format!("verdict = \"{verdict}\""),
        );
        assert_reports_error(&Flow::with_tasks(&tasks), "plan/probe-unhealthy");
    }
}

#[test]
fn a_probe_is_absent_only_on_a_checked_row_marked_as_not_writing_the_build() {
    let unprobed = swap(TASKS, PROBE, "");
    assert_reports_warning(&Flow::with_tasks(&unprobed), "plan/probe-absent");

    let writes = swap(&unprobed, "writes_build = false", "writes_build = true");
    assert_clean(&Flow::with_tasks(&writes));

    let unlabelled = swap(&unprobed, ", writes_build = false", "");
    assert_clean(&Flow::with_tasks(&unlabelled));

    let unchecked = swap(&unprobed, "check = \"cargo test retry\"", "check = \"\"");
    assert_eq!(
        Flow::with_tasks(&unchecked).class_names(),
        vec!["plan/accept-no-check".to_string()],
        "a row with no check has nothing to probe"
    );
}

#[test]
fn a_gate_owned_check_is_never_absent_a_probe() {
    let unprobed = swap(TASKS, PROBE, "");
    let gate = swap(
        &unprobed,
        "writes_build = false",
        "writes_build = false, run_by = \"gate\"",
    );
    assert_clean(&Flow::with_tasks(&gate));
}

#[test]
fn check_reports_unknown_cover() {
    let covered = |gate: &str| {
        swap(
            TASKS,
            "writes_build = false",
            &format!("writes_build = false, run_by = \"covered\", covered_by = \"{gate}\""),
        )
    };
    assert_reports_error(
        &Flow::with_tasks(&covered("cargo test other")),
        "plan/accept-cover-unknown",
    );
    assert_clean(&Flow::with_tasks(&swap(
        &covered(GATE),
        "check = \"cargo test retry\"",
        "check = \"cargo nextest run --no-fail-fast -E 'test(retry)'\"",
    )));
}

/// The base fixture's gate: a suite the runner module recognises, run to the end.
const GATE: &str = "cargo nextest run --no-fail-fast";

/// The base fixture with its gate swapped for `gates`, each written as given.
fn gated(gates: &[&str]) -> String {
    let list: Vec<String> = gates.iter().map(|gate| format!("\"{gate}\"")).collect();
    swap(
        TASKS,
        &format!("gates = [\"{GATE}\"]"),
        &format!("gates = [{}]", list.join(", ")),
    )
}

fn details(flow: &Flow, class: &str) -> Vec<String> {
    let (_, report) = flow.run();
    report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .filter(|finding| finding["class"] == class)
        .map(|finding| finding["detail"].as_str().expect("a detail").to_string())
        .collect()
}

#[test]
fn gate_stops_early_fires_on_a_suite_that_stops_at_its_first_failure() {
    let flow = Flow::with_tasks(&gated(&["cargo test"]));
    assert_reports_warning(&flow, "plan/gate-stops-early");
    assert_eq!(finding_ids(&flow, "plan/gate-stops-early"), vec![1]);
    let detail = details(&flow, "plan/gate-stops-early").join("\n");
    assert!(detail.contains("`--no-fail-fast`"), "{detail}");

    let flow = Flow::with_tasks(&gated(&["cargo nextest run --fail-fast"]));
    assert_reports_warning(&flow, "plan/gate-stops-early");
}

#[test]
fn gate_stops_early_is_quiet_for_a_run_everything_suite_or_a_cheap_tool() {
    assert_clean(&Flow::with_tasks(&gated(&[
        GATE,
        "cargo test --no-fail-fast",
    ])));
    let cheap = Flow::with_tasks(&gated(&[
        GATE,
        "cargo clippy --all-targets",
        "cargo fmt -- --check",
    ]));
    assert!(
        !cheap
            .classes()
            .iter()
            .any(|(class, _)| class == "plan/gate-stops-early"),
        "{:?}",
        cheap.classes()
    );
}

#[test]
fn gate_no_files_form_fires_on_a_cheap_gate_until_the_config_declares_one() {
    let flow = Flow::with_tasks(&gated(&[GATE, "cargo clippy --all-targets"]));
    assert_reports_warning(&flow, "plan/gate-no-files-form");
    assert_eq!(finding_ids(&flow, "plan/gate-no-files-form"), vec![1]);
    fs::write(
        flow.root.join(".claude").join("gates.toml"),
        "[[gate]]\nmatch = '^cargo clippy'\ntier = \"cheap\"\n\
         files = \"cargo clippy --all-targets\"\npaths = [\"src/**/*.rs\"]\n",
    )
    .expect("gates config");
    assert_clean(&flow);
}

#[test]
fn gate_unrecognised_fires_on_a_gate_no_module_or_entry_knows() {
    let flow = Flow::with_tasks(&gated(&[GATE, "bun run --cwd web test"]));
    assert_reports_warning(&flow, "plan/gate-unrecognised");
    assert_eq!(finding_ids(&flow, "plan/gate-unrecognised"), vec![1]);
    let detail = details(&flow, "plan/gate-unrecognised").join("\n");
    assert!(detail.contains("`bun run --cwd web test`"), "{detail}");
    assert!(detail.contains(".claude/gates.toml"), "{detail}");
}

#[test]
fn gate_unrecognised_is_quiet_once_declared_or_marked_external() {
    let flow = Flow::with_tasks(&gated(&[GATE, "bun run --cwd web test"]));
    fs::write(
        flow.root.join(".claude").join("gates.toml"),
        "[[gate]]\nmatch = '^bun run --cwd web test$'\nrunner = \"vitest\"\n",
    )
    .expect("gates config");
    assert_clean(&flow);

    let external = swap(
        &gated(&[GATE, "deploy-preview --wait"]),
        "elaboration = \"upfront\"",
        "external_gates = [\"deploy-preview --wait\"]\nelaboration = \"upfront\"",
    );
    assert_clean(&Flow::with_tasks(&external));
}

/// The base fixture with its accept entry covered by the gate and `check`
/// as that entry's command.
fn covered_check(check: &str) -> String {
    swap(
        &swap(
            TASKS,
            "writes_build = false",
            &format!("writes_build = false, run_by = \"covered\", covered_by = \"{GATE}\""),
        ),
        "check = \"cargo test retry\"",
        &format!("check = \"{check}\""),
    )
}

#[test]
fn proof_unreadable_fires_on_a_covered_check_the_runner_module_cannot_read() {
    let flow = Flow::with_tasks(&covered_check("cargo test retry"));
    assert_reports_warning(&flow, "plan/proof-unreadable");
    assert_eq!(finding_ids(&flow, "plan/proof-unreadable"), vec![1]);
    let detail = details(&flow, "plan/proof-unreadable").join("\n");
    assert!(detail.contains("`[[gate]]`"), "{detail}");
    assert!(detail.contains("gate-owned"), "{detail}");

    let piped = covered_check("cargo nextest run --no-fail-fast -E 'test(retry)' | grep PASS");
    assert_reports_warning(&Flow::with_tasks(&piped), "plan/proof-unreadable");
}

#[test]
fn proof_unreadable_is_quiet_for_the_gates_own_command() {
    assert_clean(&Flow::with_tasks(&covered_check(GATE)));
}

/// The base fixture with `links` as its milestone's `base_links`, in the
/// repository [`in_git`] makes.
fn linked(links: &[&str]) -> Option<Flow> {
    let list: Vec<String> = links.iter().map(|link| format!("\"{link}\"")).collect();
    let tasks = swap(
        TASKS,
        "elaboration = \"upfront\"",
        &format!(
            "base_links = [{}]\nelaboration = \"upfront\"",
            list.join(", ")
        ),
    );
    in_git(&tasks)
}

/// A flow over `tasks` in a git repository tracking `web/index.ts` and holding
/// an untracked `node_modules/`; none without git.
fn in_git(tasks: &str) -> Option<Flow> {
    if !common::git_available() {
        return None;
    }
    let flow = Flow::with_tasks(tasks);
    for (dir, file) in [("web", "index.ts"), ("node_modules", "pkg.js")] {
        fs::create_dir_all(flow.root.join(dir)).expect("a directory");
        fs::write(flow.root.join(dir).join(file), "x\n").expect("a file");
    }
    let git = |args: &[&str]| {
        let status = common::git_command(&flow.root)
            .args(args)
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    git(&["add", "web/index.ts"]);
    Some(flow)
}

#[test]
fn base_link_tracked_fires_on_a_link_over_tracked_files() {
    let Some(flow) = linked(&["node_modules", "web"]) else {
        return;
    };
    assert_reports_warning(&flow, "plan/base-link-tracked");
    assert_eq!(finding_ids(&flow, "plan/base-link-tracked"), vec![1]);
    let detail = details(&flow, "plan/base-link-tracked").join("\n");
    assert!(detail.contains("`web`"), "{detail}");
    assert!(detail.contains("`base_overlays`"), "{detail}");
    assert!(!detail.contains("node_modules"), "{detail}");
}

/// The base fixture with one base premise per check, in a repository that
/// ignores `node_modules/`.
fn premised(checks: &[&str]) -> Option<Flow> {
    let premises: Vec<String> = checks
        .iter()
        .map(|check| format!("{{ claim = \"c\", check = \"{check}\", at = \"base\" }}"))
        .collect();
    let flow = in_git(&swap(
        TASKS,
        "design = [",
        &format!("premises = [{}]\ndesign = [", premises.join(", ")),
    ))?;
    fs::write(flow.root.join(".gitignore"), "node_modules/\n").expect(".gitignore");
    Some(flow)
}

const UNTRACKED: &str = "plan/premise-untracked-path";

#[test]
fn a_premise_naming_a_path_the_digest_leaves_out_warns() {
    let Some(flow) = premised(&[
        "test -f web/index.ts",
        "test -f node_modules/pkg.js",
        "grep -q x .claude/flows/plan-check/tasks.toml",
        "scan --config=./node_modules/a.json",
        "grep x :/web ../out '' node_modules/b.js 2>&1",
    ]) else {
        return;
    };
    let found = details(&flow, UNTRACKED);
    let named = [
        ("premises[1]", "`node_modules/pkg.js`"),
        ("premises[2]", "`.claude/flows/plan-check/tasks.toml`"),
        ("premises[3]", "`./node_modules/a.json`"),
        ("premises[4]", "`node_modules/b.js`"),
    ];
    assert_eq!(found.len(), named.len(), "{found:?}");
    for (detail, (premise, path)) in found.iter().zip(named) {
        assert!(detail.contains("task 1"), "{detail}");
        assert!(
            detail.contains(premise) && detail.contains(path),
            "{detail}"
        );
    }
    assert_eq!(finding_ids(&flow, UNTRACKED), vec![1]);
}

#[test]
fn a_premise_naming_no_path_the_digest_leaves_out_is_clean() {
    let Some(flow) = premised(&[
        "grep -q x web/index.ts",
        "test -f web/index.ts > node_modules/log 2>/dev/null",
        "cmp web/index.ts /dev/null # node_modules/pkg.js",
        "sed -n '/^pub struct A {/,/^}/p' web/index.ts",
    ]) else {
        return;
    };
    assert_clean(&flow);
}

#[test]
fn a_premise_that_reads_an_ignored_file_through_a_redirection_is_reported() {
    let Some(flow) = premised(&[
        "grep -q x < node_modules/a.js",
        "grep -q x web/index.ts > node_modules/b.js",
    ]) else {
        return;
    };
    let found = details(&flow, UNTRACKED);
    let [read] = found.as_slice() else {
        panic!("one finding: {found:?}");
    };
    assert!(
        read.contains("premises[0]") && read.contains("`node_modules/a.js`"),
        "{read}"
    );

    let store = flow.flow.join("tasks.toml");
    let text = fs::read_to_string(&store).expect("tasks.toml");
    let done = swap(&text, "status = \"pending\"", "status = \"done\"");
    fs::write(&store, done).expect("tasks.toml");
    assert!(details(&flow, UNTRACKED).is_empty());
}

#[cfg(unix)]
#[test]
fn a_premise_path_outside_the_repository_warns_and_one_beyond_a_link_hides_no_other() {
    let Some(flow) = premised(&["test -x /usr/bin/env", "cat out/a node_modules/pkg.js"]) else {
        return;
    };
    std::os::unix::fs::symlink("web", flow.root.join("out")).expect("a link");
    let found = details(&flow, UNTRACKED);
    let [outside, ignored] = found.as_slice() else {
        panic!("two findings: {found:?}");
    };
    assert!(outside.contains("`/usr/bin/env`"), "{outside}");
    assert!(ignored.contains("`node_modules/pkg.js`"), "{ignored}");
    assert!(!ignored.contains("out/a"), "{ignored}");
}

#[cfg(unix)]
#[test]
fn a_premise_path_beyond_a_link_warns_when_the_link_is_ignored_or_leads_out() {
    let Some(flow) = premised(&[
        "grep -q x deps/i.js",
        "test -f cache/index.ts",
        "test -f shared/i.js",
        "test -f out/index.ts",
    ]) else {
        return;
    };
    let elsewhere = flow.root.parent().expect("a parent").join("elsewhere");
    fs::create_dir(&elsewhere).expect("a directory");
    let link = |target: &std::path::Path, name: &str| {
        std::os::unix::fs::symlink(target, flow.root.join(name)).expect("a link");
    };
    link(&elsewhere, "deps");
    link("web".as_ref(), "cache");
    link(&elsewhere, "shared");
    link("web".as_ref(), "out");
    fs::write(flow.root.join(".gitignore"), "deps\ncache\n").expect(".gitignore");
    let found = details(&flow, UNTRACKED);
    let named = ["`deps/i.js`", "`cache/index.ts`", "`shared/i.js`"];
    assert_eq!(found.len(), named.len(), "{found:?}");
    for (detail, path) in found.iter().zip(named) {
        assert!(detail.contains(path), "{detail}");
    }
}

#[cfg(unix)]
#[test]
fn a_premise_path_through_a_link_warns_when_the_digest_leaves_out_where_it_leads() {
    let Some(flow) = premised(&[
        "test -f mods/pkg.js",
        "test -d mods",
        "test -f web/pkg",
        "test ! -e whole/absent.js",
        "test -f twice/index.ts",
        "test -f here/node_modules/pkg.js",
        "test -f out/index.ts",
        "test -d out",
        "test -f page",
        "test -f whole/index.ts",
        "test -f loop/a",
        "test -f state/plan-check/tasks.toml",
        "test -d away",
    ]) else {
        return;
    };
    let elsewhere = flow.root.parent().expect("a parent").join("elsewhere");
    fs::create_dir(&elsewhere).expect("a directory");
    let link = |target: &std::path::Path, name: &str| {
        std::os::unix::fs::symlink(target, flow.root.join(name)).expect("a link");
    };
    link("node_modules".as_ref(), "mods");
    link("../node_modules/pkg.js".as_ref(), "web/pkg");
    link(&flow.root.join("node_modules"), "whole");
    link("cache".as_ref(), "twice");
    link("web".as_ref(), "cache");
    link(".".as_ref(), "here");
    link("web".as_ref(), "out");
    link("web/index.ts".as_ref(), "page");
    link("loop".as_ref(), "loop");
    link(".claude/flows".as_ref(), "state");
    link(&elsewhere, "away");
    fs::write(flow.root.join(".gitignore"), "node_modules/\ncache\n").expect(".gitignore");
    let found = details(&flow, UNTRACKED);
    let named = [
        "`mods/pkg.js`",
        "`mods`",
        "`web/pkg`",
        "`whole/absent.js`",
        "`twice/index.ts`",
        "`here/node_modules/pkg.js`",
        "`whole/index.ts`",
        "`state/plan-check/tasks.toml`",
        "`away`",
    ];
    assert_eq!(found.len(), named.len(), "{found:?}");
    for (detail, path) in found.iter().zip(named) {
        assert!(detail.contains(path), "{detail}");
    }
}

#[test]
fn a_premise_path_in_a_submodule_hides_no_ignored_one() {
    let Some(flow) = premised(&["test -f node_modules/pkg.js", "test -f vendor/h"]) else {
        return;
    };
    let gitlink = format!("160000,{},vendor", "1".repeat(40));
    let status = common::git_command(&flow.root)
        .args(["update-index", "--add", "--cacheinfo", &gitlink])
        .status()
        .expect("git runs");
    assert!(status.success());
    let found = details(&flow, UNTRACKED);
    let [ignored] = found.as_slice() else {
        panic!("one finding: {found:?}");
    };
    assert!(ignored.contains("`node_modules/pkg.js`"), "{ignored}");
}

#[test]
fn check_reports_an_unknown_owner_and_accepts_a_worker_building_check() {
    let worker = swap(
        TASKS,
        "writes_build = false",
        "writes_build = true, run_by = \"worker\"",
    );
    assert_clean(&Flow::with_tasks(&worker));

    let tasks = swap(
        TASKS,
        "writes_build = false",
        "writes_build = true, run_by = \"nobody\"",
    );
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/accept-owner-invalid");

    let stray = swap(
        TASKS,
        "writes_build = false",
        "writes_build = false, covered_by = \"cargo nextest run --no-fail-fast\"",
    );
    assert_reports_error(&Flow::with_tasks(&stray), "plan/accept-owner-invalid");
}

#[test]
fn a_probe_is_absent_only_on_a_pending_row() {
    let unprobed = swap(TASKS, PROBE, "");
    for status in ["in-progress", "done", "failed", "deferred", "parked"] {
        let tasks = swap(
            &unprobed,
            "status = \"pending\"",
            &format!("status = \"{status}\""),
        );
        assert_clean(&Flow::with_tasks(&tasks));
    }
}

/// `review schedule` mints a removal's `--gone` check beside the base premise
/// that is its negative control.
#[test]
fn a_gone_check_beside_its_anchor_premise_is_not_absent_a_probe() {
    let unprobed = swap(TASKS, PROBE, "");
    let gone = swap(
        &unprobed,
        "check = \"cargo test retry\"",
        "check = \"tomlctl review anchor F1 --scope t --gone\"",
    );
    assert_reports_warning(&Flow::with_tasks(&gone), "plan/probe-absent");

    let premise = |check: &str| {
        swap(
            &gone,
            "means = [",
            &format!(
                "premises = [{{ claim = \"F1's anchor holds\", check = \"{check}\", \
                 at = \"base\" }}]\nmeans = ["
            ),
        )
    };
    assert_clean(&Flow::with_tasks(&premise(
        "tomlctl review anchor F1 --scope t",
    )));
    assert_reports_warning(
        &Flow::with_tasks(&premise("tomlctl review anchor F2 --scope t")),
        "plan/probe-absent",
    );
}

/// The `[[changes]]` row an audited `tasks add-many` leaves for the fixture's row.
const ADDED: &str = "\n[[changes]]\nref = \"add-guard\"\nfield = \"*\"\nold = \"\"\n\
                     new = \"Add guard\"\nactor = \"agent\"\nreason = \"a drain fix\"\n";

#[test]
fn a_row_added_after_approval_is_not_absent_a_probe() {
    let unprobed = swap(TASKS, PROBE, "");
    let audited = swap(
        &unprobed,
        "last_updated = 2026-11-05",
        "last_updated = 2026-11-05\naudit = true",
    );
    assert_clean(&Flow::with_tasks(&format!("{audited}{ADDED}")));

    assert_reports_warning(&Flow::with_tasks(&audited), "plan/probe-absent");
    let removed = swap(ADDED, "old = \"\"", "old = \"Add guard\"");
    assert_reports_warning(
        &Flow::with_tasks(&format!("{audited}{removed}")),
        "plan/probe-absent",
    );
}

#[test]
fn a_minted_row_with_no_precedent_is_warned_until_it_starts() {
    for (entry, class) in [
        ("", "plan/spec-no-precedent"),
        ("precedent = [\"src/a.rs\"]", "plan/precedent-no-use"),
    ] {
        let audited = swap(
            &with_spec_keys(&format!("executor = \"deep\"\n{entry}")),
            "last_updated = 2026-11-05",
            "last_updated = 2026-11-05\naudit = true",
        );
        let minted = |tasks: &str| {
            Flow::seeded(
                &format!("{tasks}{ADDED}"),
                &approved_plan(),
                BRIEF.as_bytes(),
            )
        };

        let pending = minted(&audited);
        assert_reports_warning(&pending, class);
        assert_eq!(finding_ids(&pending, class), vec![1]);

        for tasks in [
            swap(&audited, "status = \"pending\"", "status = \"in-progress\""),
            swap(&audited, "status = \"pending\"", "status = \"done\""),
            format!("{audited}agent = \"plan-worker-deep\"\n"),
            deferring(&audited),
        ] {
            let classes = minted(&tasks).class_names();
            assert!(!classes.contains(&class.to_string()), "{classes:?}");
        }
        assert_clean(&Flow::seeded(&audited, &approved_plan(), BRIEF.as_bytes()));
    }
}

/// `TASKS` with `keys` added to its row's spec.
fn with_spec_keys(keys: &str) -> String {
    swap(
        TASKS,
        "outcome = \"the guard holds\"",
        &format!("outcome = \"the guard holds\"\n{keys}"),
    )
}

#[test]
fn spec_no_precedent_warns_on_a_lite_or_deep_row_that_names_none() {
    for keys in [
        "executor = \"deep\"",
        "executor = \"lite\"",
        "executor = \"deep\"\nprecedent = [\" \"]",
    ] {
        let flow = Flow::with_tasks(&with_spec_keys(keys));
        assert_reports_warning(&flow, "plan/spec-no-precedent");
        assert_eq!(finding_ids(&flow, "plan/spec-no-precedent"), vec![1]);
    }
}

#[test]
fn spec_no_precedent_is_quiet_for_any_named_precedent_and_for_a_tool_row() {
    for keys in [
        "executor = \"deep\"\nprecedent = [\"follow src/b.rs\"]",
        "executor = \"lite\"\nprecedent = [\"none found: rg -n retry src\"]",
        "executor = \"tool\"",
    ] {
        assert_clean(&Flow::with_tasks(&with_spec_keys(keys)));
    }
}

#[test]
fn spec_no_precedent_is_not_raised_for_a_deferred_milestone_or_a_row_approved_with_the_plan() {
    let unnamed = with_spec_keys("executor = \"deep\"");
    assert_clean(&Flow::with_tasks(&deferring(&unnamed)));
    assert_clean(&Flow::seeded(&unnamed, &approved_plan(), BRIEF.as_bytes()));
}

#[test]
fn spec_no_precedent_warns_on_an_approved_plan_while_an_elaborate_run_is_open() {
    let unnamed = with_spec_keys("executor = \"deep\"");
    for tasks in [&deferring(&unnamed), &unnamed] {
        let open = approved_with_run(tasks, "elaborate:A", "\"\"");
        assert_reports_warning(&open, "plan/spec-no-precedent");
        assert_eq!(finding_ids(&open, "plan/spec-no-precedent"), vec![1]);

        assert_clean(&approved_with_run(
            tasks,
            "elaborate:A",
            "2026-11-05T14:00:00Z",
        ));
        assert_clean(&approved_with_run(tasks, "elaborate:B", "\"\""));
    }
}

/// `tasks` under an approved plan holding one run of `step`.
fn approved_with_run(tasks: &str, step: &str, finished: &str) -> Flow {
    let plan = format!(
        "{}\n[[run]]\nstep = \"{step}\"\nrun_id = \"r1\"\n\
         started = 2026-11-05T13:00:00Z\nfinished = {finished}\n",
        approved_plan()
    );
    Flow::seeded(tasks, &plan, BRIEF.as_bytes())
}

#[test]
fn precedent_use_is_clean_for_a_call_a_follow_and_an_extend_of_a_held_file() {
    assert_clean(&Flow::with_tasks(&with_spec_keys(
        "executor = \"deep\"\nprecedent = [\"extend src/a.rs::retry, the loop\", \
         \"extend SRC/A.rs\", \"call src/b.rs\", \"follow `src/c.rs`\", \"none found: rg x\"]",
    )));

    let folder = swap(
        &with_spec_keys("precedent = [\"extend SRC/sub/b.rs\"]"),
        "files = [\"src/a.rs\"]",
        "files = [\"src\", \"src/a.rs\"]",
    );
    let classes = Flow::with_tasks(&folder).class_names();
    assert!(
        !classes.contains(&"plan/extend-outside-files".to_string()),
        "{classes:?}"
    );
}

#[test]
fn precedent_use_missing_warns_once_per_task_naming_each_entry() {
    let flow = Flow::with_tasks(&with_spec_keys(
        "executor = \"tool\"\nprecedent = [\"src/a.rs\", \" \", \"call src/b.rs\", \"the loop\"]",
    ));
    assert_reports_warning(&flow, "plan/precedent-no-use");
    assert_eq!(finding_ids(&flow, "plan/precedent-no-use"), vec![1]);
    let (_, report) = flow.run();
    let detail = report["findings"][0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("`src/a.rs`, `the loop`"), "{detail}");
    assert!(!detail.contains("src/b.rs"), "{detail}");
}

#[test]
fn precedent_use_extend_warns_when_the_task_does_not_hold_the_file() {
    for (entry, needle) in [
        ("extend src/b.rs::fetch", "`fetch` in `src/b.rs`"),
        ("extend src/a.rs.bak", "`src/a.rs.bak`"),
        ("extend", "names no path"),
    ] {
        let flow = Flow::with_tasks(&with_spec_keys(&format!("precedent = [\"{entry}\"]")));
        assert_reports_warning(&flow, "plan/extend-outside-files");
        assert_eq!(finding_ids(&flow, "plan/extend-outside-files"), vec![1]);
        let (_, report) = flow.run();
        let detail = report["findings"][0]["detail"].as_str().expect("a detail");
        assert!(detail.contains(needle), "{detail}");
    }
}

#[test]
fn precedent_use_of_a_row_approved_with_the_plan_is_checked_only_while_it_is_elaborated() {
    for (entry, class) in [
        ("src/a.rs", "plan/precedent-no-use"),
        ("extend src/b.rs", "plan/extend-outside-files"),
    ] {
        let tasks = with_spec_keys(&format!("executor = \"deep\"\nprecedent = [\"{entry}\"]"));
        assert_clean(&Flow::with_tasks(&deferring(&tasks)));
        assert_clean(&Flow::seeded(&tasks, &approved_plan(), BRIEF.as_bytes()));
        assert_reports_warning(
            &approved_with_run(&deferring(&tasks), "elaborate:A", "\"\""),
            class,
        );
        assert_clean(&approved_with_run(&tasks, "elaborate:B", "\"\""));
    }
}

/// `tasks` with its milestone deferred.
fn deferring(tasks: &str) -> String {
    swap(
        &swap(
            tasks,
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the store\"",
    )
}

fn approved_plan() -> String {
    format!(
        "{PLAN}{}",
        approval(&hex_digest(BRIEF.as_bytes()), "abc1234")
    )
}

/// A second row in milestone A, needing the first and editing its file.
const CHAINED: &str = r#"
[[specs]]
ref = "use-guard"
outcome = "the guard is used"
accept = [{ behaviour = "a retry is guarded", check = "cargo test guarded", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } }]

[[items]]
id = 2
ref = "use-guard"
title = "Use guard"
effort = "S"
status = "pending"
milestone = "A"
files = ["./src/a.rs", "src/b.rs"]
needs = [1]
"#;

#[test]
fn a_needs_link_over_one_shared_file_is_reported_at_info() {
    let flow = Flow::with_tasks(&format!("{TASKS}{CHAINED}"));
    assert_eq!(flow.classes(), only("plan/file-only-chain", "info"));
    let (code, report) = flow.run();
    assert_eq!(code, Some(0), "{report}");
    let finding = &report["findings"][0];
    assert_eq!(finding["ids"], serde_json::json!([1, 2]), "{report}");
    let detail = finding["detail"].as_str().expect("a detail");
    assert!(detail.contains("1 -> 2 over `./src/a.rs`"), "{detail}");
    assert!(
        detail.contains("longest needs chain is 2 of 2 rows"),
        "{detail}"
    );
}

#[test]
fn folder_overlap_counts_a_folder_and_a_file_beneath_it_as_one_claim() {
    let folder = swap(
        CHAINED,
        r#"files = ["./src/a.rs", "src/b.rs"]"#,
        r#"files = ["src/"]"#,
    );
    let flow = Flow::with_tasks(&format!("{TASKS}{folder}"));
    assert_eq!(flow.classes(), only("plan/file-only-chain", "info"));
    let (_, report) = flow.run();
    let detail = report["findings"][0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("1 -> 2 over `src/`"), "{detail}");

    let sibling = swap(
        CHAINED,
        r#"files = ["./src/a.rs", "src/b.rs"]"#,
        r#"files = ["srcx"]"#,
    );
    assert_clean(&Flow::with_tasks(&format!("{TASKS}{sibling}")));
}

/// A second row, needing nothing, whose files are set per case.
fn wide_row(files: &str) -> String {
    let row = swap(CHAINED, r#"files = ["./src/a.rs", "src/b.rs"]"#, files);
    swap(&row, "needs = [1]\n", "")
}

#[test]
fn files_entry_too_wide_refuses_the_repo_root() {
    for files in [r#"files = ["."]"#, r#"files = ["./"]"#, r#"files = [""]"#] {
        let flow = Flow::with_tasks(&format!("{TASKS}{}", wide_row(files)));
        assert_reports_error(&flow, "plan/files-entry-too-wide");
    }
}

#[test]
fn files_entry_too_wide_refuses_the_claude_and_flow_directories() {
    for files in [
        r#"files = [".claude"]"#,
        r#"files = ["docs/flows/plan-check"]"#,
        r#"files = ["docs/flows/plan-check/"]"#,
        r#"files = ["docs"]"#,
    ] {
        let flow = Flow::with_tasks(&format!("{TASKS}{}", wide_row(files)));
        assert_reports_error(&flow, "plan/files-entry-too-wide");
        let (_, report) = flow.run();
        assert_eq!(
            report["findings"][0]["ids"],
            serde_json::json!([2]),
            "{report}"
        );
    }
}

#[test]
fn files_entry_too_wide_leaves_a_path_beneath_the_flow_directory_alone() {
    let flow = Flow::with_tasks(&format!(
        "{TASKS}{}",
        wide_row(r#"files = ["docs/flows/plan-check/notes/x.md", ".claude/skills"]"#)
    ));
    assert_clean(&flow);
}

#[test]
fn a_contract_a_premise_or_an_approval_quiets_a_shared_file_link() {
    let chained = format!("{TASKS}{CHAINED}");
    let contracted = Flow::seeded(
        &chained,
        &swap(PLAN, "tasks = [1]", "tasks = [1, 2]"),
        BRIEF.as_bytes(),
    );
    assert_clean(&contracted);

    let premised = swap(
        &chained,
        "outcome = \"the guard is used\"",
        "outcome = \"the guard is used\"\npremises = [{ claim = \"the guard exists\", check = \"true\", at = \"after:1\" }]",
    );
    assert_clean(&Flow::with_tasks(&premised));

    let approved = format!(
        "{PLAN}{}",
        approval(&hex_digest(BRIEF.as_bytes()), "abc1234")
    );
    assert_clean(&Flow::seeded(&chained, &approved, BRIEF.as_bytes()));

    let disjoint = swap(
        &chained,
        "files = [\"./src/a.rs\", \"src/b.rs\"]",
        "files = [\"src/b.rs\"]",
    );
    assert_clean(&Flow::with_tasks(&disjoint));
}

/// A second milestone `B` holding row 2, with no needs and its own file.
const LATER: &str = r#"
[[milestones]]
id = "B"
rationale = "the caller"
serves = ["S1"]
gates = ["cargo nextest run --no-fail-fast"]
elaboration = "upfront"
defer_reason = ""

[[specs]]
ref = "call-guard"
outcome = "the guard is called"
accept = [{ behaviour = "a call is guarded", check = "cargo test called", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } }]

[[items]]
id = 2
ref = "call-guard"
title = "Call guard"
effort = "S"
status = "pending"
milestone = "B"
files = ["src/c.rs"]
"#;

#[test]
fn milestone_width_reports_a_later_row_with_no_needs_at_info() {
    let flow = Flow::with_tasks(&format!("{TASKS}{LATER}"));
    assert_eq!(
        flow.classes(),
        vec![
            (
                "plan/milestone-order-unqualified".to_string(),
                "warning".to_string()
            ),
            ("plan/milestone-width".to_string(), "info".to_string()),
        ]
    );
    let (code, report) = flow.run();
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["ok"], true, "{report}");
    let finding = &report["findings"][1];
    assert_eq!(finding["ids"], serde_json::json!([2]), "{report}");
    let detail = finding["detail"].as_str().expect("a detail");
    assert!(detail.contains("milestone `B`"), "{detail}");
    assert!(detail.contains("2 could join `A`"), "{detail}");
    assert!(detail.contains("1 of 1 rows"), "{detail}");
}

#[test]
fn milestone_width_skips_a_row_needing_the_milestone_before_its_own() {
    let needing = format!("{TASKS}{LATER}needs = [1]\n");
    assert_clean(&Flow::with_tasks(&needing));
}

#[test]
fn milestone_width_names_a_row_whose_needs_sit_two_milestones_back() {
    let third = swap(
        &swap(LATER, "id = \"B\"", "id = \"C\""),
        "milestone = \"B\"",
        "milestone = \"C\"",
    );
    let middle = "\n[[milestones]]\nid = \"B\"\nrationale = \"between\"\nserves = [\"S1\"]\n\
                  gates = [\"cargo nextest run --no-fail-fast\"]\nelaboration = \"upfront\"\n\
                  defer_reason = \"\"\n";
    let flow = Flow::with_tasks(&format!("{TASKS}{middle}{third}needs = [1]\n"));
    let (code, report) = flow.run();
    assert_eq!(code, Some(0), "{report}");
    let widths: Vec<&Value> = report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .filter(|finding| finding["class"] == "plan/milestone-width")
        .collect();
    assert_eq!(widths.len(), 1, "{report}");
    assert_eq!(widths[0]["ids"], serde_json::json!([2]), "{report}");
    let detail = widths[0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("milestone `C`"), "{detail}");
    assert!(detail.contains("2 could join `B`"), "{detail}");
}

#[test]
fn milestone_width_is_not_raised_for_a_deferred_milestone() {
    let deferred = swap(
        &swap(
            LATER,
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the guard\"",
    );
    assert_reports_warning(
        &Flow::with_tasks(&format!("{TASKS}{deferred}")),
        "plan/milestone-order-unqualified",
    );
}

/// `TASKS`, then a deferred milestone `B` with no rows, then `LATER` as `C`.
fn deferred_between(row_needs: &str) -> String {
    let middle = "\n[[milestones]]\nid = \"B\"\nrationale = \"later\"\nserves = [\"S1\"]\n\
                  gates = [\"cargo nextest run --no-fail-fast\"]\nelaboration = \"deferred\"\n\
                  defer_reason = \"depends on the guard\"\n";
    let third = swap(
        &swap(LATER, "id = \"B\"", "id = \"C\""),
        "milestone = \"B\"",
        "milestone = \"C\"",
    );
    format!("{TASKS}{middle}{third}{row_needs}")
}

fn widths(flow: &Flow) -> Vec<Value> {
    let (code, report) = flow.run();
    assert_eq!(code, Some(0), "{report}");
    report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .filter(|finding| finding["class"] == "plan/milestone-width")
        .cloned()
        .collect()
}

#[test]
fn milestone_width_never_offers_a_deferred_milestone() {
    let after_deferred = widths(&Flow::with_tasks(&deferred_between("needs = [1]\n")));
    assert!(after_deferred.is_empty(), "{after_deferred:?}");

    let with_needs = widths(&Flow::with_tasks(&deferred_between("")));
    assert_eq!(with_needs.len(), 1, "{with_needs:?}");
    let detail = with_needs[0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("2 could join `A`"), "{detail}");
}

#[test]
fn milestone_width_moves_a_deferred_target_to_the_next_milestone() {
    let deferred_first = swap(
        &swap(
            TASKS,
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the store\"",
    );
    let middle = "\n[[milestones]]\nid = \"B\"\nrationale = \"between\"\nserves = [\"S1\"]\n\
                  gates = [\"cargo nextest run --no-fail-fast\"]\nelaboration = \"upfront\"\n\
                  defer_reason = \"\"\n";
    let third = swap(
        &swap(LATER, "id = \"B\"", "id = \"C\""),
        "milestone = \"B\"",
        "milestone = \"C\"",
    );
    let moved = widths(&Flow::with_tasks(&format!(
        "{deferred_first}{middle}{third}"
    )));
    assert_eq!(moved.len(), 1, "{moved:?}");
    assert_eq!(moved[0]["ids"], serde_json::json!([2]));
    let detail = moved[0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("2 could join `B`"), "{detail}");

    let none_earlier = widths(&Flow::with_tasks(&format!("{deferred_first}{LATER}")));
    assert!(none_earlier.is_empty(), "{none_earlier:?}");
}

/// `LATER` with `after` on its milestone row.
fn later_after(after: &str) -> String {
    swap(
        LATER,
        "elaboration = \"upfront\"\ndefer_reason = \"\"",
        &format!("elaboration = \"upfront\"\ndefer_reason = \"\"\nafter = {after}"),
    )
}

#[test]
fn an_after_naming_no_milestone_is_an_error() {
    let flow = Flow::with_tasks(&format!("{TASKS}{}", later_after("[\"Z\"]")));
    let classes = flow.classes();
    assert!(
        classes.contains(&(
            "plan/milestone-after-unknown".to_string(),
            "error".to_string()
        )),
        "{classes:?}"
    );
    let (code, report) = flow.run();
    assert_eq!(code, Some(1), "{report}");
}

#[test]
fn an_after_naming_itself_or_a_later_milestone_is_an_error() {
    let own = Flow::with_tasks(&format!("{TASKS}{}", later_after("[\"B\"]")));
    assert!(
        own.class_names()
            .contains(&"plan/milestone-after-forward".to_string()),
        "{:?}",
        own.class_names()
    );

    let forward = swap(
        TASKS,
        "elaboration = \"upfront\"\ndefer_reason = \"\"",
        "elaboration = \"upfront\"\ndefer_reason = \"\"\nafter = [\"B\"]",
    );
    let flow = Flow::with_tasks(&format!("{forward}{LATER}"));
    let (code, report) = flow.run();
    assert_eq!(code, Some(1), "{report}");
    let forwards: Vec<&Value> = report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .filter(|finding| finding["class"] == "plan/milestone-after-forward")
        .collect();
    assert_eq!(forwards.len(), 1, "{report}");
    assert_eq!(forwards[0]["ids"], serde_json::json!([1]), "{report}");
}

#[test]
fn an_after_naming_an_earlier_milestone_is_accepted_and_orders_it() {
    let needing = format!("{}needs = [1]\n", later_after("[\"A\"]"));
    assert_clean(&Flow::with_tasks(&format!("{TASKS}{needing}")));
}

#[test]
fn an_independent_later_milestone_warns_that_it_may_run_first() {
    let flow = Flow::with_tasks(&format!("{TASKS}{LATER}needs = []\n"));
    let (code, report) = flow.run();
    assert_eq!(code, Some(0), "{report}");
    let orders: Vec<&Value> = report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .filter(|finding| finding["class"] == "plan/milestone-order-unqualified")
        .collect();
    assert_eq!(orders.len(), 1, "{report}");
    assert_eq!(orders[0]["severity"], "warning", "{report}");
    assert_eq!(orders[0]["ids"], serde_json::json!([]), "{report}");
    let detail = orders[0]["detail"].as_str().expect("a detail");
    assert!(
        detail.contains("milestone `B` does not depend on `A`"),
        "{detail}"
    );
    assert!(detail.contains("--after <id>"), "{detail}");
}

#[test]
fn milestone_order_counts_after_coupling_and_distant_needs() {
    let after = Flow::with_tasks(&format!("{TASKS}{}", later_after("[\"A\"]")));
    assert_eq!(after.classes(), only("plan/milestone-width", "info"));

    let coupled = Flow::with_tasks(&format!("{TASKS}{LATER}coupling = [1]\n"));
    assert!(
        !coupled
            .class_names()
            .contains(&"plan/milestone-order-unqualified".to_string()),
        "{:?}",
        coupled.class_names()
    );

    let middle = "\n[[milestones]]\nid = \"B\"\nrationale = \"between\"\nserves = [\"S1\"]\n\
                  gates = [\"cargo nextest run --no-fail-fast\"]\nelaboration = \"upfront\"\n\
                  defer_reason = \"\"\nafter = [\"A\"]\n";
    let third = swap(
        &swap(LATER, "id = \"B\"", "id = \"C\""),
        "milestone = \"B\"",
        "milestone = \"C\"",
    );
    let chained = swap(
        &third,
        "defer_reason = \"\"",
        "defer_reason = \"\"\nafter = [\"B\"]",
    );
    let transitive = Flow::with_tasks(&format!("{TASKS}{middle}{chained}"));
    assert!(
        !transitive
            .class_names()
            .contains(&"plan/milestone-order-unqualified".to_string()),
        "{:?}",
        transitive.class_names()
    );
}

#[test]
fn milestone_width_and_order_are_not_raised_once_the_plan_is_approved() {
    let approved = format!(
        "{PLAN}{}",
        approval(&hex_digest(BRIEF.as_bytes()), "abc1234")
    );
    assert_clean(&Flow::seeded(
        &format!("{TASKS}{LATER}"),
        &approved,
        BRIEF.as_bytes(),
    ));
}

#[test]
fn milestone_width_is_not_raised_on_a_one_milestone_plan() {
    let one = swap(
        &format!("{TASKS}{CHAINED}"),
        "files = [\"./src/a.rs\", \"src/b.rs\"]\nneeds = [1]",
        "files = [\"src/b.rs\"]",
    );
    assert_clean(&Flow::with_tasks(&one));
}

#[test]
fn every_defect_is_reported_in_one_run_sorted_by_class() {
    let tasks = swap(
        &swap(TASKS, "outcome = \"the guard holds\"", "outcome = \"\""),
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = []",
    );
    let plan = swap(PLAN, "tasks = [1]", "tasks = [7]");
    let flow = Flow::seeded(&tasks, &plan, BRIEF.as_bytes());
    assert_eq!(
        flow.class_names(),
        vec![
            "plan/contract-task-unknown".to_string(),
            "plan/milestone-no-gate".to_string(),
            "plan/spec-no-outcome".to_string(),
        ]
    );
}

/// `TASKS`, a deferred milestone `D` holding row 3 with no spec yet, then
/// `LATER` with `row_needs` appended to its row.
fn half_written_between(row_needs: &str) -> String {
    let middle = "\n[[milestones]]\nid = \"D\"\nrationale = \"later\"\nserves = [\"S1\"]\n\
                  gates = [\"cargo nextest run --no-fail-fast\"]\nelaboration = \"deferred\"\n\
                  defer_reason = \"depends on the guard\"\n\n[[items]]\nid = 3\n\
                  ref = \"half-written\"\ntitle = \"Half written\"\neffort = \"S\"\n\
                  milestone = \"D\"\nfiles = [\"src/d.rs\"]\n";
    format!("{TASKS}{middle}{LATER}{row_needs}")
}

fn scoped_classes(report: &Value) -> Vec<String> {
    report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .map(|finding| finding["class"].as_str().expect("a class").to_string())
        .collect()
}

#[test]
fn a_half_written_row_fails_only_milestones_standing_on_it() {
    let independent = Flow::with_tasks(&half_written_between(""));
    let (code, report) = independent.run();
    assert_eq!(code, Some(1), "{report}");
    assert!(
        scoped_classes(&report).contains(&"plan/task-no-spec".to_string()),
        "{report}"
    );

    for milestone in ["A", "B"] {
        let (code, report) = independent.run_with(&["--milestone", milestone]);
        assert_eq!(code, Some(0), "--milestone {milestone}: {report}");
        assert_eq!(report["ok"], true, "{report}");
        assert!(
            !scoped_classes(&report).contains(&"plan/task-no-spec".to_string()),
            "{report}"
        );
    }

    let downstream = Flow::with_tasks(&half_written_between("needs = [3]\n"));
    let (code, report) = downstream.run_with(&["--milestone", "B"]);
    assert_eq!(code, Some(1), "{report}");
    assert_eq!(report["ok"], false, "{report}");
    assert!(
        scoped_classes(&report).contains(&"plan/task-no-spec".to_string()),
        "{report}"
    );
}

#[test]
fn a_contract_naming_a_removed_task_fails_every_milestone_scope() {
    let plan = swap(PLAN, "tasks = [1]", "tasks = [1, 9]");
    let flow = Flow::seeded(&format!("{TASKS}{LATER}"), &plan, BRIEF.as_bytes());
    let (code, report) = flow.run_with(&["--milestone", "B"]);
    assert_eq!(code, Some(1), "{report}");
    assert!(
        scoped_classes(&report).contains(&"plan/contract-task-unknown".to_string()),
        "{report}"
    );
}

#[test]
fn an_incomplete_handover_fails_every_milestone_scope() {
    let tasks = swap(
        &format!("{TASKS}{LATER}"),
        "status = \"pending\"\nmilestone = \"A\"",
        "status = \"done\"\nmilestone = \"A\"",
    );
    let plan = format!("{PLAN}\n[[handover]]\nid = \"H1\"\nsource_task = 1\ndone = false\n");
    let flow = Flow::seeded(&tasks, &plan, BRIEF.as_bytes());
    let (code, report) = flow.run_with(&["--milestone", "B"]);
    assert_eq!(code, Some(1), "{report}");
    assert!(
        scoped_classes(&report).contains(&"plan/handover-incomplete".to_string()),
        "{report}"
    );
}

const UI_LISTS: &str = "defer_reason = \"\"\nui_states = [\"list-empty\"]\nui_controls = \
     [\"list-broken\"]\nui_describe = { list-empty = \"the empty list, at /list\", list-broken = \"the list \
     with a long row, at /list\" }";

const LOOK: &str = r#", { behaviour = "the empty list reads well", check = "", kind = "forward", run_by = "look", states = ["list-empty"] }]"#;

/// The base fixture with its milestone declaring `ui` and its spec carrying a
/// `look` entry when `look` is set.
fn ui_tasks(ui: &str, look: bool) -> String {
    let tasks = swap(TASKS, "defer_reason = \"\"", ui);
    if look {
        swap(&tasks, " } }]", &format!(" }} }}{LOOK}"))
    } else {
        tasks
    }
}

fn write_capture_config(flow: &Flow, text: &str) {
    let dir = flow.root.join(".claude");
    fs::create_dir_all(&dir).expect(".claude dir");
    fs::write(dir.join("ui-capture.toml"), text).expect("ui-capture.toml");
}

fn finding_ids(flow: &Flow, class: &str) -> Vec<Value> {
    let (_, report) = flow.run();
    report["findings"]
        .as_array()
        .expect("a findings array")
        .iter()
        .find(|finding| finding["class"] == class)
        .unwrap_or_else(|| panic!("no `{class}` in {report}"))["ids"]
        .as_array()
        .expect("an ids array")
        .clone()
}

#[test]
fn check_ui_a_plan_without_states_or_a_capture_config_reports_nothing_new() {
    assert_clean(&Flow::with_tasks(TASKS));

    let flow = Flow::with_tasks(TASKS);
    write_capture_config(
        &flow,
        "command = \"bun run visual-audit\"\nout = \".ui-capture\"\n",
    );
    assert_clean(&flow);

    let flow = Flow::with_tasks(TASKS);
    write_capture_config(&flow, "paths = [\"web/src/**\"]\n");
    assert_clean(&flow);
}

#[test]
fn check_ui_a_look_state_the_milestone_does_not_list_is_an_error() {
    let tasks = swap(
        &ui_tasks(UI_LISTS, true),
        "states = [\"list-empty\"] }",
        "states = [\"list-full\"] }",
    );
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/look-state-unknown");
    let (_, report) = Flow::with_tasks(&tasks).run();
    let detail = report["findings"][0]["detail"].as_str().expect("a detail");
    assert!(
        !detail.contains("a control state is the inspector's to fail"),
        "{report}"
    );

    let control = swap(
        &ui_tasks(UI_LISTS, true),
        "states = [\"list-empty\"] }",
        "states = [\"list-broken\"] }",
    );
    assert_reports_error(&Flow::with_tasks(&control), "plan/look-state-unknown");
    let (_, report) = Flow::with_tasks(&control).run();
    let detail = report["findings"][0]["detail"].as_str().expect("a detail");
    assert!(
        detail.contains("a control state is the inspector's to fail"),
        "{report}"
    );
}

#[test]
fn check_ui_a_look_entry_in_a_milestone_without_states_is_an_error() {
    let tasks = ui_tasks("defer_reason = \"\"", true);
    assert_reports_error(&Flow::with_tasks(&tasks), "plan/look-without-states");
}

#[test]
fn check_ui_a_milestone_with_states_and_no_control_is_an_error() {
    let tasks = ui_tasks(
        "defer_reason = \"\"\nui_states = [\"list-empty\"]\nui_describe = { list-empty = \"the empty list, \
         at /list\" }",
        true,
    );
    let flow = Flow::with_tasks(&tasks);
    assert_reports_error(&flow, "plan/ui-controls-missing");
    assert_eq!(finding_ids(&flow, "plan/ui-controls-missing"), vec![1]);
}

#[test]
fn check_ui_a_pending_row_proving_a_ui_milestone_on_reads_alone_warns() {
    let flow = Flow::with_tasks(&ui_tasks(UI_LISTS, false));
    assert_reports_warning(&flow, "plan/ui-accept-structural");
    assert_eq!(finding_ids(&flow, "plan/ui-accept-structural"), vec![1]);

    let done = swap(
        &ui_tasks(UI_LISTS, false),
        "status = \"pending\"",
        "status = \"done\"",
    );
    assert_clean(&Flow::with_tasks(&done));

    let building = swap(
        &ui_tasks(UI_LISTS, false),
        "writes_build = false",
        "writes_build = true",
    );
    assert_clean(&Flow::with_tasks(&building));

    let deferred = swap(
        &ui_tasks(
            "defer_reason = \"depends on the store\"\nui_states = [\"list-empty\"]\nui_controls = \
             [\"list-broken\"]\nui_describe = { list-empty = \"the empty list, at /list\", \
             list-broken = \"the list with a long row, at /list\" }",
            false,
        ),
        "elaboration = \"upfront\"",
        "elaboration = \"deferred\"",
    );
    assert_clean(&Flow::with_tasks(&deferred));
}

#[test]
fn ui_accept_structural_skips_a_row_off_the_capture_paths() {
    let flow = Flow::with_tasks(&ui_tasks(UI_LISTS, false));
    write_capture_config(&flow, "paths = [\"ui/**\"]\n");
    assert_clean(&flow);

    let flow = Flow::with_tasks(&swap(
        &ui_tasks(UI_LISTS, false),
        r#"files = ["src/a.rs"]"#,
        r#"files = ["src/a.rs", "Makefile"]"#,
    ));
    write_capture_config(&flow, "paths = [\"**/*.vue\"]\n");
    assert_clean(&flow);

    let flow = Flow::with_tasks(&ui_tasks(UI_LISTS, false));
    write_capture_config(&flow, "paths = [\"src/**\"]\n");
    assert_reports_warning(&flow, "plan/ui-accept-structural");
    assert_eq!(finding_ids(&flow, "plan/ui-accept-structural"), vec![1]);

    let flow = Flow::with_tasks(&ui_tasks(UI_LISTS, false));
    write_capture_config(&flow, "command = \"bun run visual-audit\"\n");
    assert_reports_warning(&flow, "plan/ui-accept-structural");
}

#[test]
fn check_ui_a_milestone_editing_capture_paths_with_no_states_warns() {
    let flow = Flow::with_tasks(TASKS);
    write_capture_config(&flow, "paths = [\"src/**\"]\n");
    assert_reports_warning(&flow, "plan/ui-milestone-no-states");
    assert_eq!(finding_ids(&flow, "plan/ui-milestone-no-states"), vec![1]);

    for (entry, glob) in [
        ("web//App.vue", "web/*.vue"),
        ("web/./App.vue", "web/*.vue"),
        ("web/", "web/**"),
        ("web/", "web/*.vue"),
    ] {
        let flow = Flow::with_tasks(&swap(
            TASKS,
            r#"files = ["src/a.rs"]"#,
            &format!(r#"files = ["src/a.rs", "{entry}"]"#),
        ));
        write_capture_config(&flow, &format!("paths = [\"{glob}\"]\n"));
        assert_eq!(
            finding_ids(&flow, "plan/ui-milestone-no-states"),
            vec![1],
            "`{entry}` under `{glob}`"
        );
    }

    for entry in ["Makefile", ".gitignore", "bin/tool"] {
        let flow = Flow::with_tasks(&swap(
            TASKS,
            r#"files = ["src/a.rs"]"#,
            &format!(r#"files = ["src/a.rs", "{entry}"]"#),
        ));
        write_capture_config(&flow, "paths = [\"**/*.vue\"]\n");
        assert_clean(&flow);
    }

    let flow = Flow::with_tasks(&ui_tasks(UI_LISTS, true));
    write_capture_config(&flow, "paths = [\"src/**\"]\n");
    assert_clean(&flow);

    let deferred = swap(
        &swap(
            TASKS,
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the store\"",
    );
    let flow = Flow::with_tasks(&deferred);
    write_capture_config(&flow, "paths = [\"src/**\"]\n");
    assert_clean(&flow);
}

#[test]
fn check_ui_a_malformed_capture_config_is_one_warning() {
    for text in [
        "paths = 3\n",
        "paths = [3]\n",
        "paths = [\"src/[\"]\n",
        "paths = [\n",
    ] {
        let flow = Flow::with_tasks(TASKS);
        write_capture_config(&flow, text);
        assert_reports_warning(&flow, "plan/ui-milestone-no-states");
        assert!(
            finding_ids(&flow, "plan/ui-milestone-no-states").is_empty(),
            "`{text}` should name no task"
        );
    }
}

#[test]
fn a_milestone_scope_naming_no_milestone_is_refused() {
    let flow = Flow::with_tasks(TASKS);
    Command::cargo_bin("tomlctl")
        .expect("the binary builds")
        .env("TOMLCTL_ROOT", &flow.root)
        .args(["plan", "check", "--slug", SLUG, "--milestone", "Z"])
        .write_stdin("")
        .assert()
        .failure()
        .stderr(predicates::str::contains("names no milestone"));
}

const CASE_COLLISION: &str = "plan/file-case-collision";

/// The base fixture's row holding `files`, each `(file, note)` pair a
/// `[[file_notes]]` entry of that row.
fn holding(files: &str, notes: &[(&str, &str)]) -> String {
    let mut tasks = swap(
        TASKS,
        r#"files = ["src/a.rs"]"#,
        &format!(r#"files = ["src/a.rs", {files}]"#),
    );
    for (file, note) in notes {
        tasks.push_str(&format!(
            "\n[[file_notes]]\nref = \"add-guard\"\nfile = \"{file}\"\nnote = \"{note}\"\n"
        ));
    }
    tasks
}

fn on_disk(flow: &Flow, files: &[&str]) {
    fs::create_dir_all(flow.root.join("src")).expect("src dir");
    for file in files {
        fs::write(flow.root.join(file), "exists").expect("on-disk file");
    }
}

#[test]
fn a_new_file_whose_stem_differs_only_by_case_from_an_existing_one_warns() {
    let flow = Flow::with_tasks(&holding(
        r#""src/colourField.ts""#,
        &[("src/colourField.ts", "(new)")],
    ));
    on_disk(&flow, &["src/ColourField.tsx"]);
    assert_reports_warning(&flow, CASE_COLLISION);
    assert_eq!(finding_ids(&flow, CASE_COLLISION), vec![1]);
}

/// Read through `Path::exists`, the planned file would count as existing on a
/// case-insensitive filesystem and so as no new file at all.
#[test]
fn an_unannotated_planned_file_absent_by_exact_name_is_new() {
    let flow = Flow::with_tasks(&holding(r#""src/foo.ts""#, &[]));
    on_disk(&flow, &["src/Foo.ts"]);
    assert_reports_warning(&flow, CASE_COLLISION);
}

#[test]
fn two_rows_planning_one_stem_in_different_case_both_are_named() {
    let tasks = format!(
        "{}{}",
        holding(r#""src/Foo.ts""#, &[]),
        r#"
[[specs]]
ref = "add-caller"
outcome = "the caller exists"
accept = [{ behaviour = "a caller calls", check = "cargo test caller", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } }]

[[items]]
id = 2
ref = "add-caller"
title = "Add caller"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/foo.tsx"]
"#
    );
    let flow = Flow::with_tasks(&tasks);
    assert_reports_warning(&flow, CASE_COLLISION);
    assert_eq!(finding_ids(&flow, CASE_COLLISION), vec![1, 2]);
}

#[test]
fn one_stem_under_two_extensions_or_a_longer_stem_is_no_collision() {
    let flow = Flow::with_tasks(&holding(
        r#""src/Button.css""#,
        &[("src/Button.css", "(new)")],
    ));
    on_disk(&flow, &["src/Button.tsx"]);
    assert_clean(&flow);

    let flow = Flow::with_tasks(&holding(
        r#""src/colourField.test.ts""#,
        &[("src/colourField.test.ts", "(new)")],
    ));
    on_disk(&flow, &["src/ColourField.tsx"]);
    assert_clean(&flow);
}

#[test]
fn an_existing_file_a_row_deletes_is_no_neighbour() {
    let flow = Flow::with_tasks(&holding(
        r#""src/ColourField.tsx", "src/colourField.ts""#,
        &[
            ("src/ColourField.tsx", "(delete)"),
            ("src/colourField.ts", "(new)"),
        ],
    ));
    on_disk(&flow, &["src/ColourField.tsx"]);
    assert_clean(&flow);
}

const GENERATED_UNHELD: &str = "plan/generated-output-unheld";

fn write_generated_config(flow: &Flow, text: &str) {
    let dir = flow.root.join(".claude");
    fs::create_dir_all(&dir).expect(".claude dir");
    fs::write(dir.join("generated.toml"), text).expect("generated.toml");
}

const GENERATOR: &str = r#"[[generators]]
id = "tokens"
inputs = ["src/a.rs"]
outputs = ["src/a.generated.rs"]
regenerate = "bun run tokens"
check = "bun run tokens --check"
"#;

#[test]
fn an_input_held_without_its_output_warns() {
    let flow = Flow::with_tasks(TASKS);
    write_generated_config(&flow, GENERATOR);
    assert_reports_warning(&flow, GENERATED_UNHELD);
    assert_eq!(finding_ids(&flow, GENERATED_UNHELD), vec![1]);
}

#[test]
fn an_input_held_with_its_output_is_clean() {
    let tasks = swap(
        TASKS,
        "files = [\"src/a.rs\"]",
        "files = [\"src/a.rs\", \"./src/a.generated.rs\"]",
    );
    let flow = Flow::with_tasks(&tasks);
    write_generated_config(&flow, GENERATOR);
    assert_clean(&flow);
}

#[test]
fn a_generated_input_on_a_done_row_or_a_deferred_milestone_does_not_warn() {
    let done = swap(TASKS, "status = \"pending\"", "status = \"done\"");
    let flow = Flow::with_tasks(&done);
    write_generated_config(&flow, GENERATOR);
    assert_clean(&flow);

    let deferred = swap(
        &swap(
            TASKS,
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the store\"",
    );
    let flow = Flow::with_tasks(&deferred);
    write_generated_config(&flow, GENERATOR);
    assert_clean(&flow);
}

#[test]
fn a_malformed_generated_config_warns_once_naming_no_row() {
    let flow = Flow::with_tasks(TASKS);
    write_generated_config(&flow, "generators = 3\n");
    assert_reports_warning(&flow, GENERATED_UNHELD);
    assert!(finding_ids(&flow, GENERATED_UNHELD).is_empty());
}

const NEEDS_GATE_EFFECT: &str = "plan/needs-gate-effect";

/// The fixture's row with its accept made a gate-run check with an external effect.
fn with_external_accept(tasks: &str) -> String {
    swap(
        tasks,
        "writes_build = false, probe",
        "writes_build = true, run_by = \"gate\", effect = \"external\", probe",
    )
}

/// A second row, in milestone `milestone`, needing the first and sharing no file.
fn needing_row(milestone: &str) -> String {
    format!(
        r#"
[[specs]]
ref = "read-deploy"
outcome = "the deploy is read"
accept = [{{ behaviour = "the page answers", check = "cargo test page", kind = "forward", positive = "", writes_build = false{PROBE} }}]

[[items]]
id = 2
ref = "read-deploy"
title = "Read deploy"
effort = "S"
status = "pending"
milestone = "{milestone}"
files = ["src/c.rs"]
needs = [1]
"#
    )
}

const MILESTONE_B: &str = "\n[[milestones]]\nid = \"B\"\nrationale = \"the reader\"\nserves = [\"S1\"]\n\
                           gates = [\"cargo nextest run --no-fail-fast\"]\n\
                           elaboration = \"upfront\"\ndefer_reason = \"\"\n";

#[test]
fn a_same_milestone_need_on_a_gate_run_external_accept_warns() {
    let tasks = format!("{}{}", with_external_accept(TASKS), needing_row("A"));
    let flow = Flow::with_tasks(&tasks);
    assert_reports_warning(&flow, NEEDS_GATE_EFFECT);
    assert_eq!(
        finding_ids(&flow, NEEDS_GATE_EFFECT),
        vec![serde_json::json!(2)]
    );
    let (_, report) = flow.run();
    let detail = report["findings"][0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("task 2 needs task 1"), "{detail}");
    assert!(detail.contains("`cargo test retry`"), "{detail}");
}

#[test]
fn a_need_reaching_the_effect_through_another_row_warns_on_each_row() {
    let middle = needing_row("A")
        .replace("read-deploy", "relay")
        .replace("id = 2", "id = 3")
        .replace("src/c.rs", "src/d.rs");
    let reader = needing_row("A").replace("needs = [1]", "needs = [3]");
    let tasks = format!("{}{middle}{reader}", with_external_accept(TASKS));
    let flow = Flow::with_tasks(&tasks);
    assert_eq!(
        flow.classes(),
        vec![
            (NEEDS_GATE_EFFECT.to_string(), "warning".to_string()),
            (NEEDS_GATE_EFFECT.to_string(), "warning".to_string()),
        ]
    );
}

#[test]
fn a_need_across_milestones_on_an_external_accept_does_not_warn() {
    let tasks = format!(
        "{}{MILESTONE_B}{}",
        with_external_accept(TASKS),
        needing_row("B")
    );
    assert_clean(&Flow::with_tasks(&tasks));
}

#[test]
fn an_external_gate_naming_no_gate_is_an_error() {
    let marked = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = [\"cargo nextest run --no-fail-fast\"]\nexternal_gates = [\"cargo nextest run --no-fail-fast\"]",
    );
    assert_clean(&Flow::with_tasks(&marked));

    let stray = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = [\"cargo nextest run --no-fail-fast\"]\nexternal_gates = [\"cargo install --path .\"]",
    );
    assert_reports_error(&Flow::with_tasks(&stray), "plan/external-gate-unknown");
}

#[test]
fn gate_meta_unknown_is_an_error_for_a_rerun_or_lock_naming_no_gate() {
    let named = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = [\"cargo nextest run --no-fail-fast\"]\n\
         gate_reruns = [{ gate = \"cargo nextest run --no-fail-fast\", rerun = \"cargo test {ids}\" }]\n\
         gate_locks = [{ gate = \"cargo nextest run --no-fail-fast\", lock = \"target/.lock\" }]",
    );
    assert_clean(&Flow::with_tasks(&named));

    let stray_rerun = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = [\"cargo nextest run --no-fail-fast\"]\n\
         gate_reruns = [{ gate = \"cargo nextest run\", rerun = \"cargo nextest run {ids}\" }]",
    );
    assert_reports_error(&Flow::with_tasks(&stray_rerun), "plan/gate-meta-unknown");

    let stray_lock = swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        "gates = [\"cargo nextest run --no-fail-fast\"]\n\
         gate_locks = [{ gate = \"bun test\", lock = \"bun.lock\" }]",
    );
    assert_reports_error(&Flow::with_tasks(&stray_lock), "plan/gate-meta-unknown");
}

const BASELINE_UNPROVED: &str = "plan/baseline-gate-unproved";

/// The base fixture with `cargo nextest run --no-fail-fast` marked a baseline gate and `proofs` as
/// its inline `baseline_proofs` array, or none when empty.
fn baseline_tasks(proofs: &str) -> String {
    let proofs = if proofs.is_empty() {
        String::new()
    } else {
        format!("\nbaseline_proofs = [{proofs}]")
    };
    swap(
        TASKS,
        "gates = [\"cargo nextest run --no-fail-fast\"]",
        &format!(
            "gates = [\"cargo nextest run --no-fail-fast\"]\nbaseline_gates = [\"cargo nextest run --no-fail-fast\"]{proofs}"
        ),
    )
}

const BASELINE_ACCEPT: &str = "\n[[decision]]\nid = \"D2\"\n\
    decision = \"Accept `cargo nextest run --no-fail-fast` failing on the unchanged tree.\"\n\
    provenance = \"user-confirmed\"\ndoor = \"two-way\"\nbinds = [\"1\"]\n";

#[test]
fn a_baseline_gate_with_no_proof_or_a_failed_one_warns() {
    let flow = Flow::with_tasks(&baseline_tasks(""));
    assert_reports_warning(&flow, BASELINE_UNPROVED);
    assert_eq!(finding_ids(&flow, BASELINE_UNPROVED), vec![1]);

    assert_clean(&Flow::with_tasks(&baseline_tasks(
        "{ gate = \"cargo nextest run --no-fail-fast\", verdict = \"pass\", at = 2026-11-21T10:00:00Z }",
    )));

    let failed =
        baseline_tasks("{ gate = \"cargo nextest run --no-fail-fast\", verdict = \"fail\" }");
    assert_reports_warning(&Flow::with_tasks(&failed), BASELINE_UNPROVED);

    let deferred = swap(
        &swap(
            &baseline_tasks(""),
            "elaboration = \"upfront\"",
            "elaboration = \"deferred\"",
        ),
        "defer_reason = \"\"",
        "defer_reason = \"depends on the store\"",
    );
    assert_clean(&Flow::with_tasks(&deferred));
}

#[test]
fn a_failed_baseline_proof_stands_once_a_user_decision_accepts_it() {
    let failed =
        baseline_tasks("{ gate = \"cargo nextest run --no-fail-fast\", verdict = \"fail\" }");
    let accepted = format!("{PLAN}{BASELINE_ACCEPT}");
    assert_clean(&Flow::seeded(&failed, &accepted, BRIEF.as_bytes()));

    let assumed = swap(&accepted, "\"user-confirmed\"", "\"agent-assumed\"");
    let flow = Flow::seeded(&failed, &assumed, BRIEF.as_bytes());
    assert_reports_warning(&flow, BASELINE_UNPROVED);

    let other_gate = swap(
        &accepted,
        "`cargo nextest run --no-fail-fast`",
        "`cargo bench`",
    );
    let flow = Flow::seeded(&failed, &other_gate, BRIEF.as_bytes());
    assert_reports_warning(&flow, BASELINE_UNPROVED);
}

#[test]
fn a_null_control_proof_needs_a_milestone_task_with_an_accept() {
    let proof = |task: u32| {
        baseline_tasks(&format!(
            "{{ gate = \"cargo nextest run --no-fail-fast\", verdict = \"null-control\", task = {task} }}"
        ))
    };
    assert_clean(&Flow::with_tasks(&proof(1)));

    assert_reports_warning(&Flow::with_tasks(&proof(7)), BASELINE_UNPROVED);

    let elsewhere = format!("{}{MILESTONE_B}{}", proof(2), needing_row("B"));
    let flow = Flow::with_tasks(&elsewhere);
    assert!(
        flow.class_names().contains(&BASELINE_UNPROVED.to_string()),
        "a task of another milestone is no null control"
    );

    let held = proof(1);
    let start = held.find("accept = [").expect("the fixture has an accept");
    let end = start + held[start..].find('\n').expect("a line end");
    let no_accept = format!("{}accept = []{}", &held[..start], &held[end..]);
    let flow = Flow::with_tasks(&no_accept);
    assert!(
        flow.class_names().contains(&BASELINE_UNPROVED.to_string()),
        "a task with no accept entry runs no null control"
    );
}

/// The base plan with one undone handover blocking `blocks`.
fn blocking_plan(blocks: &str) -> String {
    format!("{PLAN}\n{HANDOVER_HEAD}source_task = 1\ndone = false\nblocks = [{blocks}]\n")
}

#[test]
fn a_handover_blocking_an_absent_task_is_an_error() {
    assert_clean(&Flow::with_plan(&blocking_plan("1")));

    let flow = Flow::with_plan(&blocking_plan("1, 7"));
    assert_reports_error(&flow, "plan/handover-blocks-unknown");
    assert_eq!(finding_ids(&flow, "plan/handover-blocks-unknown"), vec![7]);
}

#[test]
fn an_undone_handover_blocking_a_done_task_warns() {
    let done = swap(TASKS, "status = \"pending\"", "status = \"done\"");
    let flow = Flow::seeded(&done, &blocking_plan("1"), BRIEF.as_bytes());
    assert_reports_warning(&flow, "plan/handover-blocks-done");
    assert_eq!(finding_ids(&flow, "plan/handover-blocks-done"), vec![1]);

    let finished = swap(&blocking_plan("1"), "done = false", "done = true");
    assert_clean(&Flow::seeded(&done, &finished, BRIEF.as_bytes()));
}

const SERVES: &str = "serves = [\"S1\"]\n";

fn unnumbered_brief() -> String {
    swap(BRIEF, "- S1: A retry waits.", "- A retry waits.")
}

#[test]
fn milestones_are_held_to_the_criteria() {
    let unserved = Flow::with_tasks(&swap(TASKS, SERVES, ""));
    assert_reports_warning(&unserved, "plan/milestone-unserved");
    assert_eq!(finding_ids(&unserved, "plan/milestone-unserved"), vec![1]);

    let unknown = Flow::with_tasks(&swap(TASKS, SERVES, "serves = [\"S1\", \"S4\", \"S9\"]\n"));
    assert_reports_error(&unknown, "plan/serves-unknown");
    assert_eq!(finding_ids(&unknown, "plan/serves-unknown"), vec![1]);
    let (_, report) = unknown.run();
    let detail = report["findings"][0]["detail"].as_str().expect("a detail");
    assert!(detail.contains("`S4`, `S9`"), "{detail}");
    assert!(!detail.contains("`S1`"), "{detail}");

    let support = swap(TASKS, SERVES, "support = \"cleanup\"\n");
    assert_clean(&Flow::with_tasks(&support));

    let unnumbered = Flow::seeded(&support, PLAN, unnumbered_brief().as_bytes());
    assert_reports_warning(&unnumbered, "plan/criteria-unnumbered");
}

#[test]
fn an_approved_unnumbered_plan_is_left_alone() {
    let approved = |brief: &str| {
        format!(
            "{PLAN}{}",
            approval(&hex_digest(brief.as_bytes()), "abc1234")
        )
    };
    let brief = unnumbered_brief();
    let unserved = swap(TASKS, SERVES, "");
    for tasks in [unserved.as_str(), TASKS] {
        assert_clean(&Flow::seeded(tasks, &approved(&brief), brief.as_bytes()));
    }

    let numbered = Flow::seeded(&unserved, &approved(BRIEF), BRIEF.as_bytes());
    assert_reports_warning(&numbered, "plan/milestone-unserved");
}

#[test]
fn a_ui_milestone_with_no_capture_states_warns_with_or_without_a_config() {
    let ui = |value: &str| {
        swap(
            TASKS,
            "defer_reason = \"\"",
            &format!("defer_reason = \"\"\nui = {value}"),
        )
    };
    let flow = Flow::with_tasks(&ui("true"));
    assert_reports_warning(&flow, "plan/ui-capture-missing");
    assert_eq!(finding_ids(&flow, "plan/ui-capture-missing"), vec![1]);

    let flow = Flow::with_tasks(&ui("true"));
    write_capture_config(&flow, "command = \"bun run visual-audit\"\n");
    assert_reports_warning(&flow, "plan/ui-capture-missing");

    assert_clean(&Flow::with_tasks(&ui("false")));
    assert_clean(&Flow::with_tasks(&swap(
        &ui_tasks(UI_LISTS, true),
        "ui_states",
        "ui = true\nui_states",
    )));
}

const USERS_MUST_HAVE: &str =
    r#"{ text = "the title stays readable at every width", by = "user" }"#;

const PART: &str = r#"{ use = "choose a filter", part = "SegmentedControl", how = "reused", why = "named for this use" }"#;

/// The base fixture, its milestone holding a sound surface that row 1 builds.
fn surface_tasks() -> String {
    let surface = format!(
        r#"defer_reason = ""

[[milestones.surfaces]]
id = "library"
job = "find one book among many and open it"
paths = ["src/**"]
passages = ["Tables"]
states = [{{ name = "library-02", shows = "four hundred books" }}]
must_haves = [{USERS_MUST_HAVE}, {{ text = "a quiet header", by = "drafter" }}]
parts = [{PART}]"#
    );
    with_surface_key(&swap(TASKS, "defer_reason = \"\"", &surface), "library")
}

fn with_surface_key(tasks: &str, surface: &str) -> String {
    swap(
        tasks,
        "outcome = \"the guard holds\"",
        &format!("outcome = \"the guard holds\"\nsurface = \"{surface}\""),
    )
}

/// The user's word on the look of what row 1 builds.
const LOOK_DECISION: &str = "\n[[decision]]\nid = \"D2\"\ndecision = \"The shelf.\"\n\
                             provenance = \"user-confirmed\"\ndoor = \"two-way\"\n\
                             class = \"look\"\nbinds = [\"1\"]\n";

fn write_design_home(flow: &Flow, declaration: &str) {
    let dir = flow.root.join(".claude");
    fs::create_dir_all(&dir).expect(".claude dir");
    fs::write(dir.join("design.toml"), declaration).expect("design.toml");
    fs::write(
        flow.root.join("DESIGN.md"),
        "# Design\n\n## Tables\n\nRows are quiet.\n\n## Forms\n\nOne column.\n",
    )
    .expect("DESIGN.md");
}

const DESIGN_HOME: &str = "document = \"DESIGN.md\"\ngrade = \"forming\"\n\
                           graded_on = 2026-11-01\nreason = \"young\"\n";

/// A flow of `tasks` and the base plan with `decision` added, in a project
/// with a design home.
fn surface_flow(tasks: &str, decision: &str) -> Flow {
    let flow = Flow::seeded(tasks, &format!("{PLAN}{decision}"), BRIEF.as_bytes());
    write_design_home(&flow, DESIGN_HOME);
    flow
}

/// Row 2 of milestone A, building `library` beside row 1.
const SECOND_BUILDER: &str = r#"
[[specs]]
ref = "rework"
outcome = "the shelf is quieter"
surface = "library"
accept = [{ behaviour = "it is quieter", check = "cargo test quieter", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } }]

[[items]]
id = 2
ref = "rework"
title = "Rework"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/b.rs"]
"#;

#[test]
fn surface_a_sound_plan_reports_nothing() {
    assert_clean(&surface_flow(&surface_tasks(), LOOK_DECISION));

    let recorded_as_ui = swap(
        &surface_tasks(),
        "defer_reason = \"\"",
        "defer_reason = \"\"\nui = true",
    );
    let flow = surface_flow(&recorded_as_ui, LOOK_DECISION);
    write_capture_config(&flow, "paths = [\"src/**\"]\n");
    assert_clean(&flow);
}

#[test]
fn surface_with_no_builder_or_two_is_unbuilt() {
    let none = swap(&surface_tasks(), "\nsurface = \"library\"", "");
    let flow = surface_flow(&none, LOOK_DECISION);
    assert_reports_error(&flow, "plan/surface-unbuilt");
    assert_eq!(finding_ids(&flow, "plan/surface-unbuilt"), vec![1]);

    let two = format!("{}{SECOND_BUILDER}", surface_tasks());
    let flow = surface_flow(&two, LOOK_DECISION);
    assert!(
        flow.classes()
            .contains(&("plan/surface-unbuilt".to_string(), "error".to_string())),
        "{:?}",
        flow.classes()
    );
    assert_eq!(finding_ids(&flow, "plan/surface-unbuilt"), vec![1, 2]);
}

#[test]
fn surface_rows_minted_for_a_change_do_not_count_as_builders() {
    let minted = |reason: &str| {
        let added = swap(
            &swap(ADDED, "ref = \"add-guard\"", "ref = \"rework\""),
            "reason = \"a drain fix\"",
            &format!("reason = \"{reason}\""),
        );
        surface_flow(
            &format!("{}{SECOND_BUILDER}{added}", surface_tasks()),
            LOOK_DECISION,
        )
    };
    let unbuilt = "plan/surface-unbuilt".to_string();
    let flow = minted("look A round 1: quieter rows");
    assert!(!flow.class_names().contains(&unbuilt));
    for other in ["a drain fix", "look B round 1: another milestone's"] {
        assert!(minted(other).class_names().contains(&unbuilt), "{other}");
    }

    let only_minted = swap(
        ADDED,
        "reason = \"a drain fix\"",
        "reason = \"look A round 1: quieter rows\"",
    );
    let flow = surface_flow(&format!("{}{only_minted}", surface_tasks()), LOOK_DECISION);
    assert_reports_error(&flow, "plan/surface-unbuilt");
}

#[test]
fn surface_a_draft_in_a_deferred_milestone_may_have_no_builder() {
    let none = swap(&surface_tasks(), "\nsurface = \"library\"", "");
    assert_clean(&surface_flow(&deferring(&none), ""));
}

#[test]
fn surface_a_row_naming_one_its_milestone_lacks_is_an_error() {
    let flow = Flow::with_tasks(&with_surface_key(TASKS, "library"));
    assert_reports_error(&flow, "plan/surface-unknown");
    assert_eq!(finding_ids(&flow, "plan/surface-unknown"), vec![1]);
}

#[test]
fn surface_a_must_have_of_the_users_needs_their_look_decision_on_the_builder() {
    let class = "plan/surface-must-have-unconfirmed";
    let swapped = |from: &str, to: &str| swap(LOOK_DECISION, from, to);
    for decision in [
        String::new(),
        swapped("user-confirmed", "agent-assumed"),
        swapped("class = \"look\"\n", ""),
        swapped("class = \"look\"", "class = \"cost\""),
        swapped("binds = [\"1\"]", "binds = [\"src/a.rs\"]"),
    ] {
        let flow = surface_flow(&surface_tasks(), &decision);
        assert_reports_error(&flow, class);
        assert_eq!(finding_ids(&flow, class), vec![1], "{decision}");
    }

    let own_answer = swapped("user-confirmed\"", "user-stated\"\nvetoed = true");
    assert_clean(&surface_flow(&surface_tasks(), &own_answer));

    let drafters = swap(
        &surface_tasks(),
        USERS_MUST_HAVE,
        &swap(USERS_MUST_HAVE, "user", "drafter"),
    );
    assert_clean(&surface_flow(&drafters, ""));
}

#[test]
fn surface_with_no_states_is_an_error() {
    let tasks = swap(
        &surface_tasks(),
        "states = [{ name = \"library-02\", shows = \"four hundred books\" }]\n",
        "",
    );
    let flow = surface_flow(&tasks, LOOK_DECISION);
    assert_reports_error(&flow, "plan/surface-no-states");
}

#[test]
fn surface_states_captured_under_one_name_are_an_error() {
    let class = "plan/surface-state-shared";
    let state = "{ name = \"library-02\", shows = \"four hundred books\" }";
    let with = |themes: [&str; 2]| {
        let states = themes.map(|theme| swap(state, " }", &format!(", theme = \"{theme}\" }}")));
        swap(&surface_tasks(), state, &states.join(", "))
    };
    const THEMES: &str = "command = \"shoot\"\nthemes = [\"light\", \"dark\"]\n";
    for (themes, config, said) in [
        (["", "light"], THEMES, "`library-02` with no theme"),
        (
            ["light", "dark"],
            "command = \"shoot\"\n",
            "`library-02` in theme `dark`",
        ),
    ] {
        let flow = surface_flow(&with(themes), LOOK_DECISION);
        assert_clean(&flow);
        write_capture_config(&flow, config);
        assert_reports_error(&flow, class);
        assert_eq!(finding_ids(&flow, class), vec![1]);
        let detail = &details(&flow, class)[0];
        assert!(detail.contains(said), "{detail}");
    }
    let flow = surface_flow(&with(["light", "dark"]), LOOK_DECISION);
    write_capture_config(&flow, THEMES);
    assert_clean(&flow);
}

#[test]
fn surface_with_more_than_five_must_haves_by_the_user_warns() {
    let holding = |count: usize| {
        swap(
            &surface_tasks(),
            USERS_MUST_HAVE,
            &vec![USERS_MUST_HAVE; count].join(", "),
        )
    };
    assert_clean(&surface_flow(&holding(5), LOOK_DECISION));
    let flow = surface_flow(&holding(6), LOOK_DECISION);
    assert_reports_warning(&flow, "plan/surface-many-must-haves");
}

#[test]
fn surface_a_part_with_no_why_warns() {
    let bare = swap(PART, ", why = \"named for this use\"", "");
    let tasks = swap(&surface_tasks(), PART, &bare);
    let flow = surface_flow(&tasks, LOOK_DECISION);
    assert_reports_warning(&flow, "plan/surface-part-no-why");
    assert!(details(&flow, "plan/surface-part-no-why")[0].contains("`SegmentedControl`"));
}

#[test]
fn surface_a_passage_the_document_does_not_hold_warns() {
    let tasks = swap(&surface_tasks(), "[\"Tables\"]", "[\"Forms\", \"Charts\"]");
    let flow = surface_flow(&tasks, LOOK_DECISION);
    assert_reports_warning(&flow, "plan/surface-passage-dead");
    let detail = &details(&flow, "plan/surface-passage-dead")[0];
    assert!(
        detail.contains("Charts") && !detail.contains("Forms"),
        "{detail}"
    );
}

#[test]
fn surface_in_a_project_with_no_readable_design_home_warns_once() {
    let plan = format!("{PLAN}{LOOK_DECISION}");
    let flow = Flow::seeded(&surface_tasks(), &plan, BRIEF.as_bytes());
    assert_reports_warning(&flow, "plan/design-home-missing");
    assert_eq!(finding_ids(&flow, "plan/design-home-missing"), vec![1]);

    for broken in [
        "document = 3\n".to_string(),
        swap(DESIGN_HOME, "DESIGN.md", "GONE.md"),
    ] {
        write_design_home(&flow, &broken);
        assert_reports_warning(&flow, "plan/design-home-missing");
        assert!(finding_ids(&flow, "plan/design-home-missing").is_empty());
    }
}

#[test]
fn surface_a_committed_milestone_is_not_held_to_todays_design_home() {
    let done = swap(
        &surface_tasks(),
        "status = \"pending\"",
        "status = \"done\"\ncommit = \"abc1234\"",
    );
    assert_clean(&Flow::seeded(
        &done,
        &format!("{PLAN}{LOOK_DECISION}"),
        BRIEF.as_bytes(),
    ));
}

#[test]
fn surface_a_look_entry_is_still_an_error_beside_surfaces() {
    let tasks = swap(&surface_tasks(), " } }]", &format!(" }} }}{LOOK}"));
    let flow = surface_flow(&tasks, LOOK_DECISION);
    assert_reports_error(&flow, "plan/look-without-states");
}

#[test]
fn surface_a_milestone_holding_capture_keys_too_raises_no_ui_class() {
    let tasks = swap(
        &surface_tasks(),
        "defer_reason = \"\"",
        "defer_reason = \"\"\nui_states = [\"list-empty\"]\nui_describe = { gone = \"it\" }",
    );
    assert_clean(&surface_flow(&tasks, LOOK_DECISION));
}

#[test]
fn surface_a_dropped_milestone_raises_no_class() {
    let surface = "\n[[milestones.surfaces]]\nid = \"cart\"\njob = \"pay\"\n\
                   parts = [{ use = \"pay\", part = \"Button\", how = \"reused\" }]\n\
                   must_haves = [{ text = \"the total shows\", by = \"user\" }]\n\n[[items]]\nid = 2";
    let later = swap(
        &swap(&unwanted(), "ui_states = [\"list-empty\"]\n", ""),
        "ui_describe = { list-empty = \"the empty list, at /list\" }\n",
        "",
    );
    let flow = Flow::with_tasks(&swap(&later, "\n[[items]]\nid = 2", surface));
    let before = flow.class_names();
    for class in ["plan/surface-no-states", "plan/surface-part-no-why"] {
        assert!(before.contains(&class.to_string()), "{class}: {before:?}");
    }
    drop_b(&flow);
    assert_clean(&flow);
}

/// The base fixture and a deferred milestone B, holding row 2, that raises
/// findings of its own.
fn unwanted() -> String {
    let milestone = "\n[[milestones]]\nid = \"B\"\nrationale = \"later\"\n\
                     serves = [\"S9\"]\ngates = []\nelaboration = \"deferred\"\n\
                     defer_reason = \"waits\"\nui_states = [\"list-empty\"]\n\
                     ui_describe = { list-empty = \"the empty list, at /list\" }\n\n[[items]]\n\
                     id = 2\nref = \"later\"\ntitle = \"Later\"\neffort = \"S\"\n\
                     status = \"pending\"\nmilestone = \"B\"\nfiles = [\"./src/b.rs\"]\n";
    format!("{TASKS}{milestone}")
}

fn drop_b(flow: &Flow) {
    Command::cargo_bin("tomlctl")
        .expect("the binary builds")
        .env("TOMLCTL_ROOT", &flow.root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .args(["plan", "milestone", "drop", "--slug", SLUG])
        .args(["--id", "B", "--reason", "not wanted"])
        .write_stdin("")
        .assert()
        .success();
}

#[test]
fn a_dropped_row_still_settles_its_bindings() {
    let binds = swap(
        PLAN,
        r#"binds = ["1", "src/a.rs"]"#,
        r#"binds = ["1", "2", "src/b.rs"]"#,
    );
    let plan = format!(
        "{}\n[[contract]]\nid = \"C2\"\nkind = \"invariant\"\nclaim = \"B holds.\"\n\
         check = \"\"\ntasks = [2]\n\n{HANDOVER_HEAD}source_task = 2\ndone = false\n\
         blocks = [1, 2]\n",
        swap(&binds, "tasks = [1]", "tasks = [1, 2]"),
    );
    let flow = Flow::seeded(&unwanted(), &plan, BRIEF.as_bytes());
    let before = flow.class_names();
    assert!(
        before.contains(&"plan/serves-unknown".to_string()),
        "{before:?}"
    );

    drop_b(&flow);
    assert_clean(&flow);
    let (code, report) = flow.run_with(&["--milestone", "A"]);
    assert_eq!(code, Some(0), "{report}");
}

#[test]
fn a_dropped_row_settles_nothing_else() {
    let never = swap(PLAN, "tasks = [1]", "tasks = [1, 2, 7]");
    let flow = Flow::seeded(&unwanted(), &never, BRIEF.as_bytes());
    drop_b(&flow);
    assert_reports_error(&flow, "plan/contract-task-unknown");
    assert_eq!(finding_ids(&flow, "plan/contract-task-unknown"), vec![7]);

    let unchecked = swap(
        &swap(PLAN, "tasks = [1]", "tasks = [1, 2]"),
        "check = \"cargo test join\"",
        "check = \"\"",
    );
    let flow = Flow::seeded(&unwanted(), &unchecked, BRIEF.as_bytes());
    drop_b(&flow);
    assert_reports_error(&flow, "plan/contract-no-check");
    assert_eq!(finding_ids(&flow, "plan/contract-no-check"), vec![1]);
}
