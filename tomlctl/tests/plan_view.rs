//! `plan view` over flows seeded directly on disk: what each projection carries,
//! what the worker's leaves out, and the refusals the verb owns.

use crate::common::Command;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{parse_json_error_envelope, stage_tasks_flow};

const SLUG: &str = "plan-view";

const BRIEF: &str = "# plan-view\n\n\
                     ## Request\nRequest-marker.\n\n\
                     ## Intent\nStop the retry storm.\n\n\
                     ## Non-goals\nNo new helper.\n\n\
                     ## Scope budget\nTwo files.\n\n\
                     ## Success criteria\nA retry waits.\n\n\
                     ## Background\nBackground-marker.\n\n\
                     ## Unknowns\n";

const DESIGN: &str = "# Store\n\n## Locking\nLocking-marker.\n\n## Sidecars\nSidecars-marker.\n";

const PLAN: &str = r#"schema_version = 1

[binding]
branch = "feature/retry"
scope = ["src/**"]

[[decision]]
id = "D1"
decision = "Use the helper."
why = "It exists."
provenance = "agent-assumed"
door = "two-way"
binds = ["1"]
surfaced = true
rejected = [{ option = "by-id-option", because = "by-id-because" }]

[[decision]]
id = "D2"
decision = "Keep the file."
provenance = "user-stated"
door = "one-way"
binds = ["./src\\a.rs"]
rejected = [{ option = "by-file-option", because = "by-file-because" }]

[[decision]]
id = "D3"
decision = "Hold the tree."
provenance = "user-confirmed"
door = "two-way"
binds = ["src/tree/"]
rejected = [{ option = "by-dir-option", because = "by-dir-because" }]

[[decision]]
id = "D4"
decision = "Other task's."
provenance = "user-stated"
door = "two-way"
binds = ["2", "src/b.rs", "src/a.rs.bak", "src/tre"]
rejected = [{ option = "unbound-option", because = "unbound-because" }]

[[contract]]
id = "C1"
kind = "invariant"
claim = "Bound-contract-claim."
check = "cargo test join"
tasks = [1]

[[contract]]
id = "C2"
kind = "interface"
claim = "Unbound-contract-claim."
check = "cargo test other"
tasks = [2]

[[run]]
step = "investigate"
workflow = "plan-investigate"
run_id = "wf_1"
started = 2026-11-05T12:00:00Z
finished = 2026-11-05T12:30:00Z

[[run]]
step = "prove"
workflow = "plan-prove"
session = "sess_prove"
started = 2026-11-05T13:00:00Z
finished = ""

[[run]]
step = "review"
started = 2026-11-05T14:00:00Z
finished = ""
skip_reason = "Low risk."

[[handover]]
id = "H1"
reason = "restart"
action = "Restart open sessions."
when = "After the run."
done_when = "The new command is listed."
source_task = 1
done = false

[[handover]]
id = "H2"
reason = "attended"
action = "done-handover-action"
when = "Earlier."
done_when = "Already true."
source_task = 2
done = true
"#;

const TASKS: &str = r#"schema_version = 8
last_updated = 2026-11-05

[[file_notes]]
ref = "add-guard"
file = "src/new.rs"
note = "(new)"

[[file_notes]]
ref = "add-guard"
file = "src/gone.rs"
note = "(deleted)"

[[file_notes]]
ref = "add-guard"
file = "src/a.rs"
note = "(new thread)"

[[specs]]
ref = "add-guard"
outcome = "Outcome-marker."
constraints = ["Constraint-marker."]
accept = [{ behaviour = "Behaviour-marker.", check = "cargo test retry", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } }]
premises = [{ claim = "Premise-marker.", check = "grep -q parse src/a.rs", at = "base" }]
means = [{ text = "Means-marker.", binding = "required", detail = "it exists" }]
design = ["design/store.md#locking", "design/store.md#vanished"]
precedent = ["src/b.rs:40"]
executor = "deep"

[[milestones]]
id = "A"
rationale = "the store lands"
gates = ["cargo test gate-marker"]
elaboration = "upfront"
defer_reason = ""

[[milestones]]
id = "B"
rationale = "the verbs land"
gates = []
elaboration = "deferred"
defer_reason = "Depends on the store."

[[items]]
id = 1
ref = "add-guard"
title = "Add guard"
effort = "S"
status = "in-progress"
milestone = "A"
files = ["src/a.rs", "src/new.rs", "src/gone.rs", "src/tree/leaf.rs"]
needs = []
coupling = []
action = "Row-action-marker."

[[items]]
id = 2
ref = "other-work"
title = "Other work"
effort = "M"
status = "pending"
milestone = "B"
files = ["src/b.rs"]
needs = [1]
coupling = []
action = "Other-row-action."
"#;

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
    flow: PathBuf,
    authored: PathBuf,
}

impl Flow {
    fn seeded(tasks: Option<&str>, plan: &str, brief: Option<&[u8]>) -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir
            .path()
            .canonicalize()
            .expect("canonical root")
            .join("repo");
        common::stamp_layout(&root);
        let store = stage_tasks_flow(&root, SLUG, "docs/flows/plan-view/brief.md", tasks);
        let flow = store.parent().expect("flow dir").to_path_buf();
        fs::write(flow.join("plan.toml"), plan).expect("plan.toml");
        let authored = root.join("docs").join("flows").join(SLUG);
        fs::create_dir_all(authored.join("design")).expect("design dir");
        if let Some(brief) = brief {
            fs::write(authored.join("brief.md"), brief).expect("brief.md");
        }
        fs::write(authored.join("design").join("store.md"), DESIGN).expect("design doc");
        Self {
            _dir: dir,
            root,
            flow,
            authored,
        }
    }

    fn standard() -> Self {
        Self::seeded(Some(TASKS), PLAN, Some(BRIEF.as_bytes()))
    }

    fn command(&self) -> Command {
        let mut cmd = Command::cargo_bin("tomlctl").expect("the binary builds");
        cmd.env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .args(["--error-format", "json"]);
        cmd
    }

    fn view(&self, args: &[&str]) -> String {
        let out = self
            .command()
            .args(["plan", "view", "--slug", SLUG])
            .args(args)
            .write_stdin("")
            .assert()
            .success();
        String::from_utf8_lossy(&out.get_output().stdout).to_string()
    }

    fn digest(&self) -> Value {
        let stdout = self.view(&["--for", "digest"]);
        serde_json::from_str(&stdout).unwrap_or_else(|e| panic!("{e}; stdout: {stdout}"))
    }

    fn refused(&self, args: &[&str]) -> Value {
        let out = self
            .command()
            .args(["plan", "view", "--slug", SLUG])
            .args(args)
            .write_stdin("")
            .assert()
            .failure()
            .code(1);
        assert!(
            out.get_output().stdout.is_empty(),
            "a refusal must print nothing on stdout"
        );
        parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr))
    }

    fn snapshot(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        walk(&self.flow, &mut files);
        walk(&self.authored, &mut files);
        files
    }
}

fn walk(dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(dir).expect("readable dir") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            walk(&path, files);
        } else {
            files.insert(path.clone(), fs::read(&path).expect("readable file"));
        }
    }
}

#[test]
fn a_bound_decision_reaches_the_worker_and_an_unbound_one_does_not() {
    let flow = Flow::standard();
    let worker = flow.view(&["--for", "worker", "--task", "1"]);

    for (present, why) in [
        ("by-id-because", "bound by task id"),
        ("by-id-option", "bound by task id"),
        ("by-file-because", "bound by a path on the row's files"),
        ("by-dir-because", "bound by a directory over a row's file"),
    ] {
        assert!(worker.contains(present), "{why}: {present}\n{worker}");
    }
    for absent in ["unbound-because", "unbound-option", "Other task's."] {
        assert!(!worker.contains(absent), "{absent} leaked:\n{worker}");
    }

    let other = flow.view(&["--for", "worker", "--task", "2"]);
    assert!(other.contains("unbound-because"), "{other}");
    assert!(!other.contains("by-id-because"), "{other}");
}

#[test]
fn the_worker_gets_intent_and_non_goals_but_not_the_rest_of_the_brief() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("Stop the retry storm."), "{worker}");
    assert!(worker.contains("No new helper."), "{worker}");
    for absent in [
        "Request-marker.",
        "Two files.",
        "A retry waits.",
        "Background-marker.",
    ] {
        assert!(!worker.contains(absent), "{absent} leaked:\n{worker}");
    }
}

#[test]
fn a_crlf_brief_reads_the_same_as_an_lf_one() {
    let crlf = BRIEF.replace('\n', "\r\n");
    let flow = Flow::seeded(Some(TASKS), PLAN, Some(crlf.as_bytes()));
    let lf = Flow::standard();
    for args in [
        &["--for", "worker", "--task", "1"][..],
        &["--for", "human"][..],
    ] {
        assert_eq!(flow.view(args), lf.view(args), "{args:?}");
    }
}

#[test]
fn a_brief_heading_in_a_fence_ends_no_section() {
    let brief = "## Intent\nBefore.\n```\n## Non-goals\nFenced-goal.\n```\nAfter.\n\n\
                 ## Non-goals\nReal-goal.\n";
    let flow = Flow::seeded(Some(TASKS), PLAN, Some(brief.as_bytes()));
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    let intent = worker
        .find("After.")
        .expect("the fence stays in the Intent");
    let real = worker.find("Real-goal.").expect("the real section is read");
    assert!(intent < real, "{worker}");
}

#[test]
fn a_brief_that_is_absent_says_so_to_the_worker() {
    let flow = Flow::seeded(Some(TASKS), PLAN, None);
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert_eq!(worker.matches("`brief.md` states nothing").count(), 2);
}

#[cfg(unix)]
#[test]
fn a_brief_link_leaving_the_authored_directory_inlines_nothing() {
    let flow = Flow::seeded(Some(TASKS), PLAN, None);
    let secret = flow.root.join("elsewhere.md");
    fs::write(&secret, "## Intent\nOutside-marker.\n").expect("outside file");
    std::os::unix::fs::symlink(&secret, flow.authored.join("brief.md")).expect("link");

    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(!worker.contains("Outside-marker"), "{worker}");
    assert_eq!(worker.matches("`brief.md` states nothing").count(), 2);

    let human = flow.view(&["--for", "human"]);
    assert!(!human.contains("Outside-marker"), "{human}");
    assert!(human.contains("`brief.md` does not exist"), "{human}");
}

#[test]
fn the_worker_gets_only_its_own_contracts() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("Bound-contract-claim."), "{worker}");
    assert!(worker.contains("cargo test join"), "{worker}");
    assert!(!worker.contains("Unbound-contract-claim."), "{worker}");
}

#[test]
fn the_worker_gets_the_row_and_every_spec_field() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    for present in [
        "Row-action-marker.",
        "Outcome-marker.",
        "Constraint-marker.",
        "Behaviour-marker.",
        "cargo test retry",
        "Premise-marker.",
        "Means-marker.",
        "it exists",
        "src/b.rs:40",
        "deep",
        "healthy",
    ] {
        assert!(worker.contains(present), "{present} missing:\n{worker}");
    }
    assert!(!worker.contains("Other-row-action."), "{worker}");
}

#[test]
fn each_file_carries_the_kind_its_note_declares() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    for line in [
        "- `src/new.rs`: new, noted (new)",
        "- `src/gone.rs`: delete, noted (deleted)",
        "- `src/a.rs`: edit, noted (new thread)",
        "- `src/tree/leaf.rs`: edit\n",
    ] {
        assert!(worker.contains(line), "{line} missing:\n{worker}");
    }
}

#[test]
fn a_cited_section_is_inlined_and_an_uncited_one_is_not() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("Locking-marker."), "{worker}");
    assert!(!worker.contains("Sidecars-marker."), "{worker}");
}

#[test]
fn a_dead_citation_stays_visible() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    let at = worker
        .find("design/store.md#vanished")
        .expect("the citation is named");
    assert!(
        worker[at..].contains("resolves to no section"),
        "the reader must be told:\n{worker}"
    );
}

#[test]
fn a_task_with_no_spec_says_so_to_the_worker() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "2"]);
    assert!(worker.contains("_No spec._"), "{worker}");
}

const REVIEW_STORE: &str = ".claude/review/t.toml";

const REVIEW: &str = r#"schema_version = 3

[[runs]]
id = "U1"
command = "review"
family = "code"
depth = "standard"
started = "2026-10-01T10:00:00Z"

[[cells]]
id = "C1"
run = "U1"
wave = 1
slice = ["src/**"]
concerns = ["correctness"]
agent = "review-finder"
reason = "proposed"
status = "covered"
sealed = true
note = "done"

[[findings]]
id = "F1"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 1
symbol = "alpha"
summary = "Fixed-summary-marker."
severity = "major"
failure_scenario = "Failure-marker."
fix = "Fix-marker."
effort = "small"
status = "scheduled"
apply_flow = "plan-view"
apply_task = "add-guard"

[[findings]]
id = "F2"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
line = 9
symbol = "beta"
summary = "Settled-summary-marker."
severity = "minor"
failure_scenario = "Other-failure-marker."
fix = "Other-fix-marker."
effort = "small"
status = "scheduled"
apply_flow = "plan-view"
apply_task = "add-guard"
"#;

fn linked_tasks(store: &str, fixes: &str, settles: &str) -> String {
    format!(
        "{TASKS}\n[[finding_links]]\nref = \"add-guard\"\nstore = \"{store}\"\nfixes = {fixes}\nsettles = {settles}\n"
    )
}

fn linked_flow(store: &str, fixes: &str, settles: &str) -> Flow {
    let tasks = linked_tasks(store, fixes, settles);
    let flow = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()));
    let review = flow.root.join(REVIEW_STORE);
    fs::create_dir_all(review.parent().expect("review dir")).expect("review dir");
    fs::write(&review, REVIEW).expect("review store");
    flow
}

#[test]
fn a_linked_task_shows_each_finding_it_fixes_or_settles() {
    let flow = linked_flow(REVIEW_STORE, "[\"F1\"]", "[\"F2\"]");
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    for present in [
        "## Findings",
        "### `F1` (fixes), from `.claude/review/t.toml`",
        "### `F2` (settles), from `.claude/review/t.toml`",
        "Fixed-summary-marker.",
        "Fix-marker.",
        "Failure-marker.",
        "Settled-summary-marker.",
        "Other-fix-marker.",
    ] {
        assert!(worker.contains(present), "{present} missing:\n{worker}");
    }
    let fixed = worker.find("Fixed-summary-marker.").expect("F1 shown");
    let settled = worker.find("Settled-summary-marker.").expect("F2 shown");
    assert!(fixed < settled, "{worker}");
    for absent in ["**lens:**", "**status:**", "**route:**", "**cell:**"] {
        assert!(
            !worker.contains(absent),
            "{absent} is outside the implementer projection:\n{worker}"
        );
    }
}

#[test]
fn a_finding_is_read_from_the_store_at_view_time() {
    let flow = linked_flow(REVIEW_STORE, "[\"F1\"]", "[]");
    fs::write(
        flow.root.join(REVIEW_STORE),
        REVIEW.replace("Fixed-summary-marker.", "Rewritten-summary-marker."),
    )
    .expect("rewrite the review store");
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("Rewritten-summary-marker."), "{worker}");
    assert!(!worker.contains("Fixed-summary-marker."), "{worker}");
}

#[test]
fn a_finding_link_to_an_absent_store_prints_one_line() {
    let flow = linked_flow(".claude/review/gone.toml", "[\"F1\", \"F2\"]", "[]");
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    let lines: Vec<&str> = worker
        .lines()
        .filter(|line| line.contains("gone.toml"))
        .collect();
    assert_eq!(lines.len(), 1, "{worker}");
    assert!(lines[0].contains("cannot be read"), "{worker}");
    assert!(worker.contains("Row-action-marker."), "{worker}");
}

#[test]
fn a_finding_the_store_does_not_hold_prints_one_line() {
    let flow = linked_flow(REVIEW_STORE, "[\"F1\", \"F9\"]", "[]");
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    let lines: Vec<&str> = worker.lines().filter(|line| line.contains("F9")).collect();
    assert_eq!(
        lines,
        ["_Finding `F9` (fixes) is not in `.claude/review/t.toml`._"],
        "{worker}"
    );
    assert!(worker.contains("Fixed-summary-marker."), "{worker}");
}

#[test]
fn a_finding_linked_to_another_task_stays_out_of_this_view() {
    let flow = linked_flow(REVIEW_STORE, "[\"F1\"]", "[]");
    let linked = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(linked.contains("## Findings"), "{linked}");
    let other = flow.view(&["--for", "worker", "--task", "2"]);
    assert_eq!(
        other,
        Flow::standard().view(&["--for", "worker", "--task", "2"])
    );
    assert!(!other.contains("## Findings"), "{other}");
}

#[test]
fn a_command_holding_backticks_survives_its_code_span() {
    let tasks = TASKS.replace(
        "check = \"cargo test retry\"",
        "check = \"test `date` = x\"",
    );
    let flow = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()));
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("`` test `date` = x ``"), "{worker}");
}

#[test]
fn human_prints_the_whole_plan_as_markdown() {
    let human = Flow::standard().view(&["--for", "human"]);
    for present in [
        "# plan-view",
        "Stop the retry storm.",
        "Background-marker.",
        "feature/retry",
        "by-id-because",
        "unbound-because",
        "Bound-contract-claim.",
        "Unbound-contract-claim.",
        "the store lands",
        "cargo test gate-marker",
        "Depends on the store.",
        "Row-action-marker.",
        "Other-row-action.",
        "Outcome-marker.",
        "Locking-marker.",
        "- [x] H2 (attended): done-handover-action When: Earlier.. Done when: Already true.. (after task 2)",
        "- [ ] H1 (restart): Restart open sessions. When: After the run.. Done when: The new command is listed.. (after task 1)",
        "`prove`: open",
        "Low risk.",
    ] {
        assert!(human.contains(present), "{present} missing:\n{human}");
    }
    assert!(!human.contains("Sidecars-marker."), "{human}");
    assert!(human.ends_with('\n'), "{human:?}");
    assert!(
        serde_json::from_str::<Value>(&human).is_err(),
        "human output is markdown"
    );
}

#[test]
fn view_decision_class() {
    let plan = PLAN
        .replacen("schema_version = 1", "schema_version = 4", 1)
        .replacen(
            "door = \"two-way\"\nbinds = [\"1\"]",
            "door = \"two-way\"\nclass = \"look\"\nbinds = [\"1\"]",
            1,
        );
    let flow = Flow::seeded(Some(TASKS), &plan, Some(BRIEF.as_bytes()));
    let human = flow.view(&["--for", "human"]);
    assert!(
        human.contains("agent-assumed, two-way door, look"),
        "{human}"
    );
    assert!(human.contains("user-stated, one-way door\n"), "{human}");
    assert_eq!(
        flow.digest()["counts"]["decisions"]["by_class"],
        json!({"look": 1})
    );
}

#[test]
fn human_shows_an_approval_and_the_audit_trail() {
    let plan = format!(
        "{PLAN}\n[[approval]]\ncommit = \"abc1234\"\nat = 2026-11-05T15:00:00Z\n\
         brief_sha256 = \"feed\"\nby = \"user\"\nreview = \"skipped-low-risk\"\n\
         reason = \"Approval-reason.\"\n"
    );
    let tasks = format!(
        "{TASKS}\n[[changes]]\nat = 2026-11-05\nref = \"add-guard\"\nfield = \"spec.outcome\"\n\
         old = \"old-outcome\"\nnew = \"new-outcome\"\nactor = \"orchestrator\"\n\
         reason = \"Change-reason.\"\n"
    );
    let human = Flow::seeded(Some(&tasks), &plan, Some(BRIEF.as_bytes())).view(&["--for", "human"]);
    for present in [
        "abc1234",
        "skipped-low-risk",
        "Approval-reason.",
        "spec.outcome",
        "old-outcome",
        "new-outcome",
        "Change-reason.",
    ] {
        assert!(human.contains(present), "{present} missing:\n{human}");
    }
}

#[test]
fn human_names_a_missing_brief() {
    let human = Flow::seeded(Some(TASKS), PLAN, None).view(&["--for", "human"]);
    assert!(human.contains("`brief.md` does not exist"), "{human}");
    assert!(human.contains("by-id-because"), "{human}");
}

#[test]
fn no_projection_writes_anything() {
    let flow = Flow::standard();
    let before = flow.snapshot();
    flow.view(&["--for", "human"]);
    flow.view(&["--for", "digest"]);
    flow.view(&["--for", "worker", "--task", "1"]);
    assert_eq!(flow.snapshot(), before);
}

#[test]
fn digest_counts_every_record() {
    let digest = Flow::standard().digest();
    assert_eq!(digest["ok"], json!(true));
    assert_eq!(digest["slug"], json!(SLUG));
    assert_eq!(
        digest["counts"],
        json!({
            "decisions": {
                "total": 4,
                "surfaced": 1,
                "vetoed": 0,
                "agent_assumed": 1,
                "one_way": 1,
            },
            "contracts": 2,
            "tasks": {
                "total": 2,
                "pending": 1,
                "in_progress": 1,
                "done": 0,
                "failed": 0,
                "deferred": 0,
                "parked": 0,
            },
            "specs": 1,
            "milestones": {"total": 2, "deferred": 1, "dropped": 0},
            "runs": 3,
            "handovers": {"total": 2, "undone": 1},
            "approvals": 0,
            "changes": 0,
        })
    );
}

#[test]
fn a_dropped_milestone_shows_its_drop_reason_and_serves_nothing() {
    let extras = r#"[[milestones]]
id = "C"
rationale = "the extras land"
gates = []
serves = ["S3"]
elaboration = "deferred"
defer_reason = "waits for A to land"

[[items]]
id = 1
"#;
    let tasks = TASKS
        .replacen(
            "elaboration = \"upfront\"",
            "serves = [\"S1\"]\nelaboration = \"upfront\"",
            1,
        )
        .replacen("[[items]]\nid = 1\n", extras, 1);
    let flow = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()));
    let waiting = flow.view(&["--for", "human"]);
    assert!(
        waiting.contains("**Deferred because:** waits for A to land"),
        "{waiting}"
    );
    assert_eq!(flow.digest()["milestones"][1]["id"], json!("C"));

    flow.command()
        .args(["plan", "milestone", "drop", "--slug", SLUG, "--id", "C"])
        .args(["--reason", "nobody needs it any more"])
        .assert()
        .success();

    let human = flow.view(&["--for", "human"]);
    assert!(
        human.contains("**Dropped because:** nobody needs it any more"),
        "{human}"
    );
    assert!(
        !human.contains("**Deferred because:** waits for A to land"),
        "{human}"
    );
    let digest = flow.digest();
    assert_eq!(
        digest["milestones"],
        json!([{"id": "A", "serves": ["S1"]}]),
        "{digest}"
    );
    assert_eq!(
        digest["counts"]["milestones"],
        json!({"total": 3, "deferred": 1, "dropped": 1})
    );
}

#[test]
fn digest_lists_what_is_still_open() {
    let digest = Flow::standard().digest();
    assert_eq!(
        digest["open_items"],
        json!({
            "unanswered_decisions": [{"id": "D1", "decision": "Use the helper."}],
            "open_runs": ["prove"],
            "undone_handovers": [
                {
                    "id": "H1",
                    "reason": "restart",
                    "action": "Restart open sessions.",
                    "when": "After the run.",
                    "done_when": "The new command is listed.",
                    "source_task": 1
                }
            ],
            "tasks_without_spec": [2],
            "failed_tasks": [],
            "parked_tasks": [],
            "deferred_milestones": [{"id": "B", "reason": "Depends on the store."}],
        })
    );
}

#[test]
fn a_parked_task_is_counted_and_listed_as_open() {
    let tasks = TASKS.replacen("status = \"in-progress\"", "status = \"parked\"", 1);
    let digest = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes())).digest();
    assert_eq!(digest["counts"]["tasks"]["parked"], json!(1));
    assert_eq!(digest["counts"]["tasks"]["in_progress"], json!(0));
    assert_eq!(digest["open_items"]["parked_tasks"], json!([1]));
    assert_eq!(digest["open_items"]["failed_tasks"], json!([]));
}

#[test]
fn a_premise_shows_its_recorded_verdict_to_the_worker() {
    let plain = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(!plain.contains("(Probe: "), "{plain}");

    let tasks = TASKS.replace(
        "at = \"base\" }]",
        "at = \"base\", probe = { at = \"def5678\", neg_rc = 1, verdict = \"fails\" } }]",
    );
    let worker = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("(Probe: fails at `def5678`)"),
        "the premise must carry its verdict:\n{worker}"
    );
}

#[test]
fn an_accept_check_shows_whether_it_writes_the_build() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Check: `cargo test retry`\n  - Writes build: no\n"),
        "an explicit false must read as no:\n{worker}"
    );

    let tasks = TASKS.replace("writes_build = false, ", "");
    let worker = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Check: `cargo test retry`\n  - Writes build: yes\n"),
        "an absent writes_build must read as yes:\n{worker}"
    );

    let tasks = TASKS.replace("check = \"cargo test retry\"", "check = \"\"");
    assert_ne!(tasks, TASKS);
    let worker = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Check: none yet\n"),
        "an empty check must read as none yet:\n{worker}"
    );
    assert!(
        !worker.contains("Writes build"),
        "an empty check must print no Writes build line:\n{worker}"
    );
}

#[test]
fn task_check_line_closes_the_workers_checks_and_names_its_task() {
    let flow = Flow::standard();
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    let call = "`tomlctl plan task-check --slug plan-view --task 1`";
    let at = worker
        .find(call)
        .unwrap_or_else(|| panic!("no task-check call:\n{worker}"));
    let accept = worker.find("**Accept:**").expect("an accept block");
    let premises = worker.find("**Premises:**").expect("a premises block");
    assert!(accept < at && at < premises, "{worker}");

    let other = flow.view(&["--for", "worker", "--task", "2"]);
    assert!(
        other.contains("`tomlctl plan task-check --slug plan-view --task 2`"),
        "a row with no spec still names its call:\n{other}"
    );
    let human = flow.view(&["--for", "human"]);
    assert!(!human.contains("plan task-check"), "{human}");
}

#[test]
fn worker_view_prints_run_by() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Writes build: no\n  - Run by: worker\n"),
        "an unlabelled non-building check is the worker's:\n{worker}"
    );

    let tasks = TASKS.replace("writes_build = false, ", "");
    let worker = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Writes build: yes\n  - Run by: gate\n"),
        "a building check is the gate's:\n{worker}"
    );

    let tasks = TASKS.replace(
        "writes_build = false, ",
        "writes_build = false, run_by = \"gate\", ",
    );
    let worker = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Writes build: no\n  - Run by: gate\n"),
        "a gate-owned store read keeps its Writes build line:\n{worker}"
    );

    let tasks = TASKS.replace(
        "writes_build = false, ",
        "writes_build = true, run_by = \"covered\", covered_by = \"cargo test gate-marker\", ",
    );
    let worker = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("  - Run by: gate (covered by `cargo test gate-marker`)\n"),
        "a covered check names its gate:\n{worker}"
    );
}

#[test]
fn worker_view_lists_undone_handovers_its_task_first() {
    let worker = Flow::standard().view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains(
            "## Handovers the plan holds\n\n\
             - H1 (restart): Restart open sessions. When: After the run.. (after task 1)\n"
        ),
        "an undone handover must reach the worker:\n{worker}"
    );
    assert!(!worker.contains("done-handover-action"), "{worker}");

    let plan = PLAN.replace("done = true", "done = false");
    let worker = Flow::seeded(Some(TASKS), &plan, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "2"]);
    let own = worker.find("- H2 (attended)").expect(&worker);
    let other = worker.find("- H1 (restart)").expect(&worker);
    assert!(
        own < other,
        "the task's own handover comes first:\n{worker}"
    );

    let plan = PLAN.replace("done = false", "done = true");
    let worker = Flow::seeded(Some(TASKS), &plan, Some(BRIEF.as_bytes()))
        .view(&["--for", "worker", "--task", "1"]);
    assert!(!worker.contains("Handovers"), "{worker}");
}

#[test]
fn an_answered_surfaced_decision_is_not_open() {
    let plan = PLAN.replacen(
        "provenance = \"agent-assumed\"",
        "provenance = \"user-confirmed\"",
        1,
    );
    let digest = Flow::seeded(Some(TASKS), &plan, Some(BRIEF.as_bytes())).digest();
    assert_eq!(digest["open_items"]["unanswered_decisions"], json!([]));
}

#[test]
fn digest_carries_the_stage_inputs() {
    let flow = Flow::standard();
    let digest = flow.digest();
    let inputs = &digest["stage_inputs"];
    assert_eq!(
        inputs["brief"],
        json!({"exists": true, "empty_sections": [], "changed_since_approval": false})
    );
    assert_eq!(inputs["tasks_store"], json!(true));
    assert_eq!(inputs["review_store"], json!(false));
    assert_eq!(inputs["audit"], json!(false));
    assert_eq!(inputs["approval"], Value::Null);
    let states: Vec<&str> = inputs["runs"]
        .as_array()
        .expect("runs")
        .iter()
        .map(|run| run["state"].as_str().expect("a state"))
        .collect();
    assert_eq!(states, ["finished", "open", "skipped"]);
    assert_eq!(inputs["runs"][1]["session"], json!("sess_prove"));
    assert_eq!(inputs["runs"][0]["session"], json!(""));
    assert!(
        inputs["check"]["errors"].as_u64().expect("a count") > 0,
        "task 2 has no spec: {inputs}"
    );
    let classes = inputs["check"]["classes"].to_string();
    assert!(classes.contains("plan/task-no-spec"), "{classes}");
    assert!(classes.contains("plan/design-anchor-dead"), "{classes}");
    assert_eq!(digest.get("stage"), None, "the stage is `plan stage`'s");

    fs::write(
        flow.flow.join(tomlctl::layout::REVIEW_STORE_FILE),
        "schema_version = 3\n",
    )
    .expect("review store");
    assert_eq!(flow.digest()["stage_inputs"]["review_store"], json!(true));
}

#[test]
fn digest_names_the_brief_sections_still_empty() {
    let brief = "## Intent\n<!-- what\nmust hold -->\n\n### Later\n\n## Non-goals\nNone.\n";
    let digest = Flow::seeded(Some(TASKS), PLAN, Some(brief.as_bytes())).digest();
    assert_eq!(
        digest["stage_inputs"]["brief"]["empty_sections"],
        json!(["Intent", "Scope budget", "Success criteria"])
    );
}

#[test]
fn digest_notices_a_brief_changed_after_approval() {
    let approved = |digest: &str| {
        format!(
            "{PLAN}\n[[approval]]\ncommit = \"abc1234\"\nat = 2026-11-05T15:00:00Z\n\
             brief_sha256 = \"{digest}\"\nby = \"user\"\nreview = \"ran\"\n"
        )
    };
    let stale = Flow::seeded(Some(TASKS), &approved("feed"), Some(BRIEF.as_bytes())).digest();
    assert_eq!(
        stale["stage_inputs"]["brief"]["changed_since_approval"],
        json!(true)
    );
    assert_eq!(
        stale["stage_inputs"]["approval"]["commit"],
        json!("abc1234")
    );

    use sha2::{Digest, Sha256};
    let hex: String = Sha256::digest(BRIEF.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let crlf = BRIEF.replace('\n', "\r\n");
    let same = Flow::seeded(Some(TASKS), &approved(&hex), Some(crlf.as_bytes())).digest();
    assert_eq!(
        same["stage_inputs"]["brief"]["changed_since_approval"],
        json!(false),
        "line endings alone are no change"
    );
}

#[test]
fn digest_of_a_draft_with_no_tasks_store_reports_rather_than_refuses() {
    let plan = "schema_version = 1\n";
    let brief = "# plan-view\n\n## Intent\n\n## Non-goals\n";
    let digest = Flow::seeded(None, plan, Some(brief.as_bytes())).digest();
    let inputs = &digest["stage_inputs"];
    assert_eq!(inputs["tasks_store"], json!(false));
    assert_eq!(inputs["check"], Value::Null);
    assert_eq!(
        inputs["brief"]["empty_sections"],
        json!(["Intent", "Non-goals", "Scope budget", "Success criteria"])
    );
    assert_eq!(digest["counts"]["tasks"]["total"], json!(0));
}

#[test]
fn digest_with_no_brief_reports_every_section_empty() {
    let digest = Flow::seeded(Some(TASKS), PLAN, None).digest();
    assert_eq!(
        digest["stage_inputs"]["brief"],
        json!({
            "exists": false,
            "empty_sections": ["Intent", "Non-goals", "Scope budget", "Success criteria"],
            "changed_since_approval": false,
        })
    );
}

#[test]
fn max_chars_caps_the_digest() {
    let flow = Flow::standard();
    let stdout = flow.view(&["--for", "digest", "--max-chars", "4"]);
    let digest: Value = serde_json::from_str(&stdout).expect("still one JSON object");
    assert_eq!(
        digest["open_items"]["unanswered_decisions"][0]["decision"],
        json!("Use …(+11)")
    );
    assert_eq!(digest["counts"]["contracts"], json!(2));
}

#[test]
fn a_shaping_flag_the_digest_cannot_apply_fails_the_read() {
    let err = Flow::standard().refused(&["--for", "digest", "--get", "nowhere"]);
    assert!(
        err["message"]
            .as_str()
            .is_some_and(|m| m.contains("nowhere")),
        "{err}"
    );
}

#[test]
fn the_markdown_projections_refuse_shaping_flags() {
    let flow = Flow::standard();
    for args in [
        &["--for", "human", "--select", "slug"][..],
        &["--for", "worker", "--task", "1", "--lines"][..],
    ] {
        let err = flow.refused(args);
        assert_eq!(err["kind"], json!("validation"), "{args:?}: {err}");
        assert!(
            err["message"]
                .as_str()
                .is_some_and(|m| m.contains("for JSON use `plan view --for digest`")),
            "{args:?}: {err}"
        );
    }
}

#[test]
fn max_chars_text_cuts_the_markdown_projection() {
    let flow = Flow::standard();
    let whole = flow.view(&["--for", "human"]);
    let cut = flow.view(&["--for", "human", "--max-chars", "4"]);
    let head: String = whole.chars().take(4).collect();
    assert!(cut.starts_with(&format!("{head}…(+")), "{cut:?}");
    assert!(cut.ends_with(")\n"), "{cut:?}");
}

#[test]
fn worker_without_a_task_is_a_validation_refusal() {
    let err = Flow::standard().refused(&["--for", "worker"]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(
        err["message"]
            .as_str()
            .is_some_and(|m| m.contains("--task")),
        "{err}"
    );
}

#[test]
fn an_unknown_audience_is_a_validation_refusal_naming_the_choices() {
    let err = Flow::standard().refused(&["--for", "auditor"]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().expect("a message");
    for word in ["auditor", "human", "digest", "worker"] {
        assert!(message.contains(word), "{message}");
    }
}

#[test]
fn a_task_on_another_audience_is_refused_rather_than_ignored() {
    let flow = Flow::standard();
    for role in ["human", "digest"] {
        let err = flow.refused(&["--for", role, "--task", "1"]);
        assert_eq!(err["kind"], json!("validation"), "{role}: {err}");
    }
}

#[test]
fn an_unknown_task_is_not_found() {
    let err = Flow::standard().refused(&["--for", "worker", "--task", "99"]);
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    assert!(
        err["message"].as_str().is_some_and(|m| m.contains("99")),
        "{err}"
    );
}

#[test]
fn a_flow_with_no_plan_store_is_not_found() {
    let flow = Flow::standard();
    fs::remove_file(flow.flow.join("plan.toml")).expect("removed");
    let err = flow.refused(&["--for", "human"]);
    assert_eq!(err["kind"], json!("not_found"), "{err}");
}

const GENERATED: &str = r#"[[generators]]
id = "sheet"
inputs = ["src/a.rs"]
outputs = ["src/a.gen.rs", "src/new.rs"]
regenerate = "make sheet"
check = "make sheet-check"
"#;

fn write_generated(flow: &Flow, text: &str) {
    let dir = flow.root.join(".claude");
    fs::create_dir_all(&dir).expect("claude dir");
    fs::write(dir.join("generated.toml"), text).expect("generated.toml");
}

#[test]
fn a_touched_generator_prints_its_outputs_command_and_not_held_note() {
    let flow = Flow::standard();
    write_generated(&flow, GENERATED);
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("**Generators:**"), "{worker}");
    assert!(
        worker.contains(
            "`sheet`: outputs `src/a.gen.rs`, `src/new.rs`, regenerate with `make sheet`"
        ),
        "{worker}"
    );
    assert!(
        worker.contains("`src/a.gen.rs` not in this task's files: ask for it with a scope request"),
        "{worker}"
    );
    assert!(!worker.contains("`src/new.rs` not in"), "{worker}");
}

#[test]
fn an_untouched_generator_prints_nothing() {
    let flow = Flow::standard();
    write_generated(&flow, GENERATED);
    let worker = flow.view(&["--for", "worker", "--task", "2"]);
    assert!(!worker.contains("Generators"), "{worker}");
}

#[test]
fn a_malformed_generator_config_leaves_the_view_whole() {
    let flow = Flow::standard();
    write_generated(&flow, "[[generators]]\nid = \"sheet\"\n");
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(worker.contains("malformed"), "{worker}");
    assert!(worker.contains("\"sheet\""), "{worker}");
    assert!(
        worker.contains("- `src/new.rs`: new, noted (new)"),
        "{worker}"
    );
}

#[test]
fn a_task_bind_reaches_a_row_on_the_bound_tasks_files() {
    let tasks = format!(
        "{TASKS}\n[[items]]\nid = 3\nref = \"fix-work\"\ntitle = \"Fix work\"\neffort = \"S\"\nstatus = \"pending\"\nmilestone = \"B\"\nfiles = [\"src/a.rs\"]\nneeds = []\ncoupling = []\naction = \"Fix-row-action.\"\n"
    );
    let flow = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()));

    let fix = flow.view(&["--for", "worker", "--task", "3"]);
    assert!(fix.contains("by-id-because"), "{fix}");

    let other = flow.view(&["--for", "worker", "--task", "2"]);
    assert!(!other.contains("by-id-because"), "{other}");
}

const THROUGH_HEADING: &str = "## Decisions reaching this task through earlier work";

fn row(id: u32, milestone: &str, files: &[&str]) -> String {
    let files: Vec<String> = files.iter().map(|f| format!("\"{f}\"")).collect();
    format!(
        "\n[[items]]\nid = {id}\nref = \"row-{id}\"\ntitle = \"Row {id}\"\neffort = \"S\"\n\
         status = \"pending\"\nmilestone = \"{milestone}\"\nfiles = [{}]\nneeds = []\n\
         coupling = []\naction = \"Row-{id}-action.\"\n",
        files.join(", ")
    )
}

/// The standard flow plus rows 3 and 4 in milestone B, each holding `src/a.rs`,
/// and a classed decision bound to row 3.
fn holders_flow() -> Flow {
    let tasks = format!(
        "{TASKS}{}{}",
        row(3, "B", &["src/a.rs"]),
        row(4, "B", &["src/a.rs"])
    );
    let plan = format!(
        "{PLAN}\n[[decision]]\nid = \"D5\"\ndecision = \"Latest-holder decision.\"\n\
         provenance = \"agent-assumed\"\ndoor = \"two-way\"\nclass = \"architecture\"\n\
         binds = [\"3\"]\nrejected = [{{ option = \"latest-option\", because = \"latest-because\" }}]\n"
    );
    Flow::seeded(Some(&tasks), &plan, Some(BRIEF.as_bytes()))
}

#[test]
fn bind_latest_holder_older_holders_decision_is_listed_not_printed() {
    let flow = holders_flow();
    let worker = flow.view(&["--for", "worker", "--task", "4"]);

    assert!(!worker.contains("by-id-because"), "{worker}");
    assert!(!worker.contains("### D1:"), "{worker}");
    let (_, listed) = worker
        .split_once(THROUGH_HEADING)
        .unwrap_or_else(|| panic!("no listed decisions:\n{worker}"));
    assert!(
        listed.contains("- D1, through task 1 and `src/a.rs`\n"),
        "{worker}"
    );
}

#[test]
fn bind_latest_holder_decision_is_printed_in_full() {
    let flow = holders_flow();
    let worker = flow.view(&["--for", "worker", "--task", "4"]);
    let (full, _) = worker
        .split_once(THROUGH_HEADING)
        .unwrap_or_else(|| panic!("no listed decisions:\n{worker}"));
    assert!(full.contains("### D5: Latest-holder decision."), "{worker}");
    assert!(full.contains("latest-because"), "{worker}");
    assert!(!worker.contains("- D5"), "{worker}");

    let between = flow.view(&["--for", "worker", "--task", "3"]);
    assert!(between.contains("by-id-because"), "{between}");
    assert!(!between.contains(THROUGH_HEADING), "{between}");
}

#[test]
fn bind_latest_holder_keeps_a_fix_rows_decisions() {
    let tasks = format!("{TASKS}{}", row(3, "B", &["src/a.rs", "src/b.rs"]));
    let flow = Flow::seeded(Some(&tasks), PLAN, Some(BRIEF.as_bytes()));
    let fix = flow.view(&["--for", "worker", "--task", "3"]);

    for present in ["by-id-because", "unbound-because"] {
        assert!(fix.contains(present), "{present}:\n{fix}");
    }
    assert!(!fix.contains(THROUGH_HEADING), "{fix}");
}

/// The view of the last of `holders`, rows 3 onwards of milestone B, with a
/// decision `D<id>` bound to each row before it.
fn folder_view(holders: &[&[&str]]) -> String {
    let mut tasks = TASKS.to_string();
    let mut plan = PLAN.to_string();
    let last = holders.len() as u32 + 2;
    for (id, files) in (3..).zip(holders) {
        tasks.push_str(&row(id, "B", files));
        if id < last {
            plan.push_str(&format!(
                "\n[[decision]]\nid = \"D{id}\"\ndecision = \"Row {id}'s decision.\"\n\
                 provenance = \"agent-assumed\"\ndoor = \"two-way\"\nbinds = [\"{id}\"]\n"
            ));
        }
    }
    Flow::seeded(Some(&tasks), &plan, Some(BRIEF.as_bytes())).view(&[
        "--for",
        "worker",
        "--task",
        &last.to_string(),
    ])
}

#[test]
fn bind_latest_holder_reaches_through_a_folder_in_both_directions() {
    for (earlier, later) in [("lib/", "lib/x.rs"), ("lib/x.rs", "lib"), ("lib", "lib/")] {
        let worker = folder_view(&[&[earlier], &[later]]);
        assert!(worker.contains("### D3:"), "{earlier} {later}:\n{worker}");
        assert!(!worker.contains(THROUGH_HEADING), "{worker}");
    }
    let apart = folder_view(&[&["lib"], &["library/x.rs"]]);
    assert!(!apart.contains("D3"), "{apart}");
}

#[test]
fn bind_latest_holder_counts_a_folders_holder_in_its_place() {
    for (first, second, listed) in [
        ("lib/x.rs", "lib/", "- D3, through task 3 and `lib/x.rs`\n"),
        ("lib/", "lib/x.rs", "- D3, through task 3 and `lib/`\n"),
    ] {
        let worker = folder_view(&[&[first], &[second], &["lib/x.rs"]]);
        assert!(worker.contains("### D4:"), "{worker}");
        assert!(!worker.contains("### D3:"), "{worker}");
        assert!(worker.contains(listed), "{worker}");
    }
}

#[test]
fn bind_latest_holder_keeps_a_path_no_later_row_held_whole() {
    let file = folder_view(&[&["lib"], &["lib/y.rs"], &["lib/x.rs"]]);
    assert!(file.contains("### D3:"), "{file}");
    assert!(!file.contains("D4"), "{file}");

    let folder = folder_view(&[&["lib/x.rs"], &["lib/y.rs"], &["lib"]]);
    for present in ["### D3:", "### D4:"] {
        assert!(folder.contains(present), "{present}:\n{folder}");
    }
}

#[test]
fn bind_latest_holder_leaves_the_human_view_whole() {
    let flow = holders_flow();
    let human = flow.view(&["--for", "human"]);
    for present in ["by-id-because", "latest-because"] {
        assert!(human.contains(present), "{present}:\n{human}");
    }
    assert!(!human.contains(THROUGH_HEADING), "{human}");
}

/// Twenty rows hold `src/hub.rs` across two milestones and a late row 21 holds it
/// too; decision `k` binds row `(k - 1) % 20 + 1`, and `also_late` binds row 21 to
/// every decision as well, which prints all of them in full.
fn hub_flow(also_late: bool) -> Flow {
    let mut tasks = String::from(
        "schema_version = 8\nlast_updated = 2026-11-05\n\n\
         [[milestones]]\nid = \"A\"\nrationale = \"first\"\n\n\
         [[milestones]]\nid = \"B\"\nrationale = \"second\"\n",
    );
    for id in 1..=21u32 {
        let milestone = if id <= 10 { "A" } else { "B" };
        let own = format!("src/f{id}.rs");
        tasks.push_str(&row(id, milestone, &["src/hub.rs", &own]));
    }
    let mut plan = String::from("schema_version = 1\n");
    for k in 1..=40u32 {
        let target = (k - 1) % 20 + 1;
        let binds = if also_late {
            format!("\"{target}\", \"21\"")
        } else {
            format!("\"{target}\"")
        };
        plan.push_str(&format!(
            "\n[[decision]]\nid = \"D{k}\"\ndecision = \"Hub decision {k} settles how the \
             shared module treats its callers.\"\nwhy = \"The shared module is read by every \
             row, so decision {k} records the reason its callers rely on the current \
             behaviour and what a change would cost them.\"\nprovenance = \"agent-assumed\"\n\
             door = \"two-way\"\nclass = \"architecture\"\nbinds = [{binds}]\n\
             evidence = \"Read the shared module and its twenty callers for decision {k}.\"\n\
             if_false = \"Decision {k} is reopened and each caller is checked again.\"\n\
             rejected = [{{ option = \"Alternative {k}\", because = \"It would move the \
             cost of decision {k} onto every caller.\" }}]\n"
        ));
    }
    Flow::seeded(Some(&tasks), &plan, Some(BRIEF.as_bytes()))
}

#[test]
fn size_hub_row() {
    let narrowed = hub_flow(false).view(&["--for", "worker", "--task", "21"]);
    let fanned = hub_flow(true).view(&["--for", "worker", "--task", "21"]);

    let (full, listed) = narrowed
        .split_once(THROUGH_HEADING)
        .unwrap_or_else(|| panic!("no listed decisions:\n{narrowed}"));
    let printed: Vec<&str> = full
        .lines()
        .filter(|line| line.starts_with("### D"))
        .collect();
    assert_eq!(
        printed,
        [
            "### D20: Hub decision 20 settles how the shared module treats its callers.",
            "### D40: Hub decision 40 settles how the shared module treats its callers.",
        ],
        "{narrowed}"
    );
    for k in (1..=40u32).filter(|k| k % 20 != 0) {
        let target = (k - 1) % 20 + 1;
        let line = format!("- D{k} (architecture), through task {target} and `src/hub.rs`\n");
        assert!(listed.contains(&line), "{line}:\n{narrowed}");
    }
    assert_eq!(
        fanned.lines().filter(|l| l.starts_with("### D")).count(),
        40,
        "{fanned}"
    );
    assert!(
        narrowed.len() * 2 < fanned.len(),
        "the narrowed view is {} bytes, the fully fanned-out view {} bytes",
        narrowed.len(),
        fanned.len()
    );
}

const OWNERS: &str = r#"schema_version = 1

[[owners]]
id = "O1"
concern = "retry pacing"
owner = "src/a.rs"
source = "by hand"
added = 2026-02-01
"#;

#[test]
fn owner_lines_name_the_concerns_a_rows_files_touch() {
    let flow = Flow::standard();
    fs::write(flow.root.join(".claude/owners.toml"), OWNERS).expect("owners.toml");
    let held = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(
        held.contains("**Owners:**\n\n- retry pacing: owned by `src/a.rs`\n"),
        "{held}"
    );
    let apart = flow.view(&["--for", "worker", "--task", "2"]);
    assert!(!apart.contains("**Owners:**"), "{apart}");
}

#[test]
fn owner_lines_name_the_symbol_while_the_file_holds_it() {
    let flow = Flow::standard();
    let store = OWNERS.replace("source", "symbol = \"pace::next_retry\"\nsource");
    fs::write(flow.root.join(".claude/owners.toml"), store).expect("owners.toml");
    fs::create_dir_all(flow.root.join("src")).expect("src");
    for (text, owner) in [
        ("fn next_retry() {}\n", "src/a.rs::pace::next_retry"),
        ("fn next_try() {}\n", "src/a.rs"),
    ] {
        fs::write(flow.root.join("src/a.rs"), text).expect("src/a.rs");
        let held = flow.view(&["--for", "worker", "--task", "1"]);
        assert!(
            held.contains(&format!("- retry pacing: owned by `{owner}`\n")),
            "{held}"
        );
    }
}

#[test]
fn owner_lines_name_a_malformed_store_without_failing_the_view() {
    let flow = Flow::standard();
    fs::write(flow.root.join(".claude/owners.toml"), "owners = 3\n").expect("owners.toml");
    let worker = flow.view(&["--for", "worker", "--task", "1"]);
    assert!(
        worker.contains("`.claude/owners.toml` is malformed: "),
        "{worker}"
    );
}

const SURFACE: &str = r#"
[[milestones.surfaces]]
id = "library"
job = "find one book among many"
replaces = true
paths = ["web/library/**"]
direction = "docs/shelf.png"
patch = "runs/shelf.patch"
passages = ["Tables"]
states = [
    { name = "library-02", shows = "four hundred books", size = "1280x800", theme = "light", must_fit = true },
    { name = "library-02", shows = "the same at night", theme = "dark" },
]
must_haves = [
    { text = "a count of the books", by = "drafter" },
    { text = "the title stays readable", by = "user" },
]
parts = [{ use = "choose a filter", part = "SegmentedControl", how = "reused", why = "named for this|use" }]
"#;

const DESIGN_HOME: &str = r#"document = "docs/DESIGN.md"
grade = "settled"
graded_on = 2026-01-31
reason = "looked at twice"
core = ["Look"]
firm = ["Nothing scrolls sideways"]

[[area]]
name = "shelves"
grade = "forming"
paths = ["web/library/**"]
passages = ["Shelves"]
reason = "still open"
"#;

const DESIGN_DOCUMENT: &str = "## Look\nLook-marker.\n\n## Layout\nLayout-marker.\n\n\
    **Nothing scrolls sideways.** Firm-marker.\n\n## Tables\nTables-marker.\n\n\
    ## Shelves\nShelves-marker.\n\n## Character\nCharacter-marker.\n\n\
    ## Liked and disliked\nLiked-marker.\n\n## Open questions\nOpen-marker.\n";

/// The standard flow, its first row building the surface `library`.
fn surface_flow(changes: &str) -> Flow {
    let tasks = TASKS
        .replacen(
            "executor = \"deep\"\n",
            "executor = \"deep\"\nsurface = \"library\"\n",
            1,
        )
        .replacen(
            "gates = [\"cargo test gate-marker\"]\nelaboration = \"upfront\"\ndefer_reason = \"\"\n",
            &format!(
                "gates = [\"cargo test gate-marker\"]\nelaboration = \"upfront\"\ndefer_reason = \"\"\n{SURFACE}"
            ),
            1,
        );
    let flow = Flow::seeded(
        Some(&format!("{tasks}{changes}")),
        PLAN,
        Some(BRIEF.as_bytes()),
    );
    fs::write(flow.root.join(".claude/design.toml"), DESIGN_HOME).expect("design.toml");
    fs::write(flow.root.join("docs/DESIGN.md"), DESIGN_DOCUMENT).expect("the document");
    fs::write(
        flow.root.join(".claude/ui-capture.toml"),
        "command = \"bun run shots\"\nthemes = [\"light\", \"dark\"]\n",
    )
    .expect("ui-capture.toml");
    flow
}

fn worker_of(flow: &Flow, task: &str) -> String {
    flow.view(&["--for", "worker", "--task", task])
}

#[test]
fn surface_section_gives_the_builder_all_it_has_to_keep() {
    let worker = worker_of(&surface_flow(""), "1");
    for line in [
        "**Job:** find one book among many\n",
        "**Grade:** forming in the area shelves: still open\n",
        "- `library-02`: four hundred books (1280x800, theme light, must fit its window)\n",
        "- `library-02+dark`: the same at night (theme dark)\n",
        "- the title stays readable (the user's)\n- a count of the books (the drafter's, which blocks nothing)\n",
        "| choose a filter | SegmentedControl | reused | named for this\\|use |\n",
        "`docs/shelf.png`",
        "`runs/shelf.patch`",
        "**Capture command:** `bun run shots`\n",
        "- `.implement-runs/plan-view/ui/A/library/before`: ",
        "- `.implement-runs/plan-view/ui/A/library/round-1`: ",
        "- `.implement-runs/plan-view/ui/A/library/round-2`: ",
        "Look-marker.",
        "Firm-marker.",
        "Tables-marker.",
        "Shelves-marker.",
        "Character-marker.",
        "Liked-marker.",
        "- `docs/DESIGN.md`: Layout; Open questions\n",
        "firm: it blocks at every grade)",
    ] {
        assert!(worker.contains(line), "{line}\n{worker}");
    }
    for absent in ["Layout-marker.", "Open-marker.", "round-change"] {
        assert!(!worker.contains(absent), "{absent}\n{worker}");
    }
}

#[test]
fn surface_section_is_absent_for_a_row_that_builds_none() {
    let with = surface_flow("");
    let without = Flow::standard();
    assert_eq!(worker_of(&with, "2"), worker_of(&without, "2"));
    assert!(!worker_of(&without, "1").contains("## Surface"));
}

#[test]
fn surface_row_minted_by_a_change_opens_that_changes_round_alone() {
    let change = "\n[[changes]]\nat = 2026-11-06T10:00:00Z\nref = \"add-guard\"\nfield = \"*\"\n\
                  old = \"\"\nnew = \"Add guard\"\nactor = \"implement\"\n\
                  reason = \"look A round 2: the shelf is too dark\"\n";
    let worker = worker_of(&surface_flow(change), "1");
    assert!(worker.contains("library/round-change-2`: "), "{worker}");
    assert!(worker.contains("library/final`: "), "{worker}");
    for absent in ["library/round-1`", "library/round-2`"] {
        assert!(!worker.contains(absent), "{absent}\n{worker}");
    }
}

#[test]
fn surface_section_names_a_problem_without_failing_the_view() {
    let flow = surface_flow("");
    fs::write(flow.root.join(".claude/design.toml"), "grade = 3\n").expect("design.toml");
    fs::write(flow.root.join(".claude/ui-capture.toml"), "command = 3\n").expect("config");
    let worker = worker_of(&flow, "1");
    assert!(worker.contains("**Grade:** unknown: "), "{worker}");
    assert!(
        worker.contains("**Capture command:** unknown: "),
        "{worker}"
    );
    assert!(worker.contains("the title stays readable"), "{worker}");

    fs::remove_file(flow.root.join(".claude/design.toml")).expect("removed");
    assert!(worker_of(&flow, "1").contains("**Grade:** none, since"));
}

const USABLE_HEADING: &str = "## What you can use";

/// A row of `milestone` with a `deep` spec.
fn worker_row(id: u32, milestone: &str, status: &str, files: &[&str], needs: &[u32]) -> String {
    let item = row(id, milestone, files)
        .replace("status = \"pending\"", &format!("status = \"{status}\""))
        .replace("needs = []", &format!("needs = {needs:?}"));
    format!("{item}\n[[specs]]\nref = \"row-{id}\"\nexecutor = \"deep\"\n")
}

fn file_note(id: u32, file: &str, note: &str) -> String {
    format!("\n[[file_notes]]\nref = \"row-{id}\"\nfile = \"{file}\"\nnote = \"{note}\"\n")
}

fn usable_flow(rows: &[String], plan: &str) -> Flow {
    let tasks = format!("{TASKS}{}", rows.concat());
    Flow::seeded(Some(&tasks), plan, Some(BRIEF.as_bytes()))
}

fn write_run_note(flow: &Flow, task: u32, text: &str) {
    let dir = flow.authored.join("notes/run");
    fs::create_dir_all(&dir).expect("the notes directory");
    fs::write(dir.join(format!("task-{task}.md")), text).expect("the run note");
}

fn providing_note(symbol: &str) -> String {
    format!(
        "Status: done — {symbol} landed\n\n```toml run-note\nfiles_touched = [\"src/touched.rs\"]\n\n\
         [[provides]]\nsymbol = \"{symbol}\"\npath = \"src/dates.rs\"\nuse = \"parse an\\nISO date\"\n```\n"
    )
}

/// The section of `task`'s view, which must have one.
fn usable_of(flow: &Flow, task: &str) -> String {
    let worker = worker_of(flow, task);
    let (_, section) = worker
        .split_once(USABLE_HEADING)
        .unwrap_or_else(|| panic!("no section:\n{worker}"));
    section
        .split_once("\n## ")
        .map_or(section, |(section, _)| section)
        .to_string()
}

#[test]
fn usable_needs_come_from_the_note_with_no_stored_attempt() {
    let flow = usable_flow(
        &[
            worker_row(3, "A", "done", &["src/dates.rs"], &[]),
            worker_row(4, "A", "done", &["src/b.rs"], &[]),
            worker_row(5, "B", "pending", &["src/c.rs"], &[3, 4]),
            file_note(3, "src/dates.rs", "(new) (owns: ISO dates)"),
        ],
        PLAN,
    );
    write_run_note(&flow, 3, &providing_note("dates::parse_iso"));
    let touched: Vec<String> = (1..=7).map(|n| format!("\"src/t{n}.rs\"")).collect();
    write_run_note(
        &flow,
        4,
        &format!(
            "Status: done — tidied\n\n```toml run-note\nfiles_touched = [{}]\n```\n",
            touched.join(", ")
        ),
    );
    let section = usable_of(&flow, "5");
    assert!(
        section.contains(
            "- 3 (done): Row 3\n  - dates::parse_iso landed\n  - owns ISO dates: src/dates.rs\n  \
             - dates::parse_iso in src/dates.rs: parse an ISO date\n  \
             - Note: `docs/flows/plan-view/notes/run/task-3.md`\n"
        ),
        "{section}"
    );
    assert!(!section.contains("src/touched.rs"), "{section}");
    assert!(section.contains("`src/t6.rs`, and 1 more\n"), "{section}");
    assert!(!section.contains("src/t7.rs"), "{section}");
}

#[test]
fn usable_needs_stop_at_eight() {
    let needs: Vec<u32> = (10..20).collect();
    let mut rows: Vec<String> = needs
        .iter()
        .map(|id| worker_row(*id, "A", "done", &["src/b.rs"], &[]))
        .collect();
    rows.push(worker_row(30, "B", "pending", &["src/c.rs"], &needs));
    let section = usable_of(&usable_flow(&rows, PLAN), "30");
    assert!(section.contains("- 17 (done)"), "{section}");
    assert!(!section.contains("- 18 (done)"), "{section}");
    assert!(
        section.contains("- 2 more, under **Needs** above\n"),
        "{section}"
    );
}

/// [`worker_row`] with a title and an outcome of its own.
fn told_row(row: String, title: &str, outcome: &str) -> String {
    let lines: Vec<String> = row
        .lines()
        .map(|line| {
            if line.starts_with("title = ") {
                format!("title = \"{title}\"")
            } else {
                line.to_string()
            }
        })
        .collect();
    format!("{}\noutcome = \"{outcome}\"\n", lines.join("\n"))
}

#[test]
fn usable_planned_beside_lists_unfinished_rows_that_neither_wait_nor_are_waited_on() {
    let beside = |id, status| worker_row(id, "C", status, &["src/x.rs"], &[]);
    let long = format!("Long {}", "z".repeat(300));
    let flow = usable_flow(
        &[
            beside(3, "in-progress"),
            told_row(beside(4, "pending"), "Read the dates", "Dates are read."),
            file_note(4, "src/x.rs", "(new) (owns: ISO dates)"),
            told_row(beside(5, "failed"), "Failed row", &long),
            beside(6, "parked"),
            told_row(beside(7, "deferred"), "Deferred row", ""),
            told_row(beside(8, "done"), "Finished row", ""),
            told_row(beside(9, "pending"), "First of the chain", ""),
            worker_row(10, "C", "pending", &["src/x.rs"], &[9]),
            worker_row(11, "C", "pending", &["src/c.rs"], &[10]),
            told_row(
                worker_row(12, "C", "pending", &["src/x.rs"], &[11]),
                "Waits on the task",
                "",
            ),
            told_row(
                worker_row(13, "D", "pending", &["src/x.rs"], &[]),
                "Another milestone",
                "",
            ),
        ],
        PLAN,
    );
    let section = usable_of(&flow, "11");
    assert!(
        section.contains("**Planned beside this task:**\n\n- 3: Row 3\n"),
        "{section}"
    );
    assert!(
        section.contains(
            "- 4: Read the dates\n  - Dates are read.\n  - owns ISO dates: src/x.rs\n- 5: Failed row\n"
        ),
        "{section}"
    );
    assert!(
        section.contains(&format!("  - Long {}…", "z".repeat(195))),
        "{section}"
    );
    assert!(section.contains("- 6: Row 6\n"), "{section}");
    for absent in [
        "Deferred row",
        "Finished row",
        "First of the chain",
        "Waits on the task",
        "Another milestone",
        "more, listed by",
    ] {
        assert!(!section.contains(absent), "{absent}\n{section}");
    }
}

#[test]
fn usable_finished_beside_keeps_full_lines_only_for_two_rare_shared_words() {
    let done = |id, file: &str| worker_row(id, "C", "done", &[file], &[]);
    let flow = usable_flow(
        &[
            told_row(done(3, "src/x.rs"), "Parse calendar stamps", ""),
            told_row(done(4, "src/y.rs"), "Parse something", ""),
            done(5, "src/z.rs"),
            done(6, "src/broken.rs"),
            done(7, "src/plain.rs"),
            done(8, "src/page.md"),
            done(9, "lib/far.rs"),
            worker_row(10, "A", "done", &["src/early.rs"], &[]),
            told_row(
                worker_row(11, "C", "pending", &["src/c.rs"], &[]),
                "Show calendar stamps",
                "",
            ),
            file_note(3, "src/x.rs", "(owns: ISO dates)"),
            file_note(5, "src/z.rs", "(owns: time zones)"),
        ],
        PLAN,
    );
    for task in [3, 4, 8, 9, 10] {
        write_run_note(&flow, task, &providing_note(&format!("made_{task}")));
    }
    let two_names = providing_note("made_4").replace(
        "\n```\n",
        "\n\n[[provides]]\nsymbol = \"also_4\"\npath = \"src/dates.rs\"\nuse = \"x\"\n```\n",
    );
    write_run_note(&flow, 4, &two_names);
    write_run_note(&flow, 6, "# No status line\n");
    let section = usable_of(&flow, "11");
    assert!(
        section.contains(
            "**Finished beside this task:**\n\n- 3: Parse calendar stamps\n  \
             - owns ISO dates: src/x.rs\n  - made_3 in src/dates.rs: parse an ISO date\n\
             - 4: Parse something; src/dates.rs: made_4, also_4\n\
             - 5: Row 5; owns time zones: src/z.rs\n\
             - 6: Row 6; Its note cannot be read: "
        ),
        "{section}"
    );
    for absent in ["Row 7", "Row 8", "Row 9", "Row 10"] {
        assert!(!section.contains(absent), "{absent}\n{section}");
    }
}

#[test]
fn usable_finished_beside_counts_a_word_as_rare_up_to_a_tenth_of_the_tasks() {
    let titled = |id, milestone, status, title: &str| {
        told_row(
            worker_row(id, milestone, status, &["src/x.rs"], &[]),
            title,
            "",
        )
    };
    for (tasks, line) in [
        (29, "- 3: Parse calendar stamps; src/dates.rs: made_3\n"),
        (
            30,
            "- 3: Parse calendar stamps\n  - made_3 in src/dates.rs: parse an ISO date\n",
        ),
    ] {
        let mut rows = vec![
            titled(3, "C", "done", "Parse calendar stamps"),
            titled(4, "A", "done", "Common calendar stamps"),
            titled(5, "C", "pending", "Show calendar stamps"),
        ];
        // `TASKS` holds rows 1 and 2.
        rows.extend((6..=tasks).map(|id| worker_row(id, "A", "done", &["src/y.rs"], &[])));
        let flow = usable_flow(&rows, PLAN);
        write_run_note(&flow, 3, &providing_note("made_3"));
        let section = usable_of(&flow, "5");
        assert!(section.contains(line), "{tasks} tasks\n{section}");
    }
}

#[test]
fn usable_finished_beside_reaches_a_task_that_holds_a_folder() {
    for (done, pending) in [
        ("src/dates.rs", "src/forms/"),
        ("src/dates.rs", "src/"),
        ("src/", "src/forms/a.rs"),
    ] {
        let flow = usable_flow(
            &[
                worker_row(3, "C", "done", &[done], &[]),
                worker_row(4, "C", "pending", &[pending], &[]),
            ],
            PLAN,
        );
        write_run_note(&flow, 3, &providing_note("parse_iso"));
        let section = usable_of(&flow, "4");
        assert!(
            section.contains("- 3: Row 3; src/dates.rs: parse_iso\n"),
            "{done} beside {pending}\n{section}"
        );
    }
}

#[test]
fn usable_lists_show_the_closest_first_and_count_the_rest() {
    let mut rows: Vec<String> = (3..=8)
        .map(|id| {
            let row = worker_row(id, "C", "pending", &["src/x.rs"], &[]);
            told_row(row, &format!("Common work {id}"), "")
        })
        .collect();
    rows.push(told_row(
        worker_row(9, "C", "pending", &["src/x.rs"], &[]),
        "Calendar",
        "Stamps are parsed.",
    ));
    rows.push(told_row(
        worker_row(10, "C", "pending", &["src/c.rs"], &[]),
        "Common work on calendar stamps",
        "",
    ));
    let flow = usable_flow(&rows, PLAN);
    let mut owners = vec![("calendar arithmetic".to_string(), "deep/a/b.rs".to_string())];
    owners.extend((1..=6).map(|n| (format!("concern {n}"), format!("src/o{n}.rs"))));
    owners.insert(1, ("unrelated".to_string(), "deep/a/b.rs".to_string()));
    fs::write(flow.root.join(".claude/owners.toml"), owners_store(&owners)).expect("owners.toml");

    let section = usable_of(&flow, "10");
    assert!(
        section.contains(
            "**Planned beside this task:**\n\n- 9: Calendar\n  - Stamps are parsed.\n\
             - 3: Common work 3\n- 4: Common work 4\n- 5: Common work 5\n- 6: Common work 6\n\
             - 2 more, listed by `tomlctl tasks list --slug plan-view --where milestone=C \
             --where-not status=done --select id,title --lines`\n"
        ),
        "{section}"
    );
    assert!(
        section.contains(
            "**Recorded owners nearby:**\n\n- unrelated; calendar arithmetic: deep/a/b.rs\n\
             - concern 6: src/o6.rs\n- concern 5: src/o5.rs\n- concern 4: src/o4.rs\n\
             - concern 3: src/o3.rs\n\
             - 2 more files, listed by `tomlctl owners list --template \
             '{concern}: {owner} {symbol} (stale: {stale})'`\n"
        ),
        "{section}"
    );
}

#[test]
fn usable_need_of_the_same_milestone_is_listed_once() {
    let flow = usable_flow(
        &[
            worker_row(3, "B", "done", &["src/dates.rs"], &[]),
            worker_row(4, "B", "pending", &["src/c.rs"], &[3]),
            file_note(3, "src/dates.rs", "(owns: ISO dates)"),
        ],
        PLAN,
    );
    let section = usable_of(&flow, "4");
    assert!(section.contains("- 3 (done): Row 3\n"), "{section}");
    assert!(!section.contains("Finished beside this task"), "{section}");
}

fn owners_store(owners: &[(String, String)]) -> String {
    let rows: String = owners
        .iter()
        .enumerate()
        .map(|(at, (concern, owner))| {
            format!(
                "\n[[owners]]\nid = \"O{}\"\nconcern = \"{concern}\"\nowner = \"{owner}\"\n\
                 source = \"test\"\nadded = 2026-02-01\n",
                at + 1
            )
        })
        .collect();
    format!("schema_version = 1\n{rows}")
}

#[test]
fn usable_nearby_owners_reach_a_task_that_only_creates_a_file_and_stop_at_five_files() {
    let flow = usable_flow(
        &[
            worker_row(3, "B", "pending", &["src/new.rs"], &[]),
            file_note(3, "src/new.rs", "(new)"),
            worker_row(4, "B", "pending", &["elsewhere/new.md"], &[]),
        ],
        PLAN,
    );
    let mut owners = vec![("held".to_string(), "src/new.rs".to_string())];
    owners.extend((1..=7).map(|n| (format!("concern {n}"), format!("src/o{n}.rs"))));
    owners.push(("also 7".to_string(), "src/o7.rs".to_string()));
    owners.push(("page rule".to_string(), "elsewhere/rules.md".to_string()));
    fs::write(flow.root.join(".claude/owners.toml"), owners_store(&owners)).expect("owners.toml");
    let more = |left: usize| {
        format!(
            "- {left} more files, listed by `tomlctl owners list --template \
             '{{concern}}: {{owner}} {{symbol}} (stale: {{stale}})'`\n"
        )
    };

    let section = usable_of(&flow, "3");
    assert!(
        section.contains("- also 7; concern 7: src/o7.rs\n- concern 6: src/o6.rs\n"),
        "{section}"
    );
    assert!(section.contains("- concern 3: src/o3.rs\n"), "{section}");
    assert!(section.contains(&more(2)), "{section}");
    for absent in ["concern 2:", "held", "page rule"] {
        assert!(!section.contains(absent), "{absent}\n{section}");
    }

    let section = usable_of(&flow, "4");
    assert!(
        section.contains("- page rule: elsewhere/rules.md\n"),
        "{section}"
    );
    assert!(section.contains(&more(4)), "{section}");
}

#[test]
fn usable_owner_with_many_concerns_carries_them_on_uncut() {
    let flow = usable_flow(&[worker_row(3, "B", "pending", &["src/new.rs"], &[])], PLAN);
    let concern = |letter: &str, long: usize| (letter.repeat(long), "src/io.rs".to_string());
    let owners = [
        concern("d", 250),
        concern("c", 95),
        concern("b", 94),
        concern("a", 93),
    ];
    fs::write(flow.root.join(".claude/owners.toml"), owners_store(&owners)).expect("owners.toml");

    let section = usable_of(&flow, "3");
    let carried = format!(
        "- {}; {}: src/io.rs\n- {}: src/io.rs\n- {}: src/io.rs\n",
        "a".repeat(93),
        "b".repeat(94),
        "c".repeat(95),
        "d".repeat(250)
    );
    assert!(section.contains(&carried), "{section}");
}

#[test]
fn usable_owner_with_a_symbol_takes_a_line_of_its_own_while_the_file_holds_it() {
    let flow = usable_flow(&[worker_row(3, "B", "pending", &["lib/new.rs"], &[])], PLAN);
    let owned = |concern: &str, owner: &str| (concern.to_string(), owner.to_string());
    let mut owners = vec![
        owned("plain", "src/io.rs"),
        owned("gone", "src/io.rs\"\nsymbol = \"lost"),
        owned("reading", "src/io.rs\"\nsymbol = \"io::read_all"),
        owned("writing", "src/io.rs\"\nsymbol = \"write_all"),
        owned("folder", "src/net\"\nsymbol = \"connect"),
    ];
    owners.extend((1..=3).map(|n| owned(&format!("concern {n}"), &format!("src/o{n}.rs"))));
    fs::write(flow.root.join(".claude/owners.toml"), owners_store(&owners)).expect("owners.toml");
    fs::create_dir_all(flow.root.join("src/net")).expect("src/net");
    let text = "fn read_all() {}\nfn write_all() {}\n";
    fs::write(flow.root.join("src/io.rs"), text).expect("src/io.rs");

    let section = usable_of(&flow, "3");
    assert!(
        section.contains(
            "- writing: src/io.rs::write_all\n- reading: src/io.rs::io::read_all\n\
             - gone; plain: src/io.rs\n"
        ),
        "{section}"
    );
    assert!(section.contains("- folder: src/net\n"), "{section}");
    assert!(!section.contains("more files"), "{section}");
}

#[test]
fn usable_section_is_absent_with_nothing_to_show_or_no_worker_to_read_it() {
    let bare = usable_flow(&[worker_row(3, "C", "pending", &["src/c.rs"], &[])], PLAN);
    assert!(!worker_of(&bare, "3").contains(USABLE_HEADING));

    let tool = worker_row(3, "B", "pending", &["src/c.rs"], &[1]).replace("\"deep\"", "\"tool\"");
    let tool = usable_flow(&[tool], PLAN);
    assert!(!worker_of(&tool, "3").contains(USABLE_HEADING));
}

#[test]
fn usable_missing_note_falls_back_to_the_attempt_and_then_the_row() {
    let plan = format!(
        "{PLAN}\n[[attempt]]\ntask = 3\nrun_id = \"wf_1\"\nmilestone = \"A\"\nstatus = \"done\"\n\
         summary = \"Attempt-summary.\"\nblock = \"present\"\nfiles_touched = [\"src/dates.rs\"]\n\
         provides = [{{ symbol = \"stored\", path = \"src/dates.rs\", use = \"from the store\" }}]\n"
    );
    let flow = usable_flow(
        &[
            worker_row(3, "A", "done", &["src/dates.rs"], &[]),
            worker_row(4, "A", "done", &["src/b.rs"], &[]),
            worker_row(5, "B", "pending", &["src/c.rs"], &[3, 4]),
        ],
        &plan,
    );
    let section = usable_of(&flow, "5");
    assert!(
        section.contains(
            "- 3 (done): Row 3\n  - Attempt-summary.\n  - stored in src/dates.rs: from the store\n"
        ),
        "{section}"
    );
    assert!(
        section.contains("- 4 (done): Row 4\n  - Files: `src/b.rs`\n"),
        "{section}"
    );
    assert!(!section.contains("Note: "), "{section}");
}

#[test]
fn usable_malformed_note_or_owner_record_leaves_the_rest_of_the_view() {
    let flow = usable_flow(
        &[
            worker_row(3, "A", "done", &["src/dates.rs"], &[]),
            worker_row(4, "A", "done", &["src/b.rs"], &[]),
            worker_row(5, "B", "pending", &["src/c.rs"], &[3, 4]),
        ],
        PLAN,
    );
    write_run_note(&flow, 3, "# No status line\n");
    write_run_note(
        &flow,
        4,
        "Status: done — kept summary\n\n```toml run-note\nfiles_touched = [\n```\n",
    );
    fs::write(flow.root.join(".claude/owners.toml"), "owners = 3\n").expect("owners.toml");
    let section = usable_of(&flow, "5");
    assert_eq!(
        section.matches("Its note cannot be read: ").count(),
        2,
        "{section}"
    );
    assert!(section.contains("  - kept summary\n"), "{section}");
    let worker = worker_of(&flow, "5");
    assert!(worker.contains("Row-5-action."), "{worker}");
    assert!(worker.contains("## Handovers the plan holds"), "{worker}");
}
