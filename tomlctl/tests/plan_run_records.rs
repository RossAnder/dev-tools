//! Black-box coverage for the `plan run` leaves that record what a milestone's
//! run left behind: `plan run notes` reading each worker's run note into an
//! `[[attempt]]`, `plan run gate` recording a gate run as a `[[gate_round]]`,
//! `plan run report` appending what an invocation left for a person,
//! `plan run visual --accept` recording an accepted visual round, and
//! `plan run look` recording the user's answer on finished surfaces.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, TASKS_SLUG, cli, implement_runs_dir, parse_json_error_envelope, sandbox,
    seed_tasks, stdout_json,
};

const MILESTONE: &str = "M";
const RUN_ID: &str = "wf_7";

fn row(id: u32, status: &str) -> Value {
    json!({
        "id": id,
        "ref": format!("row-{id}"),
        "title": format!("Row {id}"),
        "effort": "S",
        "status": status,
        "milestone": MILESTONE,
        "files": [format!("src/row{id}.rs")],
    })
}

fn tasks_store(statuses: &[&str]) -> String {
    let items: Vec<Value> = statuses
        .iter()
        .enumerate()
        .map(|(i, status)| row(u32::try_from(i).unwrap() + 1, status))
        .collect();
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": MILESTONE, "rationale": "this one" }],
        "items": items,
    });
    toml::to_string(&doc).expect("the fixture serialises")
}

fn implement_run(run_id: &str, tasks: &[u32], started: &str) -> String {
    let tasks: Vec<String> = tasks.iter().map(u32::to_string).collect();
    format!(
        "\n[[run]]\nstep = \"implement:{MILESTONE}\"\nrun_id = \"{run_id}\"\n\
         started = {started}\nfinished = {started}\nskip_reason = \"\"\noutcome = \"ok\"\n\
         tasks = [{}]\n",
        tasks.join(", ")
    )
}

fn flow_dir(root: &Path) -> PathBuf {
    common::flow_dir(root, TASKS_SLUG)
}

/// A flow whose task store holds one row per status and whose plan records
/// one `implement:M` run dispatching every row.
fn flow(statuses: &[&str]) -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    seed_tasks(&root, &tasks_store(statuses));
    let ids: Vec<u32> = (1..=u32::try_from(statuses.len()).unwrap()).collect();
    fs::write(
        flow_dir(&root).join("plan.toml"),
        format!(
            "schema_version = 2\n{}",
            implement_run(RUN_ID, &ids, "2026-11-05T11:00:00Z")
        ),
    )
    .unwrap();
    (dir, root)
}

fn write_note(root: &Path, task: u32, text: &str) {
    let dir = root
        .join("docs")
        .join("flows")
        .join(TASKS_SLUG)
        .join("notes")
        .join("run");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(format!("task-{task}.md")), text).unwrap();
}

fn notes(root: &Path) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "notes", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE])
        .assert()
}

fn plan_text(root: &Path) -> String {
    fs::read_to_string(flow_dir(root).join("plan.toml")).unwrap()
}

fn attempts(root: &Path) -> Vec<toml::Value> {
    let doc: toml::Value = toml::from_str(&plan_text(root)).expect("the store parses");
    doc.get("attempt")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn attempt_of(attempts: &[toml::Value], task: i64, run_id: &str) -> toml::Value {
    attempts
        .iter()
        .find(|a| a["task"].as_integer() == Some(task) && a["run_id"].as_str() == Some(run_id))
        .unwrap_or_else(|| panic!("no attempt for task {task} in run {run_id}: {attempts:?}"))
        .clone()
}

fn rows(out: &Value) -> Vec<Value> {
    out["rows"].as_array().expect("rows is an array").clone()
}

const BLOCK_NOTE: &str = r#"Status: done — the overlay lists a task's records

```toml run-note
files_touched = ["src/row1.rs"]

[[deviations]]
what = "split the overlay"
why = "the file was too long"
means = "one file"

[[tangential]]
kind = "debt"
area = "src/app.rs"
summary = "a long match"
why = "hard to extend"

[[checks]]
command = "cargo clippy"
result = "pass"

[handover]
reason = "restart"
action = "restart the session"
when = "after landing"
done_when = "the overlay shows"
```

## What changed

prose
"#;

const OLD_NOTE: &str = "Status: done — an old-style note\n\n## What changed\n\nprose\n\n\
    TANGENTIAL: bug | src/target.rs | a stale test | the gate fails\n\
    TANGENTIAL: flaky-test | tests/a.rs | it times out | it blocks the gate\n";

#[test]
fn a_block_note_records_every_field_and_reports_its_counts() {
    let (_dir, root) = flow(&["done"]);
    write_note(&root, 1, BLOCK_NOTE);

    let out = stdout_json(&notes(&root).success());
    assert_eq!(out["ok"], json!(true));
    assert_eq!(out["milestone"], json!(MILESTONE));
    assert_eq!(out["run_id"], json!(RUN_ID));
    assert_eq!(
        rows(&out),
        [json!({
            "task": 1,
            "status": "done",
            "block": "present",
            "deviations": 1,
            "tangential": 1,
            "handover": true,
            "provides": 0,
            "reuse": 0,
            "problem": "",
        })]
    );

    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    assert_eq!(attempt["milestone"].as_str(), Some(MILESTONE));
    assert_eq!(attempt["status"].as_str(), Some("done"));
    assert_eq!(
        attempt["summary"].as_str(),
        Some("the overlay lists a task's records")
    );
    assert_eq!(attempt["block"].as_str(), Some("present"));
    assert_eq!(
        attempt["files_touched"].as_array().unwrap()[0].as_str(),
        Some("src/row1.rs")
    );
    assert_eq!(attempt["deviations"][0]["means"].as_str(), Some("one file"));
    assert_eq!(attempt["tangential"][0]["kind"].as_str(), Some("debt"));
    assert_eq!(attempt["checks"][0]["result"].as_str(), Some("pass"));
    assert_eq!(attempt["handover"]["reason"].as_str(), Some("restart"));
}

const BUILT_NOTE: &str = r#"Status: done — x

```toml run-note
files_touched = ["src/row1.rs"]

[[provides]]
symbol = "dates::parse_iso"
path = "src/dates.rs"
use = "parse an ISO date"
changed = "takes a time zone"

[[provides]]
symbol = "dates::format_iso"
path = "src/dates.rs"

[[reuse]]
need = "parse an ISO date"
found = "src/dates.rs parse_iso"
did = "extended"
why = "it read no zone"

[[reuse]]
need = "format a date"
did = "borrowed"
```
"#;

#[test]
fn provides_and_reuse_entries_reach_the_attempt_and_a_bad_one_is_dropped_alone() {
    let (_dir, root) = flow(&["done"]);
    write_note(&root, 1, BUILT_NOTE);

    let out = stdout_json(&notes(&root).success());
    let row = &rows(&out)[0];
    assert_eq!(row["block"], json!("present"));
    assert_eq!(row["provides"], json!(1));
    assert_eq!(row["reuse"], json!(1));
    let problem = row["problem"].as_str().unwrap();
    assert!(
        problem.contains("provides entry #2") && problem.contains("no `use`"),
        "{problem}"
    );
    assert!(
        problem.contains("reuse entry #2") && problem.contains("`borrowed`"),
        "{problem}"
    );

    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    assert_eq!(attempt["files_touched"].as_array().map(Vec::len), Some(1));
    let provides = attempt["provides"].as_array().unwrap();
    assert_eq!(provides.len(), 1);
    assert_eq!(
        serde_json::to_value(&provides[0]).unwrap(),
        json!({
            "symbol": "dates::parse_iso",
            "path": "src/dates.rs",
            "use": "parse an ISO date",
            "changed": "takes a time zone",
        })
    );
    let reuse = attempt["reuse"].as_array().unwrap();
    assert_eq!(reuse.len(), 1);
    assert_eq!(
        serde_json::to_value(&reuse[0]).unwrap(),
        json!({
            "need": "parse an ISO date",
            "found": "src/dates.rs parse_iso",
            "did": "extended",
            "why": "it read no zone",
        })
    );

    cli(&root)
        .args(["plan", "run", "skip", "--slug", TASKS_SLUG])
        .args(["--step", "review", "--reason", "low risk"])
        .assert()
        .success();
    assert_eq!(attempt_of(&attempts(&root), 1, RUN_ID), attempt);
}

#[test]
fn provides_or_reuse_alone_raises_the_stamp_and_neither_keeps_it() {
    let provides = "[[provides]]\nsymbol = \"s\"\npath = \"p\"\nuse = \"u\"\n";
    let reuse = "[[reuse]]\nneed = \"n\"\ndid = \"new\"\n";
    for (block, version) in [(provides, 12), (reuse, 12), ("", 3)] {
        let (_dir, root) = flow(&["done"]);
        write_note(
            &root,
            1,
            &format!("Status: done — x\n\n```toml run-note\n{block}```\n"),
        );
        notes(&root).success();
        let doc: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
        assert_eq!(doc["schema_version"].as_integer(), Some(version), "{doc}");
        let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
        if block.is_empty() {
            assert!(attempt.get("provides").is_none() && attempt.get("reuse").is_none());
        }
    }
}

#[test]
fn an_owns_is_kept_on_the_attempt_and_alone_raises_the_stamp() {
    for (owns, version) in [("owns = \"ISO  dates\"\n", 14), ("", 12)] {
        let (_dir, root) = flow(&["done"]);
        write_note(
            &root,
            1,
            &format!(
                "Status: done — x\n\n```toml run-note\n[[provides]]\nsymbol = \"s\"\n\
                 path = \"p\"\nuse = \"u\"\n{owns}```\n"
            ),
        );
        let out = stdout_json(&notes(&root).success());
        assert_eq!(rows(&out)[0]["problem"], json!(""), "{out}");
        // A later write of the store re-emits it from its shape.
        cli(&root)
            .args(["plan", "run", "skip", "--slug", TASKS_SLUG])
            .args(["--step", "review", "--reason", "low risk"])
            .assert()
            .success();
        let doc: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
        assert_eq!(doc["schema_version"].as_integer(), Some(version), "{doc}");
        let mut expected = json!({"symbol": "s", "path": "p", "use": "u", "changed": ""});
        if !owns.is_empty() {
            expected["owns"] = json!("ISO  dates");
        }
        let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
        assert_eq!(
            serde_json::to_value(&attempt["provides"]).unwrap(),
            json!([expected])
        );
    }
}

#[test]
fn an_old_style_note_keeps_its_tangential_lines() {
    let (_dir, root) = flow(&["done"]);
    write_note(&root, 1, OLD_NOTE);

    let out = stdout_json(&notes(&root).success());
    let row = &rows(&out)[0];
    assert_eq!(row["block"], json!("absent"));
    assert_eq!(row["tangential"], json!(2));
    assert_eq!(row["problem"], json!(""));

    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    assert_eq!(attempt["block"].as_str(), Some("absent"));
    let tangential = attempt["tangential"].as_array().unwrap();
    assert_eq!(tangential.len(), 2);
    assert_eq!(tangential[0]["area"].as_str(), Some("src/target.rs"));
    assert_eq!(tangential[1]["kind"].as_str(), Some("flaky-test"));
}

#[test]
fn a_missing_note_records_an_absent_attempt_with_the_row_status() {
    let (_dir, root) = flow(&["done", "failed"]);
    write_note(&root, 1, BLOCK_NOTE);

    let out = stdout_json(&notes(&root).success());
    let rows = rows(&out);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["task"], json!(2));
    assert_eq!(rows[1]["status"], json!("failed"));
    assert_eq!(rows[1]["block"], json!("absent"));
    let problem = rows[1]["problem"].as_str().unwrap();
    assert!(
        problem.contains("missing") && problem.contains("task-2.md"),
        "{problem}"
    );

    let attempt = attempt_of(&attempts(&root), 2, RUN_ID);
    assert_eq!(attempt["status"].as_str(), Some("failed"));
    assert_eq!(attempt["block"].as_str(), Some("absent"));
}

#[test]
fn a_status_that_disagrees_with_the_row_is_a_problem() {
    let (_dir, root) = flow(&["parked"]);
    write_note(&root, 1, BLOCK_NOTE);

    let out = stdout_json(&notes(&root).success());
    let row = &rows(&out)[0];
    assert_eq!(row["status"], json!("done"));
    let problem = row["problem"].as_str().unwrap();
    assert!(
        problem.contains("`done`") && problem.contains("`parked`"),
        "{problem}"
    );
    assert_eq!(
        attempt_of(&attempts(&root), 1, RUN_ID)["status"].as_str(),
        Some("done")
    );
}

#[test]
fn a_malformed_block_or_first_line_records_a_malformed_attempt() {
    let (_dir, root) = flow(&["done", "done"]);
    write_note(
        &root,
        1,
        "Status: done — x\n\n```toml run-note\nfiles_touched = [\n```\n",
    );
    write_note(&root, 2, "# Task 2\n\nStatus: done — x\n");

    let out = stdout_json(&notes(&root).success());
    let rows = rows(&out);
    for row in &rows {
        assert_eq!(row["block"], json!("malformed"), "{row}");
        let problem = row["problem"].as_str().unwrap();
        assert!(
            problem.contains("malformed") && !problem.contains('\n'),
            "{problem}"
        );
    }
    let recorded = attempts(&root);
    assert_eq!(recorded.len(), 2);
    assert!(recorded.iter().all(|a| {
        a["block"].as_str() == Some("malformed")
            && a["problem"]
                .as_str()
                .is_some_and(|p| p.contains("malformed"))
    }));
}

#[test]
fn a_tangential_entry_may_carry_a_proposal() {
    let (_dir, root) = flow(&["done"]);
    write_note(
        &root,
        1,
        "Status: done — x\n\n```toml run-note\n\
         [[tangential]]\nkind = \"bug\"\narea = \"a.rs\"\nsummary = \"s\"\nwhy = \"w\"\n\
         proposal = \"rename the helper\"\n\n\
         [[tangential]]\nkind = \"debt\"\narea = \"b.rs\"\nsummary = \"s\"\nwhy = \"w\"\n```\n",
    );

    let out = stdout_json(&notes(&root).success());
    assert_eq!(rows(&out)[0]["tangential"], json!(2));

    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    let entries = attempt["tangential"].as_array().unwrap();
    assert_eq!(entries[0]["proposal"].as_str(), Some("rename the helper"));
    assert!(entries[1].get("proposal").is_none());
}

#[test]
fn an_unknown_check_result_keeps_the_rest_of_the_block_and_records_the_problem() {
    let (_dir, root) = flow(&["done"]);
    write_note(
        &root,
        1,
        "Status: done — x\n\n```toml run-note\n\
         [[tangential]]\nkind = \"bug\"\narea = \"a.rs\"\nsummary = \"s\"\nwhy = \"w\"\n\n\
         [[checks]]\ncommand = \"bun test\"\nresult = \"pass (9 tests)\"\n```\n",
    );

    let out = stdout_json(&notes(&root).success());
    let row = &rows(&out)[0];
    assert_eq!(row["block"], json!("present"));
    assert_eq!(row["tangential"], json!(1));
    let problem = row["problem"].as_str().unwrap();
    assert!(problem.contains("`pass (9 tests)`"), "{problem}");

    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    assert_eq!(attempt["tangential"].as_array().map(Vec::len), Some(1));
    assert_eq!(attempt["checks"].as_array().map(Vec::len), Some(0));
    assert_eq!(attempt["problem"].as_str(), Some(problem));
}

#[test]
fn a_second_call_writes_the_same_store() {
    let (_dir, root) = flow(&["done", "done", "failed"]);
    write_note(&root, 1, BLOCK_NOTE);
    write_note(&root, 2, OLD_NOTE);

    let first = stdout_json(&notes(&root).success());
    let after_first = plan_text(&root);
    let second = stdout_json(&notes(&root).success());
    assert_eq!(first, second);
    assert_eq!(plan_text(&root), after_first);
    assert_eq!(attempts(&root).len(), 3);
}

#[test]
fn a_later_run_records_attempts_beside_the_earlier_ones() {
    let (_dir, root) = flow(&["done"]);
    write_note(&root, 1, OLD_NOTE);
    notes(&root).success();

    let mut doc: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    let later: toml::Value =
        toml::from_str(&implement_run("wf_8", &[1], "2026-11-06T11:00:00Z")).unwrap();
    doc["run"]
        .as_array_mut()
        .unwrap()
        .push(later["run"][0].clone());
    fs::write(
        flow_dir(&root).join("plan.toml"),
        toml::to_string(&doc).unwrap(),
    )
    .unwrap();
    write_note(&root, 1, BLOCK_NOTE);

    let out = stdout_json(&notes(&root).success());
    assert_eq!(out["run_id"], json!("wf_8"));
    let recorded = attempts(&root);
    assert_eq!(recorded.len(), 2);
    assert_eq!(
        attempt_of(&recorded, 1, RUN_ID)["block"].as_str(),
        Some("absent")
    );
    assert_eq!(
        attempt_of(&recorded, 1, "wf_8")["block"].as_str(),
        Some("present")
    );
}

#[test]
fn only_the_attempt_array_is_written() {
    let (_dir, root) = flow(&["done"]);
    write_note(&root, 1, BLOCK_NOTE);
    let before: toml::Value = toml::from_str(&plan_text(&root)).unwrap();

    notes(&root).success();
    let after: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    let keys = |doc: &toml::Value| -> Vec<String> {
        doc.as_table()
            .unwrap()
            .keys()
            .filter(|k| !["attempt", "last_updated", "schema_version"].contains(&k.as_str()))
            .cloned()
            .collect()
    };
    assert_eq!(keys(&before), keys(&after));
    assert_eq!(before["run"], after["run"]);
}

#[test]
fn a_milestone_with_no_run_is_refused_naming_it() {
    let (_dir, root) = sandbox();
    seed_tasks(&root, &tasks_store(&["done"]));
    fs::write(flow_dir(&root).join("plan.toml"), "schema_version = 2\n").unwrap();

    let assert = notes(&root).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("not_found"));
    assert!(
        err["message"]
            .as_str()
            .unwrap()
            .contains(&format!("implement:{MILESTONE}")),
        "{err}"
    );
    assert_eq!(plan_text(&root), "schema_version = 2\n");
}

/// Writes the `task-result.json` `plan task-check` leaves for `task`, one check per
/// `(command, outcome)`.
fn write_task_result(root: &Path, task: u32, checks: &[(&str, &str)]) {
    let dir = implement_runs_dir(root, TASKS_SLUG)
        .join("checks")
        .join(format!("task-{task}"));
    fs::create_dir_all(&dir).unwrap();
    let checks: Vec<Value> = checks
        .iter()
        .enumerate()
        .map(|(index, (command, outcome))| {
            json!({
                "id": format!("c{}", index + 1),
                "kind": "accept",
                "accept": index,
                "command": command,
                "outcome": outcome,
                "summary": "",
                "failed_ids": [],
                "paths": [],
                "tail": "",
            })
        })
        .collect();
    let outcome = if checks.is_empty() {
        "no_checks"
    } else if checks.iter().all(|check| {
        ["pass", "fixed", "flaky", "noise"].contains(&check["outcome"].as_str().unwrap())
    }) {
        "pass"
    } else {
        "fail"
    };
    let record = json!({ "task": task, "digest": "0", "outcome": outcome, "checks": checks });
    fs::write(dir.join("task-result.json"), record.to_string()).unwrap();
}

/// Each `(command, result)` of an attempt's checks.
fn attempt_checks(attempt: &toml::Value) -> Vec<(String, String)> {
    attempt["checks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|check| {
            (
                check["command"].as_str().unwrap().to_string(),
                check["result"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn attempt_checks_come_from_the_task_result_and_map_each_outcome() {
    let (_dir, root) = flow(&["done"]);
    write_note(&root, 1, BLOCK_NOTE);
    let outcomes = [
        ("a", "pass"),
        ("b", "fixed"),
        ("c", "flaky"),
        ("d", "fail"),
        ("e", "timeout"),
        ("f", "noise"),
        ("g", "not_run"),
    ];
    write_task_result(&root, 1, &outcomes);

    notes(&root).success();

    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    let expected: Vec<(String, String)> = [
        ("a", "pass"),
        ("b", "pass"),
        ("c", "pass"),
        ("d", "fail"),
        ("e", "fail"),
        ("f", "not-run"),
        ("g", "not-run"),
    ]
    .iter()
    .map(|(command, result)| ((*command).to_string(), (*result).to_string()))
    .collect();
    assert_eq!(
        attempt_checks(&attempt),
        expected,
        "the recorded outcomes replace the note's checks: {attempt:?}"
    );
    assert_eq!(
        attempt["deviations"][0]["means"].as_str(),
        Some("one file"),
        "every other field still comes from the note"
    );
}

#[test]
fn attempt_checks_come_from_the_note_without_a_task_result() {
    let (_dir, root) = flow(&["done", "done"]);
    write_note(&root, 1, BLOCK_NOTE);
    write_note(&root, 2, &BLOCK_NOTE.replace("src/row1.rs", "src/row2.rs"));
    write_task_result(&root, 2, &[("cargo test", "fail")]);

    notes(&root).success();

    let attempts = attempts(&root);
    assert_eq!(
        attempt_checks(&attempt_of(&attempts, 1, RUN_ID)),
        [("cargo clippy".to_string(), "pass".to_string())],
        "a task with no result keeps its note's checks"
    );
    assert_eq!(
        attempt_checks(&attempt_of(&attempts, 2, RUN_ID)),
        [("cargo test".to_string(), "fail".to_string())],
        "another task's result is not read for it"
    );
}

#[test]
fn attempt_checks_come_from_the_task_result_when_the_note_is_missing() {
    let (_dir, root) = flow(&["done"]);
    write_task_result(&root, 1, &[("cargo clippy", "pass")]);

    let out = stdout_json(&notes(&root).success());

    assert_eq!(rows(&out)[0]["block"], json!("absent"), "{out}");
    assert_eq!(
        attempt_checks(&attempt_of(&attempts(&root), 1, RUN_ID)),
        [("cargo clippy".to_string(), "pass".to_string())]
    );
}

fn gate(root: &Path, round: u32, rerun: bool, rows: &[Value]) -> assert_cmd::assert::Assert {
    let stdin: String = rows.iter().map(|row| format!("{row}\n")).collect();
    let round = round.to_string();
    let mut cmd = cli(root);
    cmd.args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", &round, "--ndjson", "-"]);
    if rerun {
        cmd.arg("--rerun");
    }
    cmd.write_stdin(stdin).assert()
}

fn gate_rounds(root: &Path) -> Vec<toml::Value> {
    let doc: toml::Value = toml::from_str(&plan_text(root)).expect("the store parses");
    doc.get("gate_round")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

/// A log in the sandbox, which sits under the OS temp directory.
fn write_log(root: &Path, name: &str, text: &str) -> String {
    let dir = root.join("verify-logs");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn command_row(command: &str, outcome: &str, log: &str) -> Value {
    json!({
        "command": command,
        "outcome": outcome,
        "exit": if outcome == "pass" { 0 } else { 101 },
        "duration_s": 12,
        "summary": format!("{command} {outcome}"),
        "failed_ids": if outcome == "fail" { json!(["a::b"]) } else { json!([]) },
        "log": log,
    })
}

#[test]
fn a_failing_gate_round_keeps_the_cut_tail_of_its_log() {
    let (_dir, root) = flow(&["done"]);
    let long_line = "x".repeat(1000);
    let text: String = (1..=300).map(|n| format!("{n} {long_line}\n")).collect();
    let log = write_log(&root, "test.log", &text);

    let out = stdout_json(
        &gate(
            &root,
            0,
            false,
            &[
                command_row("cargo clippy", "pass", ""),
                command_row("cargo test", "fail", &log),
            ],
        )
        .success(),
    );
    let kept_path = format!(".claude/flows/{TASKS_SLUG}/gates/{MILESTONE}-r0-s1-c2.log");
    assert_eq!(
        out,
        json!({
            "ok": true,
            "milestone": MILESTONE,
            "round": 0,
            "scope": "full",
            "outcome": "fail",
            "gate_passed": false,
            "commands": [
                {"command": "cargo clippy", "outcome": "pass", "log": ""},
                {"command": "cargo test", "outcome": "fail", "log": kept_path},
            ],
            "unread": [],
        })
    );

    let kept = fs::read(root.join(&kept_path)).unwrap();
    assert!(kept.len() <= 64 * 1024, "{}", kept.len());
    assert!(
        String::from_utf8(kept)
            .unwrap()
            .ends_with(&format!("300 {long_line}\n"))
    );

    let rounds = gate_rounds(&root);
    assert_eq!(rounds.len(), 1);
    assert_eq!(rounds[0]["seq"].as_integer(), Some(1));
    assert_eq!(rounds[0]["outcome"].as_str(), Some("fail"));
    let test = &rounds[0]["commands"][1];
    assert_eq!(test["exit"].as_integer(), Some(101));
    assert_eq!(test["duration_s"].as_integer(), Some(12));
    assert_eq!(test["failed_ids"][0].as_str(), Some("a::b"));
    assert_eq!(test["log"].as_str(), Some(kept_path.as_str()));
}

#[test]
fn the_tail_keeps_the_last_two_hundred_lines() {
    let (_dir, root) = flow(&["done"]);
    let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
    let log = write_log(&root, "short.log", &text);

    gate(&root, 0, false, &[command_row("cargo test", "flaky", &log)]).success();
    let kept = fs::read_to_string(
        flow_dir(&root)
            .join("gates")
            .join(format!("{MILESTONE}-r0-s1-c1.log")),
    )
    .unwrap();
    assert!(kept.starts_with("line 101\n"), "{kept}");
    assert_eq!(kept.lines().count(), 200);
}

#[test]
fn a_pass_round_keeps_no_log() {
    let (_dir, root) = flow(&["done"]);
    let log = write_log(&root, "pass.log", "all good\n");

    let out = stdout_json(
        &gate(
            &root,
            0,
            false,
            &[
                command_row("cargo test", "pass", &log),
                json!({"command": "cargo clippy", "outcome": "pass"}),
            ],
        )
        .success(),
    );
    assert_eq!(out["outcome"], json!("pass"));
    assert_eq!(out["unread"], json!([]));
    let round = &gate_rounds(&root)[0];
    let clippy = &round["commands"][1];
    assert!(clippy.get("exit").is_none());
    assert_eq!(clippy["duration_s"].as_integer(), Some(0));
    assert_eq!(clippy["summary"].as_str(), Some(""));
    assert!(round["commands"][0]["log"].as_str() == Some(""));
    assert!(!flow_dir(&root).join("gates").exists());
}

#[test]
fn a_rerun_replaces_only_the_commands_it_names() {
    let (_dir, root) = flow(&["done"]);
    let log = write_log(&root, "first.log", "boom\n");
    gate(
        &root,
        1,
        false,
        &[
            command_row("cargo clippy", "pass", ""),
            command_row("cargo test", "timeout", &log),
        ],
    )
    .success();
    assert_eq!(gate_rounds(&root)[0]["outcome"].as_str(), Some("timeout"));

    let out =
        stdout_json(&gate(&root, 1, true, &[command_row("cargo test", "pass", "")]).success());
    assert_eq!(out["outcome"], json!("pass"));
    let rounds = gate_rounds(&root);
    assert_eq!(rounds.len(), 1);
    assert_eq!(rounds[0]["seq"].as_integer(), Some(1));
    let commands = rounds[0]["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0]["summary"].as_str(), Some("cargo clippy pass"));
    assert_eq!(commands[1]["outcome"].as_str(), Some("pass"));
    assert_eq!(commands[1]["log"].as_str(), Some(""));
}

#[test]
fn a_call_without_rerun_records_a_new_run_of_the_round() {
    let (_dir, root) = flow(&["done"]);
    let rows = [command_row("cargo test", "fail", "")];
    gate(&root, 0, false, &rows).success();
    gate(&root, 0, false, &rows).success();

    let rounds = gate_rounds(&root);
    assert_eq!(rounds.len(), 2);
    assert_eq!(rounds[0]["seq"].as_integer(), Some(1));
    assert_eq!(rounds[1]["seq"].as_integer(), Some(2));
}

#[test]
fn a_rerun_of_an_unrecorded_round_is_refused() {
    let (_dir, root) = flow(&["done"]);
    let before = plan_text(&root);
    let assert = gate(&root, 0, true, &[command_row("cargo test", "pass", "")]).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"));
    assert!(
        err["message"].as_str().unwrap().contains("--rerun"),
        "{err}"
    );
    assert_eq!(plan_text(&root), before);
}

#[test]
fn a_rerun_into_a_run_of_the_other_scope_is_refused() {
    let (_dir, root) = narrow_flow();
    narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success();
    let before = plan_text(&root);
    let full_into_narrow = gate(&root, 1, true, &[passed(NARROW_SUITE)]).failure();
    let message = validation_message(&full_into_narrow);
    assert!(
        message.contains("pass `--narrow` exactly when"),
        "{message}"
    );
    assert_eq!(plan_text(&root), before);

    gate(
        &root,
        2,
        false,
        &[
            passed(NARROW_SUITE),
            passed(NARROW_LINT),
            passed(NARROW_CHECK),
        ],
    )
    .success();
    let before = plan_text(&root);
    let narrow_into_full = cli(&root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", "2", "--ndjson", "-"])
        .args(["--narrow", "--rerun"])
        .write_stdin(format!("{}\n", passed(NARROW_RERUN)))
        .assert()
        .failure();
    let message = validation_message(&narrow_into_full);
    assert!(
        message.contains("pass `--narrow` exactly when"),
        "{message}"
    );
    assert_eq!(plan_text(&root), before);
}

/// Runs `plan run gate` with the OS temp directory moved inside the sandbox,
/// so the sandbox root itself no longer lies under it.
fn gate_with_temp_elsewhere(root: &Path, input: &str, rows: &str) -> assert_cmd::assert::Assert {
    let temp = root.join("other-temp");
    fs::create_dir_all(&temp).unwrap();
    cli(root)
        .env("TMP", &temp)
        .env("TEMP", &temp)
        .env("TMPDIR", &temp)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", "0", input, "-"])
        .write_stdin(rows.to_string())
        .assert()
}

/// A log file under the sandbox's implement runs directory, where the
/// implement engine points a gate run's `run_dir`.
fn write_run_log(root: &Path, name: &str, text: &str) -> String {
    let dir = implement_runs_dir(root, TASKS_SLUG).join("gate-M-0-1");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

#[test]
fn a_log_under_the_runs_directory_is_kept_and_one_outside_both_roots_is_not() {
    let (_dir, root) = flow(&["done"]);
    let kept = write_run_log(&root, "c1.log", "boom\n");
    let stray = write_log(&root, "stray.log", "boom\n");
    let tracked = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let rows: String = [
        command_row("cargo test", "fail", &kept),
        command_row("cargo build", "fail", &stray),
        command_row("cargo doc", "fail", &tracked.to_string_lossy()),
    ]
    .iter()
    .map(|row| format!("{row}\n"))
    .collect();

    let out = stdout_json(&gate_with_temp_elsewhere(&root, "--ndjson", &rows).success());
    assert_eq!(out["unread"], json!(["cargo build", "cargo doc"]), "{out}");
    let round = &gate_rounds(&root)[0];
    let kept_path = format!(".claude/flows/{TASKS_SLUG}/gates/{MILESTONE}-r0-s1-c1.log");
    assert_eq!(
        round["commands"][0]["log"].as_str(),
        Some(kept_path.as_str())
    );
    assert_eq!(fs::read_to_string(root.join(&kept_path)).unwrap(), "boom\n");
    assert_eq!(round["commands"][1]["log"].as_str(), Some(""));
    assert_eq!(round["commands"][2]["log"].as_str(), Some(""));
}

#[test]
fn failed_ids_come_from_an_ids_file_under_the_runs_directory() {
    let (_dir, root) = flow(&["done"]);
    let log = write_run_log(&root, "c1.log", "fail\n");
    fs::write(
        format!("{log}.ids"),
        "suite > adds two numbers\nthird::id\n",
    )
    .unwrap();
    let text = format!(
        "command: bun test\noutcome: fail\nexit: 1\nduration_s: 4\nlog: {log}\nsummary: 2 fail\nfailed_ids: suite > adds two numbers third::id\ntail:\nx\n"
    );
    gate_with_temp_elsewhere(&root, "--blocks", &text).success();
    let command = &gate_rounds(&root)[0]["commands"][0];
    assert_eq!(
        strings(command.get("failed_ids")),
        ["suite > adds two numbers", "third::id"]
    );
}

#[test]
fn a_log_outside_the_temp_directory_or_unreadable_is_not_read() {
    let (_dir, root) = flow(&["done"]);
    let outside = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let missing = root.join("verify-logs").join("gone.log");

    let out = stdout_json(
        &gate(
            &root,
            0,
            false,
            &[
                command_row("cargo build", "fail", &outside.to_string_lossy()),
                command_row("cargo test", "fail", &missing.to_string_lossy()),
            ],
        )
        .success(),
    );
    assert_eq!(out["unread"], json!(["cargo build", "cargo test"]));
    let round = &gate_rounds(&root)[0];
    assert_eq!(round["commands"][0]["log"].as_str(), Some(""));
    assert_eq!(round["commands"][1]["log"].as_str(), Some(""));
    assert!(!flow_dir(&root).join("gates").exists());
}

#[test]
fn a_refused_row_writes_nothing_and_names_its_line() {
    let (_dir, root) = flow(&["done"]);
    let before = plan_text(&root);
    for bad in [
        json!({"command": "cargo test", "outcome": "pass", "status": "x"}),
        json!({"command": "cargo test", "outcome": "meh"}),
    ] {
        let assert = gate(
            &root,
            0,
            false,
            &[command_row("cargo clippy", "pass", ""), bad],
        )
        .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        let err = parse_json_error_envelope(&stderr);
        assert_eq!(err["kind"], json!("validation"));
        assert!(err["message"].as_str().unwrap().contains("line 2"), "{err}");
        assert_eq!(plan_text(&root), before);
    }
}

fn gate_blocks(root: &Path, round: u32, rerun: bool, text: &str) -> assert_cmd::assert::Assert {
    let round = round.to_string();
    let mut cmd = cli(root);
    cmd.args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", &round, "--blocks", "-"]);
    if rerun {
        cmd.arg("--rerun");
    }
    cmd.write_stdin(text.to_string()).assert()
}

#[test]
fn blocks_keep_a_piped_pass_line_and_store_exit_zero() {
    let (_dir, root) = flow(&["done"]);
    let text = "outcome: pass | command: cargo test 2>&1 | tail -n 5 | duration: 41 | summary: Test Files  3 passed | Tests  12 passed (12) | log: C:/t/c1.log\n\
                outcome: pass | command: cargo build | duration: 9 | summary: none | log: C:/t/c2t.log | retried: transient\n";
    let out = stdout_json(&gate_blocks(&root, 0, false, text).success());
    assert_eq!(out["outcome"], json!("pass"));
    let commands = gate_rounds(&root)[0]["commands"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(commands.len(), 2);
    assert_eq!(
        commands[0]["command"].as_str(),
        Some("cargo test 2>&1 | tail -n 5")
    );
    assert_eq!(
        commands[0]["summary"].as_str(),
        Some("Test Files  3 passed | Tests  12 passed (12)")
    );
    assert_eq!(commands[0]["exit"].as_integer(), Some(0));
    assert_eq!(commands[0]["duration_s"].as_integer(), Some(41));
    assert_eq!(commands[1]["command"].as_str(), Some("cargo build"));
    assert_eq!(commands[1]["summary"].as_str(), Some(""));
    assert_eq!(commands[1]["exit"].as_integer(), Some(0));
    assert_eq!(commands[1]["log"].as_str(), Some(""));
}

#[test]
fn a_fail_block_tail_may_hold_a_command_line() {
    let (_dir, root) = flow(&["done"]);
    let log = write_log(&root, "c2.log", "tail text\n");
    let text = format!(
        "```\n\
         command: cargo clippy --all-targets\n\
         outcome: fail\n\
         exit: 101\n\
         duration_s: 31\n\
         log: {log}\n\
         summary: none\n\
         tail:\n\
         command: not a block, only a log line\n\
         error[E0308]: mismatched types\n\
         not_run: cargo audit --file Cargo.lock\n\
         ```\n"
    );
    let out = stdout_json(&gate_blocks(&root, 0, false, &text).success());
    assert_eq!(out["outcome"], json!("fail"));
    let commands = gate_rounds(&root)[0]["commands"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(commands.len(), 1);
    let block = &commands[0];
    assert_eq!(
        block["command"].as_str(),
        Some("cargo clippy --all-targets")
    );
    assert_eq!(block["exit"].as_integer(), Some(101));
    assert_eq!(block["duration_s"].as_integer(), Some(31));
    assert_eq!(block["summary"].as_str(), Some(""));
    assert!(
        block.get("failed_ids").is_none() || block["failed_ids"].as_array().unwrap().is_empty()
    );
    assert!(block["log"].as_str().unwrap().ends_with("-r0-s1-c1.log"));
}

#[test]
fn a_flaky_block_drops_its_rerun_and_tangential_lines() {
    let (_dir, root) = flow(&["done"]);
    let text = "command: cargo nextest run --no-fail-fast\n\
                outcome: flaky\n\
                exit: 100\n\
                duration_s: 412\n\
                log: C:/t/c2.log\n\
                summary: Summary [ 410.2s] 812 tests run: 811 passed, 1 failed\n\
                failed_ids: store::tests::lock_contention\n\
                rerun: cargo nextest run -- --exact 'store::tests::lock_contention' → exit 0; 1 passed\n\
                TANGENTIAL: flaky-test | store::tests::lock_contention | failed under x, passed on narrow rerun | y\n\
                \n\
                outcome: pass | command: cargo build | duration: 2 | summary: none | log: C:/t/c3.log\n";
    let out = stdout_json(&gate_blocks(&root, 0, false, text).success());
    assert_eq!(out["outcome"], json!("pass"));
    let commands = gate_rounds(&root)[0]["commands"]
        .as_array()
        .unwrap()
        .clone();
    assert_eq!(commands.len(), 2);
    let flaky = &commands[0];
    assert_eq!(flaky["outcome"].as_str(), Some("flaky"));
    assert_eq!(
        flaky["failed_ids"],
        toml::Value::Array(vec![toml::Value::String(
            "store::tests::lock_contention".into()
        )])
    );
    let keys: Vec<&String> = flaky.as_table().unwrap().keys().collect();
    assert!(
        keys.iter().all(|k| [
            "command",
            "outcome",
            "exit",
            "duration_s",
            "summary",
            "failed_ids",
            "log"
        ]
        .contains(&k.as_str())),
        "{keys:?}"
    );
    assert_eq!(commands[1]["command"].as_str(), Some("cargo build"));
}

#[test]
fn quoted_commands_are_kept_byte_for_byte_and_replaced_under_rerun() {
    let (_dir, root) = flow(&["done"]);
    let command = r#"test "$(grep -c '#\[test\]' tomlctl/tests/it.rs)" -gt 0"#;
    let fail = format!(
        "command: {command}\noutcome: fail\nexit: 1\nduration_s: 1\nsummary: none\ntail:\nno\n"
    );
    gate_blocks(&root, 0, false, &fail).success();
    let pass = format!(
        "outcome: pass | command: {command} | duration: 1 | summary: none | log: C:/t/c1.log\n"
    );
    let out = stdout_json(&gate_blocks(&root, 0, true, &pass).success());
    assert_eq!(out["outcome"], json!("pass"));
    let rounds = gate_rounds(&root);
    assert_eq!(rounds.len(), 1);
    let commands = rounds[0]["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0]["command"].as_str(), Some(command));
    assert_eq!(commands[0]["outcome"].as_str(), Some("pass"));
}

#[test]
fn failed_ids_come_from_the_ids_file_beside_the_log() {
    let (_dir, root) = flow(&["done"]);
    let log = write_log(&root, "c1.log", "fail\n");
    fs::write(
        format!("{log}.ids"),
        "suite > adds two numbers\r\nsuite > keeps order\nthird::id\n",
    )
    .unwrap();
    let text = format!(
        "command: bun test\noutcome: fail\nexit: 1\nduration_s: 4\nlog: {log}\nsummary: 3 fail\nfailed_ids: suite > adds two numbers suite > keeps order (+1 more)\ntail:\nx\n"
    );
    gate_blocks(&root, 0, false, &text).success();
    let ids: Vec<String> = gate_rounds(&root)[0]["commands"][0]["failed_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        ids,
        [
            "suite > adds two numbers",
            "suite > keeps order",
            "third::id"
        ]
    );
}

#[test]
fn a_refused_command_block_takes_the_defaults() {
    let (_dir, root) = flow(&["done"]);
    let text = "command: git reset --hard HEAD~1\noutcome: fail\nexit: none\ntail:\nrefused — verification agent cannot mutate the working tree. Returning to orchestrator.\n";
    let out = stdout_json(&gate_blocks(&root, 0, false, text).success());
    assert_eq!(out["outcome"], json!("fail"));
    let block = &gate_rounds(&root)[0]["commands"][0];
    assert!(block.get("exit").is_none());
    assert_eq!(block["duration_s"].as_integer(), Some(0));
    assert_eq!(block["log"].as_str(), Some(""));
}

#[test]
fn blocks_with_no_entry_or_beside_ndjson_are_refused() {
    let (_dir, root) = flow(&["done"]);
    let before = plan_text(&root);
    let assert = gate_blocks(&root, 0, false, "```\nnothing to record\n```\n").failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert_eq!(
        parse_json_error_envelope(&stderr)["kind"],
        json!("validation")
    );

    let file = root.join("verify-logs");
    fs::create_dir_all(&file).unwrap();
    let file = file.join("blocks.txt");
    fs::write(
        &file,
        "outcome: pass | command: a | duration: 1 | summary: none | log: x\n",
    )
    .unwrap();
    let file = file.to_string_lossy().into_owned();
    let assert = cli(&root)
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", "0"])
        .args(["--blocks", &file, "--ndjson", &file])
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert!(stderr.contains("cannot be used with"), "{stderr}");
    assert_eq!(plan_text(&root), before);
}

#[test]
fn the_gate_leaf_writes_only_the_gate_round_array() {
    let (_dir, root) = flow(&["done"]);
    let before: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    gate(&root, 0, false, &[command_row("cargo test", "pass", "")]).success();
    let after: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    let keys = |doc: &toml::Value| -> Vec<String> {
        doc.as_table()
            .unwrap()
            .keys()
            .filter(|k| !["gate_round", "last_updated", "schema_version"].contains(&k.as_str()))
            .cloned()
            .collect()
    };
    assert_eq!(keys(&before), keys(&after));
    assert_eq!(before["run"], after["run"]);
    assert!(after.get("gate_round").is_some());
}

#[test]
fn a_gate_run_of_a_stored_id_the_rule_refuses_is_refused() {
    let (_dir, root) = flow(&["done"]);
    let seeded = tasks_store(&["done"]).replace(r#""M""#, r#""v1.2""#);
    seed_tasks(&root, &seeded);
    let before = plan_text(&root);

    let refused = cli(&root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", "v1.2", "--round", "0", "--ndjson", "-"])
        .write_stdin(format!("{}\n", command_row("cargo test", "pass", "")))
        .assert()
        .failure();

    let message = validation_message(&refused);
    assert!(
        message.contains("v1.2") && message.contains("plan milestone drop"),
        "{message}"
    );
    assert_eq!(plan_text(&root), before);
}

/// A flow whose milestone's gates are `cargo test` and `cargo nextest`, with
/// rows 1 and 2 naming `src/row1.rs` and `src/row2.rs`.
fn base_flow() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{
            "id": MILESTONE,
            "rationale": "this one",
            "gates": ["cargo test", "cargo nextest"],
        }],
        "items": [row(1, "done"), row(2, "done")],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    fs::write(flow_dir(&root).join("plan.toml"), "schema_version = 2\n").unwrap();
    (dir, root)
}

fn failed(command: &str, ids: &[&str]) -> Value {
    json!({"command": command, "outcome": "fail", "exit": 101, "failed_ids": ids})
}

fn base(root: &Path, round: u32, rows: &[Value]) -> assert_cmd::assert::Assert {
    let stdin: String = rows.iter().map(|row| format!("{row}\n")).collect();
    let round = round.to_string();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", &round, "--ndjson", "-"])
        .arg("--base")
        .write_stdin(stdin)
        .assert()
}

fn base_command(root: &Path, command: &str) -> toml::Value {
    let rounds = gate_rounds(root);
    let latest = rounds.last().expect("a recorded run");
    latest["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["command"].as_str() == Some(command))
        .unwrap_or_else(|| panic!("no command `{command}` in {latest:?}"))
        .clone()
}

fn strings(value: Option<&toml::Value>) -> Vec<String> {
    value
        .and_then(toml::Value::as_array)
        .map(|ids| {
            ids.iter()
                .map(|id| id.as_str().unwrap().to_string())
                .collect()
        })
        .unwrap_or_default()
}

fn validation_message(assert: &assert_cmd::assert::Assert) -> String {
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    err["message"].as_str().unwrap().to_string()
}

#[test]
fn a_base_rerun_marks_base_and_partial_base_failures_ignoring_foreign_ids() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        0,
        false,
        &[
            command_row("cargo clippy", "pass", ""),
            failed("cargo test", &["a::b", "c::d"]),
            failed("cargo nextest", &["e::f", "g::h"]),
        ],
    )
    .success();

    let out = stdout_json(
        &base(
            &root,
            0,
            &[
                failed("cargo test a::b c::d", &["c::d", "z::z", "a::b"]),
                failed("cargo nextest e::f g::h", &["g::h", "q::q"]),
            ],
        )
        .success(),
    );
    assert_eq!(out["base"], json!(true));
    assert_eq!(out["commands"][0]["base_failure"], json!(true), "{out}");
    assert_eq!(out["commands"][1]["base_failure"], json!(false), "{out}");

    let test = base_command(&root, "cargo test");
    assert_eq!(test["base_checked"].as_bool(), Some(true));
    assert_eq!(strings(test.get("base_failed_ids")), ["a::b", "c::d"]);
    assert!(test.get("base_whole_failed").is_none());
    let nextest = base_command(&root, "cargo nextest");
    assert_eq!(nextest["base_checked"].as_bool(), Some(true));
    assert_eq!(strings(nextest.get("base_failed_ids")), ["g::h"]);
    let clippy = base_command(&root, "cargo clippy");
    assert!(clippy.get("base_checked").is_none(), "{clippy:?}");
    assert_eq!(gate_rounds(&root).len(), 1);
}

#[test]
fn a_whole_gate_failing_at_base_is_a_base_failure() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        1,
        false,
        &[
            failed("cargo test", &[]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();

    let out = stdout_json(&base(&root, 1, &[failed("cargo test", &[])]).success());
    assert_eq!(out["commands"][0]["base_failure"], json!(true), "{out}");
    let test = base_command(&root, "cargo test");
    assert_eq!(test["base_checked"].as_bool(), Some(true));
    assert_eq!(test["base_whole_failed"].as_bool(), Some(true));
    assert!(test.get("base_failed_ids").is_none(), "{test:?}");
}

#[test]
fn a_whole_command_passing_at_base_is_not_a_base_failure() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        0,
        false,
        &[
            failed("cargo test", &[]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();

    let out = stdout_json(&base(&root, 0, &[command_row("cargo test", "pass", "")]).success());
    assert_eq!(out["commands"][0]["base_failure"], json!(false), "{out}");
    let test = base_command(&root, "cargo test");
    assert_eq!(test["base_checked"].as_bool(), Some(true));
    assert!(test.get("base_failed_ids").is_none(), "{test:?}");
    assert!(
        test.get("failed_ids")
            .is_none_or(|ids| ids.as_array().unwrap().is_empty())
    );
    assert!(test.get("base_whole_failed").is_none(), "{test:?}");
}

#[test]
fn an_id_less_command_outside_the_gates_failing_at_base_is_checked_but_not_whole() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        0,
        false,
        &[
            failed("cargo test --test one", &[]),
            command_row("cargo test", "pass", ""),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();

    let out = stdout_json(&base(&root, 0, &[failed("cargo test --test one", &[])]).success());
    assert_eq!(out["commands"][0]["base_failure"], json!(false), "{out}");
    let check = base_command(&root, "cargo test --test one");
    assert_eq!(check["base_checked"].as_bool(), Some(true));
    assert!(check.get("base_whole_failed").is_none(), "{check:?}");
    assert!(check.get("base_failed_ids").is_none(), "{check:?}");
}

#[test]
fn a_skip_holds_its_place_between_two_reruns() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        0,
        false,
        &[
            failed("cargo test", &["a::b"]),
            failed("cargo deploy", &[]),
            failed("cargo nextest", &["e::f"]),
        ],
    )
    .success();

    let text = "command: cargo test a::b\noutcome: fail\nexit: 101\nfailed_ids: a::b\ntail:\nboom\n\
                skip: cargo deploy\n\
                outcome: pass | command: cargo nextest e::f | duration: 3 | summary: none | log: C:/t/n.log\n";
    cli(&root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", "0", "--blocks", "-"])
        .arg("--base")
        .write_stdin(text.to_string())
        .assert()
        .success();

    let test = base_command(&root, "cargo test");
    assert_eq!(test["base_checked"].as_bool(), Some(true));
    assert_eq!(strings(test.get("base_failed_ids")), ["a::b"]);
    let deploy = base_command(&root, "cargo deploy");
    assert!(deploy.get("base_checked").is_none(), "{deploy:?}");
    let nextest = base_command(&root, "cargo nextest");
    assert_eq!(nextest["base_checked"].as_bool(), Some(true));
    assert!(nextest.get("base_failed_ids").is_none(), "{nextest:?}");
}

#[test]
fn a_skip_row_without_base_is_refused() {
    let (_dir, root) = base_flow();
    let before = plan_text(&root);
    let assert = gate(
        &root,
        0,
        false,
        &[json!({"command": "cargo deploy", "skip": true})],
    )
    .failure();
    assert!(validation_message(&assert).contains("--base"));
    assert_eq!(plan_text(&root), before);
}

#[test]
fn a_base_call_on_a_round_with_no_run_is_refused() {
    let (_dir, root) = base_flow();
    let before = plan_text(&root);
    let assert = base(&root, 2, &[failed("cargo test", &[])]).failure();
    let message = validation_message(&assert);
    assert!(message.contains("record it first"), "{message}");
    assert!(message.contains("--round 2"), "{message}");
    assert_eq!(plan_text(&root), before);
}

#[test]
fn a_base_call_with_the_wrong_count_is_refused() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        0,
        false,
        &[
            failed("cargo test", &["a::b"]),
            failed("cargo nextest", &["e::f"]),
        ],
    )
    .success();
    let before = plan_text(&root);
    let assert = base(&root, 0, &[failed("cargo test a::b", &["a::b"])]).failure();
    let message = validation_message(&assert);
    assert!(message.contains("2 failing commands"), "{message}");
    assert_eq!(plan_text(&root), before);
}

#[test]
fn a_failing_run_records_its_tree_and_a_passing_run_none() {
    let (_dir, root) = base_flow();
    let body = b"fn a() {\r\n    b();\n}\n";
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src").join("row1.rs"), body).unwrap();

    gate(
        &root,
        0,
        false,
        &[
            failed("cargo test", &["a::b"]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();
    let rounds = gate_rounds(&root);
    let tree = rounds[0]["tree"].as_array().expect("a failing run's tree");
    assert_eq!(tree.len(), 2, "{tree:?}");
    assert_eq!(tree[0]["path"].as_str(), Some("src/row1.rs"));
    assert_eq!(
        tree[0]["raw"].as_str(),
        Some(common::hex_digest(body).as_str())
    );
    assert_eq!(
        tree[0]["stripped"].as_str(),
        Some(common::hex_digest(b"fna(){b();}").as_str())
    );
    assert_eq!(tree[1]["path"].as_str(), Some("src/row2.rs"));
    assert_eq!(tree[1]["raw"].as_str(), Some("deleted"));
    assert_eq!(tree[1]["stripped"].as_str(), Some("deleted"));

    gate(
        &root,
        1,
        false,
        &[
            command_row("cargo test", "pass", ""),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();
    let rounds = gate_rounds(&root);
    assert!(rounds[1].get("tree").is_none(), "{:?}", rounds[1]);
}

/// Round 1 of `base_flow`: clippy passes, `cargo test` fails on two ids and
/// `cargo nextest` on one.
fn red_round(root: &Path) {
    gate(
        root,
        1,
        false,
        &[
            command_row("cargo clippy", "pass", ""),
            failed("cargo test", &["a::b", "c::d"]),
            failed("cargo nextest", &["e::f"]),
        ],
    )
    .success();
}

fn gate_accept(root: &Path, round: u32, payload: &Value) -> assert_cmd::assert::Assert {
    let round = round.to_string();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", &round])
        .args(["--accept", "--json", "-"])
        .write_stdin(payload.to_string())
        .assert()
}

fn gate_accepts(root: &Path) -> Vec<toml::Value> {
    plan_doc(root)
        .get("gate_accept")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn waiver(kind: &str, backlog: &str, commands: Value) -> Value {
    json!({
        "kind": kind,
        "why": "two cases flake under load",
        "backlog": backlog,
        "commands": commands,
    })
}

fn every_failure() -> Value {
    json!([
        { "command": "cargo test", "failed_ids": ["a::b", "c::d"] },
        { "command": "cargo nextest", "failed_ids": ["e::f"] },
    ])
}

#[test]
fn an_acceptance_naming_every_failing_command_is_recorded() {
    let (_dir, root) = base_flow();
    red_round(&root);
    let out = stdout_json(
        &gate_accept(&root, 1, &waiver("accept", "B-1a2b3c4d", every_failure())).success(),
    );
    assert_eq!(
        out,
        json!({"ok": true, "milestone": MILESTONE, "round": 1, "kind": "accept"})
    );

    let doc = plan_doc(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(7), "{doc}");
    let records = gate_accepts(&root);
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record["milestone"].as_str(), Some(MILESTONE));
    assert_eq!(record["round"].as_integer(), Some(1));
    assert!(record["at"].as_datetime().is_some());
    assert_eq!(record["kind"].as_str(), Some("accept"));
    assert_eq!(record["why"].as_str(), Some("two cases flake under load"));
    assert_eq!(record["backlog"].as_str(), Some("B-1a2b3c4d"));
    assert_eq!(
        record["commands"][0]["command"].as_str(),
        Some("cargo test")
    );
    assert_eq!(
        strings(record["commands"][0].get("failed_ids")),
        ["a::b", "c::d"]
    );
    assert_eq!(
        record["commands"][1]["command"].as_str(),
        Some("cargo nextest")
    );
}

#[test]
fn an_acceptance_omitting_a_failing_command_is_refused() {
    let (_dir, root) = base_flow();
    red_round(&root);
    let before = plan_text(&root);
    let payload = waiver(
        "accept",
        "B-1a2b3c4d",
        json!([{ "command": "cargo test", "failed_ids": ["a::b"] }]),
    );
    let message = validation_message(&gate_accept(&root, 1, &payload).failure());
    assert!(
        message.contains("every failing command") && message.contains("cargo nextest"),
        "{message}"
    );
    assert_eq!(plan_text(&root), before);
}

#[test]
fn an_extra_round_needs_no_backlog_and_refuses_one() {
    let (_dir, root) = base_flow();
    red_round(&root);
    let one = json!([{ "command": "cargo nextest", "failed_ids": ["e::f"] }]);
    let before = plan_text(&root);
    let message = validation_message(
        &gate_accept(&root, 1, &waiver("extra-round", "B-1a2b3c4d", one.clone())).failure(),
    );
    assert!(message.contains("`backlog`"), "{message}");
    assert_eq!(plan_text(&root), before);

    let mut payload = waiver("extra-round", "", one);
    payload.as_object_mut().unwrap().remove("backlog");
    gate_accept(&root, 1, &payload).success();
    let records = gate_accepts(&root);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["kind"].as_str(), Some("extra-round"));
    assert_eq!(records[0]["backlog"].as_str(), Some(""));
}

#[test]
fn a_bad_acceptance_is_refused_naming_its_field() {
    let (_dir, root) = base_flow();
    red_round(&root);
    let before = plan_text(&root);
    let mut stray_id = every_failure();
    stray_id[0]["failed_ids"] = json!(["a::b", "z::z"]);
    let mut passed = every_failure();
    passed
        .as_array_mut()
        .unwrap()
        .push(json!({ "command": "cargo clippy" }));
    for (payload, needle) in [
        (waiver("accept", "", every_failure()), "`backlog`"),
        (waiver("accept", "  ", every_failure()), "`backlog`"),
        (waiver("accept", "B-1", stray_id), "`z::z`"),
        (waiver("accept", "B-1", passed), "not `fail`"),
        (
            waiver("accept", "B-1", json!([{ "command": "cargo bench" }])),
            "not a command of",
        ),
        (waiver("waive", "B-1", every_failure()), "`kind`"),
        (waiver("accept", "B-1", json!([])), "at least one"),
        (
            json!({ "kind": "accept", "backlog": "B-1", "commands": every_failure() }),
            "`why`",
        ),
        (
            json!({ "kind": "accept", "why": "w", "backlog": "B-1",
                    "commands": every_failure(), "stray": 1 }),
            "kind, why, backlog, commands",
        ),
    ] {
        let message = validation_message(&gate_accept(&root, 1, &payload).failure());
        assert!(message.contains(needle), "{payload}: {message}");
        assert_eq!(plan_text(&root), before);
    }
}

#[test]
fn an_acceptance_of_an_unrecorded_or_timed_out_round_is_refused() {
    let (_dir, root) = base_flow();
    let payload = waiver("accept", "B-1", every_failure());
    let message = validation_message(&gate_accept(&root, 1, &payload).failure());
    assert!(message.contains("there is none"), "{message}");

    gate(
        &root,
        1,
        false,
        &[
            failed("cargo test", &["a::b", "c::d"]),
            failed("cargo nextest", &["e::f"]),
            command_row("cargo clippy", "timeout", ""),
        ],
    )
    .success();
    let message = validation_message(&gate_accept(&root, 1, &payload).failure());
    assert!(message.contains("`timeout`"), "{message}");
    assert!(gate_accepts(&root).is_empty());
}

#[test]
fn an_acceptance_payload_beside_gate_rows_is_refused() {
    let (_dir, root) = base_flow();
    let before = plan_text(&root);
    for source in ["--ndjson", "--blocks"] {
        let assert = cli(&root)
            .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE, "--round", "0"])
            .args([source, "-", "--json", "{}"])
            .write_stdin(command_row("cargo test", "pass", "").to_string())
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("cannot be used with"), "{stderr}");
        assert!(stderr.contains("--json"), "{stderr}");
    }
    assert_eq!(plan_text(&root), before);
}

#[test]
fn a_second_record_for_the_round_replaces_the_first_and_a_base_record_sits_beside() {
    let (_dir, root) = base_flow();
    red_round(&root);
    base(
        &root,
        1,
        &[
            failed("cargo test", &["a::b"]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();
    gate_accept(&root, 1, &waiver("accept", "B-1", every_failure())).success();
    gate_accept(
        &root,
        1,
        &waiver(
            "extra-round",
            "",
            json!([{ "command": "cargo test", "failed_ids": ["c::d"] }]),
        ),
    )
    .success();
    gate_accept(
        &root,
        1,
        &waiver(
            "base",
            "B-2",
            json!([{ "command": "cargo test", "failed_ids": ["a::b"] }]),
        ),
    )
    .success();

    let records = gate_accepts(&root);
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(records[0]["kind"].as_str(), Some("extra-round"));
    assert_eq!(records[1]["kind"].as_str(), Some("base"));
    assert_eq!(records[1]["backlog"].as_str(), Some("B-2"));
    assert_eq!(
        strings(records[1]["commands"][0].get("failed_ids")),
        ["a::b"]
    );
}

#[test]
fn a_base_record_naming_a_non_base_failure_is_refused() {
    let (_dir, root) = base_flow();
    red_round(&root);
    base(
        &root,
        1,
        &[
            failed("cargo test", &["a::b"]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();
    let before = plan_text(&root);
    for (commands, needle) in [
        (
            json!([{ "command": "cargo test", "failed_ids": ["c::d"] }]),
            "`c::d`",
        ),
        (
            json!([{ "command": "cargo nextest", "failed_ids": ["e::f"] }]),
            "not a base or partial base failure",
        ),
        (json!([{ "command": "cargo test" }]), "failed whole at base"),
    ] {
        let payload = waiver("base", "B-2", commands);
        let message = validation_message(&gate_accept(&root, 1, &payload).failure());
        assert!(message.contains(needle), "{payload}: {message}");
        assert_eq!(plan_text(&root), before);
    }
    let payload = waiver(
        "base",
        "",
        json!([{ "command": "cargo test", "failed_ids": ["a::b"] }]),
    );
    let message = validation_message(&gate_accept(&root, 1, &payload).failure());
    assert!(message.contains("`backlog`"), "{message}");
}

#[test]
fn a_base_record_may_name_a_command_that_failed_whole_at_base_alone() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        0,
        false,
        &[
            failed("cargo test", &[]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();
    base(&root, 0, &[failed("cargo test", &[])]).success();
    gate_accept(
        &root,
        0,
        &waiver("base", "B-2", json!([{ "command": "cargo test" }])),
    )
    .success();
    let records = gate_accepts(&root);
    assert_eq!(records[0]["kind"].as_str(), Some("base"));
    assert!(strings(records[0]["commands"][0].get("failed_ids")).is_empty());
}

fn report(root: &Path, why: &str, rows: Option<&[Value]>) -> assert_cmd::assert::Assert {
    let mut cmd = cli(root);
    cmd.args(["--error-format", "json"])
        .args(["plan", "run", "report", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--why", why]);
    if let Some(rows) = rows {
        let stdin: String = rows.iter().map(|row| format!("{row}\n")).collect();
        cmd.args(["--ndjson", "-"]).write_stdin(stdin);
    }
    cmd.assert()
}

fn reports(root: &Path) -> Vec<toml::Value> {
    let doc: toml::Value = toml::from_str(&plan_text(root)).expect("the store parses");
    doc.get("report")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

#[test]
fn a_report_keeps_its_entries_with_their_defaults() {
    let (_dir, root) = flow(&["parked"]);
    let out = stdout_json(
        &report(
            &root,
            "a task is parked",
            Some(&[
                json!({"kind": "parked", "task": 1, "text": "needs a restart", "path": "docs/x.md"}),
                json!({"kind": "audit", "text": "the run was not audited", "needs_person": false}),
            ]),
        )
        .success(),
    );
    assert_eq!(out["ok"], json!(true));
    assert_eq!(out["milestone"], json!(MILESTONE));
    assert_eq!(out["entries"], json!(2));
    assert_eq!(out["replaced"], json!(false));
    assert_eq!(
        out["recorded"],
        json!([
            {"kind": "parked", "task": 1, "text": "needs a restart", "path": "docs/x.md",
             "needs_person": true},
            {"kind": "audit", "task": 0, "text": "the run was not audited", "path": "",
             "needs_person": false},
        ])
    );

    let recorded = reports(&root);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0]["milestone"].as_str(), Some(MILESTONE));
    assert_eq!(recorded[0]["why"].as_str(), Some("a task is parked"));
    assert!(recorded[0]["at"].as_datetime().is_some());
    let entries = recorded[0]["entries"].as_array().unwrap();
    assert_eq!(entries[0]["kind"].as_str(), Some("parked"));
    assert_eq!(entries[0]["task"].as_integer(), Some(1));
    assert_eq!(entries[0]["path"].as_str(), Some("docs/x.md"));
    assert_eq!(entries[0]["needs_person"].as_bool(), Some(true));
    assert_eq!(entries[1]["kind"].as_str(), Some("audit"));
    assert_eq!(entries[1]["task"].as_integer(), Some(0));
    assert_eq!(entries[1]["path"].as_str(), Some(""));
    assert_eq!(entries[1]["needs_person"].as_bool(), Some(false));
}

#[test]
fn a_report_without_ndjson_has_no_entries() {
    let (_dir, root) = flow(&["done"]);
    let out = stdout_json(&report(&root, "nothing to report", None).success());
    assert_eq!(out["entries"], json!(0));
    let recorded = reports(&root);
    assert_eq!(recorded.len(), 1);
    assert!(
        recorded[0]
            .get("entries")
            .and_then(toml::Value::as_array)
            .is_none_or(Vec::is_empty)
    );
}

/// Appends an `implement:M` run started long after any report this test
/// records, so the next report belongs to a later invocation.
fn start_later_run(root: &Path) {
    let mut text = plan_text(root);
    text.push_str(&implement_run("wf_8", &[1], "2099-01-01T00:00:00Z"));
    fs::write(flow_dir(root).join("plan.toml"), text).unwrap();
}

#[test]
fn two_reports_are_kept_in_order() {
    let (_dir, root) = flow(&["done"]);
    report(
        &root,
        "first",
        Some(&[json!({"kind": "gate", "text": "cargo test failed"})]),
    )
    .success();
    start_later_run(&root);
    let out = stdout_json(&report(&root, "second", None).success());
    assert_eq!(out["replaced"], json!(false));

    let recorded = reports(&root);
    assert_eq!(recorded.len(), 2);
    assert_eq!(recorded[0]["why"].as_str(), Some("first"));
    assert_eq!(recorded[0]["entries"][0]["kind"].as_str(), Some("gate"));
    assert_eq!(recorded[1]["why"].as_str(), Some("second"));
}

#[test]
fn a_refused_report_row_writes_nothing_and_names_its_line() {
    let (_dir, root) = flow(&["done"]);
    let before = plan_text(&root);
    for bad in [
        json!({"kind": "panic", "text": "x"}),
        json!({"kind": "gate", "text": "x", "status": "y"}),
        json!({"kind": "gate", "text": "x", "path": "../outside"}),
    ] {
        let assert = report(
            &root,
            "refused",
            Some(&[json!({"kind": "handover", "text": "ok"}), bad]),
        )
        .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        let err = parse_json_error_envelope(&stderr);
        assert_eq!(err["kind"], json!("validation"));
        assert!(err["message"].as_str().unwrap().contains("line 2"), "{err}");
        assert_eq!(plan_text(&root), before);
    }
}

#[test]
fn the_report_leaf_writes_only_the_report_array() {
    let (_dir, root) = flow(&["done"]);
    let before: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    report(&root, "done", None).success();
    let after: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    let keys = |doc: &toml::Value| -> Vec<String> {
        doc.as_table()
            .unwrap()
            .keys()
            .filter(|k| !["report", "last_updated", "schema_version"].contains(&k.as_str()))
            .cloned()
            .collect()
    };
    assert_eq!(keys(&before), keys(&after));
    assert_eq!(before["run"], after["run"]);
    assert!(after.get("report").is_some());
}

const GATE: &str = "cargo nextest run --no-fail-fast";
const WORKER_CHECK: &str = "cargo nextest run -E 'test(/^a::/)'";

/// [`report_flow_accepting`] the check [`WORKER_CHECK`].
fn report_flow() -> (tempfile::TempDir, PathBuf) {
    report_flow_accepting(WORKER_CHECK)
}

/// A flow whose milestone gates on [`GATE`], row 1 holding `check` as a worker
/// accept check, and whose plan holds one `implement:M` run, an undone
/// handover from task 1 and a done one.
fn report_flow_accepting(check: &str) -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": MILESTONE, "rationale": "this one", "gates": [GATE] }],
        "items": [row(1, "done")],
        "specs": [{
            "ref": "row-1",
            "outcome": "it holds",
            "executor": "lite",
            "accept": [{
                "behaviour": "the narrow tests pass",
                "check": check,
                "kind": "forward",
                "writes_build": false,
            }],
        }],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    fs::write(
        flow_dir(&root).join("plan.toml"),
        format!(
            "schema_version = 2\n{}\n\
             [[handover]]\nid = \"H1\"\nreason = \"restart\"\naction = \"Reinstall tomlctl.\"\n\
             when = \"after merge\"\ndone_when = \"the new verb answers\"\nsource_task = 1\n\
             done = false\n\n\
             [[handover]]\nid = \"H2\"\nreason = \"attended\"\naction = \"Watch the run.\"\n\
             when = \"after merge\"\ndone_when = \"it finishes\"\nsource_task = 1\ndone = true\n",
            implement_run(RUN_ID, &[1], "2026-11-05T11:00:00Z")
        ),
    )
    .unwrap();
    (dir, root)
}

fn bash_line(command: &str) -> String {
    let line = json!({"message": {"content": [
        {"type": "tool_use", "name": "Bash", "input": {"command": command}},
    ]}});
    format!("{line}\n")
}

/// A transcript directory holding one agent that ran `commands` in order.
fn transcripts(root: &Path, commands: &[&str]) -> String {
    let dir = root.join("transcripts");
    fs::create_dir_all(&dir).unwrap();
    let text: String = commands.iter().map(|c| bash_line(c)).collect();
    fs::write(dir.join("agent-a1.jsonl"), text).unwrap();
    dir.to_string_lossy().into_owned()
}

fn report_with(root: &Path, flags: &[&str], rows: Option<&[Value]>) -> assert_cmd::assert::Assert {
    let mut cmd = cli(root);
    cmd.args(["--error-format", "json"])
        .args(["plan", "run", "report", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--why", "closing"])
        .args(flags);
    if let Some(rows) = rows {
        let stdin: String = rows.iter().map(|row| format!("{row}\n")).collect();
        cmd.args(["--ndjson", "-"]).write_stdin(stdin);
    }
    cmd.assert()
}

fn recorded(out: &Value) -> Vec<Value> {
    out["recorded"]
        .as_array()
        .expect("recorded is an array")
        .clone()
}

fn audit_text(command: &str, verdict: &str) -> String {
    format!("agent-a1: {command} — {verdict}")
}

#[test]
fn report_include_audit_classes_a_cd_prefixed_accept_check_as_allowed() {
    let (_dir, root) = report_flow();
    let command = format!("cd tomlctl && CARGO_INCREMENTAL=0 {WORKER_CHECK} --no-capture");
    let dir = transcripts(&root, &[&command, "rg -n foo src"]);
    let out = stdout_json(
        &report_with(&root, &["--include", "audit", "--transcripts", &dir], None).success(),
    );
    assert_eq!(
        recorded(&out),
        vec![
            json!({"kind": "audit", "task": 0, "text": audit_text(&command, "allowed"),
                    "ref": audit_ref("agent-a1", &command),
                    "path": "", "needs_person": false})
        ]
    );
    let stored = reports(&root);
    assert_eq!(
        stored[0]["entries"][0]["text"].as_str(),
        Some(audit_text(&command, "allowed").as_str())
    );
    assert_eq!(
        stored[0]["entries"][0]["ref"].as_str(),
        Some(audit_ref("agent-a1", &command).as_str())
    );
}

/// `<agent>:` and the first 8 hex of the SHA-256 of the whitespace-collapsed command.
fn audit_ref(agent: &str, command: &str) -> String {
    use sha2::{Digest, Sha256};
    let collapsed = command.split_whitespace().collect::<Vec<_>>().join(" ");
    let digest = Sha256::digest(collapsed.as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    format!("{agent}:{}", &hex[..8])
}

#[test]
fn report_audit_ref_override_replaces_that_row_and_an_unknown_ref_is_refused() {
    let (_dir, root) = report_flow();
    let dir = transcripts(&root, &["cargo build", "cargo test --test x"]);
    let build = audit_ref("agent-a1", "cargo build");
    let out = stdout_json(
        &report_with(
            &root,
            &["--include", "audit", "--transcripts", &dir],
            Some(&[json!({"kind": "audit", "ref": build, "needs_person": false})]),
        )
        .success(),
    );
    assert_eq!(
        verdicts(&out),
        [
            (audit_text("cargo build", "allowed"), false),
            (audit_text("cargo test --test x", "breach"), true),
        ],
        "{out}"
    );
    assert_eq!(recorded(&out)[0]["ref"], json!(build));

    let before = plan_text(&root);
    let assert = report_with(
        &root,
        &["--include", "audit", "--transcripts", &dir],
        Some(&[json!({"kind": "audit", "ref": "agent-a1:00000000", "needs_person": false})]),
    )
    .failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"), "{stderr}");
    assert!(
        err["message"]
            .as_str()
            .unwrap_or_default()
            .contains("agent-a1:00000000"),
        "{stderr}"
    );
    assert_eq!(plan_text(&root), before);
}

#[test]
fn report_include_audit_reads_each_implement_runs_kept_transcript_file() {
    let (_dir, root) = report_flow();
    let dir = transcripts(&root, &["cargo build"]);
    for run_id in ["wf_8", "wf_9"] {
        cli(&root)
            .args(["plan", "run", "start", "--slug", TASKS_SLUG])
            .args([
                "--step",
                &format!("implement:{MILESTONE}"),
                "--run-id",
                run_id,
            ])
            .assert()
            .success();
    }
    // Only wf_8's launch kept its transcript directory, in the git-ignored
    // run directory rather than the plan store.
    let runs = implement_runs_dir(&root, TASKS_SLUG);
    fs::create_dir_all(&runs).unwrap();
    fs::write(runs.join("transcripts-wf_8.txt"), format!("{dir}\n")).unwrap();
    let out = stdout_json(&report_with(&root, &["--include", "audit"], None).success());
    assert_eq!(
        verdicts(&out),
        [
            (audit_text("cargo build", "breach"), true),
            (
                format!("run {RUN_ID} not audited: no transcript directory was kept"),
                true
            ),
            (
                "run wf_9 not audited: no transcript directory was kept".to_string(),
                true
            ),
        ],
        "{out}"
    );
    let stored = plan_text(&root);
    assert!(!stored.contains("transcript_dirs"), "{stored}");
    assert!(!stored.contains(&dir), "{stored}");
}

#[test]
fn plan_run_start_takes_no_transcript_dir() {
    let (_dir, root) = report_flow();
    let before = plan_text(&root);
    cli(&root)
        .args([
            "plan",
            "run",
            "start",
            "--slug",
            TASKS_SLUG,
            "--step",
            "implement:A",
        ])
        .args(["--transcript-dir", "transcripts"])
        .assert()
        .failure()
        .code(2);
    assert_eq!(plan_text(&root), before);
}

#[test]
fn an_audited_command_is_stored_bounded_without_its_heredoc() {
    let (_dir, root) = report_flow();
    let filler = "x".repeat(400);
    let file_only = "cat > n.md <<'EOF'\nrun cargo build first\nEOF\nwc -l n.md";
    let file_then_build = format!("cat > n.md <<'EOF'\n{filler} cargo test\nEOF\ncargo build");
    let shell = "bash <<'EOF'\ncargo build\nEOF";
    let late_build = format!("{WORKER_CHECK} && echo {filler} && cargo build && echo {filler}");
    let late_gate = format!("{WORKER_CHECK} && echo {filler} && {GATE}");
    let dir = transcripts(
        &root,
        &[file_only, &file_then_build, shell, &late_build, &late_gate],
    );
    let out = stdout_json(
        &report_with(&root, &["--include", "audit", "--transcripts", &dir], None).success(),
    );

    let entries = recorded(&out);
    let refs: Vec<&str> = entries.iter().filter_map(|e| e["ref"].as_str()).collect();
    assert_eq!(
        refs,
        [&file_then_build, shell, &late_build, &late_gate]
            .map(|command| audit_ref("agent-a1", command)),
        "{out}"
    );
    assert_eq!(
        entries[0]["text"],
        json!(audit_text("cat > n.md <<'EOF'\ncargo build", "breach"))
    );
    assert_eq!(entries[1]["text"], json!(audit_text(shell, "breach")));
    for (entry, kept) in [(&entries[2], "cargo build"), (&entries[3], GATE)] {
        let text = entry["text"].as_str().unwrap();
        assert!(text.contains(kept), "{text}");
        assert!(text.starts_with("agent-a1: ..."), "{text}");
        let excerpt = text
            .strip_prefix("agent-a1: ")
            .and_then(|text| text.strip_suffix(" — breach"))
            .unwrap();
        assert!(excerpt.chars().count() <= 206, "{text}");
    }
    let stored = reports(&root);
    for (i, entry) in entries.iter().enumerate() {
        assert_eq!(
            stored[0]["entries"][i]["text"].as_str(),
            entry["text"].as_str()
        );
    }
}

#[test]
fn a_heredoc_fed_to_a_shell_behind_a_keyword_is_judged() {
    let (_dir, root) = report_flow();
    let shells = [
        "(bash <<EOF\ncargo build\nEOF\n)",
        "{ bash <<EOF\ncargo build\nEOF\n}",
        "if true; then bash <<EOF\ncargo build\nEOF\nfi",
        "exec bash <<EOF\ncargo build\nEOF",
        "sudo bash <<EOF\ncargo build\nEOF",
        "sudo -u ci -E bash -s <<EOF\ncargo build\nEOF",
        "out=$(bash <<EOF\ncargo build\nEOF\n)",
    ];
    let file_only = "(cat > run.sh <<EOF\ncargo build\nEOF\n)";
    let mut all = shells.to_vec();
    all.push(file_only);
    let dir = transcripts(&root, &all);
    let out = stdout_json(
        &report_with(&root, &["--include", "audit", "--transcripts", &dir], None).success(),
    );

    assert_eq!(
        verdicts(&out),
        shells.map(|command| (audit_text(command, "breach"), true)),
        "{out}"
    );
}

#[test]
fn a_wrapped_accept_check_is_no_breach() {
    const CHECK: &str = "cargo build --manifest-path x/Cargo.toml";
    let (_dir, root) = report_flow_accepting(CHECK);
    let wrapped = [
        "timeout 60",
        "time",
        "nice -n 10",
        "env CI=1",
        "RUSTFLAGS=\"-Dwarnings\" time",
        "RUSTFLAGS=\"-C debuginfo=0\"",
    ]
    .map(|wrapper| format!("{wrapper} {CHECK}"));
    let other = "time cargo build --manifest-path y/Cargo.toml";
    let mut ran: Vec<&str> = wrapped.iter().map(String::as_str).collect();
    ran.push(other);
    let dir = transcripts(&root, &ran);
    let out = stdout_json(
        &report_with(&root, &["--include", "audit", "--transcripts", &dir], None).success(),
    );
    let mut expected: Vec<(String, bool)> = wrapped
        .iter()
        .map(|command| (audit_text(command, "allowed"), false))
        .collect();
    expected.push((audit_text(other, "breach"), true));
    assert_eq!(verdicts(&out), expected, "{out}");
}

#[test]
fn report_include_audit_classes_a_verbatim_gate_run_as_breach() {
    let (_dir, root) = report_flow();
    let dir = transcripts(&root, &[GATE, "cargo build"]);
    let out = stdout_json(
        &report_with(&root, &["--include", "audit", "--transcripts", &dir], None).success(),
    );
    let entries = recorded(&out);
    assert_eq!(entries.len(), 2, "{out}");
    assert_eq!(entries[0]["text"], json!(audit_text(GATE, "breach")));
    assert_eq!(entries[0]["needs_person"], json!(true));
    assert_eq!(
        entries[1]["text"],
        json!(audit_text("cargo build", "breach"))
    );
}

#[test]
fn report_include_audit_row_override_flips_a_breach_to_allowed() {
    let (_dir, root) = report_flow();
    let dir = transcripts(&root, &["cargo build", "cargo test --test x"]);
    let out = stdout_json(
        &report_with(
            &root,
            &["--include", "audit", "--transcripts", &dir],
            Some(&[
                json!({"kind": "audit", "text": audit_text("cargo build", "allowed"),
                          "needs_person": false}),
            ]),
        )
        .success(),
    );
    let entries = recorded(&out);
    assert_eq!(entries.len(), 2, "{out}");
    assert_eq!(
        entries[0]["text"],
        json!(audit_text("cargo build", "allowed"))
    );
    assert_eq!(entries[0]["needs_person"], json!(false));
    assert_eq!(
        entries[1]["text"],
        json!(audit_text("cargo test --test x", "breach"))
    );
}

/// The text and `needs_person` of each recorded entry, in order.
fn verdicts(out: &Value) -> Vec<(String, bool)> {
    recorded(out)
        .iter()
        .map(|entry| {
            (
                entry["text"].as_str().unwrap().to_owned(),
                entry["needs_person"].as_bool().unwrap(),
            )
        })
        .collect()
}

#[test]
fn narrow_test_on_every_stack_is_allowed_and_a_whole_run_is_a_breach() {
    let (_dir, root) = report_flow();
    let narrowed = [
        "npx vitest run src/cart.test.ts 2>&1 | tail -20",
        "bun test -t 'adds an item'",
        "python -m pytest tests/test_cart.py",
        "dotnet test --filter FullyQualifiedName~Cart.Tests",
        "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::target",
    ];
    let whole = [
        "npx vitest run",
        "bun test",
        "python -m pytest",
        "dotnet test",
        "cargo test --manifest-path tomlctl/Cargo.toml --lib",
    ];
    let task_check = "tomlctl plan task-check --slug s --task 1";
    let mixed = format!("{task_check} && npx vitest run");
    let mut ran: Vec<&str> = narrowed.iter().chain(&whole).copied().collect();
    ran.extend([task_check, mixed.as_str()]);
    let dir = transcripts(&root, &ran);
    let out = stdout_json(
        &report_with(&root, &["--include", "audit", "--transcripts", &dir], None).success(),
    );

    let mut expected: Vec<(String, bool)> = narrowed
        .iter()
        .map(|command| (audit_text(command, "allowed"), false))
        .chain(
            whole
                .iter()
                .map(|command| (audit_text(command, "breach"), true)),
        )
        .collect();
    expected.push((audit_text(&mixed, "breach"), true));
    assert_eq!(verdicts(&out), expected, "{out}");
}

#[test]
fn narrow_test_of_a_wrapped_command_follows_the_gates_config() {
    let (_dir, root) = report_flow();
    let narrowed = "npm test -- src/cart.test.ts";
    let dir = transcripts(&root, &[narrowed, "npm test"]);
    let audited = |root: &Path| {
        verdicts(&stdout_json(
            &report_with(root, &["--include", "audit", "--transcripts", &dir], None).success(),
        ))
    };
    assert_eq!(
        audited(&root),
        [
            (audit_text(narrowed, "breach"), true),
            (audit_text("npm test", "breach"), true)
        ],
        "with no gates config the wrapped command is unknown"
    );

    fs::write(
        root.join(".claude/gates.toml"),
        "[[gate]]\nmatch = '^npm test'\nrunner = \"vitest\"\n",
    )
    .unwrap();
    assert_eq!(
        audited(&root),
        [
            (audit_text(narrowed, "allowed"), false),
            (audit_text("npm test", "breach"), true)
        ]
    );
}

#[test]
fn report_include_audit_without_transcripts_says_the_run_was_not_audited() {
    let (_dir, root) = report_flow();
    let out = stdout_json(&report_with(&root, &["--include", "audit"], None).success());
    assert_eq!(
        recorded(&out),
        vec![json!({"kind": "audit", "task": 0,
                    "text": format!("run {RUN_ID} not audited: no transcript directory was kept"),
                    "path": "", "needs_person": true})]
    );
}

#[test]
fn report_include_transcripts_without_audit_is_refused() {
    let (_dir, root) = report_flow();
    let dir = transcripts(&root, &["cargo build"]);
    let before = plan_text(&root);
    let assert = report_with(
        &root,
        &["--include", "handovers", "--transcripts", &dir],
        None,
    )
    .failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"));
    assert_eq!(plan_text(&root), before);
}

#[test]
fn report_include_handovers_lists_each_undone_handover() {
    let (_dir, root) = report_flow();
    let out = stdout_json(&report_with(&root, &["--include", "handovers"], None).success());
    assert_eq!(
        recorded(&out),
        vec![json!({"kind": "handover", "task": 1,
                    "text": "H1 from task 1 (restart): Reinstall tomlctl. — when: after merge; \
                             done when: the new verb answers",
                    "path": "", "needs_person": true})]
    );
}

#[test]
fn report_include_handovers_row_with_the_same_text_replaces_it() {
    let (_dir, root) = report_flow();
    let text = "H1 from task 1 (restart): Reinstall tomlctl. — when: after merge; \
                done when: the new verb answers";
    let out = stdout_json(
        &report_with(
            &root,
            &["--include", "handovers"],
            Some(&[
                json!({"kind": "handover", "task": 1, "text": text, "needs_person": false}),
                json!({"kind": "parked", "task": 1, "text": "needs a person"}),
            ]),
        )
        .success(),
    );
    let entries = recorded(&out);
    assert_eq!(entries.len(), 2, "{out}");
    assert_eq!(entries[0]["kind"], json!("parked"));
    assert_eq!(entries[1]["text"], json!(text));
    assert_eq!(entries[1]["needs_person"], json!(false));
}

#[test]
fn report_include_ignored_lists_both_commit_scopes() {
    if !common::git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    let (_dir, root) = report_flow();
    let ignore = root.join(".gitignore");
    let mut rules = fs::read_to_string(&ignore).unwrap();
    rules.push_str("*.log\nsrc/row1.rs\n");
    fs::write(&ignore, rules).unwrap();
    fs::write(flow_dir(&root).join("gate.log"), "gate output\n").unwrap();
    let out = stdout_json(&report_with(&root, &["--include", "ignored"], None).success());
    let entries = recorded(&out);
    let flow_log = format!(".claude/flows/{TASKS_SLUG}/gate.log");
    let paths: Vec<&str> = entries
        .iter()
        .map(|e| e["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, vec!["src/row1.rs", flow_log.as_str()], "{out}");
    for entry in &entries {
        assert_eq!(entry["kind"], json!("reconcile"));
        assert_eq!(entry["needs_person"], json!(true));
        let path = entry["path"].as_str().unwrap();
        let text = entry["text"].as_str().unwrap();
        assert!(
            text.starts_with(&format!("{path} is ignored by .gitignore:")),
            "{text}"
        );
    }
    assert!(
        entries[0]["text"]
            .as_str()
            .unwrap()
            .ends_with(":src/row1.rs")
    );
    assert!(entries[1]["text"].as_str().unwrap().ends_with(":*.log"));
}

fn tracked_ignored_entries(settings: Option<&str>) -> usize {
    let (_dir, root) = report_flow();
    fs::write(root.join(".gitignore"), "src/row1.rs\n").unwrap();
    if let Some(settings) = settings {
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(root.join(".claude").join("settings.json"), settings).unwrap();
    }
    let out = stdout_json(&report_with(&root, &["--include", "ignored"], None).success());
    recorded(&out).len()
}

#[test]
fn report_tracked_true_suppresses_the_ignored_entries() {
    if !common::git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    assert_eq!(
        tracked_ignored_entries(Some(r#"{"tomlctl":{"flowStoresTracked":true}}"#)),
        0
    );
}

#[test]
fn report_tracked_false_or_absent_keeps_the_ignored_entries() {
    if !common::git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    assert_eq!(
        tracked_ignored_entries(Some(r#"{"tomlctl":{"flowStoresTracked":false}}"#)),
        1
    );
    assert_eq!(tracked_ignored_entries(Some("{}")), 1);
    assert_eq!(tracked_ignored_entries(None), 1);
}

/// The ignored entries' paths after `flow tracking --set <mode>`, with
/// `src/row1.rs` and every `.log` ignored and a log in the flow directory.
fn ignored_paths_in_mode(mode: &str) -> Vec<String> {
    let (_dir, root) = report_flow();
    let ignore = root.join(".gitignore");
    let mut rules = fs::read_to_string(&ignore).unwrap();
    rules.push_str("*.log\nsrc/row1.rs\n");
    fs::write(&ignore, rules).unwrap();
    fs::write(flow_dir(&root).join("gate.log"), "gate output\n").unwrap();
    cli(&root)
        .args(["flow", "tracking", "--set", mode])
        .assert()
        .success();
    let out = stdout_json(&report_with(&root, &["--include", "ignored"], None).success());
    recorded(&out)
        .iter()
        .map(|e| e["path"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn local_mode_report_drops_the_exclude_block_roots_and_keeps_an_ignored_work_file() {
    if !common::git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    assert_eq!(ignored_paths_in_mode("local"), ["src/row1.rs"]);
}

#[test]
fn local_mode_report_tracked_mode_set_in_git_config_builds_no_ignored_entries() {
    if !common::git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    assert!(ignored_paths_in_mode("tracked").is_empty());
}

#[test]
fn report_rerecord_of_the_same_run_replaces_its_report() {
    let (_dir, root) = report_flow();
    report_with(
        &root,
        &[],
        Some(&[json!({"kind": "gate", "text": "first"})]),
    )
    .success();
    let out = stdout_json(&report_with(&root, &["--include", "handovers"], None).success());
    assert_eq!(out["replaced"], json!(true));
    let stored = reports(&root);
    assert_eq!(stored.len(), 1, "{stored:?}");
    let entries = stored[0]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["kind"].as_str(), Some("handover"));
}

#[test]
fn report_rerecord_after_a_later_run_appends() {
    let (_dir, root) = report_flow();
    report_with(&root, &[], None).success();
    start_later_run(&root);
    let out = stdout_json(&report_with(&root, &[], None).success());
    assert_eq!(out["replaced"], json!(false));
    assert_eq!(reports(&root).len(), 2);
}

/// A flow whose milestone declares two UI states and a control, task 1
/// holding a look entry at accept 0 and a gate-run check at accept 1.
fn visual_flow() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{
            "id": MILESTONE,
            "rationale": "this one",
            "gates": ["cargo test"],
            "ui_states": ["list-empty", "list-full"],
            "ui_controls": ["list-broken"],
        }],
        "items": [row(1, "done")],
        "specs": [{
            "ref": "row-1",
            "outcome": "the list renders",
            "executor": "lite",
            "accept": [
                {
                    "behaviour": "the badge is legible",
                    "check": "",
                    "kind": "forward",
                    "writes_build": false,
                    "run_by": "look",
                    "states": ["list-full"],
                },
                {
                    "behaviour": "it builds",
                    "check": "cargo test --test one",
                    "kind": "forward",
                    "writes_build": true,
                },
            ],
        }],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    fs::write(
        flow_dir(&root).join("plan.toml"),
        format!(
            "schema_version = 2\n{}",
            implement_run(RUN_ID, &[1], "2026-11-05T11:00:00Z")
        ),
    )
    .unwrap();
    (dir, root)
}

fn visual(root: &Path, round: u32, flags: &[&str], payload: &Value) -> assert_cmd::assert::Assert {
    let round = round.to_string();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "visual", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", &round])
        .args(flags)
        .args(["--json", "-"])
        .write_stdin(payload.to_string())
        .assert()
}

fn plan_doc(root: &Path) -> toml::Value {
    toml::from_str(&plan_text(root)).expect("the store parses")
}

fn accepted() -> Value {
    json!({
        "why": "the clipped badge waits on the font update",
        "states": ["list-full"],
        "looks": [{ "task": 1, "accept": 0 }],
        "defects": [{ "state": "list-full", "class": "clipping", "location": "the badge" }],
        "backlog": "B-1a2b3c4d",
    })
}

#[test]
fn an_accepted_round_is_stored_and_kept_by_a_later_plan_write() {
    let (_dir, root) = visual_flow();
    let out = stdout_json(&visual(&root, 1, &["--accept"], &accepted()).success());
    assert_eq!(out, json!({"ok": true, "milestone": MILESTONE, "round": 1}));

    let doc = plan_doc(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(6), "{doc}");
    let records = doc["visual_accept"]
        .as_array()
        .expect("the array is written");
    assert_eq!(records.len(), 1);
    let record = &records[0];
    assert_eq!(record["milestone"].as_str(), Some(MILESTONE));
    assert_eq!(record["round"].as_integer(), Some(1));
    assert!(record["at"].as_datetime().is_some());
    assert_eq!(
        record["why"].as_str(),
        Some("the clipped badge waits on the font update")
    );
    assert_eq!(record["states"][0].as_str(), Some("list-full"));
    assert_eq!(record["looks"][0]["task"].as_integer(), Some(1));
    assert_eq!(record["looks"][0]["accept"].as_integer(), Some(0));
    assert_eq!(record["defects"][0]["class"].as_str(), Some("clipping"));
    assert_eq!(record["defects"][0]["detail"].as_str(), Some(""));
    assert_eq!(record["backlog"].as_str(), Some("B-1a2b3c4d"));

    report(&root, "the visual pass was accepted", None).success();
    let after = plan_doc(&root);
    assert_eq!(after["visual_accept"], doc["visual_accept"]);
    assert_eq!(after["schema_version"].as_integer(), Some(6));
}

#[test]
fn a_second_call_for_the_same_round_replaces_the_first() {
    let (_dir, root) = visual_flow();
    visual(&root, 1, &["--accept"], &accepted()).success();
    let mut later = accepted();
    later["why"] = json!("a second look");
    later["states"] = json!(["list-empty", "list-full"]);
    visual(&root, 1, &["--accept"], &later).success();
    visual(&root, 2, &["--accept"], &accepted()).success();

    let records = plan_doc(&root)["visual_accept"].as_array().unwrap().clone();
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(records[0]["round"].as_integer(), Some(1));
    assert_eq!(records[0]["why"].as_str(), Some("a second look"));
    assert_eq!(records[0]["states"].as_array().unwrap().len(), 2);
    assert_eq!(records[1]["round"].as_integer(), Some(2));
}

#[test]
fn a_state_or_look_the_milestone_does_not_hold_is_refused_writing_nothing() {
    let (_dir, root) = visual_flow();
    let before = plan_text(&root);
    let with = |key: &str, value: Value| {
        let mut payload = accepted();
        payload[key] = value;
        payload
    };
    let with_states = |states: Value| {
        let mut payload = with("states", states);
        payload["defects"] = json!([]);
        payload
    };
    for (payload, needle) in [
        (
            with_states(json!(["list-broken"])),
            "a control is not a state",
        ),
        (with_states(json!(["checkout"])), "not one of its ui_states"),
        (
            with("looks", json!([{ "task": 1, "accept": 1 }])),
            "not run_by = \"look\"",
        ),
        (
            with("looks", json!([{ "task": 1, "accept": 5 }])),
            "no accept entry 5",
        ),
        (
            with("looks", json!([{ "task": 9, "accept": 0 }])),
            "not a row of milestone",
        ),
        (with("why", json!("  ")), "`why`"),
        (with("backlog", json!("")), "`backlog`"),
        (with_states(json!([])), "at least one"),
        (
            with("stray", json!(1)),
            "why, states, looks, defects, backlog",
        ),
    ] {
        let assert = visual(&root, 1, &["--accept"], &payload).failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        let err = parse_json_error_envelope(&stderr);
        assert_eq!(err["kind"], json!("validation"), "{payload}: {err}");
        assert!(
            err["message"].as_str().unwrap().contains(needle),
            "{payload}: {err}"
        );
        assert_eq!(plan_text(&root), before);
    }
}

#[test]
fn an_unknown_milestone_or_a_missing_accept_flag_is_refused() {
    let (_dir, root) = visual_flow();
    let before = plan_text(&root);
    cli(&root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "visual", "--slug", TASKS_SLUG])
        .args([
            "--milestone",
            "Z",
            "--round",
            "1",
            "--accept",
            "--json",
            "-",
        ])
        .write_stdin(accepted().to_string())
        .assert()
        .failure();
    let assert = visual(&root, 1, &[], &accepted()).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert!(stderr.contains("--accept"), "{stderr}");
    assert_eq!(plan_text(&root), before);
}

#[test]
fn a_store_without_an_acceptance_keeps_its_version() {
    let (_dir, root) = visual_flow();
    report(&root, "nothing accepted", None).success();
    let doc = plan_doc(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(3), "{doc}");
    assert!(doc.get("visual_accept").is_none(), "{doc}");
}

/// A flow whose milestone holds the surfaces `library`, which replaces a screen
/// and which task 1 builds, and `loans`, which is new.
fn look_flow() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{
            "id": MILESTONE,
            "rationale": "this one",
            "surfaces": [
                { "id": "library", "job": "find one book", "replaces": true },
                { "id": "loans", "job": "see what is due" },
            ],
        }],
        "items": [row(1, "done")],
        "specs": [{
            "ref": "row-1",
            "outcome": "the library is a shelf",
            "executor": "deep",
            "surface": "library",
        }],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    fs::write(
        flow_dir(&root).join("plan.toml"),
        format!(
            "schema_version = 2\n{}",
            implement_run(RUN_ID, &[1], "2026-11-05T11:00:00Z")
        ),
    )
    .unwrap();
    (dir, root)
}

fn look(root: &Path, payload: &Value) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "look", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--json", "-"])
        .write_stdin(payload.to_string())
        .assert()
}

fn look_refused(root: &Path, payload: &Value, needle: &str) {
    let before = plan_text(root);
    let assert = look(root, payload).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"), "{payload}: {err}");
    assert!(
        err["message"].as_str().unwrap().contains(needle),
        "{payload}: {err}"
    );
    assert_eq!(plan_text(root), before);
}

/// Both surfaces landed clean, `library` with `change` laid over its keys.
fn landed(answer: &str, change: &Value) -> Value {
    let mut library = json!({ "id": "library", "answer": "land", "blockers": [] });
    for (key, value) in change.as_object().expect("an object") {
        library[key] = value.clone();
    }
    json!({
        "answer": answer,
        "why": "as they said it",
        "surfaces": [library, { "id": "loans", "answer": "land", "blockers": [] }],
    })
}

const PATTERN_NOTE: &str = r#"Status: done — the library is a shelf

```toml run-note
files_touched = ["src/row1.rs"]
new_patterns = ["Shelf"]

[[deviations]]
what = "filters moved into the heading"
why = "they were read before the titles"
means = "the picked direction"
```
"#;

#[test]
fn look_row_lands_a_clean_surface_with_no_backlog_item() {
    let (_dir, root) = look_flow();
    let payload = landed("land", &json!({ "word": "the shelf carries it" }));
    let out = stdout_json(&look(&root, &payload).success());
    assert_eq!(out["answer"], json!("land"));
    assert_eq!(out["surfaces"][0]["id"], json!("library"));

    let looks = plan_doc(&root)["look"].as_array().unwrap().clone();
    assert_eq!(looks.len(), 1);
    assert_eq!(looks[0]["milestone"].as_str(), Some(MILESTONE));
    assert!(looks[0]["at"].as_datetime().is_some());
    assert_eq!(looks[0]["answer"].as_str(), Some("land"));
    assert_eq!(looks[0]["why"].as_str(), Some("as they said it"));
    assert!(looks[0].get("backlog").is_none());
    let library = &looks[0]["surfaces"][0];
    assert_eq!(library["answer"].as_str(), Some("land"));
    assert_eq!(library["word"].as_str(), Some("the shelf carries it"));
    assert_eq!(library["blockers"].as_array().unwrap().len(), 0);
}

#[test]
fn look_row_lands_a_blocked_surface_only_with_a_backlog_item() {
    let (_dir, root) = look_flow();
    let mut payload = landed("land", &json!({ "blockers": ["the title is cut"] }));
    look_refused(&root, &payload, "`backlog`");

    payload["backlog"] = json!("B-1a2b3c4d");
    look(&root, &payload).success();
    let doc = plan_doc(&root);
    let look = &doc["look"][0];
    assert_eq!(look["backlog"].as_str(), Some("B-1a2b3c4d"));
    assert_eq!(
        look["surfaces"][0]["blockers"][0].as_str(),
        Some("the title is cut")
    );
}

#[test]
fn look_row_takes_new_patterns_and_departures_from_the_builders_note() {
    let (_dir, root) = look_flow();
    write_note(&root, 1, PATTERN_NOTE);
    let out = stdout_json(&notes(&root).success());
    assert_eq!(rows(&out)[0]["block"], json!("present"), "{out}");
    assert_eq!(rows(&out)[0]["problem"], json!(""), "{out}");
    let attempt = attempt_of(&attempts(&root), 1, RUN_ID);
    assert_eq!(attempt["new_patterns"][0].as_str(), Some("Shelf"));

    let out = stdout_json(&look(&root, &landed("land", &json!({}))).success());
    assert_eq!(out["surfaces"][0]["new_patterns"], json!(["Shelf"]));
    assert_eq!(
        out["surfaces"][0]["departures"],
        json!(["filters moved into the heading"])
    );
    assert_eq!(out["surfaces"][1]["new_patterns"], json!([]));

    let given = landed("land", &json!({ "departures": [], "new_patterns": [] }));
    let out = stdout_json(&look(&root, &given).success());
    assert_eq!(out["surfaces"][0]["new_patterns"], json!([]));
    assert_eq!(out["surfaces"][0]["departures"], json!([]));
}

#[test]
fn look_row_is_added_each_time_and_may_leave_out_a_settled_surface() {
    let (_dir, root) = look_flow();
    let mut first = landed("change", &json!({ "answer": "keep-old" }));
    first["surfaces"][1]["answer"] = json!("change");
    look(&root, &first).success();

    let only = |id: &str| {
        json!({
            "answer": "land",
            "why": "better",
            "surfaces": [{ "id": id, "answer": "land", "blockers": [] }],
        })
    };
    look_refused(&root, &only("library"), "no answer for loans");
    look(&root, &only("loans")).success();

    let doc = plan_doc(&root);
    let looks = doc["look"].as_array().unwrap();
    assert_eq!(looks.len(), 2, "{looks:?}");
    assert_eq!(looks[0]["answer"].as_str(), Some("change"));
    assert_eq!(looks[0]["surfaces"][0]["answer"].as_str(), Some("keep-old"));
    assert_eq!(looks[1]["answer"].as_str(), Some("land"));
}

#[test]
fn look_row_refuses_what_the_milestone_or_the_answers_do_not_bear_out() {
    let (_dir, root) = look_flow();
    let mut new_kept = landed("change", &json!({}));
    new_kept["surfaces"][1]["answer"] = json!("keep-old");
    let mut twice = landed("land", &json!({}));
    twice["surfaces"][1]["id"] = json!("library");
    let mut no_blockers = landed("land", &json!({}));
    no_blockers["surfaces"][1]
        .as_object_mut()
        .unwrap()
        .remove("blockers");
    let mut silent = landed("land", &json!({}));
    silent["why"] = json!(" ");
    for (payload, needle) in [
        (
            landed("land", &json!({ "id": "checkout" })),
            "holds no surface `checkout`: it holds library, loans",
        ),
        (new_kept, "`loans` replaces nothing"),
        (twice, "named twice"),
        (no_blockers, "`blockers` is missing"),
        (silent, "`why`"),
        (landed("change", &json!({})), "make it `land`"),
        (
            landed("land", &json!({ "answer": "change" })),
            "make it `change`",
        ),
        (
            landed("land", &json!({ "answer": "undo" })),
            "land, change, keep-old",
        ),
        (
            landed("land", &json!({ "stray": 1 })),
            "unknown key `stray`",
        ),
    ] {
        look_refused(&root, &payload, needle);
    }
}

/// Rounds 1 and 2 of `library` on the disk, saved and read clean, round 2 to
/// land.
fn two_versions(root: &Path) {
    for (round, previous) in [("1", Value::Null), ("2", json!("1"))] {
        let folder = implement_runs_dir(root, TASKS_SLUG)
            .join(format!("ui/{MILESTONE}/library/round-{round}"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("changes.patch"), "a patch\n").unwrap();
        let critique = json!({
            "round": round, "previous": previous, "keep": round, "blockers": [],
        });
        fs::write(folder.join("critique.json"), critique.to_string()).unwrap();
    }
}

/// `library` answered with its other version, which has the pattern `Ledger`.
fn taken() -> Value {
    landed(
        "change",
        &json!({
            "answer": "other-version",
            "departures": ["the count left the heading"],
            "new_patterns": ["Ledger"],
        }),
    )
}

#[test]
fn look_row_other_version_is_recorded_with_what_it_was_given() {
    let (_dir, root) = look_flow();
    two_versions(&root);
    write_note(&root, 1, PATTERN_NOTE);
    notes(&root).success();
    let out = stdout_json(&look(&root, &taken()).success());
    assert_eq!(out["answer"], json!("change"));

    let doc = plan_doc(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(11), "{doc}");
    assert_eq!(doc["look"][0]["answer"].as_str(), Some("change"));
    let library = serde_json::to_value(&doc["look"][0]["surfaces"][0]).unwrap();
    assert_eq!(library["answer"], json!("other-version"));
    assert_eq!(library["departures"], json!(["the count left the heading"]));
    assert_eq!(library["new_patterns"], json!(["Ledger"]));

    // The surface is settled, so a later look may leave it out.
    let only_loans = json!({
        "answer": "land",
        "why": "fine",
        "surfaces": [{ "id": "loans", "answer": "land", "blockers": [] }],
    });
    look(&root, &only_loans).success();
}

#[test]
fn look_row_other_version_is_refused_as_a_landing_unnamed_or_with_none() {
    let (_dir, root) = look_flow();
    look_refused(&root, &taken(), "`library` has no other version");
    two_versions(&root);

    let mut whole = taken();
    whole["answer"] = json!("land");
    look_refused(&root, &whole, "make it `change`");
    for key in ["departures", "new_patterns"] {
        let mut silent = taken();
        silent["surfaces"][0].as_object_mut().unwrap().remove(key);
        look_refused(&root, &silent, "of its own");
    }
    let mut new_one = taken();
    new_one["surfaces"][1]["answer"] = json!("other-version");
    new_one["surfaces"][1]["departures"] = json!([]);
    new_one["surfaces"][1]["new_patterns"] = json!([]);
    look_refused(&root, &new_one, "`loans` has no other version");
}

#[test]
fn look_row_after_a_pick_keeps_what_was_picked() {
    let (_dir, root) = look_flow();
    two_versions(&root);
    write_note(&root, 1, PATTERN_NOTE);
    notes(&root).success();
    look(&root, &taken()).success();

    let land = |change: Value| {
        let out = stdout_json(&look(&root, &landed("land", &change)).success());
        out["surfaces"][0].clone()
    };
    let refused_one = land(json!({ "new_patterns": [] }));
    assert_eq!(refused_one["new_patterns"], json!([]));
    assert_eq!(
        refused_one["departures"],
        json!(["the count left the heading"])
    );
    let later = land(json!({}));
    assert_eq!(later["new_patterns"], json!(["Ledger"]));
    assert_eq!(later["departures"], json!(["the count left the heading"]));

    // Going back to the first pick's rival gives that one's own lists.
    let mut back = taken();
    back["surfaces"][0]["new_patterns"] = json!(["Shelf"]);
    look(&root, &back).success();
    assert_eq!(land(json!({}))["new_patterns"], json!(["Shelf"]));
}

#[test]
fn look_row_after_a_pick_adds_what_a_later_change_brought() {
    let (_dir, root) = look_flow();
    two_versions(&root);
    look(&root, &taken()).success();

    // Row 2 is minted for a change the user asks for after the pick.
    let path = flow_dir(&root).join("tasks.toml");
    let mut doc: toml::Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let minted = json!({
        "items": row(2, "done"),
        "specs": {
            "ref": "row-2", "outcome": "a calmer count", "executor": "deep", "surface": "library",
        },
        "changes": {
            "at": "2026-12-06T12:00:00Z", "ref": "row-2", "field": "*", "old": "",
            "new": "row-2", "actor": "orchestrator", "reason": "look M round 1: a calmer count",
        },
    });
    for (key, entry) in minted.as_object().unwrap() {
        let entry: toml::Value = serde_json::from_value(entry.clone()).unwrap();
        let rows = doc
            .entry(key.clone())
            .or_insert_with(|| toml::Value::Array(Vec::new()));
        rows.as_array_mut().unwrap().push(entry);
    }
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    let mut plan = plan_text(&root);
    for (task, pattern) in [(1, "Shelf"), (2, "Tally")] {
        plan.push_str(&format!(
            "\n[[attempt]]\ntask = {task}\nrun_id = \"{RUN_ID}\"\nmilestone = \"{MILESTONE}\"\n\
             status = \"done\"\nblock = \"present\"\nnew_patterns = [\"{pattern}\"]\n"
        ));
    }
    fs::write(flow_dir(&root).join("plan.toml"), plan).unwrap();

    let out = stdout_json(&look(&root, &landed("land", &json!({}))).success());
    assert_eq!(
        out["surfaces"][0]["new_patterns"],
        json!(["Ledger", "Tally"]),
        "the note of row 1 tells of the version that was taken out"
    );
}

#[test]
fn look_row_is_refused_on_a_milestone_with_ui_states() {
    let (_dir, root) = visual_flow();
    look_refused(&root, &landed("land", &json!({})), "`plan run visual`");
}

#[test]
fn look_version_rises_only_in_a_store_holding_a_look() {
    let (_dir, root) = look_flow();
    write_note(&root, 1, PATTERN_NOTE);
    notes(&root).success();
    let doc = plan_doc(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(3), "{doc}");
    assert!(doc.get("look").is_none(), "{doc}");

    let payload = landed("land", &json!({ "word": "the shelf carries it" }));
    look(&root, &payload).success();
    let doc = plan_doc(&root);
    assert_eq!(doc["schema_version"].as_integer(), Some(11), "{doc}");

    report(&root, "the user landed it", None).success();
    let after = plan_doc(&root);
    assert_eq!(after["look"], doc["look"]);
    assert_eq!(after["schema_version"].as_integer(), Some(11));
}

const NARROW_SUITE: &str = "cargo test";
const NARROW_LINT: &str = "cargo clippy";
const NARROW_CHECK: &str = "cargo test --test two";
const NARROW_RERUN: &str = "cargo test 'a::b'";

/// A milestone gating `cargo test` (rerun as `cargo test {ids}`) and
/// `cargo clippy`, whose row 2 was minted from round 0's failure and owns the
/// gate check `cargo test --test two`, after a round 0 that failed `a::b` of
/// `cargo test` and passed `cargo clippy`.
fn narrow_flow() -> (tempfile::TempDir, PathBuf) {
    narrow_flow_minted_at("2099-01-01T00:00:00Z")
}

/// [`narrow_flow`] with row 2's add entry stamped `minted`.
fn narrow_flow_minted_at(minted: &str) -> (tempfile::TempDir, PathBuf) {
    narrow_flow_shaped(minted, false)
}

/// [`narrow_flow_minted_at`], with a second milestone after the first when
/// `later`.
fn narrow_flow_shaped(minted: &str, later: bool) -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    let mut milestones = vec![json!({
        "id": MILESTONE,
        "rationale": "this one",
        "gates": [NARROW_SUITE, NARROW_LINT],
        "gate_reruns": [{ "gate": NARROW_SUITE, "rerun": "cargo test {ids}" }],
    })];
    let mut items = vec![row(1, "done"), row(2, "done")];
    if later {
        milestones.push(json!({ "id": "next", "rationale": "after", "gates": [] }));
        let mut pending = row(3, "pending");
        pending["milestone"] = json!("next");
        items.push(pending);
    }
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": milestones,
        "items": items,
        "specs": [{
            "ref": "row-2",
            "outcome": "it holds",
            "executor": "lite",
            "accept": [{
                "behaviour": "it holds",
                "check": NARROW_CHECK,
                "kind": "forward",
                "writes_build": true,
            }],
        }],
        "changes": [{
            "at": minted,
            "ref": "row-2",
            "field": "*",
            "old": "",
            "new": "Row 2",
            "actor": "implement",
            "reason": format!("gate {MILESTONE} round 1: cargo test failed"),
        }],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    fs::write(flow_dir(&root).join("plan.toml"), "schema_version = 2\n").unwrap();
    fs::write(root.join("named.rs"), "fn b() {}\n").unwrap();
    gate(
        &root,
        0,
        false,
        &[
            failed(NARROW_SUITE, &["a::b"]),
            json!({ "command": NARROW_LINT, "outcome": "pass" }),
            json!({ "command": NARROW_CHECK, "outcome": "pass" }),
        ],
    )
    .success();
    (dir, root)
}

fn narrow_gate(root: &Path, round: u32, rows: &[Value]) -> assert_cmd::assert::Assert {
    let stdin: String = rows.iter().map(|row| format!("{row}\n")).collect();
    let round = round.to_string();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", &round, "--ndjson", "-"])
        .arg("--narrow")
        .write_stdin(stdin)
        .assert()
}

fn passed(command: &str) -> Value {
    json!({ "command": command, "outcome": "pass" })
}

#[test]
fn narrow_record_of_exactly_the_narrow_list_is_accepted() {
    let (_dir, root) = narrow_flow();

    let out = stdout_json(
        &narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success(),
    );

    assert_eq!(out["scope"], json!("narrow"), "{out}");
    assert_eq!(out["outcome"], json!("pass"), "{out}");
    let rounds = gate_rounds(&root);
    assert_eq!(rounds.len(), 2);
    assert!(
        rounds[0].get("scope").is_none(),
        "a full run writes no scope"
    );
    assert_eq!(rounds[1]["scope"].as_str(), Some("narrow"));
    assert_eq!(rounds[1]["round"].as_integer(), Some(1));
}

#[test]
fn narrow_record_missing_or_extra_command_is_refused() {
    let (_dir, root) = narrow_flow();
    let before = plan_text(&root);

    let missing = narrow_gate(&root, 1, &[passed(NARROW_RERUN)]).failure();
    let message = validation_message(&missing);
    assert!(message.contains(&format!("`{NARROW_CHECK}`")), "{message}");

    let extra = narrow_gate(
        &root,
        1,
        &[
            passed(NARROW_RERUN),
            passed(NARROW_CHECK),
            passed(NARROW_LINT),
        ],
    )
    .failure();
    let message = validation_message(&extra);
    assert!(message.contains(&format!("`{NARROW_LINT}`")), "{message}");
    assert!(message.contains("--narrow 0"), "{message}");

    let first = narrow_gate(&root, 0, &[passed(NARROW_RERUN)]).failure();
    assert!(validation_message(&first).contains("round 0"));
    assert_eq!(plan_text(&root), before, "a refused record writes nothing");
}

#[test]
fn narrow_run_passing_does_not_pass_the_gate() {
    let (_dir, root) = narrow_flow();

    let out = stdout_json(
        &narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success(),
    );
    assert_eq!(out["outcome"], json!("pass"), "{out}");
    assert_eq!(out["gate_passed"], json!(false), "{out}");

    let payload = json!({
        "kind": "accept",
        "why": "it flakes",
        "backlog": "B-1",
        "commands": [{ "command": NARROW_RERUN }],
    });
    let message = validation_message(&gate_accept(&root, 1, &payload).failure());
    assert!(message.contains("--after-round 0"), "{message}");

    let full = stdout_json(
        &gate(
            &root,
            1,
            false,
            &[
                passed(NARROW_SUITE),
                passed(NARROW_LINT),
                passed(NARROW_CHECK),
            ],
        )
        .success(),
    );
    assert_eq!(full["scope"], json!("full"), "{full}");
    assert_eq!(full["gate_passed"], json!(true), "{full}");
}

#[test]
fn narrow_round_one_reads_its_carry_from_round_zero() {
    let (_dir, root) = narrow_flow();

    let out = stdout_json(
        &gate(
            &root,
            1,
            false,
            &[passed(NARROW_SUITE), passed(NARROW_CHECK)],
        )
        .success(),
    );

    assert_eq!(
        out["gate_passed"],
        json!(true),
        "round 0 passed `{NARROW_LINT}` and no file changed, so round 1 owes it no row: {out}"
    );
}

#[test]
fn narrow_run_stamps_the_store_one_version_up() {
    let (_dir, root) = narrow_flow();
    assert_eq!(plan_doc(&root)["schema_version"].as_integer(), Some(7));

    narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success();

    assert_eq!(plan_doc(&root)["schema_version"].as_integer(), Some(8));
}

/// Appends an approval, so `plan next` reads the milestone's step.
fn approve(root: &Path) {
    let text = plan_text(root);
    fs::write(
        flow_dir(root).join("plan.toml"),
        format!(
            "{text}\n[[approval]]\ncommit = \"abc\"\nat = 2026-11-05T12:00:00Z\n\
             by = \"user\"\nreview = \"ran\"\n"
        ),
    )
    .unwrap();
}

fn next_step(root: &Path) -> Value {
    let out = stdout_json(
        &cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "next", "--slug", TASKS_SLUG])
            .assert()
            .success(),
    );
    assert_eq!(out["milestone"].as_str(), Some(MILESTONE), "{out}");
    out
}

fn base_waiver(command: &str) -> Value {
    waiver(
        "base",
        "B-1",
        json!([{ "command": command, "failed_ids": ["a::b"] }]),
    )
}

#[test]
fn a_passing_narrow_run_stands_when_a_later_milestone_follows() {
    let (_dir, root) = narrow_flow_shaped("2000-01-01T00:00:00Z", true);
    let out = stdout_json(
        &narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success(),
    );
    assert_eq!(out["gate_passed"], json!(true), "{out}");
    approve(&root);

    let step = next_step(&root);
    assert_eq!(step["step"], json!("commit"), "{step}");
}

#[test]
fn a_narrow_pass_waits_for_an_external_gate_never_run() {
    let install = "cargo xtask install";
    let (_dir, root) = narrow_flow_shaped("2000-01-01T00:00:00Z", true);
    let store = flow_dir(&root).join("tasks.toml");
    let mut doc: toml::Value = toml::from_str(&fs::read_to_string(&store).unwrap()).unwrap();
    let milestone = doc["milestones"][0].as_table_mut().unwrap();
    milestone["gates"]
        .as_array_mut()
        .unwrap()
        .push(install.into());
    milestone.insert("external_gates".into(), vec![install].into());
    common::write_tasks_store(&store, &toml::to_string(&doc).unwrap());

    let out = stdout_json(
        &narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success(),
    );
    assert_eq!(out["outcome"], json!("pass"), "{out}");
    assert_eq!(out["gate_passed"], json!(false), "{out}");

    let held = stdout_json(
        &cli(&root)
            .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE, "--round", "1", "--ndjson", "-"])
            .args(["--narrow", "--rerun"])
            .write_stdin(format!("{}\n", passed(install)))
            .assert()
            .success(),
    );
    assert_eq!(held["scope"], json!("narrow"), "{held}");
    assert_eq!(held["gate_passed"], json!(true), "{held}");
}

#[test]
fn a_passing_narrow_run_owes_the_full_list_when_no_milestone_follows() {
    let (_dir, root) = narrow_flow_shaped("2000-01-01T00:00:00Z", false);
    let out = stdout_json(
        &narrow_gate(&root, 1, &[passed(NARROW_RERUN), passed(NARROW_CHECK)]).success(),
    );
    assert_eq!(out["gate_passed"], json!(false), "{out}");
    approve(&root);

    let step = next_step(&root);
    assert_eq!(step["step"], json!("gate"), "{step}");
}

#[test]
fn a_full_run_base_waiver_routes_the_same_failure_in_the_next_narrow_run() {
    let (_dir, root) = narrow_flow_minted_at("2000-01-01T00:00:00Z");
    base(&root, 0, &[failed(NARROW_RERUN, &["a::b"])]).success();
    gate_accept(&root, 0, &base_waiver(NARROW_SUITE)).success();
    narrow_gate(
        &root,
        1,
        &[failed(NARROW_RERUN, &["a::b"]), passed(NARROW_CHECK)],
    )
    .success();
    base(&root, 1, &[failed(NARROW_RERUN, &["a::b"])]).success();
    approve(&root);

    let out = next_step(&root);
    assert_eq!(
        out["step"],
        json!("gate"),
        "a narrow run red only on a routed base failure goes on to the full list: {out}"
    );
}

#[test]
fn a_narrow_run_base_waiver_routes_the_same_failure_in_the_following_full_run() {
    let (_dir, root) = narrow_flow_minted_at("2000-01-01T00:00:00Z");
    narrow_gate(
        &root,
        1,
        &[failed(NARROW_RERUN, &["a::b"]), passed(NARROW_CHECK)],
    )
    .success();
    base(&root, 1, &[failed(NARROW_RERUN, &["a::b"])]).success();
    gate_accept(&root, 1, &base_waiver(NARROW_RERUN)).success();
    let records = gate_accepts(&root);
    assert_eq!(
        records[0]["commands"][0]["command"].as_str(),
        Some(NARROW_SUITE),
        "a base waiver is stored under the full command: {records:?}"
    );

    gate(
        &root,
        1,
        false,
        &[
            failed(NARROW_SUITE, &["a::b"]),
            passed(NARROW_LINT),
            passed(NARROW_CHECK),
        ],
    )
    .success();
    base(&root, 1, &[failed(NARROW_SUITE, &["a::b"])]).success();
    approve(&root);

    let out = next_step(&root);
    assert_eq!(
        out["step"],
        json!("commit"),
        "a full run red only on a routed base failure passes the gate: {out}"
    );
}

#[test]
fn a_full_run_red_only_on_waived_base_with_a_command_not_run_owes_the_gate() {
    let (_dir, root) = narrow_flow_minted_at("2000-01-01T00:00:00Z");
    base(&root, 0, &[failed(NARROW_RERUN, &["a::b"])]).success();
    gate_accept(&root, 0, &base_waiver(NARROW_SUITE)).success();
    gate(
        &root,
        1,
        false,
        &[
            failed(NARROW_SUITE, &["a::b"]),
            passed(NARROW_LINT),
            passed(NARROW_CHECK),
        ],
    )
    .success();
    let mut doc: toml::Value = toml::from_str(&plan_text(&root)).unwrap();
    let rounds = doc["gate_round"].as_array_mut().unwrap();
    let last = rounds.last_mut().unwrap();
    for command in last["commands"].as_array_mut().unwrap() {
        if command["command"].as_str() == Some(NARROW_LINT) {
            command["outcome"] = toml::Value::String("not_run".into());
        }
    }
    fs::write(
        flow_dir(&root).join("plan.toml"),
        toml::to_string(&doc).unwrap(),
    )
    .unwrap();
    base(&root, 1, &[failed(NARROW_SUITE, &["a::b"])]).success();
    approve(&root);

    let out = next_step(&root);
    assert_eq!(out["step"], json!("gate"), "{out}");
}

#[test]
fn a_narrow_run_base_waiver_routes_the_same_failure_in_the_next_narrow_run() {
    let (_dir, root) = narrow_flow_minted_at("2000-01-01T00:00:00Z");
    narrow_gate(
        &root,
        1,
        &[failed(NARROW_RERUN, &["a::b"]), passed(NARROW_CHECK)],
    )
    .success();
    base(&root, 1, &[failed(NARROW_RERUN, &["a::b"])]).success();
    gate_accept(&root, 1, &base_waiver(NARROW_RERUN)).success();
    narrow_gate(&root, 2, &[failed(NARROW_RERUN, &["a::b"])]).success();
    base(&root, 2, &[failed(NARROW_RERUN, &["a::b"])]).success();
    approve(&root);

    assert_eq!(next_step(&root)["step"], json!("gate"));
}

/// Round 0 fails `a::b` at base and waives it; round 1's full run then fails
/// `a::b` and `c::d` of the same command, both at base too.
fn a_waived_then_a_new_base_failure(root: &Path) {
    base(root, 0, &[failed(NARROW_RERUN, &["a::b"])]).success();
    gate_accept(root, 0, &base_waiver(NARROW_SUITE)).success();
    gate(
        root,
        1,
        false,
        &[
            failed(NARROW_SUITE, &["a::b", "c::d"]),
            passed(NARROW_LINT),
            passed(NARROW_CHECK),
        ],
    )
    .success();
    base(root, 1, &[failed(NARROW_SUITE, &["a::b", "c::d"])]).success();
}

#[test]
fn a_waiver_for_one_id_does_not_route_a_new_base_failure_of_the_command() {
    let (_dir, root) = narrow_flow_minted_at("2000-01-01T00:00:00Z");
    a_waived_then_a_new_base_failure(&root);
    approve(&root);

    let out = next_step(&root);
    assert_eq!(out["step"], json!("gate-fix"), "{out}");
    assert_eq!(out["round"], json!(1), "{out}");
}

#[test]
fn waivers_for_each_id_together_route_a_run_failing_both() {
    let (_dir, root) = narrow_flow_minted_at("2000-01-01T00:00:00Z");
    a_waived_then_a_new_base_failure(&root);
    let second = waiver(
        "base",
        "B-2",
        json!([{ "command": NARROW_SUITE, "failed_ids": ["c::d"] }]),
    );
    gate_accept(&root, 1, &second).success();
    approve(&root);

    assert_eq!(next_step(&root)["step"], json!("commit"));
}

#[test]
fn an_accepted_red_round_goes_on_to_the_commit() {
    let (_dir, root) = base_flow();
    red_round(&root);
    approve(&root);
    assert_eq!(next_step(&root)["step"], json!("gate-fix"));

    gate_accept(&root, 1, &waiver("accept", "B-1", every_failure())).success();
    let out = next_step(&root);
    assert_eq!(out["step"], json!("commit"), "{out}");
}

#[test]
fn an_id_less_base_waiver_of_a_whole_failure_goes_on_to_the_commit() {
    let (_dir, root) = base_flow();
    gate(
        &root,
        1,
        false,
        &[
            failed("cargo test", &[]),
            command_row("cargo nextest", "pass", ""),
        ],
    )
    .success();
    base(&root, 1, &[failed("cargo test", &[])]).success();
    gate_accept(
        &root,
        1,
        &waiver(
            "base",
            "B-1",
            json!([{ "command": "cargo test", "failed_ids": [] }]),
        ),
    )
    .success();
    approve(&root);

    let out = next_step(&root);
    assert_eq!(out["step"], json!("commit"), "{out}");
}

#[test]
fn a_base_waiver_on_a_narrow_run_may_name_the_full_command() {
    let (_dir, root) = narrow_flow();
    narrow_gate(
        &root,
        1,
        &[failed(NARROW_RERUN, &["a::b"]), passed(NARROW_CHECK)],
    )
    .success();
    base(&root, 1, &[failed(NARROW_RERUN, &["a::b"])]).success();

    gate_accept(&root, 1, &base_waiver(NARROW_SUITE)).success();
    assert_eq!(
        gate_accepts(&root)[0]["commands"][0]["command"].as_str(),
        Some(NARROW_SUITE)
    );

    let both = waiver(
        "base",
        "B-1",
        json!([
            { "command": NARROW_RERUN, "failed_ids": ["a::b"] },
            { "command": NARROW_SUITE, "failed_ids": ["a::b"] },
        ]),
    );
    let message = validation_message(&gate_accept(&root, 1, &both).failure());
    assert!(message.contains("again"), "{message}");
}

#[test]
fn a_base_skip_on_a_narrow_run_names_the_narrowed_or_the_full_command() {
    let (_dir, root) = narrow_flow();
    narrow_gate(
        &root,
        1,
        &[failed(NARROW_RERUN, &["a::b"]), passed(NARROW_CHECK)],
    )
    .success();

    for named in [NARROW_RERUN, NARROW_SUITE] {
        let out =
            stdout_json(&base(&root, 1, &[json!({ "command": named, "skip": true })]).success());
        assert_eq!(out["commands"][0]["base_checked"], json!(false), "{out}");
    }
    let before = plan_text(&root);
    let wrong = base(&root, 1, &[json!({ "command": NARROW_LINT, "skip": true })]).failure();
    let message = validation_message(&wrong);
    assert!(
        message.contains(&format!("stands for `{NARROW_SUITE}`")),
        "{message}"
    );
    assert_eq!(plan_text(&root), before, "a refused skip writes nothing");
}

const PROOF_SUITE: &str = "cargo nextest run --manifest-path x/Cargo.toml";
const PROOF_LINT: &str = "cargo clippy --manifest-path x/Cargo.toml";
const PROOF_CHECK: &str = "cargo nextest run --manifest-path x/Cargo.toml -E 'test(/^one::/)'";
const PROOF_PATTERN: &str = "test(/^one::/)";

/// A milestone gating [`PROOF_LINT`] and [`PROOF_SUITE`], whose row 1 owns
/// the gate check [`PROOF_CHECK`], which the gate list turns into a proof.
fn proof_flow() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [{
            "id": MILESTONE,
            "rationale": "this one",
            "gates": [PROOF_SUITE, PROOF_LINT],
        }],
        "items": [row(1, "done")],
        "specs": [{
            "ref": "row-1",
            "outcome": "it holds",
            "executor": "lite",
            "accept": [{
                "behaviour": "it holds",
                "check": PROOF_CHECK,
                "kind": "forward",
                "writes_build": true,
            }],
        }],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    fs::write(flow_dir(&root).join("plan.toml"), "schema_version = 2\n").unwrap();
    (dir, root)
}

/// How one command of a list runner's run ended, and the files it left.
struct Ran<'a> {
    outcome: &'a str,
    log: &'a str,
    passed: &'a [&'a str],
    failed: &'a [&'a str],
}

const LINT_PASSED: Ran<'static> = Ran {
    outcome: "pass",
    log: "Finished\n",
    passed: &[],
    failed: &[],
};

fn suite_passing(passed: &'static [&'static str]) -> Ran<'static> {
    Ran {
        outcome: "pass",
        log: "Summary 3 tests run: 3 passed\n",
        passed,
        failed: &[],
    }
}

/// The block the list runner writes for `ran`.
fn ran_block(command: &str, ran: &Ran<'_>, log: &str) -> String {
    if ran.outcome == "pass" {
        return format!(
            "outcome: pass | command: {command} | duration: 1 | summary: none | log: {log}\n"
        );
    }
    let exit = if ran.outcome == "timeout" {
        "none"
    } else {
        "1"
    };
    let mut block = format!(
        "command: {command}\noutcome: {}\nexit: {exit}\nduration_s: 2\nlog: {log}\nsummary: none\n",
        ran.outcome
    );
    if matches!(ran.outcome, "fail" | "timeout") {
        block.push_str("tail:\nx\n");
    }
    block
}

/// Writes a list runner's run directory for the lint and the suite, with
/// `list.toml` when `with_list`, and records its `blocks.txt` as round 0.
fn proof_gate(
    root: &Path,
    lint: &Ran<'_>,
    suite: &Ran<'_>,
    with_list: bool,
) -> assert_cmd::assert::Assert {
    let dir = implement_runs_dir(root, TASKS_SLUG).join("gate-M-0-1");
    fs::create_dir_all(&dir).unwrap();
    let mut blocks = Vec::new();
    for (id, command, ran) in [("c1", PROOF_LINT, lint), ("c2", PROOF_SUITE, suite)] {
        let log = dir.join(format!("{id}.log"));
        fs::write(&log, ran.log).unwrap();
        let lines = |ids: &[&str]| ids.iter().map(|id| format!("{id}\n")).collect::<String>();
        fs::write(dir.join(format!("{id}.log.passed")), lines(ran.passed)).unwrap();
        fs::write(dir.join(format!("{id}.log.ids")), lines(ran.failed)).unwrap();
        blocks.push(ran_block(command, ran, &log.to_string_lossy()));
    }
    if with_list {
        fs::write(
            dir.join("list.toml"),
            format!(
                "[[command]]\nid = \"c1\"\ncommand = \"{PROOF_LINT}\"\nsource = \"gate\"\ntier = \"cheap\"\n\n\
                 [[command]]\nid = \"c2\"\ncommand = \"{PROOF_SUITE}\"\nsource = \"gate\"\n\
                 runner = \"nextest\"\ntier = \"suite\"\n"
            ),
        )
        .unwrap();
    }
    let file = dir.join("blocks.txt");
    fs::write(&file, blocks.join("\n")).unwrap();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", "0", "--blocks"])
        .arg(&file)
        .assert()
}

fn proof_row(root: &Path) -> toml::Value {
    let rounds = gate_rounds(root);
    rounds[0]["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c.get("source").and_then(toml::Value::as_str) == Some("accept:1:0"))
        .unwrap_or_else(|| panic!("no proof row in {rounds:?}"))
        .clone()
}

#[test]
fn proof_with_a_matching_passed_id_passes() {
    let (_dir, root) = proof_flow();

    let out = stdout_json(
        &proof_gate(
            &root,
            &LINT_PASSED,
            &suite_passing(&["one::a", "two::b"]),
            true,
        )
        .success(),
    );

    assert_eq!(out["outcome"], json!("pass"), "{out}");
    assert_eq!(out["gate_passed"], json!(true), "{out}");
    let proof = proof_row(&root);
    assert_eq!(proof["command"].as_str(), Some(PROOF_CHECK));
    assert_eq!(proof["outcome"].as_str(), Some("pass"), "{proof:?}");
    assert!(plan_text(&root).starts_with("schema_version = 9\n"));
}

#[test]
fn proof_with_no_matching_passed_id_fails_naming_its_pattern() {
    let (_dir, root) = proof_flow();

    let out =
        stdout_json(&proof_gate(&root, &LINT_PASSED, &suite_passing(&["two::b"]), true).success());

    assert_eq!(out["outcome"], json!("fail"), "{out}");
    let proof = proof_row(&root);
    assert_eq!(proof["outcome"].as_str(), Some("fail"), "{proof:?}");
    assert_eq!(
        proof["summary"].as_str(),
        Some(format!("no passed test matches {PROOF_PATTERN}").as_str())
    );
}

#[test]
fn proof_with_a_matching_failed_id_fails_listing_it() {
    let (_dir, root) = proof_flow();
    let suite = Ran {
        outcome: "fail",
        log: "Summary 2 tests run: 1 passed, 1 failed\n",
        passed: &["one::a"],
        failed: &["one::c"],
    };

    proof_gate(&root, &LINT_PASSED, &suite, true).success();

    let proof = proof_row(&root);
    assert_eq!(proof["outcome"].as_str(), Some("fail"), "{proof:?}");
    assert_eq!(strings(proof.get("failed_ids")), ["one::c"]);
    assert!(
        proof["summary"].as_str().unwrap().contains(PROOF_PATTERN),
        "{proof:?}"
    );
}

#[test]
fn proof_whose_gate_did_not_run_is_not_run() {
    let (_dir, root) = proof_flow();
    let suite = Ran {
        outcome: "timeout",
        log: "",
        passed: &[],
        failed: &[],
    };

    let out = stdout_json(&proof_gate(&root, &LINT_PASSED, &suite, true).success());

    assert_eq!(out["outcome"], json!("timeout"), "{out}");
    assert_eq!(proof_row(&root)["outcome"].as_str(), Some("not_run"));
}

#[test]
fn proof_flaky_test_that_passed_on_its_rerun_proves_its_entry() {
    let (_dir, root) = proof_flow();
    let suite = Ran {
        outcome: "flaky",
        log: "Summary 2 tests run: 1 passed, 1 failed\n",
        passed: &["one::a", "two::b"],
        failed: &[],
    };

    let out = stdout_json(&proof_gate(&root, &LINT_PASSED, &suite, true).success());

    assert_eq!(out["outcome"], json!("pass"), "{out}");
    assert_eq!(proof_row(&root)["outcome"].as_str(), Some("pass"));
}

#[test]
fn proof_run_directory_with_no_list_file_records_as_before() {
    let (_dir, root) = proof_flow();

    let out =
        stdout_json(&proof_gate(&root, &LINT_PASSED, &suite_passing(&["two::b"]), false).success());

    assert_eq!(out["outcome"], json!("pass"), "{out}");
    assert!(out.get("pre_gate").is_none(), "{out}");
    let round = &gate_rounds(&root)[0];
    let commands = round["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 2, "{round:?}");
    for command in commands {
        for key in ["source", "tier", "base"] {
            assert!(command.get(key).is_none(), "{key}: {round:?}");
        }
    }
    assert!(plan_text(&root).starts_with("schema_version = 3\n"));
}

fn lint_failing(log: &'static str) -> Ran<'static> {
    Ran {
        outcome: "fail",
        log,
        passed: &[],
        failed: &[],
    }
}

#[test]
fn pre_gate_round_failing_only_in_the_cheap_tier_is_marked() {
    let (_dir, root) = proof_flow();

    let out = stdout_json(
        &proof_gate(
            &root,
            &lint_failing("error: unused import\n"),
            &suite_passing(&["one::a"]),
            true,
        )
        .success(),
    );

    assert_eq!(out["outcome"], json!("fail"), "{out}");
    assert_eq!(out["pre_gate"], json!(true), "{out}");
    let round = &gate_rounds(&root)[0];
    assert_eq!(round["pre_gate"].as_bool(), Some(true), "{round:?}");
    assert_eq!(round["commands"][0]["tier"].as_str(), Some("cheap"));
}

#[test]
fn pre_gate_round_with_a_suite_failure_is_not_marked() {
    let (_dir, root) = proof_flow();
    let suite = Ran {
        outcome: "fail",
        log: "Summary 2 tests run: 1 passed, 1 failed\n",
        passed: &["one::a"],
        failed: &["two::b"],
    };

    let out = stdout_json(
        &proof_gate(&root, &lint_failing("error: unused import\n"), &suite, true).success(),
    );

    assert_eq!(out["outcome"], json!("fail"), "{out}");
    assert!(out.get("pre_gate").is_none(), "{out}");
    assert!(gate_rounds(&root)[0].get("pre_gate").is_none());
}

#[test]
fn pre_gate_proof_only_failure_is_never_marked() {
    let (_dir, root) = proof_flow();

    let out =
        stdout_json(&proof_gate(&root, &LINT_PASSED, &suite_passing(&["two::b"]), true).success());

    assert_eq!(out["outcome"], json!("fail"), "{out}");
    assert!(out.get("pre_gate").is_none(), "{out}");
    assert!(gate_rounds(&root)[0].get("pre_gate").is_none());
}

/// A list runner's run directory where the lint ran as `lint` and the suite
/// was left `not_run` for `reason`, which `result.json` records unless it is
/// `None`; `list.toml` only when `with_list`. Records its `blocks.txt`.
fn stopped_gate(
    root: &Path,
    lint: &Ran<'_>,
    reason: Option<&str>,
    with_list: bool,
) -> assert_cmd::assert::Assert {
    let dir = implement_runs_dir(root, TASKS_SLUG).join("gate-M-0-1");
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("c1.log");
    fs::write(&log, lint.log).unwrap();
    fs::write(dir.join("c1.log.passed"), "").unwrap();
    fs::write(dir.join("c1.log.ids"), "").unwrap();
    let blocks = format!(
        "{}not_run: {PROOF_SUITE}\n",
        ran_block(PROOF_LINT, lint, &log.to_string_lossy())
    );
    if with_list {
        fs::write(
            dir.join("list.toml"),
            format!(
                "[[command]]\nid = \"c1\"\ncommand = \"{PROOF_LINT}\"\nsource = \"gate\"\ntier = \"cheap\"\n\n\
                 [[command]]\nid = \"c2\"\ncommand = \"{PROOF_SUITE}\"\nsource = \"gate\"\n\
                 runner = \"nextest\"\ntier = \"suite\"\n"
            ),
        )
        .unwrap();
    }
    if let Some(reason) = reason {
        let result = json!({
            "counts": {},
            "stopped_after_tier": if reason == "tier" { json!("cheap") } else { json!(null) },
            "commands": [
                { "id": "c1", "command": PROOF_LINT, "tier": "cheap", "outcome": lint.outcome, "reason": null },
                { "id": "c2", "command": PROOF_SUITE, "tier": "suite", "outcome": "not_run", "reason": reason },
            ],
        });
        fs::write(dir.join("result.json"), result.to_string()).unwrap();
    }
    let file = dir.join("blocks.txt");
    fs::write(&file, blocks).unwrap();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--round", "0", "--blocks"])
        .arg(&file)
        .assert()
}

#[test]
fn pre_gate_tier_stopped_run_records_its_suite_not_run_and_never_passes() {
    let (_dir, root) = proof_flow();

    let out = stdout_json(
        &stopped_gate(
            &root,
            &lint_failing("error: unused import\n"),
            Some("tier"),
            true,
        )
        .success(),
    );

    assert_eq!(out["outcome"], json!("fail"), "{out}");
    assert_eq!(out["pre_gate"], json!(true), "{out}");
    assert_eq!(out["gate_passed"], json!(false), "{out}");
    let round = &gate_rounds(&root)[0];
    let suite = round["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["command"].as_str() == Some(PROOF_SUITE))
        .unwrap_or_else(|| panic!("no suite row in {round:?}"));
    assert_eq!(suite["outcome"].as_str(), Some("not_run"), "{suite:?}");
    assert_eq!(suite["tier"].as_str(), Some("suite"), "{suite:?}");
    assert_eq!(proof_row(&root)["outcome"].as_str(), Some("not_run"));
}

#[test]
fn pre_gate_command_left_for_a_lock_wait_or_a_budget_is_still_owed() {
    for reason in ["lock", "budget", "stopped"] {
        let (_dir, root) = proof_flow();

        let message =
            validation_message(&stopped_gate(&root, &LINT_PASSED, Some(reason), true).failure());

        assert!(message.contains("no row for"), "{reason}: {message}");
        assert!(message.contains(PROOF_SUITE), "{reason}: {message}");
        assert!(
            gate_rounds(&root).is_empty(),
            "{reason}: nothing is written"
        );
    }
}

#[test]
fn pre_gate_command_the_run_directory_cannot_account_for_is_still_owed() {
    for (reason, with_list) in [(Some("tier"), false), (None, true)] {
        let (_dir, root) = proof_flow();

        let message = validation_message(
            &stopped_gate(
                &root,
                &lint_failing("error: unused import\n"),
                reason,
                with_list,
            )
            .failure(),
        );

        assert!(message.contains("no row for"), "{reason:?}: {message}");
        assert!(gate_rounds(&root).is_empty(), "{reason:?}");
    }
}

fn commit_all(root: &Path) {
    for args in [
        &["add", "-A"][..],
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "-m",
            "fixture",
        ][..],
    ] {
        let out = common::git_command(root).args(args).output().unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

/// A committed `x/src/old.rs`, then an uncommitted `x/src/new.rs`.
fn old_and_new_files(root: &Path) {
    let src = root.join("x").join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("old.rs"), "fn a() {}\n").unwrap();
    commit_all(root);
    fs::write(src.join("new.rs"), "fn b() {}\n").unwrap();
}

fn lint_command(root: &Path) -> toml::Value {
    gate_rounds(root)[0]["commands"][0].clone()
}

#[test]
fn base_skip_failure_naming_only_files_absent_at_head_is_marked() {
    if !common::git_available() {
        return;
    }
    let (_dir, root) = proof_flow();
    old_and_new_files(&root);

    let out = stdout_json(
        &proof_gate(
            &root,
            &lint_failing("error: unused import\n  --> src/new.rs:1:4\n"),
            &suite_passing(&["one::a"]),
            true,
        )
        .success(),
    );

    assert_eq!(lint_command(&root)["base"].as_str(), Some("skip"));
    assert_eq!(out["commands"][0]["base"], json!("skip"), "{out}");
}

#[test]
fn base_skip_failure_naming_a_file_at_head_keeps_its_base_rerun() {
    if !common::git_available() {
        return;
    }
    let (_dir, root) = proof_flow();
    old_and_new_files(&root);

    proof_gate(
        &root,
        &lint_failing("  --> src/new.rs:1:4\n  --> src/old.rs:1:4\n"),
        &suite_passing(&["one::a"]),
        true,
    )
    .success();

    assert!(lint_command(&root).get("base").is_none());
}

#[test]
fn base_skip_no_path_named_keeps_its_base_rerun() {
    let (_dir, root) = proof_flow();

    proof_gate(
        &root,
        &lint_failing("error: could not compile\n"),
        &suite_passing(&["one::a"]),
        true,
    )
    .success();

    assert!(lint_command(&root).get("base").is_none());
}
