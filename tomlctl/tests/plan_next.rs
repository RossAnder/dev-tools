//! `plan next` over flows seeded directly on disk: the settle list, the
//! milestone it picks and the step rule that names where that milestone stands.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, cli, empty_commit, git_available, git_bash, git_command,
    stage_tasks_flow, stamp_layout, stdout_json,
};

const SLUG: &str = "plan-next";
const MILESTONE: &str = "A";
const GATE: &str = "cargo test";
const WORKER: &str = "plan-worker-deep";

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Flow {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().canonicalize().expect("canonical root");
        fs::create_dir_all(root.join(".claude")).expect(".claude");
        stamp_layout(&root);
        Self { _dir: dir, root }
    }

    fn tasks(&self, doc: &Value) {
        stage_tasks_flow(
            &self.root,
            SLUG,
            "docs/flows/plan-next/brief.md",
            Some(&toml::to_string(doc).expect("the tasks fixture serialises")),
        );
    }

    fn plan(&self, doc: &Value) {
        let flow = self.root.join(".claude").join("flows").join(SLUG);
        fs::create_dir_all(&flow).expect("flow dir");
        fs::write(
            flow.join("plan.toml"),
            toml::to_string(doc).expect("the plan fixture serialises"),
        )
        .expect("plan.toml");
    }

    fn review(&self, findings: Vec<Value>, reproductions: Vec<Value>) {
        let mut doc = json!({ "schema_version": 3, "findings": findings });
        if !reproductions.is_empty() {
            doc["reproductions"] = json!(reproductions);
        }
        write(&self.root, &store(), &toml::to_string(&doc).unwrap());
    }

    /// Makes the root a repository with one commit and returns the bash a
    /// premise script runs under; `None` when this machine lacks either.
    fn repository(&self) -> Option<PathBuf> {
        let bash = git_bash().filter(|_| git_available());
        if bash.is_none() {
            eprintln!("skipping: no git or no bash found");
            return None;
        }
        let made = git_command(&self.root).args(["init", "-q"]).status();
        assert!(made.unwrap().success());
        empty_commit(&self.root, "fixture");
        bash
    }

    fn commit_all(&self) {
        let added = git_command(&self.root).args(["add", "-A"]).status();
        assert!(added.unwrap().success());
        empty_commit(&self.root, "next");
    }

    /// Emits the premise script, runs it and records its capture, both files
    /// lying outside the repository.
    fn check_premises(&self, bash: &Path) {
        let probes = |flags: &[&str]| {
            cli(&self.root)
                .args(["plan", "probes", "--slug", SLUG, "--premises"])
                .args(flags)
                .assert()
                .success()
        };
        let scratch = tempfile::tempdir().unwrap();
        let script = scratch.path().join("premises.sh");
        fs::write(&script, &probes(&["--emit"]).get_output().stdout).unwrap();
        let ran = std::process::Command::new(bash)
            .arg(script.to_string_lossy().replace('\\', "/"))
            .current_dir(&self.root)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .unwrap();
        let capture = scratch.path().join("capture.tsv");
        fs::write(&capture, &ran.stdout).unwrap();
        probes(&["--record", capture.to_str().unwrap()]);
    }

    fn next(&self) -> Value {
        stdout_json(
            &cli(&self.root)
                .args(["--error-format", "json"])
                .args(["plan", "next", "--slug", SLUG])
                .assert()
                .success(),
        )
    }
}

/// The flow's review store, relative to the repository root.
fn store() -> String {
    format!(
        ".claude/flows/{SLUG}/{}",
        tomlctl::layout::REVIEW_STORE_FILE
    )
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn row(id: u32, status: &str) -> Value {
    let mut row = json!({
        "id": id,
        "ref": format!("row-{id}"),
        "title": format!("Row {id}"),
        "effort": "S",
        "status": status,
        "milestone": MILESTONE,
        "files": [format!("src/r{id}.rs")],
    });
    if status != "pending" {
        row["agent"] = json!(WORKER);
    }
    row
}

fn committed(id: u32) -> Value {
    let mut row = row(id, "done");
    row["commit"] = json!("abc1234");
    row
}

fn spec(id: u32) -> Value {
    json!({ "ref": format!("row-{id}"), "outcome": "it holds", "executor": "lite" })
}

/// A store of one milestone gated by [`GATE`], with `extra` merged over it.
fn tasks(items: Vec<Value>, extra: Value) -> Value {
    let specs: Vec<Value> = items
        .iter()
        .map(|row| spec(u32::try_from(row["id"].as_u64().unwrap()).unwrap()))
        .collect();
    let mut doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": MILESTONE, "rationale": "the one", "gates": [GATE] }],
        "items": items,
        "specs": specs,
    });
    if let Value::Object(extra) = extra {
        doc.as_object_mut().unwrap().extend(extra);
    }
    doc
}

/// An approved plan store with `extra` merged over it.
fn approved(extra: Value) -> Value {
    let mut doc = json!({
        "schema_version": 8,
        "approval": [{
            "commit": "abc",
            "at": "2026-11-05T12:00:00Z",
            "by": "user",
            "review": "ran",
        }],
    });
    if let Value::Object(extra) = extra {
        doc.as_object_mut().unwrap().extend(extra);
    }
    doc
}

fn gate_run(round: u32, seq: u32, scope: &str, outcome: &str, at: &str) -> Value {
    json!({
        "milestone": MILESTONE,
        "round": round,
        "seq": seq,
        "at": at,
        "scope": scope,
        "outcome": outcome,
        "commands": [{ "command": GATE, "outcome": outcome, "failed_ids": [] }],
    })
}

fn link(row: u32, fixes: &[&str]) -> Value {
    json!({ "ref": format!("row-{row}"), "store": store(), "fixes": fixes, "settles": [] })
}

fn finding(id: &str, status: &str, extra: Value) -> Value {
    let mut finding = json!({
        "id": id, "family": "code", "kind": "defect", "status": status, "route": "verifier",
    });
    if let Value::Object(extra) = extra {
        finding.as_object_mut().unwrap().extend(extra);
    }
    finding
}

fn cleanup(id: &str) -> Value {
    finding(id, "scheduled", json!({ "kind": "cleanup" }))
}

fn reproduction(finding: &str, verdict: &str) -> Value {
    json!({
        "finding": finding, "flow": SLUG, "milestone": MILESTONE, "round": 1,
        "task": "row-1", "verdict": verdict, "by": "verifier",
    })
}

#[track_caller]
fn assert_step(out: &Value, step: &str, round: Option<u32>) {
    assert_eq!(out["milestone"].as_str(), Some(MILESTONE), "{out}");
    assert_eq!(out["step"].as_str(), Some(step), "{out}");
    assert_eq!(out["round"].as_u64(), round.map(u64::from), "{out}");
}

#[test]
fn a_draft_prints_stage_and_next_and_no_milestone() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "pending")], json!({})));
    flow.plan(&json!({ "schema_version": 1 }));
    let out = flow.next();
    assert_eq!(out["stage"].as_str(), Some("open"), "{out}");
    assert_eq!(out["next"].as_str(), Some("plan open"), "{out}");
    assert!(out["milestone"].is_null(), "{out}");
    assert!(out["step"].is_null(), "{out}");
    assert_eq!(out["settle"], json!([]), "{out}");
}

#[test]
fn an_approved_plan_owes_a_premise_check_until_a_verdict_carries_its_digest() {
    let flow = Flow::new();
    let mut doc = tasks(vec![row(1, "pending")], json!({}));
    doc["specs"][0]["premises"] = json!([base_premise("true")]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({})));
    assert_step(&flow.next(), "premises", None);

    doc["specs"][0]["premises"][0]["probe"] =
        json!({ "at": "abc", "neg_rc": 0, "verdict": "holds" });
    flow.tasks(&doc);
    let out = flow.next();
    assert_step(&out, "premises", None);
    assert_eq!(out["stage"].as_str(), Some("approved"), "{out}");
}

fn base_premise(check: &str) -> Value {
    json!({ "claim": "it is there", "check": check, "at": "base" })
}

#[test]
fn premises_stand_while_no_file_outside_the_flow_reads_otherwise() {
    let flow = Flow::new();
    let mut doc = tasks(vec![row(1, "pending")], json!({}));
    doc["specs"][0]["premises"] = json!([base_premise("true")]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({})));
    let Some(bash) = flow.repository() else {
        return;
    };
    write(&flow.root, "src/r1.rs", "fn one() {}\n");
    flow.check_premises(&bash);
    assert_step(&flow.next(), "launch", None);

    flow.commit_all();
    assert_step(&flow.next(), "launch", None);
    write(&flow.root, "docs/flows/plan-next/notes/a.md", "a note\n");
    assert_step(&flow.next(), "launch", None);
    flow.commit_all();
    assert_step(&flow.next(), "launch", None);

    write(&flow.root, "src/r1.rs", "fn two() {}\n");
    assert_step(&flow.next(), "premises", None);
    flow.commit_all();
    assert_step(&flow.next(), "premises", None);
    flow.check_premises(&bash);
    assert_step(&flow.next(), "launch", None);
}

#[test]
fn premises_stand_until_one_is_added_or_edited_or_its_task_is_done() {
    let flow = Flow::new();
    let mut doc = tasks(vec![row(1, "pending"), row(2, "pending")], json!({}));
    doc["specs"][0]["premises"] = json!([
        base_premise("true"),
        { "claim": "it lands", "check": "true", "at": "after:2" },
    ]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({})));
    let Some(bash) = flow.repository() else {
        return;
    };
    flow.check_premises(&bash);
    assert_step(&flow.next(), "launch", None);

    let after = json!({ "claim": "it lands", "check": "true", "at": "after:2" });
    for premises in [
        json!([base_premise("true"), after, base_premise("test -d .")]),
        json!([base_premise("test -e ."), after, base_premise("test -d .")]),
    ] {
        let update = json!({ "id": 1, "spec": { "premises": premises } });
        cli(&flow.root)
            .args(["tasks", "update", "--slug", SLUG, "--ndjson", "-"])
            .write_stdin(format!("{update}\n"))
            .assert()
            .success();
        assert_step(&flow.next(), "premises", None);
        flow.check_premises(&bash);
        assert_step(&flow.next(), "launch", None);
    }

    cli(&flow.root)
        .args(["tasks", "update", "2", "--slug", SLUG, "--status", "done"])
        .assert()
        .success();
    assert_step(&flow.next(), "premises", None);
    flow.check_premises(&bash);
    assert_step(&flow.next(), "launch", None);
}

#[test]
fn an_open_run_is_listed_under_settle() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "in-progress")], json!({})));
    flow.plan(&approved(json!({ "run": [{
        "step": "implement:A",
        "run_id": "wf-1",
        "session": "s-1",
        "started": "2026-11-06T10:00:00Z",
    }]})));
    let out = flow.next();
    assert_eq!(
        out["settle"],
        json!([{ "kind": "open-run", "ids": ["wf-1"], "step": "implement:A", "session": "s-1" }]),
        "{out}"
    );
    assert_step(&out, "drain", None);
}

#[test]
fn an_in_progress_row_with_no_open_run_gives_launch() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "in-progress")], json!({})));
    flow.plan(&approved(json!({})));
    let out = flow.next();
    assert_step(&out, "launch", None);
    assert_eq!(out["settle"], json!([]), "{out}");

    flow.plan(&approved(json!({ "run": [{
        "step": "implement:A",
        "run_id": "wf-1",
        "started": "2026-11-06T10:00:00Z",
        "finished": "2026-11-06T11:00:00Z",
        "outcome": "ok",
    }]})));
    let out = flow.next();
    assert_step(&out, "launch", None);
    assert_eq!(out["settle"], json!([]), "{out}");
}

#[test]
fn settle_lists_unstamped_and_request_entries_but_not_a_milestone_scoped_run() {
    let flow = Flow::new();
    let mut other = row(2, "done");
    other["milestone"] = json!("B");
    let mut doc = tasks(vec![row(1, "done"), other], json!({}));
    doc["milestones"] = json!([
        { "id": MILESTONE, "rationale": "the one", "gates": [GATE] },
        { "id": "B", "rationale": "the other", "gates": [GATE] },
    ]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({
        "run": [{
            "step": "elaborate:B",
            "run_id": "wf-1",
            "session": "s-1",
            "started": "2026-11-06T10:00:00Z",
        }],
        "request": [{
            "id": "Q1",
            "run_id": "wf-0",
            "milestone": "B",
            "task": 2,
            "at": "2026-11-06T09:00:00Z",
            "status": "open",
        }],
    })));
    let out = flow.next();
    assert_eq!(out["milestone"].as_str(), Some(MILESTONE), "{out}");
    assert_eq!(
        out["settle"],
        json!([
            { "kind": "unstamped", "milestone": "B", "ids": [2] },
            { "kind": "request", "ids": ["Q1"] },
        ]),
        "{out}"
    );
}

#[test]
fn an_open_checkpoint_blocks_nothing() {
    let flow = Flow::new();
    let mut later = row(2, "pending");
    later["milestone"] = json!("B");
    let mut doc = tasks(vec![committed(1), later], json!({}));
    doc["milestones"] = json!([
        { "id": MILESTONE, "rationale": "the one", "gates": [GATE] },
        { "id": "B", "rationale": "the other", "gates": [GATE] },
    ]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({})));
    let before = flow.next();
    assert!(before["checkpoint"].is_null(), "{before}");

    flow.plan(&approved(json!({ "run": [{
        "step": "checkpoint:A",
        "session": "s-1",
        "started": "2026-11-06T10:00:00Z",
    }]})));
    let open = flow.next();
    assert_eq!(
        open["checkpoint"],
        json!({ "milestone": "A", "step": "checkpoint:A", "session": "s-1" }),
        "{open}"
    );
    assert_eq!(open["settle"], json!([]), "{open}");
    assert_eq!(open["milestone"].as_str(), Some("B"), "{open}");
    assert_eq!(open["step"].as_str(), Some("launch"), "{open}");
    assert_eq!(open["next"], before["next"], "{open}");
}

#[test]
fn a_pending_row_after_a_finished_run_gives_launch() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done"), row(2, "pending")], json!({})));
    flow.plan(&approved(json!({ "run": [{
        "step": "implement:A",
        "run_id": "wf-1",
        "started": "2026-11-06T10:00:00Z",
        "finished": "2026-11-06T11:00:00Z",
        "outcome": "ok",
    }]})));
    assert_step(&flow.next(), "launch", None);
}

#[test]
fn a_failed_or_parked_row_with_no_pending_row_gives_drain() {
    let flow = Flow::new();
    flow.plan(&approved(json!({})));
    for status in ["failed", "parked"] {
        flow.tasks(&tasks(vec![row(1, "done"), row(2, status)], json!({})));
        let out = flow.next();
        assert_step(&out, "drain", None);
        assert_eq!(
            out["settle"],
            json!([{ "kind": status, "ids": [2] }]),
            "{out}"
        );
    }
}

#[test]
fn a_failed_full_gate_gives_gate_fix_with_its_round() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done")], json!({})));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "fail", "2026-11-06T12:00:00Z"),
    ]})));
    assert_step(&flow.next(), "gate-fix", Some(0));
}

#[test]
fn a_failed_narrow_run_gives_gate_fix_with_its_round() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done")], json!({})));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "fail", "2026-11-06T12:00:00Z"),
        gate_run(1, 1, "narrow", "fail", "2026-11-06T13:00:00Z"),
    ]})));
    assert_step(&flow.next(), "gate-fix", Some(1));
}

#[test]
fn a_passed_narrow_run_gives_gate() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done")], json!({})));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "fail", "2026-11-06T12:00:00Z"),
        gate_run(1, 1, "narrow", "pass", "2026-11-06T13:00:00Z"),
    ]})));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn an_external_gate_never_run_holds_the_commit() {
    let install = "cargo xtask install";
    let mut later = row(2, "pending");
    later["milestone"] = json!("B");
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done"), later],
        json!({ "milestones": [
            {
                "id": MILESTONE, "rationale": "the first",
                "gates": [GATE, install], "external_gates": [install],
            },
            { "id": "B", "rationale": "the second", "gates": [] },
        ]}),
    ));
    let failed = gate_run(0, 1, "full", "fail", "2026-11-06T12:00:00Z");
    let mut narrow = gate_run(1, 1, "narrow", "pass", "2026-11-06T13:00:00Z");
    flow.plan(&approved(json!({ "gate_round": [failed, narrow] })));
    assert_step(&flow.next(), "gate", None);

    narrow["commands"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "command": install, "outcome": "pass", "failed_ids": [] }));
    flow.plan(&approved(json!({ "gate_round": [failed, narrow] })));
    assert_step(&flow.next(), "commit", None);
}

#[test]
fn a_linked_finding_the_store_lacks_still_owes_reproduce() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done")],
        json!({ "finding_links": [link(1, &["F1"])] }),
    ));
    flow.plan(&approved(json!({})));
    flow.review(vec![cleanup("F2")], vec![]);
    assert_step(&flow.next(), "reproduce", None);
}

#[test]
fn a_milestone_fixing_only_cleanups_owes_no_reproduce_or_settle() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done")],
        json!({ "finding_links": [link(1, &["F1"]), link(2, &["F2"])] }),
    ));
    for reproductions in [vec![], vec![reproduction("F1", "reproduces")]] {
        flow.review(vec![cleanup("F1"), cleanup("F2")], reproductions);
        flow.plan(&approved(json!({})));
        let out = flow.next();
        assert_step(&out, "duplicates", None);
        assert_eq!(out["beside"], json!([]), "{out}");

        flow.plan(&approved(json!({ "run": [duplicates_run("ok")] })));
        assert_step(&flow.next(), "gate", None);
    }

    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done")],
        json!({
            "finding_links": [link(1, &["F1"])],
            "changes": [added(2, "gate A round 1: the suite failed")],
        }),
    ));
    flow.plan(&approved(json!({})));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn a_cleanup_beside_a_defect_never_holds_the_settle_step() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done")],
        json!({ "finding_links": [link(1, &["F1", "F2"])] }),
    ));
    flow.plan(&approved(json!({})));
    let findings = || vec![finding("F1", "scheduled", json!({})), cleanup("F2")];
    flow.review(findings(), vec![]);
    assert_step(&flow.next(), "reproduce", None);

    flow.review(findings(), vec![reproduction("F1", "reproduces")]);
    assert_step(&flow.next(), "settle", None);

    flow.review(findings(), vec![reproduction("F1", "gone")]);
    assert_step(&flow.next(), "gate", None);
}

fn reproduce_run(run_id: &str, started: &str, outcome: &str) -> Value {
    json!({
        "step": "reproduce:A",
        "run_id": run_id,
        "started": started,
        "finished": started,
        "outcome": outcome,
    })
}

#[test]
fn a_done_reproduce_fix_round_gives_reproduce_until_a_check_runs_after_it() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done")],
        json!({
            "finding_links": [link(1, &["F1"]), link(2, &["F1"])],
            "changes": [{
                "at": "2026-11-06T12:30:00Z", "ref": "row-2", "field": "*", "old": "",
                "new": "row-2", "actor": "orchestrator",
                "reason": "reproduce A round 1: F1, src/r1.rs:4 still divides first",
            }],
        }),
    ));
    let first = reproduce_run("wf-2", "2026-11-06T12:00:00Z", "ok");
    flow.plan(&approved(json!({ "run": [first.clone()] })));
    flow.review(
        vec![finding("F1", "scheduled", json!({}))],
        vec![reproduction("F1", "reproduces")],
    );
    assert_step(&flow.next(), "reproduce", None);

    let abandoned = reproduce_run("wf-3", "2026-11-06T13:00:00Z", "abandoned");
    flow.plan(&approved(
        json!({ "run": [first.clone(), abandoned.clone()] }),
    ));
    assert_step(&flow.next(), "reproduce", None);

    let second = reproduce_run("wf-4", "2026-11-06T13:30:00Z", "ok");
    flow.plan(&approved(json!({ "run": [first, abandoned, second] })));
    let mut gone = reproduction("F1", "gone");
    gone["round"] = json!(2);
    flow.review(
        vec![finding("F1", "scheduled", json!({}))],
        vec![reproduction("F1", "reproduces"), gone],
    );
    assert_step(&flow.next(), "gate", None);
}

fn duplicates_run(outcome: &str) -> Value {
    json!({
        "step": "duplicates:A",
        "run_id": "agent-1",
        "session": "s-1",
        "started": "2026-11-06T10:00:00Z",
        "finished": "2026-11-06T10:30:00Z",
        "outcome": outcome,
    })
}

/// The add entry of `id`, made after [`duplicates_run`] finished.
fn added(id: u32, reason: &str) -> Value {
    json!({
        "at": "2026-11-06T11:00:00Z", "ref": format!("row-{id}"), "field": "*", "old": "",
        "new": format!("row-{id}"), "actor": "orchestrator", "reason": reason,
    })
}

#[test]
fn duplicates_step_is_owed_until_its_run_finishes_or_is_skipped() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done"), row(2, "done")], json!({})));
    flow.plan(&approved(json!({})));
    assert_step(&flow.next(), "duplicates", None);

    flow.plan(&approved(json!({ "run": [duplicates_run("abandoned")] })));
    assert_step(&flow.next(), "duplicates", None);

    let mut other = duplicates_run("ok");
    other["step"] = json!("duplicates:B");
    flow.plan(&approved(json!({ "run": [other] })));
    assert_step(&flow.next(), "duplicates", None);

    for outcome in ["ok", "errors"] {
        flow.plan(&approved(json!({ "run": [duplicates_run(outcome)] })));
        assert_step(&flow.next(), "gate", None);
    }

    flow.plan(&approved(json!({ "run": [{
        "step": "duplicates:A",
        "started": "2026-11-06T10:00:00Z",
        "skip_reason": "the user left it",
    }]})));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn duplicates_step_lists_its_open_run_under_settle() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done"), row(2, "done")], json!({})));
    let mut open = duplicates_run("ok");
    open.as_object_mut().unwrap().remove("finished");
    open.as_object_mut().unwrap().remove("outcome");
    flow.plan(&approved(json!({ "run": [open] })));
    let out = flow.next();
    assert_step(&out, "duplicates", None);
    assert_eq!(
        out["settle"],
        json!([{
            "kind": "open-run", "ids": ["agent-1"], "step": "duplicates:A", "session": "s-1",
        }]),
        "{out}"
    );
}

#[test]
fn reproduce_names_the_duplicate_check_beside_it_only_while_both_are_owed() {
    let flow = Flow::new();
    let linked = |ids: &[u32]| {
        tasks(
            ids.iter().map(|&id| row(id, "done")).collect(),
            json!({ "finding_links": [link(1, &["F1"])] }),
        )
    };
    flow.tasks(&linked(&[1, 2]));
    flow.plan(&approved(json!({})));
    flow.review(vec![finding("F1", "scheduled", json!({}))], vec![]);
    let out = flow.next();
    assert_step(&out, "reproduce", None);
    assert_eq!(out["beside"], json!(["duplicates"]), "{out}");

    for extra in [
        json!({ "run": [duplicates_run("ok")] }),
        json!({ "gate_round": [gate_run(0, 1, "narrow", "pass", "2026-11-06T12:00:00Z")] }),
    ] {
        flow.plan(&approved(extra));
        let out = flow.next();
        assert_step(&out, "reproduce", None);
        assert_eq!(out["beside"], json!([]), "{out}");
    }

    flow.plan(&approved(json!({})));
    flow.tasks(&linked(&[1]));
    let out = flow.next();
    assert_step(&out, "reproduce", None);
    assert_eq!(out["beside"], json!([]), "{out}");

    let mut gateless = linked(&[1, 2]);
    gateless["milestones"][0]["gates"] = json!([]);
    flow.tasks(&gateless);
    let out = flow.next();
    assert_step(&out, "reproduce", None);
    assert_eq!(out["beside"], json!([]), "{out}");

    flow.tasks(&tasks(vec![row(1, "done"), row(2, "done")], json!({})));
    let out = flow.next();
    assert_step(&out, "duplicates", None);
    assert_eq!(out["beside"], json!([]), "{out}");
}

#[test]
fn settle_names_the_duplicate_check_beside_it_only_while_both_are_owed() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done")],
        json!({ "finding_links": [link(1, &["F1"]), link(2, &["F2"])] }),
    ));
    let findings = || {
        vec![
            finding("F1", "scheduled", json!({})),
            finding("F2", "scheduled", json!({})),
        ]
    };
    for reproductions in [
        vec![reproduction("F1", "gone"), reproduction("F2", "reproduces")],
        vec![reproduction("F1", "gone")],
    ] {
        flow.review(findings(), reproductions);
        flow.plan(&approved(json!({})));
        let out = flow.next();
        assert_step(&out, "settle", None);
        assert_eq!(out["beside"], json!(["duplicates"]), "{out}");

        flow.plan(&approved(json!({ "run": [duplicates_run("ok")] })));
        let out = flow.next();
        assert_step(&out, "settle", None);
        assert_eq!(out["beside"], json!([]), "{out}");
    }
}

#[test]
fn duplicates_step_never_holds_for_one_task_or_after_a_gate_run() {
    let flow = Flow::new();
    flow.plan(&approved(json!({})));
    flow.tasks(&tasks(vec![row(1, "done")], json!({})));
    assert_step(&flow.next(), "gate", None);

    flow.tasks(&tasks(vec![row(1, "done"), row(2, "done")], json!({})));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "narrow", "pass", "2026-11-06T12:00:00Z"),
    ]})));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn a_repair_row_sends_a_one_task_milestone_to_its_gate() {
    let flow = Flow::new();
    // Row 2 of a visual fix round is captured again before any gate.
    flow.plan(&approved(json!({ "run": [visual_run(
        "wf-2", "2026-11-06T12:00:00Z", "2026-11-06T12:10:00Z",
    )]})));
    for reason in [
        "gate A round 1: the suite failed",
        "gate A stopped: the wrong command ran",
        "reproduce A round 1: F1, src/r1.rs:4 still divides first",
        "visual A round 1: empty, overlap at the header",
        "look A round 1: what the user asked for",
        "base A: make check",
        "duplicates A: one parser",
    ] {
        flow.tasks(&tasks(
            vec![row(1, "done"), row(2, "done")],
            json!({ "changes": [added(2, reason)] }),
        ));
        let out = flow.next();
        assert_eq!(out["step"], "gate", "{reason}: {out}");
    }
}

#[test]
fn cleanup_rows_are_counted_so_theirs_is_no_one_task_milestone() {
    let flow = Flow::new();
    flow.plan(&approved(json!({})));
    let one = json!({ "changes": [added(1, "cleanup: B-1")] });
    flow.tasks(&tasks(vec![row(1, "done")], one));
    assert_step(&flow.next(), "gate", None);

    let two = json!({ "changes": [added(1, "cleanup: B-1"), added(2, "cleanup: B-2")] });
    flow.tasks(&tasks(vec![row(1, "done"), row(2, "done")], two));
    assert_step(&flow.next(), "duplicates", None);
}

#[test]
fn duplicates_step_does_not_return_for_the_rows_the_check_minted() {
    let flow = Flow::new();
    flow.plan(&approved(json!({ "run": [duplicates_run("ok")] })));
    let changes = json!({ "changes": [added(3, "duplicates A: two parsers of one date")] });
    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done"), row(3, "pending")],
        changes.clone(),
    ));
    assert_step(&flow.next(), "launch", None);

    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done"), row(3, "done")],
        changes,
    ));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn done_duplicates_fix_rows_on_apply_rows_give_reproduce_before_the_gate() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done"), row(3, "done")],
        json!({
            "finding_links": [link(1, &["F1"])],
            "changes": [added(3, "duplicates A: two parsers of one date")],
        }),
    ));
    flow.review(
        vec![finding("F1", "scheduled", json!({}))],
        vec![reproduction("F1", "gone")],
    );
    let first = reproduce_run("wf-2", "2026-11-06T09:00:00Z", "ok");
    flow.plan(&approved(
        json!({ "run": [first.clone(), duplicates_run("ok")] }),
    ));
    assert_step(&flow.next(), "reproduce", None);

    let second = reproduce_run("wf-3", "2026-11-06T12:00:00Z", "ok");
    flow.plan(&approved(
        json!({ "run": [first, duplicates_run("ok"), second] }),
    ));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn a_done_gate_fix_round_on_apply_rows_gives_reproduce_before_the_narrow_gate() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done"), row(2, "done")],
        json!({
            "finding_links": [link(1, &["F1"])],
            "changes": [{
                "at": "2026-11-06T12:30:00Z", "ref": "row-2", "field": "*", "old": "",
                "new": "row-2", "actor": "orchestrator", "reason": "gate A round 1: the suite failed",
            }],
        }),
    ));
    flow.review(
        vec![finding("F1", "scheduled", json!({}))],
        vec![reproduction("F1", "gone")],
    );
    let failed = gate_run(0, 1, "full", "fail", "2026-11-06T12:00:00Z");
    let first = reproduce_run("wf-2", "2026-11-06T11:00:00Z", "ok");
    flow.plan(&approved(json!({
        "gate_round": [failed.clone()],
        "run": [first.clone()],
    })));
    assert_step(&flow.next(), "reproduce", None);

    let second = reproduce_run("wf-3", "2026-11-06T13:00:00Z", "ok");
    flow.plan(&approved(json!({
        "gate_round": [failed.clone()],
        "run": [first.clone(), second],
    })));
    assert_step(&flow.next(), "gate", None);

    // A check that found no unit left records no run; the gate run after the
    // round shows the engine went on.
    flow.plan(&approved(json!({
        "gate_round": [failed, gate_run(1, 1, "narrow", "pass", "2026-11-06T13:00:00Z")],
        "run": [first],
    })));
    assert_step(&flow.next(), "gate", None);
}

#[test]
fn an_unreadable_gate_round_still_owes_the_reproduce_check_and_a_stopped_gate_does_not() {
    let flow = Flow::new();
    flow.plan(&approved(json!({})));
    flow.review(
        vec![finding("F1", "scheduled", json!({}))],
        vec![reproduction("F1", "gone")],
    );
    for (reason, step) in [
        ("gate A round 1 - suite failed", "reproduce"),
        ("gate A stopped: the wrong command ran", "gate"),
    ] {
        flow.tasks(&tasks(
            vec![row(1, "done"), row(2, "done")],
            json!({
                "finding_links": [link(1, &["F1"])],
                "changes": [added(2, reason)],
            }),
        ));
        assert_step(&flow.next(), step, None);
    }
}

#[test]
fn a_ui_milestone_whose_full_gate_passed_with_no_visual_pass_gives_visual() {
    let flow = Flow::new();
    let mut doc = tasks(vec![row(1, "done")], json!({}));
    doc["milestones"][0]["ui_states"] = json!(["empty"]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z"),
    ]})));
    assert_step(&flow.next(), "visual", None);

    flow.plan(&approved(json!({
        "gate_round": [gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z")],
        "run": [{
            "step": "visual:A",
            "run_id": "wf-2",
            "started": "2026-11-06T12:10:00Z",
            "finished": "2026-11-06T12:40:00Z",
            "outcome": "ok",
        }],
    })));
    assert_step(&flow.next(), "commit", None);
}

fn visual_run(run_id: &str, started: &str, finished: &str) -> Value {
    json!({
        "step": "visual:A",
        "run_id": run_id,
        "started": started,
        "finished": finished,
        "outcome": "ok",
    })
}

#[test]
fn a_visual_run_that_finished_failed_gives_visual_not_commit() {
    let flow = Flow::new();
    let mut doc = tasks(vec![row(1, "done")], json!({}));
    doc["milestones"][0]["ui_states"] = json!(["empty"]);
    flow.tasks(&doc);
    let mut failed = visual_run("wf-2", "2026-11-06T12:10:00Z", "2026-11-06T12:40:00Z");
    failed["outcome"] = json!("failed");
    flow.plan(&approved(json!({
        "gate_round": [gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z")],
        "run": [failed],
    })));
    assert_step(&flow.next(), "visual", None);
}

#[test]
fn a_done_visual_fix_round_gives_visual_then_one_closing_gate() {
    let flow = Flow::new();
    let mut doc = tasks(
        vec![row(1, "done"), row(2, "done")],
        json!({ "changes": [{
            "at": "2026-11-06T12:45:00Z", "ref": "row-2", "field": "*", "old": "",
            "new": "row-2", "actor": "orchestrator",
            "reason": "visual A round 1: empty, overlap at the header",
        }]}),
    );
    doc["milestones"][0]["ui_states"] = json!(["empty"]);
    flow.tasks(&doc);
    let first_pass = visual_run("wf-2", "2026-11-06T12:10:00Z", "2026-11-06T12:40:00Z");
    flow.plan(&approved(json!({
        "gate_round": [gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z")],
        "run": [first_pass.clone()],
    })));
    assert_step(&flow.next(), "visual", None);

    let recapture = visual_run("wf-3", "2026-11-06T13:10:00Z", "2026-11-06T13:40:00Z");
    flow.plan(&approved(json!({
        "gate_round": [gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z")],
        "run": [first_pass.clone(), recapture.clone()],
    })));
    assert_step(&flow.next(), "gate", None);

    flow.plan(&approved(json!({
        "gate_round": [
            gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z"),
            gate_run(0, 2, "full", "pass", "2026-11-06T14:00:00Z"),
        ],
        "run": [first_pass, recapture],
    })));
    assert_step(&flow.next(), "commit", None);
}

/// Milestone A holding `library`, which replaces a screen, and `loans`, which
/// is new.
fn surface_tasks(items: Vec<Value>, changes: Value) -> Value {
    let mut doc = tasks(items, json!({ "changes": changes }));
    doc["milestones"][0]["surfaces"] = json!([
        { "id": "library", "job": "find one book", "replaces": true },
        { "id": "loans", "job": "see what is due" },
    ]);
    doc
}

/// An approved plan holding `extra`, stamped for a store with looks.
fn surface_plan(extra: Value) -> Value {
    let mut doc = approved(extra);
    doc["schema_version"] = json!(11);
    doc
}

fn before_run(outcome: &str) -> Value {
    json!({
        "step": "before:A",
        "run_id": "agent-1",
        "started": "2026-11-06T09:00:00Z",
        "finished": "2026-11-06T09:10:00Z",
        "outcome": outcome,
    })
}

fn look(at: &str, library: &str, loans: &str) -> Value {
    let whole = if [library, loans] == ["land", "land"] {
        "land"
    } else {
        "change"
    };
    json!({
        "milestone": MILESTONE,
        "at": at,
        "answer": whole,
        "why": "as I said",
        "surfaces": [
            { "id": "library", "answer": library },
            { "id": "loans", "answer": loans },
        ],
    })
}

/// The add entry of row 2, minted for a look.
fn look_row(at: &str, round: u32) -> Value {
    json!({
        "at": at, "ref": "row-2", "field": "*", "old": "", "new": "row-2",
        "actor": "orchestrator", "reason": format!("look A round {round}: what the user asked for"),
    })
}

#[test]
fn surface_step_before_holds_until_its_run_is_ok_or_skipped() {
    let flow = Flow::new();
    let doc = surface_tasks(vec![row(1, "pending")], json!([]));
    flow.tasks(&doc);
    flow.plan(&surface_plan(json!({})));
    assert_step(&flow.next(), "before", None);

    for outcome in ["failed", "errors", "abandoned"] {
        flow.plan(&surface_plan(json!({ "run": [before_run(outcome)] })));
        assert_step(&flow.next(), "before", None);
    }

    let mut open = before_run("ok");
    open.as_object_mut().unwrap().remove("finished");
    open.as_object_mut().unwrap().remove("outcome");
    let mut other = before_run("ok");
    other["step"] = json!("before:B");
    for run in [open, other] {
        flow.plan(&surface_plan(json!({ "run": [run] })));
        assert_step(&flow.next(), "before", None);
    }

    let skipped = json!({
        "step": "before:A",
        "started": "2026-11-06T09:00:00Z",
        "skip_reason": "the screen does not start today",
    });
    for run in [before_run("ok"), skipped] {
        flow.plan(&surface_plan(json!({ "run": [before_run("failed"), run] })));
        assert_step(&flow.next(), "launch", None);
    }

    let mut new_only = doc;
    new_only["milestones"][0]["surfaces"][0]["replaces"] = json!(false);
    flow.tasks(&new_only);
    flow.plan(&surface_plan(json!({})));
    assert_step(&flow.next(), "launch", None);
}

#[test]
fn surface_step_look_follows_the_gate_and_a_landing_newer_than_it_the_commit() {
    let flow = Flow::new();
    flow.tasks(&surface_tasks(vec![row(1, "done")], json!([])));
    let first = gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z");
    let landed = look("2026-11-06T12:30:00Z", "land", "land");

    flow.plan(&surface_plan(json!({})));
    assert_step(&flow.next(), "gate", None);
    flow.plan(&surface_plan(json!({ "gate_round": [first.clone()] })));
    assert_step(&flow.next(), "look", None);

    let mut elsewhere = landed.clone();
    elsewhere["milestone"] = json!("B");
    flow.plan(&surface_plan(
        json!({ "gate_round": [first.clone()], "look": [elsewhere] }),
    ));
    assert_step(&flow.next(), "look", None);

    flow.plan(&surface_plan(
        json!({ "gate_round": [first.clone()], "look": [landed.clone()] }),
    ));
    assert_step(&flow.next(), "commit", None);

    let again = gate_run(0, 2, "full", "pass", "2026-11-06T13:00:00Z");
    flow.plan(&surface_plan(
        json!({ "gate_round": [first, again], "look": [landed] }),
    ));
    assert_step(&flow.next(), "look", None);
}

#[test]
fn surface_step_change_mints_rows_that_lead_back_to_the_look() {
    let flow = Flow::new();
    let first = gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z");
    let asked = look("2026-11-06T12:30:00Z", "land", "change");
    let before = before_run("ok");
    let plan = |gates: Value, looks: Value| {
        flow.plan(&surface_plan(
            json!({ "run": [before], "gate_round": gates, "look": looks }),
        ));
    };
    plan(json!([first]), json!([asked]));
    flow.tasks(&surface_tasks(vec![row(1, "done")], json!([])));
    assert_step(&flow.next(), "change", None);

    // The same second as the look: the stamps hold no finer time.
    let minted = json!([look_row("2026-11-06T12:30:00Z", 1)]);
    flow.tasks(&surface_tasks(
        vec![row(1, "done"), row(2, "pending")],
        minted.clone(),
    ));
    assert_step(&flow.next(), "launch", None);
    flow.tasks(&surface_tasks(vec![row(1, "done"), row(2, "done")], minted));
    assert_step(&flow.next(), "gate", None);

    let second = gate_run(0, 2, "full", "pass", "2026-11-06T13:00:00Z");
    plan(json!([first, second]), json!([asked]));
    assert_step(&flow.next(), "look", None);

    // A row minted for the first change does not answer the second.
    let asked_again = look("2026-11-06T13:30:00Z", "land", "change");
    plan(json!([first, second]), json!([asked, asked_again]));
    assert_step(&flow.next(), "change", None);

    let landed = look("2026-11-06T13:30:00Z", "land", "land");
    plan(json!([first, second]), json!([asked, landed]));
    assert_step(&flow.next(), "commit", None);
}

#[test]
fn surface_step_before_is_not_owed_by_a_milestone_with_capture_states() {
    let flow = Flow::new();
    let mut doc = tasks(vec![row(1, "pending")], json!({}));
    doc["milestones"][0]["ui_states"] = json!(["empty"]);
    flow.tasks(&doc);
    flow.plan(&approved(json!({})));
    assert_step(&flow.next(), "launch", None);
}

#[test]
fn surface_keep_old_leads_from_the_next_passed_gate_to_the_commit() {
    let flow = Flow::new();
    let first = gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z");
    let second = gate_run(0, 2, "full", "pass", "2026-11-06T13:00:00Z");
    let kept = look("2026-11-06T12:30:00Z", "keep-old", "land");
    let plan = |gates: Value, looks: Value| {
        flow.plan(&surface_plan(json!({ "gate_round": gates, "look": looks })));
    };

    plan(json!([first]), json!([kept]));
    flow.tasks(&surface_tasks(vec![row(1, "done")], json!([])));
    assert_step(&flow.next(), "change", None);

    // No look has asked for a change yet, so its row may name round 0.
    flow.tasks(&surface_tasks(
        vec![row(1, "done"), row(2, "done")],
        json!([look_row("2026-11-06T12:40:00Z", 0)]),
    ));
    assert_step(&flow.next(), "gate", None);
    plan(json!([first, second]), json!([kept]));
    assert_step(&flow.next(), "commit", None);

    let mixed = look("2026-11-06T12:30:00Z", "keep-old", "change");
    plan(json!([first, second]), json!([mixed]));
    assert_step(&flow.next(), "look", None);
}

#[test]
fn surface_other_version_leads_from_the_next_passed_gate_to_the_commit() {
    let flow = Flow::new();
    let first = gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z");
    let second = gate_run(0, 2, "full", "pass", "2026-11-06T13:00:00Z");
    let taken = look("2026-11-06T12:30:00Z", "other-version", "land");
    let plan = |gates: Value, looks: Value| {
        flow.plan(&surface_plan(json!({ "gate_round": gates, "look": looks })));
    };

    plan(json!([first]), json!([taken]));
    flow.tasks(&surface_tasks(vec![row(1, "done")], json!([])));
    assert_step(&flow.next(), "change", None);

    flow.tasks(&surface_tasks(
        vec![row(1, "done"), row(2, "done")],
        json!([look_row("2026-11-06T12:40:00Z", 0)]),
    ));
    assert_step(&flow.next(), "gate", None);
    plan(json!([first, second]), json!([taken]));
    assert_step(&flow.next(), "commit", None);

    let mixed = look("2026-11-06T12:30:00Z", "other-version", "change");
    plan(json!([first, second]), json!([mixed]));
    assert_step(&flow.next(), "look", None);
}

/// A flow whose surface `library` has rounds on the disk.
struct Rounds(Flow);

impl Rounds {
    /// Rounds 1 and 2 saved and read clean, round 2 to land.
    fn two() -> Self {
        let rounds = Self::none();
        rounds.build("1", None, "1");
        rounds.build("2", Some("1"), "2");
        rounds
    }

    fn none() -> Self {
        let flow = Flow::new();
        flow.tasks(&surface_tasks(vec![row(1, "done")], json!([])));
        Self(flow)
    }

    fn write(&self, round: &str, file: &str, text: &str) {
        let folder = format!(".implement-runs/{SLUG}/ui/{MILESTONE}/library/round-{round}");
        write(&self.0.root, &format!("{folder}/{file}"), text);
    }

    fn save(&self, round: &str) {
        self.write(round, "changes.patch", "a patch\n");
    }

    fn read(&self, round: &str, previous: Option<&str>, keep: &str, blockers: Value) {
        let critique = json!({
            "round": round, "previous": previous, "keep": keep, "blockers": blockers,
        });
        self.write(round, "critique.json", &critique.to_string());
    }

    fn build(&self, round: &str, previous: Option<&str>, keep: &str) {
        self.save(round);
        self.read(round, previous, keep, json!([]));
    }

    /// What is printed of the surfaces after the user answered `library` so.
    fn after(&self, answers: &[&str]) -> Value {
        let looks: Vec<Value> = answers
            .iter()
            .map(|answer| look("2026-11-06T12:30:00Z", answer, "land"))
            .collect();
        self.0.plan(&surface_plan(json!({ "look": looks })));
        self.0.next()["surfaces"].clone()
    }
}

fn versions(landed: &str, other: Option<&str>, judged: Option<&str>) -> Value {
    json!([{
        "surface": "library", "landed": landed, "other_version": other, "judged": judged,
    }])
}

fn blocked() -> Value {
    json!([{ "state": "s1", "kind": "break", "evidence": "nav", "detail": "d" }])
}

#[test]
fn other_version_is_printed_beside_the_one_that_landed() {
    let rounds = Rounds::two();
    assert_eq!(rounds.after(&[]), versions("2", Some("1"), Some("2")));
    assert_eq!(rounds.after(&["land"]), versions("2", Some("1"), Some("2")));
    // The critic preferred the first.
    rounds.build("2", Some("1"), "1");
    assert_eq!(rounds.after(&[]), versions("1", Some("2"), Some("1")));

    let none = Rounds::none();
    assert_eq!(none.after(&[]), json!([]));
    none.read("1", None, "1", json!([]));
    assert_eq!(none.after(&[]), json!([]), "no version is saved");
}

#[test]
fn other_version_is_null_while_a_blocker_stands_in_either() {
    for round in ["1", "2"] {
        for keep in ["1", "2"] {
            let rounds = Rounds::two();
            rounds.build("2", Some("1"), keep);
            rounds.read(round, None, keep, blocked());
            let out = rounds.after(&[]);
            assert!(out[0]["other_version"].is_null(), "{round} {keep}: {out}");
        }
    }
    let rounds = Rounds::two();
    rounds.read("after-0", Some("2"), "after-0", blocked());
    let blocked_after = versions("2", None, Some("after-0"));
    assert_eq!(rounds.after(&[]), blocked_after);
    // After a pick that capture speaks for the version passed over.
    let out = rounds.after(&["other-version"]);
    assert_eq!(out, versions("1", None, Some("1")));
}

#[test]
fn other_version_is_null_with_one_round_a_change_or_the_old_screen() {
    let one = Rounds::none();
    one.build("1", None, "1");
    assert_eq!(one.after(&[]), versions("1", None, Some("1")));

    let two = Rounds::two();
    for answers in [
        &["change"][..],
        &["change", "land"],
        &["keep-old"],
        &["land", "keep-old"],
        &["other-version", "keep-old"],
    ] {
        let out = two.after(answers);
        assert!(out[0]["other_version"].is_null(), "{answers:?}: {out}");
    }
    fs::remove_file(two.0.root.join(format!(
        ".implement-runs/{SLUG}/ui/{MILESTONE}/library/round-1/changes.patch"
    )))
    .unwrap();
    assert_eq!(two.after(&[]), versions("2", None, Some("2")));
}

#[test]
fn landed_version_counts_a_build_no_critic_read() {
    let rounds = Rounds::none();
    rounds.save("1");
    assert_eq!(rounds.after(&[]), versions("1", None, None));
    rounds.build("1", None, "1");
    rounds.save("2");
    assert_eq!(rounds.after(&[]), versions("2", None, None));

    let changed = Rounds::two();
    changed.read("after-0", Some("2"), "after-0", json!([]));
    changed.save("change-1");
    assert_eq!(changed.after(&["change"]), versions("change-1", None, None));
}

#[test]
fn picked_version_changes_places_with_the_other() {
    let rounds = Rounds::two();
    let picks = ["other-version"; 2];
    let once = rounds.after(&picks[..1]);
    assert_eq!(once, versions("1", Some("2"), Some("1")));
    assert_eq!(rounds.after(&picks), versions("2", Some("1"), Some("2")));
}

#[test]
fn picked_version_stays_after_a_later_land() {
    let rounds = Rounds::two();
    let out = rounds.after(&["other-version", "land"]);
    assert_eq!(out, versions("1", Some("2"), Some("1")));
}

#[test]
fn judged_round_is_the_newest_that_goes_back_to_the_landed_version() {
    let rounds = Rounds::two();
    rounds.read("after-0", Some("2"), "after-0", json!([]));
    assert_eq!(rounds.after(&[]), versions("2", Some("1"), Some("after-0")));
    let picked = rounds.after(&["other-version"]);
    assert_eq!(picked, versions("1", Some("2"), Some("1")));

    // The change was asked of the other surface, so this one has no build of it.
    rounds.read("after-1", Some("after-0"), "after-1", json!([]));
    let elsewhere = look("2026-11-06T12:30:00Z", "land", "change");
    let plan = surface_plan(json!({ "look": [elsewhere] }));
    rounds.0.plan(&plan);
    assert_eq!(
        rounds.0.next()["surfaces"],
        versions("2", Some("1"), Some("after-1"))
    );

    rounds.build("change-1", Some("after-0"), "change-1");
    assert_eq!(
        rounds.after(&["change"]),
        versions("change-1", None, Some("change-1"))
    );
}

#[test]
fn all_rows_done_and_gated_give_commit() {
    let flow = Flow::new();
    flow.tasks(&tasks(vec![row(1, "done"), row(2, "done")], json!({})));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z"),
    ]})));
    let out = flow.next();
    assert_step(&out, "commit", None);
    assert_eq!(out["settle"], json!([]), "{out}");
}

#[test]
fn unresolved_linked_findings_after_commit_give_reconcile() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![committed(1)],
        json!({ "finding_links": [link(1, &["F1"])] }),
    ));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z"),
    ]})));
    let scheduled = json!({ "apply_flow": SLUG, "apply_task": "row-1" });
    flow.review(
        vec![finding("F1", "scheduled", scheduled)],
        vec![reproduction("F1", "gone")],
    );
    assert_step(&flow.next(), "reconcile", None);

    flow.review(
        vec![finding(
            "F1",
            "resolved",
            json!({ "resolution": "done", "resolved": "2026-11-06" }),
        )],
        vec![reproduction("F1", "gone")],
    );
    let out = flow.next();
    assert!(out["milestone"].is_null(), "{out}");
    assert!(out["step"].is_null(), "{out}");
}

#[test]
fn with_no_review_store_reproduce_and_reconcile_never_hold() {
    let flow = Flow::new();
    flow.tasks(&tasks(
        vec![row(1, "done")],
        json!({ "finding_links": [link(1, &["F1"])] }),
    ));
    flow.plan(&approved(json!({ "gate_round": [
        gate_run(0, 1, "full", "pass", "2026-11-06T12:00:00Z"),
    ]})));
    assert_step(&flow.next(), "commit", None);

    flow.tasks(&tasks(
        vec![committed(1)],
        json!({ "finding_links": [link(1, &["F1"])] }),
    ));
    let out = flow.next();
    assert!(out["milestone"].is_null(), "{out}");
    assert!(out["step"].is_null(), "{out}");
}
