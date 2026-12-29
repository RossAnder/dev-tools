//! `plan checkpoint` over flows seeded directly on disk, in a repository whose
//! commits the task rows are stamped with.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, cli, empty_commit, flow_dir, flow_review_store_path, git_available,
    sandbox, stage_tasks_flow, stdout_json,
};

const SLUG: &str = "plan-checkpoint";

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Flow {
    fn new() -> Option<Self> {
        if !git_available() {
            eprintln!("skipping: git is not available");
            return None;
        }
        let (dir, root) = sandbox();
        Some(Self { _dir: dir, root })
    }

    fn commit(&self, message: &str) -> String {
        empty_commit(&self.root, message)
    }

    fn tasks(&self, milestones: Value, items: Value, changes: Value) {
        let doc = json!({
            "schema_version": TASKS_SCHEMA_VERSION,
            "milestones": milestones,
            "items": items,
            "changes": changes,
        });
        stage_tasks_flow(
            &self.root,
            SLUG,
            "docs/flows/plan-checkpoint/brief.md",
            Some(&toml::to_string(&doc).expect("the tasks fixture serialises")),
        );
    }

    fn plan(&self, extra: Value) {
        let mut doc = json!({
            "schema_version": 8,
            "approval": [{
                "commit": "abc",
                "at": "2026-11-05T12:00:00Z",
                "by": "user",
                "review": "ran",
            }],
        });
        let Value::Object(extra) = extra else {
            panic!("the extra plan tables are an object");
        };
        doc.as_object_mut().unwrap().extend(extra);
        fs::write(
            flow_dir(&self.root, SLUG).join("plan.toml"),
            toml::to_string(&doc).expect("the plan fixture serialises"),
        )
        .expect("plan.toml");
    }

    fn store(&self, name: &str, doc: &Value) {
        fs::write(
            self.root.join(".claude").join(name),
            toml::to_string(doc).expect("the store fixture serialises"),
        )
        .expect("a store beside the flows");
    }

    fn checkpoint(&self) -> Value {
        stdout_json(
            &cli(&self.root)
                .args(["plan", "checkpoint", "--slug", SLUG])
                .assert()
                .success(),
        )
    }
}

fn row(id: u32, milestone: &str, status: &str, commit: &str) -> Value {
    json!({
        "id": id,
        "ref": format!("row-{id}"),
        "title": format!("Row {id}"),
        "effort": "S",
        "status": status,
        "milestone": milestone,
        "files": [format!("src/r{id}.rs")],
        "agent": if status == "done" { "plan-worker-deep" } else { "" },
        "commit": commit,
    })
}

fn change(id: u32, at: &str, field: &str, old: &str, reason: &str) -> Value {
    json!({
        "at": at, "ref": format!("row-{id}"), "field": field,
        "old": old, "new": "new", "actor": "orchestrator", "reason": reason,
    })
}

fn gate(milestone: &str, round: u32, seq: u32, outcome: &str) -> Value {
    json!({
        "milestone": milestone, "round": round, "seq": seq, "at": "2026-11-06T12:00:00Z",
        "scope": "full", "outcome": outcome, "commands": [],
    })
}

fn attempt(milestone: &str, task: u32, status: &str) -> Value {
    json!({
        "task": task, "run_id": "wf-1", "milestone": milestone, "status": status,
        "block": "present",
    })
}

fn finished(step: &str, at: &str) -> Value {
    json!({ "step": step, "started": "2026-11-06T10:00:00Z", "finished": at, "outcome": "ok" })
}

fn skipped(step: &str) -> Value {
    json!({ "step": step, "started": "2026-11-06T10:00:00Z", "skip_reason": "not now" })
}

#[test]
fn facts_cover_unreviewed_work() {
    let Some(flow) = Flow::new() else { return };
    let (a, b) = (flow.commit("a"), flow.commit("b"));
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            { "id": "B", "rationale": "the middle", "after": ["A"] },
            {
                "id": "C", "rationale": "the rest", "after": ["B"], "elaboration": "deferred",
                "defer_reason": "later", "serves": ["S1"],
            },
            { "id": "D", "rationale": "the docs", "after": ["C"], "support": "docs" },
        ]),
        json!([
            row(1, "A", "done", &a),
            row(2, "B", "done", &b),
            row(3, "B", "done", &b),
            row(4, "D", "pending", ""),
        ]),
        json!([
            change(
                3,
                "2026-11-06T09:00:00Z",
                "spec.outcome",
                "old",
                "before the launch"
            ),
            change(
                2,
                "2026-11-06T11:00:00Z",
                "spec.accept",
                "old",
                "the check was wrong"
            ),
            change(
                3,
                "2026-11-06T11:00:00Z",
                "files",
                "[]",
                "needs another file"
            ),
            change(
                3,
                "2026-11-06T11:30:00Z",
                "*",
                "",
                "visual B round 1: the list is cut off"
            ),
        ]),
    );
    flow.plan(json!({
        "run": [finished("implement:B", "2026-11-06T13:00:00Z")],
        "attempt": [
            attempt("A", 1, "failed"),
            attempt("B", 2, "failed"),
            attempt("B", 2, "done"),
            attempt("B", 3, "parked"),
        ],
        "gate_round": [
            gate("A", 2, 1, "fail"),
            gate("B", 0, 1, "fail"),
            gate("B", 1, 1, "fail"),
            gate("B", 1, 2, "pass"),
        ],
    }));
    let review = json!({
        "schema_version": 3,
        "runs": [
            {
                "id": "U1", "family": "code", "depth": "quick", "base": a,
                "started": "2026-11-06T08:00:00Z", "finished": "2026-11-06T09:00:00Z",
                "stamps": [a],
            },
            {
                "id": "U2", "family": "code", "depth": "quick", "base": a,
                "started": "2026-11-06T14:00:00Z", "stamps": [b],
            },
        ],
    });
    fs::write(
        flow_review_store_path(&flow.root, SLUG),
        toml::to_string(&review).unwrap(),
    )
    .unwrap();

    let out = flow.checkpoint();
    assert_eq!(out["unreviewed"], json!(["B"]), "{out}");
    assert_eq!(out["next"], json!("C"), "{out}");
    assert_eq!(out["next_builds_on"], json!(["B"]), "{out}");
    assert_eq!(out["base_for"], json!({ "B": ["C", "D"] }), "{out}");
    assert_eq!(
        out["rough"],
        json!([{
            "milestone": "B",
            "failed_gate_rounds": 1,
            "visual_fix_rounds": 1,
            "failed": [2],
            "parked": [3],
            "respecified": [2],
        }]),
        "{out}"
    );
    assert_eq!(
        out["remaining"],
        json!([
            {
                "id": "C", "state": "deferred", "goal": "the rest",
                "serves": ["S1"], "support": "",
            },
            {
                "id": "D", "state": "waiting", "goal": "the docs",
                "serves": [], "support": "docs",
            },
        ]),
        "{out}"
    );
}

/// A flow of one committed milestone and one pending after it.
fn two_milestones(flow: &Flow) {
    let a = flow.commit("a");
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            { "id": "B", "rationale": "the rest", "after": ["A"] },
        ]),
        json!([row(1, "A", "done", &a), row(2, "B", "pending", "")]),
        json!([]),
    );
}

#[test]
fn raised_items_start_at_the_last_checkpoint() {
    let Some(flow) = Flow::new() else { return };
    two_milestones(&flow);
    let item = |id: &str, flow: &str, status: &str, created: &str| {
        json!({
            "id": id, "fingerprints": [id], "kind": "debt", "need": "ready",
            "tags": ["cleanup"], "summary": format!("item {id}"), "area": "src",
            "status": status, "flow": flow,
            "created": created.parse::<toml::value::Datetime>().unwrap().to_string(),
        })
    };
    let mut bare = item("B-00000005", SLUG, "open", "2026-11-07T13:00:00Z");
    bare.as_object_mut().unwrap().remove("need");
    bare.as_object_mut().unwrap().remove("tags");
    flow.store(
        "backlog.toml",
        &json!({ "schema_version": 2, "backlog": [
            item("B-00000001", SLUG, "open", "2026-11-07T11:00:00Z"),
            item("B-00000002", SLUG, "open", "2026-11-07T13:00:00Z"),
            item("B-00000003", "other", "open", "2026-11-07T13:00:00Z"),
            item("B-00000004", SLUG, "dismissed", "2026-11-07T13:00:00Z"),
            bare,
            item("B-00000006", SLUG, "open", "2026-11-07"),
            item("B-00000007", SLUG, "open", "2026-11-06"),
        ]}),
    );
    let ids = |out: &Value| -> Vec<String> {
        out["raised"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["id"].as_str().unwrap().to_string())
            .collect()
    };

    flow.plan(json!({ "run": [skipped("checkpoint:A")] }));
    let out = flow.checkpoint();
    assert_eq!(
        ids(&out),
        [
            "B-00000001",
            "B-00000002",
            "B-00000005",
            "B-00000006",
            "B-00000007"
        ],
        "a declined checkpoint settles nothing it was shown: {out}"
    );

    let mut abandoned = finished("checkpoint:A", "2026-11-07T14:00:00Z");
    abandoned["outcome"] = json!("abandoned");
    flow.plan(json!({ "run": [
        finished("checkpoint:A", "2026-11-06T12:00:00Z"),
        finished("checkpoint:A", "2026-11-07T12:00:00Z"),
        abandoned,
    ]}));
    let out = flow.checkpoint();
    assert_eq!(
        ids(&out),
        ["B-00000002", "B-00000005", "B-00000006"],
        "{out}"
    );
    assert_eq!(
        out["raised"]["items"][0],
        json!({
            "id": "B-00000002", "summary": "item B-00000002", "kind": "debt",
            "need": "ready", "tags": ["cleanup"],
        }),
        "{out}"
    );
    assert!(out["raised"]["items"][1]["need"].is_null(), "{out}");
    assert_eq!(out["raised"]["items"][1]["tags"], json!([]), "{out}");
}

#[test]
fn a_skip_counts_as_answered() {
    let Some(flow) = Flow::new() else { return };
    two_milestones(&flow);
    let step = "checkpoint:A";
    let open = json!({ "step": step, "started": "2026-11-06T10:00:00Z" });
    let mut abandoned = finished(step, "2026-11-06T11:00:00Z");
    abandoned["outcome"] = json!("abandoned");
    for (runs, want) in [
        (json!([]), Value::Null),
        (json!([skipped("checkpoint:B")]), Value::Null),
        (json!([skipped(step)]), json!("skipped")),
        (json!([skipped(step), open]), json!("open")),
        (
            json!([open, finished(step, "2026-11-06T11:00:00Z")]),
            json!("finished"),
        ),
        (json!([skipped(step), abandoned]), Value::Null),
    ] {
        flow.plan(json!({ "run": runs }));
        let out = flow.checkpoint();
        assert_eq!(out["milestone"], json!("A"), "{out}");
        assert_eq!(out["answered"], want, "{runs}: {out}");
    }
}

#[test]
fn unanswered_questions_come_from_both_stores() {
    let Some(flow) = Flow::new() else { return };
    two_milestones(&flow);
    let decision = |id: &str, provenance: &str, surfaced: bool| {
        json!({
            "id": id, "decision": format!("take {id}"), "why": "it fits",
            "provenance": provenance, "door": "two-way", "surfaced": surfaced,
        })
    };
    flow.plan(json!({ "decision": [
        decision("D1", "agent-assumed", true),
        decision("D2", "user-confirmed", true),
        decision("D3", "agent-assumed", false),
    ]}));
    let input = |id: &str, kind: &str, status: &str, flow: &str| {
        json!({
            "id": id, "kind": kind, "author": "implement", "status": status,
            "created": "2026-11-06T10:00:00Z", "ledger": "plan", "flow": flow,
            "prompt": format!("ask {id}"), "choice": "text",
        })
    };
    flow.store(
        "inputs.toml",
        &json!({ "schema_version": 1, "inputs": [
            input("I1", "question", "new", SLUG),
            input("I2", "question", "handled", SLUG),
            input("I3", "question", "new", "other"),
            input("I4", "note", "new", SLUG),
        ]}),
    );

    let raised = &flow.checkpoint()["raised"];
    assert_eq!(
        raised["decisions"],
        json!([{ "id": "D1", "decision": "take D1" }]),
        "{raised}"
    );
    assert_eq!(
        raised["questions"],
        json!([{ "id": "I1", "prompt": "ask I1" }]),
        "{raised}"
    );
}

#[test]
fn a_respec_counts_from_the_first_launch_of_its_row() {
    let Some(flow) = Flow::new() else { return };
    let (a, b) = (flow.commit("a"), flow.commit("b"));
    let respec = |id: u32| change(id, "2026-11-06T11:00:00Z", "spec.accept", "old", "respec");
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            { "id": "B", "rationale": "the rest", "after": ["A"] },
        ]),
        json!([
            row(1, "A", "done", &a),
            row(2, "B", "done", &b),
            row(3, "B", "done", &b),
        ]),
        json!([respec(2), respec(3)]),
    );
    let launch = |started: &str, tasks: &[u32]| {
        json!({
            "step": "implement:B", "started": started, "finished": "2026-11-06T13:00:00Z",
            "outcome": "ok", "tasks": tasks,
        })
    };
    flow.plan(json!({ "run": [
        launch("2026-11-06T10:00:00Z", &[2]),
        launch("2026-11-06T12:00:00Z", &[2, 3]),
    ]}));

    let out = flow.checkpoint();
    assert_eq!(out["rough"][1]["milestone"], json!("B"), "{out}");
    assert_eq!(out["rough"][1]["respecified"], json!([2]), "{out}");
}

#[test]
fn a_runnable_milestone_is_next_and_dropped_or_empty_ones_do_not_remain() {
    let Some(flow) = Flow::new() else { return };
    let a = flow.commit("a");
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            {
                "id": "B", "rationale": "unwanted", "after": ["A"], "elaboration": "dropped",
                "drop_reason": "the goal no longer needs it",
            },
            { "id": "E", "rationale": "no rows" },
            { "id": "C", "rationale": "the rest", "after": ["A"] },
        ]),
        json!([row(1, "A", "done", &a), row(2, "C", "pending", "")]),
        json!([]),
    );
    flow.plan(json!({}));

    let out = flow.checkpoint();
    assert_eq!(out["next"], json!("C"), "{out}");
    assert_eq!(out["next_builds_on"], json!(["A"]), "{out}");
    assert_eq!(out["base_for"], json!({ "A": ["C"] }), "{out}");
    let remaining: Vec<&Value> = out["remaining"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| &m["id"])
        .collect();
    assert_eq!(remaining, [&json!("C")], "{out}");
}

#[test]
fn commits_git_no_longer_knows_read_as_unreviewed() {
    let Some(flow) = Flow::new() else { return };
    let b = flow.commit("b");
    let gone = "0123456789abcdef0123456789abcdef01234567";
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            { "id": "B", "rationale": "the rest", "after": ["A"] },
        ]),
        json!([row(1, "A", "done", gone), row(2, "B", "done", &b)]),
        json!([]),
    );
    flow.plan(json!({}));
    let review = json!({
        "schema_version": 3,
        "runs": [
            {
                "id": "U1", "family": "code", "depth": "quick", "base": gone,
                "started": "2026-11-06T08:00:00Z", "finished": "2026-11-06T09:00:00Z",
                "stamps": [b],
            },
            {
                "id": "U2", "family": "code", "depth": "quick", "base": gone, "head": gone,
                "started": "2026-11-06T10:00:00Z", "finished": "2026-11-06T11:00:00Z",
            },
        ],
    });
    fs::write(
        flow_review_store_path(&flow.root, SLUG),
        toml::to_string(&review).unwrap(),
    )
    .unwrap();

    let out = flow.checkpoint();
    assert_eq!(out["unreviewed"], json!(["A"]), "{out}");
    assert_eq!(out["milestone"], json!("B"), "{out}");
}

#[test]
fn missing_stores_read_as_empty() {
    let Some(flow) = Flow::new() else { return };
    let (a, b) = (flow.commit("a"), flow.commit("b"));
    flow.tasks(
        json!([
            { "id": "A", "rationale": "one" },
            { "id": "B", "rationale": "two" },
        ]),
        json!([row(1, "A", "done", &a), row(2, "B", "done", &b)]),
        json!([]),
    );
    flow.plan(json!({}));

    let smooth = |id: &str| {
        json!({
            "milestone": id, "failed_gate_rounds": 0, "visual_fix_rounds": 0,
            "failed": [], "parked": [], "respecified": [],
        })
    };
    assert_eq!(
        flow.checkpoint(),
        json!({
            "milestone": "B",
            "answered": null,
            "unreviewed": ["A", "B"],
            "next": null,
            "next_builds_on": [],
            "base_for": { "A": [], "B": [] },
            "rough": [smooth("A"), smooth("B")],
            "raised": { "items": [], "decisions": [], "questions": [] },
            "remaining": [],
            "direction": {
                "agreed": null, "changed": [], "elsewhere": { "departures": 0, "items": 0 },
                "left": [],
            },
        })
    );
}

#[test]
fn surface_rounds_count_each_round_the_critic_read_once() {
    let Some(flow) = Flow::new() else { return };
    let (a, b) = (flow.commit("a"), flow.commit("b"));
    flow.tasks(
        json!([
            {
                "id": "A", "rationale": "the shelf",
                "surfaces": [
                    { "id": "library", "job": "find one book" },
                    { "id": "library-late", "job": "see what is due" },
                ],
            },
            { "id": "B", "rationale": "the store" },
        ]),
        json!([row(1, "A", "done", &a), row(2, "B", "done", &b)]),
        json!([]),
    );
    flow.plan(json!({}));
    let rough = |at: usize| flow.checkpoint()["rough"][at].clone();
    assert_eq!(rough(0)["surface_rounds"], json!(0), "no note yet");

    let notes = flow.root.join(format!("docs/flows/{SLUG}/notes/run"));
    fs::create_dir_all(&notes).unwrap();
    for name in [
        "ui-A-library-directions-1",
        "ui-A-library-1-1",
        "ui-A-library-1-2",
        "ui-A-library-1-3",
        "ui-A-library-2-1",
        "ui-A-library-after-0-1",
        "ui-A-library-change-1-1",
        "ui-A-library-change-1-2",
        "ui-A-library-late-1-1",
        "ui-A-library-3-1",
        "ui-A-loans-1-1",
        "ui-B-library-1-1",
        "task-1",
    ] {
        fs::write(notes.join(format!("{name}.md")), "read\n").unwrap();
    }
    let shelf = rough(0);
    assert_eq!(shelf["surface_rounds"], json!(5), "{shelf}");
    assert_eq!(shelf["visual_fix_rounds"], json!(0), "{shelf}");
    let store = rough(1);
    assert!(store.get("surface_rounds").is_none(), "{store}");
}

const AGREED: &str = "2026-11-06T12:00:00Z";
const BEFORE: &str = "2026-11-06T11:00:00Z";
const SINCE: &str = "2026-11-06T14:00:00Z";

/// A done, then two milestones left: B, whose row 2 needs row 1, and C, which is
/// deferred and holds row 3.
fn work_left(flow: &Flow, extra_rows: &[Value], changes: &[Value]) {
    let a = flow.commit("a");
    let mut second = row(2, "B", "pending", "");
    second["needs"] = json!([1]);
    let mut rows = vec![row(1, "A", "done", &a), second, row(3, "C", "pending", "")];
    rows.extend_from_slice(extra_rows);
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            { "id": "B", "rationale": "the middle", "after": ["A"] },
            {
                "id": "C", "rationale": "the rest", "after": ["B"], "elaboration": "deferred",
                "defer_reason": "later",
            },
            { "id": "P", "rationale": "the fixes", "support": "cleanup" },
            { "id": "D", "rationale": "under way" },
            { "id": "E", "rationale": "being written out" },
        ]),
        json!(rows),
        json!(changes),
    );
}

/// The entry of a row that went from milestone `old` to `new`, since the
/// direction was agreed.
fn placed(id: u32, old: &str, new: &str) -> Value {
    let mut entry = change(id, SINCE, "milestone", old, "why");
    entry["new"] = json!(new);
    entry
}

/// The entry of row 9 taken out since the direction was agreed.
fn taken_out() -> Value {
    let mut entry = change(9, SINCE, "*", "Row 9", "not needed");
    entry["new"] = json!("");
    entry
}

fn milestone_change(id: &str, at: &str, field: &str) -> Value {
    let mut entry = change(0, at, field, "old", "why");
    entry["ref"] = json!(format!("milestone:{id}"));
    entry
}

/// An implement run of A under `run_id`.
fn launched(run_id: &str, at: &str) -> Value {
    let mut run = finished("implement:A", at);
    run["run_id"] = json!(run_id);
    run
}

fn departed(task: u32, run_id: &str, what: &[&str]) -> Value {
    let mut entry = attempt("A", task, "done");
    entry["run_id"] = json!(run_id);
    entry["deviations"] = what
        .iter()
        .map(|what| json!({ "what": what, "why": "the code asked for it" }))
        .collect();
    entry
}

fn item_on(id: &str, area: &str, created: &str) -> Value {
    json!({
        "id": id, "fingerprints": [id], "kind": "debt", "summary": format!("item {id}"),
        "area": area, "status": "open", "flow": SLUG, "created": created,
    })
}

#[test]
fn direction_lists_what_changed_on_the_work_left() {
    let Some(flow) = Flow::new() else { return };
    let runs = json!([finished("direction", AGREED), launched("wf-1", SINCE)]);
    let approval = |at: &str| json!({ "commit": "abc", "at": at, "by": "user", "review": "ran" });
    work_left(&flow, &[], &[]);
    flow.plan(json!({
        "run": runs, "attempt": [departed(1, "wf-1", &[])], "approval": [approval(SINCE)],
    }));
    let out = flow.checkpoint();
    assert_eq!(
        out["direction"],
        json!({
            "agreed": AGREED, "changed": [], "elsewhere": { "departures": 0, "items": 0 },
            "left": ["B", "C"],
        }),
        "a milestone that landed as planned is no change: {out}"
    );

    let mut added_goal = milestone_change("C", SINCE, "*");
    added_goal["old"] = json!("");
    work_left(
        &flow,
        &[row(4, "C", "pending", ""), row(5, "C", "deferred", "")],
        &[
            milestone_change("B", SINCE, "goal"),
            milestone_change("B", SINCE, "serves"),
            added_goal,
            change(2, SINCE, "spec.outcome", "old", "why"),
            change(2, SINCE, "detail", "old", "why"),
            change(2, SINCE, "spec.outcome", "old", "why"),
            change(4, SINCE, "*", "", "why"),
            placed(5, "A", "C"),
            taken_out(),
            placed(9, "B", ""),
        ],
    );
    flow.plan(json!({
        "run": runs,
        "attempt": [departed(1, "wf-1", &["kept the old parser", "no cache"])],
        "approval": [approval(BEFORE), approval(SINCE)],
    }));
    flow.store(
        "backlog.toml",
        &json!({ "schema_version": 2, "backlog": [
            item_on("B-00000001", "src/r3.rs", SINCE),
        ]}),
    );
    let row_entry = |milestone: &str, task: Value, name: &str, how: &str, fields: Value| {
        json!({
            "kind": "row", "milestone": milestone, "task": task, "ref": name, "how": how,
            "fields": fields,
        })
    };
    let out = flow.checkpoint();
    assert_eq!(
        out["direction"]["changed"],
        json!([
            {
                "kind": "departure", "milestone": "A", "task": 1,
                "what": ["kept the old parser", "no cache"],
            },
            { "kind": "item", "id": "B-00000001", "summary": "item B-00000001" },
            { "kind": "goal", "milestone": "B", "how": "changed", "fields": ["goal", "serves"] },
            { "kind": "goal", "milestone": "C", "how": "added", "fields": [] },
            row_entry("B", json!(2), "row-2", "changed", json!(["spec.outcome", "detail"])),
            row_entry("C", json!(4), "row-4", "added", json!([])),
            row_entry("C", json!(5), "row-5", "moved", json!([])),
            row_entry("B", Value::Null, "row-9", "removed", json!([])),
            { "kind": "brief", "at": SINCE },
        ]),
        "{out}"
    );
}

#[test]
fn direction_lists_an_agreed_milestone_whose_work_is_gone() {
    let Some(flow) = Flow::new() else { return };
    let a = flow.commit("a");
    let entry = |name: &str, field: &str, old: &str, new: &str| {
        let mut entry = change(0, SINCE, field, old, "why");
        entry["ref"] = json!(name);
        entry["new"] = json!(new);
        entry
    };
    let dropped = |id: &str| {
        json!({
            "id": id, "rationale": "unwanted", "elaboration": "dropped",
            "drop_reason": "not needed",
        })
    };
    let mut dropped_before = entry("milestone:G", "elaboration", "upfront", "dropped");
    dropped_before["at"] = json!(BEFORE);
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            dropped("B"),
            { "id": "C", "rationale": "emptied" },
            dropped("D"),
            { "id": "E", "rationale": "held no row when agreed" },
            dropped("G"),
            { "id": "F", "rationale": "emptied by its own elaboration" },
            { "id": "P", "rationale": "the fixes", "support": "cleanup" },
        ]),
        json!([row(1, "A", "done", &a)]),
        json!([
            entry("milestone:B", "elaboration", "upfront", "dropped"),
            entry("row-3", "*", "Row 3", ""),
            entry("row-3", "milestone", "C", ""),
            entry("milestone:D", "*", "", "unwanted"),
            entry("milestone:D", "elaboration", "upfront", "dropped"),
            entry("row-5", "*", "", "Row 5"),
            entry("row-5", "*", "Row 5", ""),
            entry("row-5", "milestone", "E", ""),
            entry("row-6", "*", "Row 6", ""),
            entry("row-6", "milestone", "F", ""),
            entry("row-7", "*", "Row 7", ""),
            entry("row-7", "milestone", "P", ""),
            dropped_before,
        ]),
    );
    let mut elaborated = finished("elaborate:F", "2026-11-06T16:00:00Z");
    elaborated["started"] = json!("2026-11-06T13:00:00Z");
    flow.plan(json!({ "run": [finished("direction", AGREED), elaborated] }));
    let out = flow.checkpoint();
    assert_eq!(
        out["direction"]["changed"],
        json!([
            { "kind": "goal", "milestone": "B", "how": "dropped", "fields": [] },
            { "kind": "goal", "milestone": "C", "how": "emptied", "fields": [] },
        ]),
        "{out}"
    );
}

#[test]
fn direction_lists_a_changed_file_shared_with_a_departure() {
    let Some(flow) = Flow::new() else { return };
    let a = flow.commit("a");
    let mut later = row(2, "B", "pending", "");
    later["files"] = json!(["src"]);
    let mut milestones = vec![
        json!({ "id": "A", "rationale": "the base" }),
        json!({ "id": "B", "rationale": "the rest" }),
    ];
    let rows = json!([row(1, "A", "done", &a), later]);
    flow.tasks(json!(milestones), rows.clone(), json!([]));
    let runs = json!([finished("direction", AGREED), launched("wf-1", SINCE)]);
    let mut gone = departed(8, "wf-1", &["another name"]);
    gone["files_touched"] = json!(["src/x.rs"]);
    flow.plan(json!({
        "run": runs, "attempt": [departed(1, "wf-1", &["split the module"]), gone],
    }));
    let out = flow.checkpoint();
    let direction = &out["direction"];
    assert_eq!(direction["changed"][0]["task"], json!(1), "{out}");
    assert_eq!(direction["changed"][1]["task"], json!(8), "{out}");
    assert_eq!(direction["elsewhere"]["departures"], json!(0), "{out}");

    // What a milestone with no row yet will touch is not known.
    milestones.push(json!({
        "id": "C", "rationale": "later", "elaboration": "deferred", "defer_reason": "later",
    }));
    flow.tasks(json!(milestones), rows, json!([]));
    let mut unrelated = departed(8, "wf-1", &["another name"]);
    unrelated["files_touched"] = json!(["docs/other.md"]);
    flow.plan(json!({ "run": runs, "attempt": [unrelated] }));
    flow.store(
        "backlog.toml",
        &json!({ "schema_version": 2, "backlog": [
            item_on("B-00000001", "docs/other.md", SINCE),
        ]}),
    );
    let out = flow.checkpoint();
    assert_eq!(
        out["direction"],
        json!({
            "agreed": AGREED,
            "changed": [
                { "kind": "departure", "milestone": "A", "task": 8, "what": ["another name"] },
                { "kind": "item", "id": "B-00000001", "summary": "item B-00000001" },
            ],
            "elsewhere": { "departures": 0, "items": 0 },
            "left": ["B", "C"],
        }),
        "{out}"
    );
}

#[test]
fn direction_leaves_out_what_touches_nothing_left() {
    let Some(flow) = Flow::new() else { return };
    let mut started = row(6, "D", "in-progress", "");
    started["agent"] = json!("plan-worker-deep");
    work_left(
        &flow,
        &[
            row(7, "P", "pending", ""),
            started,
            row(8, "E", "pending", ""),
        ],
        &[
            change(2, BEFORE, "detail", "old", "before the say"),
            change(2, SINCE, "needs", "[]", "the engine's own"),
            change(2, SINCE, "files", "[]", "the engine's own"),
            milestone_change("B", SINCE, "after"),
            milestone_change("B", SINCE, "gates"),
            change(
                3,
                "2026-11-06T15:00:00Z",
                "spec.accept",
                "old",
                "written out",
            ),
            milestone_change("C", "2026-11-06T15:00:00Z", "goal"),
            change(7, SINCE, "detail", "old", "a pass's own milestone"),
            change(6, SINCE, "detail", "old", "work under way"),
        ],
    );
    let mut elaborated = finished("elaborate:C", "2026-11-06T16:00:00Z");
    elaborated["started"] = json!("2026-11-06T14:30:00Z");
    let mut unrelated = departed(8, "wf-2", &["another name"]);
    unrelated["files_touched"] = json!(["docs/other.md"]);
    flow.plan(json!({
        "run": [
            launched("wf-0", BEFORE),
            finished("direction", BEFORE),
            finished("direction", AGREED),
            launched("wf-2", SINCE),
            elaborated,
            { "step": "elaborate:E", "started": BEFORE },
        ],
        "attempt": [departed(1, "wf-0", &["agreed already"]), unrelated],
    }));
    flow.store(
        "backlog.toml",
        &json!({ "schema_version": 2, "backlog": [
            item_on("B-00000001", "src/r2.rs", BEFORE),
            item_on("B-00000002", "docs/other.md", SINCE),
            item_on("B-00000003", "src/r7.rs", SINCE),
            item_on("B-00000004", "src/r8.rs", SINCE),
        ]}),
    );
    let out = flow.checkpoint();
    assert_eq!(
        out["direction"],
        json!({
            "agreed": AGREED, "changed": [], "elsewhere": { "departures": 1, "items": 3 },
            "left": ["B", "C"],
        }),
        "{out}"
    );
}

#[test]
fn direction_reads_each_row_as_the_milestones_left_see_it() {
    let Some(flow) = Flow::new() else { return };
    work_left(
        &flow,
        &[row(5, "C", "pending", "")],
        &[
            change(5, "2026-11-06T15:00:00Z", "*", "", "written out"),
            change(9, SINCE, "*", "", "why"),
            taken_out(),
            placed(9, "B", ""),
            placed(3, "B", "C"),
        ],
    );
    let mut elaborated = finished("elaborate:C", "2026-11-06T16:00:00Z");
    elaborated["started"] = json!("2026-11-06T14:30:00Z");
    flow.plan(json!({ "run": [finished("direction", AGREED), elaborated] }));
    let out = flow.checkpoint();
    let row_3 = |milestone: &str, how: &str| {
        json!({
            "kind": "row", "milestone": milestone, "task": 3, "ref": "row-3", "how": how,
            "fields": [],
        })
    };
    assert_eq!(
        out["direction"]["changed"],
        json!([row_3("B", "removed"), row_3("C", "moved")]),
        "{out}"
    );
}

#[test]
fn direction_never_agreed_prints_no_time_and_no_change() {
    let Some(flow) = Flow::new() else { return };
    work_left(&flow, &[], &[change(2, SINCE, "detail", "old", "why")]);
    let mut abandoned = finished("direction", AGREED);
    abandoned["outcome"] = json!("abandoned");
    flow.plan(json!({
        "run": [skipped("direction"), abandoned, launched("wf-1", SINCE)],
        "attempt": [departed(1, "wf-1", &["another name"])],
    }));
    let out = flow.checkpoint();
    assert_eq!(
        out["direction"],
        json!({
            "agreed": null, "changed": [], "elsewhere": { "departures": 0, "items": 0 },
            "left": ["B", "C"],
        }),
        "{out}"
    );
}

#[test]
fn direction_lists_the_milestones_left() {
    let Some(flow) = Flow::new() else { return };
    let a = flow.commit("a");
    flow.tasks(
        json!([
            { "id": "A", "rationale": "the base" },
            { "id": "B", "rationale": "parked" },
            { "id": "C", "rationale": "untouched" },
        ]),
        json!([
            row(1, "A", "done", &a),
            row(2, "B", "parked", ""),
            row(3, "C", "pending", ""),
        ]),
        json!([]),
    );
    for runs in [json!([]), json!([finished("direction", AGREED)])] {
        flow.plan(json!({ "run": runs }));
        let out = flow.checkpoint();
        assert_eq!(out["direction"]["left"], json!(["C"]), "{out}");
    }
}

#[test]
fn an_answer_outlives_later_fix_milestones() {
    let Some(flow) = Flow::new() else { return };
    let mut milestones = vec![json!({ "id": "Z", "rationale": "another" })];
    let mut rows = vec![row(9, "Z", "pending", "")];
    let stamp = flow.commit("ordinary");
    milestones.push(json!({ "id": "A", "rationale": "the work" }));
    rows.push(row(1, "A", "done", &stamp));
    flow.tasks(json!(milestones), json!(rows), json!([]));
    flow.plan(json!({ "run": [skipped("checkpoint:A")] }));
    assert_eq!(flow.checkpoint()["answered"], json!("skipped"));

    for (id, support) in (2..).zip(["settle", "apply", "cleanup"]) {
        let stamp = flow.commit(support);
        let milestone = format!("{support}-{id}");
        milestones.push(json!({ "id": milestone, "rationale": "fixes", "support": support }));
        rows.push(row(id, &milestone, "done", &stamp));
        flow.tasks(json!(milestones), json!(rows), json!([]));
        let out = flow.checkpoint();
        assert_eq!(out["milestone"], json!("A"), "{out}");
        assert_eq!(out["answered"], json!("skipped"), "{out}");
    }

    // Stored before A and committed after it, so only git can tell it is newer.
    rows[0] = row(9, "Z", "done", &flow.commit("later"));
    flow.tasks(json!(milestones), json!(rows), json!([]));
    let out = flow.checkpoint();
    assert_eq!(out["milestone"], json!("Z"), "{out}");
    assert!(out["answered"].is_null(), "{out}");
}
