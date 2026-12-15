//! Black-box coverage for `tomlctl tasks snapshot` — the one read a flow
//! viewer polls.
//!
//! The snapshot restates what `ready` already answers and carries the agent
//! records and the plan store beside the rows, so the frontier is pinned
//! against that verb's own output rather than a hand-written copy of it.
//! `revision` is what a poller skips on, so each input file it fingerprints is
//! edited in turn and must move it, and a file it does not read must not.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{TASKS_SLUG, cli, sandbox, seed_tasks};

/// 1 → {2, 3}, 1 → 4, 3 → 5, plus a `coupling` edge 2 → 3. Row 3 is the one
/// `in-progress` row and shares `shared.rs` with 4, so the frontier has a held
/// claim as well as a wave behind it.
const STORE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "the store and its engine"

[[milestones]]
id = "B"
rationale = "the renderer and its docs"

[[items]]
id = 1
ref = "scaffold-the-module-tree"
title = "Scaffold the module tree"
effort = "S"
status = "done"
milestone = "A"
files = ["tomlctl/src/tasks/mod.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = "aaaa111"

[[items]]
id = 2
ref = "wire-the-graph-engine"
title = "Wire the graph engine"
effort = "M"
status = "done"
milestone = "A"
files = ["tomlctl/src/tasks/graph.rs"]
needs = [1]
coupling = []
action = ""
detail = ""
agent = ""
commit = "bbbb222"

[[items]]
id = 3
ref = "write-the-read-verbs"
title = "Write the read verbs"
effort = "M"
status = "in-progress"
milestone = "A"
files = ["tomlctl/src/tasks/read.rs", "tomlctl/src/tasks/shared.rs"]
needs = [1]
coupling = [2]
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 4
ref = "render-the-plan"
title = "Render the plan"
effort = "L"
status = "pending"
milestone = "B"
files = ["tomlctl/src/tasks/shared.rs"]
needs = [1]
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 5
ref = "publish-the-docs"
title = "Publish the docs"
effort = "S"
status = "pending"
milestone = "B"
files = ["tomlctl/README.md"]
needs = [3]
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;

const AGENTS: &str = r#"schema_version = 1

[[agents]]
id = "A1"
agent_id = "a1b2c3"
task_id = 3
state = "running"
"#;

fn flow_dir(root: &Path) -> std::path::PathBuf {
    common::flow_dir(root, TASKS_SLUG)
}

/// A staged flow with the agents file beside the store.
fn seed_full(root: &Path) {
    seed_tasks(root, STORE);
    fs::write(flow_dir(root).join("agents.toml"), AGENTS).unwrap();
}

/// Run `tomlctl tasks <args…> --slug TASKS_SLUG`, require exit 0, and hand
/// back stdout verbatim.
fn tasks_stdout(root: &Path, args: &[&str]) -> String {
    let out = cli(root)
        .arg("tasks")
        .args(args)
        .args(["--slug", TASKS_SLUG])
        .write_stdin("")
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone()).expect("stdout must be UTF-8")
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text.trim())
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; got: {text}"))
}

fn snapshot(root: &Path) -> Value {
    parse(&tasks_stdout(root, &["snapshot"]))
}

/// Top-level keys in emitted order: nested keys sit deeper than two spaces.
fn top_level_keys(stdout: &str) -> Vec<&str> {
    stdout
        .lines()
        .filter(|line| line.starts_with("  \""))
        .map(|line| {
            line.trim_start()
                .trim_start_matches('"')
                .split('"')
                .next()
                .expect("a quoted key")
        })
        .collect()
}

fn dir_listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn top_level_keys_follow_the_contract_order() {
    let (_tmp, root) = sandbox();
    seed_full(&root);

    let stdout = tasks_stdout(&root, &["snapshot"]);
    assert_eq!(
        top_level_keys(&stdout),
        [
            "schema",
            "revision",
            "slug",
            "running_milestone",
            "tasks",
            "layers",
            "frontier",
            "edges",
            "milestone_groups",
            "agents",
            "milestones",
            "changes",
            "plan",
        ]
    );
    let snap = parse(&stdout);
    assert_eq!(snap["schema"], json!(1));
    assert_eq!(snap["slug"], json!(TASKS_SLUG));
    assert_eq!(
        snap["agents"],
        json!([{"id": "A1", "agent_id": "a1b2c3", "task_id": 3, "state": "running"}])
    );
}

#[test]
fn file_target_takes_its_slug_from_the_flow_directory() {
    let (_tmp, root) = sandbox();
    seed_full(&root);
    let store = flow_dir(&root).join("tasks.toml");

    let out = cli(&root)
        .args(["tasks", "snapshot", "--file"])
        .arg(&store)
        .write_stdin("")
        .assert()
        .success();
    let by_file = parse(&String::from_utf8_lossy(&out.get_output().stdout));
    assert_eq!(by_file, snapshot(&root));
}

#[test]
fn layers_are_the_kahn_rounds_over_needs_and_coupling() {
    let (_tmp, root) = sandbox();
    seed_full(&root);

    assert_eq!(snapshot(&root)["layers"], json!([[1], [2, 4], [3], [5]]));
}

#[test]
fn frontier_is_byte_equal_to_ready_with_the_in_progress_row_in_flight() {
    let (_tmp, root) = sandbox();
    seed_full(&root);

    let ready = tasks_stdout(&root, &["ready", "--in-flight", "3"]);
    let snap = snapshot(&root);
    let frontier = serde_json::to_string_pretty(&snap["frontier"]).unwrap();
    assert_eq!(frontier, ready.trim_end());
    assert_eq!(snap["frontier"]["held"][0]["holder"], json!(3));
}

#[test]
fn milestone_groups_carry_only_their_group_facts() {
    let (_tmp, root) = sandbox();
    seed_full(&root);

    let snap = snapshot(&root);
    assert_eq!(
        snap["milestone_groups"],
        json!([
            {
                "id": "A",
                "rationale": "the store and its engine",
                "members": [1, 2, 3],
                "maximal": [3],
                "valid_cut": true,
            },
            {
                "id": "B",
                "rationale": "the renderer and its docs",
                "members": [4, 5],
                "maximal": [4, 5],
                "valid_cut": true,
            },
        ])
    );
}

#[test]
fn revision_is_stable_and_moves_with_agents_and_plan() {
    let (_tmp, root) = sandbox();
    seed_full(&root);
    let flow = flow_dir(&root);

    let first = snapshot(&root)["revision"].clone();
    assert_eq!(
        snapshot(&root)["revision"],
        first,
        "an unchanged flow keeps its revision"
    );

    fs::write(
        flow.join("agents.toml"),
        format!("{AGENTS}\n[[agents]]\nid = \"A2\"\n"),
    )
    .unwrap();
    let after_agents = snapshot(&root)["revision"].clone();
    assert_ne!(
        after_agents, first,
        "an agents.toml edit moves the revision"
    );

    fs::write(flow.join("plan.toml"), "schema_version = 1\n").unwrap();
    let after_plan = snapshot(&root)["revision"].clone();
    assert_ne!(
        after_plan, after_agents,
        "a plan.toml edit moves the revision"
    );
    assert_ne!(after_plan, first);
}

#[test]
fn the_context_and_the_review_store_are_not_read() {
    let (_tmp, root) = sandbox();
    seed_full(&root);
    let flow = flow_dir(&root);
    let first = snapshot(&root)["revision"].clone();

    let context = fs::read_to_string(flow.join("context.toml")).unwrap();
    fs::write(
        flow.join("context.toml"),
        context.replace("status = \"in-progress\"", "status = \"review\""),
    )
    .unwrap();
    fs::write(
        common::flow_review_store_path(&root, TASKS_SLUG),
        "schema_version = 3\n",
    )
    .unwrap();
    assert_eq!(snapshot(&root)["revision"], first);
}

#[test]
fn absent_agents_and_plan_read_as_empty_and_are_not_created() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, STORE);
    let flow = flow_dir(&root);
    let before = dir_listing(&flow);

    let snap = snapshot(&root);
    assert_eq!(snap["agents"], json!([]));
    assert_eq!(snap["plan"], Value::Null);
    assert_eq!(dir_listing(&flow), before, "a read creates no file");
    assert!(!flow.join("agents.toml").exists());
    assert!(!flow.join("plan.toml").exists());
}

/// The side tables a store keys on a row's `ref`, all on row 4, plus a change
/// trail. Accept 0 is a worker check and probed; accept 1 writes the build, so
/// the gate owns it and no probe runs it. Premise 0 is a probed `base`
/// premise, 1 waits on pending row 5 and 2 on done row 1.
const SIDE_TABLES: &str = r#"
[[specs]]
ref = "render-the-plan"
outcome = "the plan renders"
constraints = ["no new deps"]
design = ["design/render.md#layout"]
precedent = ["tomlctl/src/tasks/show.rs"]
executor = "deep"
means = [{ text = "reuse the renderer", binding = "required", detail = "it exists" }]
accept = [
    { behaviour = "renders", check = "grep -q render src/a.rs", kind = "forward", positive = "", writes_build = false, probe = { at = "abc", neg_rc = 1, pos_rc = 0, verdict = "healthy" } },
    { behaviour = "builds", check = "cargo test render", kind = "forward", positive = "", writes_build = true },
]
premises = [
    { claim = "the renderer exists", check = "grep -q fn src/r.rs", at = "base", probe = { at = "abc", neg_rc = 0, verdict = "holds" } },
    { claim = "the docs landed", check = "test -f README.md", at = "after:5" },
    { claim = "the tree is scaffolded", check = "test -d src", at = "after:1" },
]

[[file_notes]]
ref = "render-the-plan"
file = "tomlctl/src/tasks/shared.rs"
note = "(new)"

[[backlog_links]]
ref = "render-the-plan"
closes = ["B-1"]
refs = ["B-2"]

[[finding_links]]
ref = "render-the-plan"
store = ".claude/review/demo.toml"
fixes = ["F1"]
settles = []

[[changes]]
at = 2026-11-05T12:00:00Z
ref = "render-the-plan"
field = "status"
old = "pending"
new = "in-progress"
actor = "orchestrator"
reason = "dispatched"
"#;

/// The execution facts milestone A carries beside its rationale.
const MILESTONE_A_FACTS: &str = r#"gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""
gate_probes = [{ gate = "cargo test", probe = "cargo --version", verdict = "holds", at = "abc" }]
"#;

/// [`STORE`] with [`SIDE_TABLES`] appended and milestone A's execution facts.
fn full_store() -> String {
    let rationale = "rationale = \"the store and its engine\"\n";
    let with_facts = STORE.replacen(rationale, &format!("{rationale}{MILESTONE_A_FACTS}"), 1);
    assert_ne!(with_facts, STORE);
    format!("{with_facts}{SIDE_TABLES}")
}

/// The task keys a row gains after `commit`, with the optional ones present.
fn task_keys(task: &Value) -> Vec<&str> {
    task.as_object()
        .expect("a task object")
        .keys()
        .map(String::as_str)
        .skip_while(|key| *key != "commit")
        .collect()
}

#[test]
fn a_store_without_side_tables_gains_only_empty_keys() {
    let (_tmp, root) = sandbox();
    seed_full(&root);

    let snap = snapshot(&root);
    for task in snap["tasks"].as_array().expect("tasks") {
        assert_eq!(
            task_keys(task),
            ["commit", "file_notes", "closes", "refs"],
            "{task}"
        );
        assert_eq!(task["file_notes"], json!({}));
        assert_eq!(task["closes"], json!([]));
        assert_eq!(task["refs"], json!([]));
    }
    assert_eq!(snap["milestones"], json!([]));
    assert_eq!(snap["changes"], json!([]));
}

#[test]
fn a_task_carries_its_spec_notes_and_links() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, &full_store());

    let snap = snapshot(&root);
    let task = &snap["tasks"][3];
    assert_eq!(task["id"], json!(4));
    assert_eq!(
        task_keys(task),
        ["commit", "spec", "file_notes", "closes", "refs", "finding"]
    );
    assert_eq!(
        task["file_notes"],
        json!({"tomlctl/src/tasks/shared.rs": "(new)"})
    );
    assert_eq!(task["closes"], json!(["B-1"]));
    assert_eq!(task["refs"], json!(["B-2"]));
    assert_eq!(
        task["finding"],
        json!({"store": ".claude/review/demo.toml", "fixes": ["F1"], "settles": []})
    );

    let spec = &task["spec"];
    assert_eq!(spec["outcome"], json!("the plan renders"));
    assert_eq!(spec["executor"], json!("deep"));
    assert_eq!(spec["means"][0]["binding"], json!("required"));
    assert_eq!(
        spec["accept"][0],
        json!({
            "behaviour": "renders",
            "check": "grep -q render src/a.rs",
            "kind": "forward",
            "positive": "",
            "writes_build": false,
            "run_by": "",
            "covered_by": "",
            "states": [],
            "owner": "worker",
            "probeable": true,
            "probe": {"at": "abc", "neg_rc": 1, "pos_rc": 0, "verdict": "healthy"},
        })
    );
    assert_eq!(spec["accept"][1]["owner"], json!("gate"));
    assert_eq!(spec["accept"][1]["probeable"], json!(false));
    assert!(spec["accept"][1].get("probe").is_none());

    assert_eq!(
        spec["premises"][0],
        json!({
            "claim": "the renderer exists",
            "check": "grep -q fn src/r.rs",
            "at": "base",
            "probeable": true,
            "probe": {"at": "abc", "neg_rc": 0, "verdict": "holds"},
        })
    );
    assert_eq!(
        spec["premises"][1]["probeable"],
        json!(false),
        "row 5 is not done"
    );
    assert_eq!(
        spec["premises"][2]["probeable"],
        json!(true),
        "row 1 is done"
    );

    let other = &snap["tasks"][0];
    assert_eq!(
        task_keys(other),
        ["commit", "file_notes", "closes", "refs"],
        "a row without a spec or finding link has neither key"
    );
}

#[test]
fn a_store_carries_its_milestones_and_change_trail() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, &full_store());

    let snap = snapshot(&root);
    assert_eq!(
        snap["milestones"],
        json!([{
            "id": "A",
            "gates": ["cargo test"],
            "elaboration": "upfront",
            "defer_reason": "",
            "gate_probes": [{
                "gate": "cargo test",
                "probe": "cargo --version",
                "verdict": "holds",
                "at": "abc",
            }],
            "after": [],
        }])
    );
    assert_eq!(
        snap["changes"],
        json!([{
            "at": "2026-11-05T12:00:00Z",
            "ref": "render-the-plan",
            "field": "status",
            "old": "pending",
            "new": "in-progress",
            "actor": "orchestrator",
            "reason": "dispatched",
        }])
    );
}

#[test]
fn a_milestone_carries_what_it_serves_or_supports() {
    let (_tmp, root) = sandbox();
    let facts = "defer_reason = \"\"\n";
    let store = full_store().replacen(
        facts,
        &format!("{facts}serves = [\"S1\", \"S3\"]\nsupport = \"cleanup\"\n"),
        1,
    );
    seed_tasks(&root, &store);

    let entry = &snapshot(&root)["milestones"][0];
    assert_eq!(entry["serves"], json!(["S1", "S3"]));
    assert_eq!(entry["support"], json!("cleanup"));
}

const PLAN_STORE: &str = r#"schema_version = 1

[[decision]]
id = "D1"
decision = "one carrier"
why = "fewer moving parts"
provenance = "user-stated"
door = "two-way"

[[run]]
step = "implement:A"
run_id = "wf_1"
started = 2026-11-11T10:00:00Z
finished = ""
"#;

#[test]
fn the_plan_store_rides_under_plan_and_is_null_without_one() {
    let (_tmp, root) = sandbox();
    seed_full(&root);
    assert_eq!(snapshot(&root)["plan"], Value::Null);

    fs::write(flow_dir(&root).join("plan.toml"), PLAN_STORE).unwrap();
    let snap = snapshot(&root);
    assert_eq!(snap["plan"]["decision"][0]["id"], json!("D1"));
    assert_eq!(snap["plan"]["run"][0]["step"], json!("implement:A"));
    assert_eq!(snap["running_milestone"], json!("A"));
}

#[test]
fn tasks_show_reports_a_recorded_premise_probe() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, &full_store());

    let shown = parse(&tasks_stdout(&root, &["show", "4", "--with", "spec"]));
    let premises = &shown["spec"]["premises"];
    assert_eq!(
        premises[0]["probe"],
        json!({"at": "abc", "neg_rc": 0, "verdict": "holds"})
    );
    assert!(premises[1].get("probe").is_none(), "{premises}");
    assert!(
        premises[0].get("probeable").is_none(),
        "probeable is the snapshot's alone"
    );
    assert!(shown["spec"]["accept"][1].get("run_by").is_none());
}

const PASSED_GATE: &str = r#"schema_version = 1

[[gate_round]]
milestone = "A"
round = 0
seq = 1
at = 2026-11-06T12:00:00Z
outcome = "pass"
commands = [{ command = "cargo test", outcome = "pass", duration_s = 10, summary = "", failed_ids = [], log = "" }]
"#;

#[test]
fn a_passed_full_gate_and_an_accept_duration_are_asserted() {
    let (_tmp, root) = sandbox();
    let store = full_store().replacen(
        "kind = \"forward\", positive = \"\", writes_build = false,",
        "kind = \"forward\", positive = \"\", writes_build = false, expected_s = 1800,",
        1,
    );
    seed_tasks(&root, &store);
    assert_eq!(
        snapshot(&root)["milestones"][0].get("gate_passed"),
        None,
        "no plan store reads as not passed"
    );

    fs::write(flow_dir(&root).join("plan.toml"), PASSED_GATE).unwrap();
    let snap = snapshot(&root);
    assert_eq!(snap["milestones"][0]["gate_passed"], json!(true));
    assert_eq!(
        snap["tasks"][3]["spec"]["accept"][0]["expected_s"],
        json!(1800)
    );
}
