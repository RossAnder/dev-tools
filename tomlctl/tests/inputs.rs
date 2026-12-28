//! Black-box coverage for the `tomlctl inputs` verbs over a sandboxed
//! `TOMLCTL_ROOT`. Ids are read back out of the envelope that minted them.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{cli, parse_json_error_envelope, sandbox};

/// Run `tomlctl inputs <args…>` with `stdin`, require success, and parse
/// stdout as JSON.
fn inputs_with_stdin(root: &Path, args: &[&str], stdin: &str) -> Value {
    let out = cli(root)
        .arg("inputs")
        .args(args)
        .write_stdin(stdin)
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!(
            "`inputs {}` stdout must be JSON: {e}; got: {stdout}",
            args.join(" ")
        )
    })
}

fn inputs(root: &Path, args: &[&str]) -> Value {
    inputs_with_stdin(root, args, "")
}

fn minted(envelope: &Value) -> String {
    envelope["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no `id` in {envelope}"))
        .to_string()
}

fn listed(root: &Path, args: &[&str]) -> Vec<Value> {
    let mut argv = vec!["list"];
    argv.extend_from_slice(args);
    inputs(root, &argv)["inputs"].as_array().unwrap().clone()
}

fn record(root: &Path, id: &str) -> Value {
    listed(root, &[])
        .into_iter()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("no input record {id}"))
}

#[test]
fn inputs_add_then_list_pending() {
    let (_dir, root) = sandbox();
    let capture = minted(&inputs_with_stdin(
        &root,
        &["add", "--json", "-"],
        r#"{"kind": "capture", "text": "flaky probe", "capture_kind": "flaky-test"}"#,
    ));
    let payload = root.join("note.json");
    fs::write(
        &payload,
        r#"{"kind": "note", "text": "look at R3", "ledger": "plan", "flow": "demo", "items": ["R3"]}"#,
    )
    .unwrap();
    let at_path = format!("@{}", payload.display());
    let note = minted(&inputs(&root, &["add", "--json", &at_path]));
    let done = minted(&inputs(
        &root,
        &[
            "add",
            "--json",
            r#"{"kind": "request", "text": "re-scope"}"#,
        ],
    ));
    assert_eq!(
        (capture.as_str(), note.as_str(), done.as_str()),
        ("I1", "I2", "I3")
    );

    let handled = inputs(
        &root,
        &["handle", &done, "--by", "review", "--note", "re-scoped"],
    );
    assert_eq!(handled["applied"], json!([done]));

    let full = inputs(&root, &["list"]);
    assert_eq!(full["path"], ".claude/inputs.toml");
    assert!(full["revision"].as_str().is_some_and(|r| r.len() == 64));
    let pending: Vec<Value> = listed(&root, &["--pending"])
        .iter()
        .map(|r| r["id"].clone())
        .collect();
    assert_eq!(pending, json!([capture, note]).as_array().unwrap().clone());
    let review: Vec<Value> = listed(&root, &["--pending", "--ledger", "plan"])
        .iter()
        .map(|r| r["id"].clone())
        .collect();
    assert_eq!(review, vec![json!(note)]);
    let stored = record(&root, &capture);
    assert_eq!(stored["author"], "user");
    assert_eq!(stored["status"], "new");
    assert!(root.join(".claude").join("inputs.toml.sha256").is_file());
}

#[test]
fn inputs_answer_marks_the_question_handled() {
    let (_dir, root) = sandbox();
    let question = json!({
        "kind": "question",
        "author": "review",
        "ledger": "plan",
        "flow": "demo",
        "items": ["R3"],
        "prompt": "Defer R3?",
        "choice": "single",
        "options": ["yes", "no"],
    })
    .to_string();
    let asked = minted(&inputs(&root, &["add", "--json", &question]));

    let out = inputs(
        &root,
        &[
            "answer",
            &asked,
            "--pick",
            "yes",
            "--text",
            "after the release",
        ],
    );
    let reply = minted(&out);
    assert_eq!(out["question"], asked);

    let closed = record(&root, &asked);
    assert_eq!(closed["status"], "handled");
    assert_eq!(closed["handled_by"], "user");
    assert_eq!(closed["handled_note"], format!("answered by {reply}"));
    assert_eq!(closed["answered_by"], reply);
    let answer = record(&root, &reply);
    assert_eq!(answer["kind"], "answer");
    assert_eq!(answer["answers"], asked);
    assert_eq!(answer["picked"], json!(["yes"]));
    assert_eq!(answer["text"], "after the release");
    assert_eq!(answer["ledger"], "plan", "the answer inherits the target");

    let answers: Vec<Value> = listed(&root, &["--pending", "--kind", "answer"])
        .iter()
        .map(|r| r["id"].clone())
        .collect();
    assert_eq!(answers, vec![json!(reply)]);
}

#[test]
fn inputs_ack_skips_and_withdraw_reopens() {
    let (_dir, root) = sandbox();
    let id = minted(&inputs(
        &root,
        &["add", "--json", r#"{"kind": "note", "text": "x"}"#],
    ));
    let first = inputs(&root, &["ack", &id, "--by", "review"]);
    assert_eq!(first["applied"], json!([id]));
    let again = inputs(&root, &["ack", &id, "--by", "review"]);
    assert_eq!(
        again["skipped"],
        json!([{"id": id, "kind": "note", "status": "acknowledged"}])
    );
    assert_eq!(record(&root, &id)["acknowledged_by"], "review");

    let question =
        r#"{"kind": "question", "author": "review", "prompt": "Why?", "choice": "text"}"#;
    let asked = minted(&inputs(&root, &["add", "--json", question]));
    let held = inputs(&root, &["ack", &asked, "--by", "review"]);
    assert_eq!(
        held["skipped"],
        json!([{"id": asked, "kind": "question", "status": "new"}]),
        "a question waits on the user"
    );
    let reply = minted(&inputs(&root, &["answer", &asked, "--text", "because"]));
    let out = inputs(&root, &["withdraw", &reply]);
    assert_eq!(out["applied"], json!([reply]));
    assert_eq!(out["reopened"], json!([asked]));
    let reopened = record(&root, &asked);
    assert_eq!(reopened["status"], "new");
    assert!(reopened.get("answered_by").is_none(), "{reopened}");
}

#[test]
fn inputs_refusals_exit_nonzero_with_a_tagged_error() {
    let (_dir, root) = sandbox();
    let out = cli(&root)
        .args(["--error-format", "json", "inputs", "add", "--json"])
        .arg(r#"{"kind": "answer", "answers": "I1", "text": "x"}"#)
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let error = parse_json_error_envelope(&stderr);
    assert_eq!(error["kind"], "validation", "{stderr}");
    assert!(
        !root.join(".claude").join("inputs.toml").exists(),
        "a refused add writes nothing"
    );

    let out = cli(&root)
        .args(["--error-format", "json", "inputs", "add", "--json"])
        .arg(r#"{"kind": "question", "author": "user", "prompt": "Why?", "choice": "text"}"#)
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let error = parse_json_error_envelope(&stderr);
    assert_eq!(error["kind"], "validation", "{stderr}");
    assert!(
        error.to_string().contains("author"),
        "the refusal explains the invalid author: {stderr}"
    );
    assert!(
        !root.join(".claude").join("inputs.toml").exists(),
        "a refused question writes nothing"
    );

    let out = cli(&root)
        .args([
            "--error-format",
            "json",
            "inputs",
            "ack",
            "I9",
            "--by",
            "review",
        ])
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let error = parse_json_error_envelope(&stderr);
    assert_eq!(error["kind"], "validation", "{stderr}");
    assert!(
        error.to_string().contains("I9"),
        "the refusal names the unknown id: {stderr}"
    );
}

#[test]
fn inputs_plan_ledger_questions_target_a_flow_task() {
    let (_dir, root) = sandbox();
    let question = r#"{"kind": "question", "author": "plan-worker", "ledger": "plan", "flow": "demo", "items": ["8"], "prompt": "Which layout?", "choice": "single", "options": ["a", "b"]}"#;
    let id = minted(&inputs_with_stdin(&root, &["add", "--json", "-"], question));
    let found = listed(
        &root,
        &["--ledger", "plan", "--flow", "demo", "--item", "8"],
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["id"], id.as_str());

    for refused in [
        r#"{"kind": "question", "author": "plan-worker", "ledger": "plan", "scope": "demo", "items": ["8"], "prompt": "Which?", "choice": "text"}"#,
        r#"{"kind": "question", "author": "implement", "ledger": "plan", "items": ["8"], "prompt": "Which?", "choice": "text"}"#,
    ] {
        let out = cli(&root)
            .args(["--error-format", "json", "inputs", "add", "--json"])
            .arg(refused)
            .write_stdin("")
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        let error = parse_json_error_envelope(&stderr);
        assert_eq!(error["kind"], "validation", "{refused}: {stderr}");
    }
    assert_eq!(
        listed(&root, &["--ledger", "plan"]).len(),
        1,
        "a refused add writes nothing"
    );
}

#[test]
fn inputs_plan_ledger_is_listed_by_the_gate_filter() {
    let (_dir, root) = sandbox();
    inputs_with_stdin(
        &root,
        &["add", "--json", "-"],
        r#"{"kind": "note", "ledger": "plan", "flow": "demo", "items": ["3"], "text": "x"}"#,
    );
    assert_eq!(listed(&root, &["--ledger", "plan"]).len(), 1);
}

#[test]
fn inputs_handle_ndjson_notes_each_record() {
    let (_dir, root) = sandbox();
    let first = minted(&inputs(
        &root,
        &["add", "--json", r#"{"kind": "capture", "text": "a"}"#],
    ));
    let second = minted(&inputs(
        &root,
        &["add", "--json", r#"{"kind": "capture", "text": "b"}"#],
    ));
    let batch = format!(
        "{{\"id\":\"{first}\",\"note\":\"minted B-1\"}}\n\n{{\"id\":\"{second}\",\"note\":\"minted B-2\"}}\n"
    );
    let out = inputs_with_stdin(
        &root,
        &["handle", "--by", "backlog", "--ndjson", "-"],
        &batch,
    );
    assert_eq!(out["applied"], json!([first, second]));
    assert_eq!(record(&root, &first)["handled_note"], "minted B-1");
    assert_eq!(record(&root, &second)["handled_note"], "minted B-2");

    for argv in [
        vec!["handle", &first, "--by", "backlog", "--ndjson", "-"],
        vec!["handle", "--id", &first, "--by", "backlog", "--ndjson", "-"],
        vec!["handle", "--by", "backlog", "--note", "x", "--ndjson", "-"],
        vec!["handle", "--by", "backlog"],
    ] {
        cli(&root)
            .arg("inputs")
            .args(&argv)
            .write_stdin(batch.as_str())
            .assert()
            .failure();
    }
}

#[test]
fn inputs_verbs_split_ids_on_commas_and_take_an_id_flag() {
    let (_dir, root) = sandbox();
    for text in ["a", "b", "c"] {
        let record = json!({"kind": "note", "text": text}).to_string();
        inputs(&root, &["add", "--json", &record]);
    }
    let acked = inputs(&root, &["ack", "I1,I2", "--by", "x"]);
    assert_eq!(acked["applied"], json!(["I1", "I2"]));
    let handled = inputs(
        &root,
        &["handle", "I1", "--id", "I2", "--by", "x", "--note", "done"],
    );
    assert_eq!(handled["applied"], json!(["I1", "I2"]));
    let withdrawn = inputs(&root, &["withdraw", "--id", "I3"]);
    assert_eq!(withdrawn["applied"], json!(["I3"]));
}

#[test]
fn handle_names_the_line_of_a_bad_row() {
    let (_dir, root) = sandbox();
    let id = minted(&inputs(
        &root,
        &["add", "--json", r#"{"kind": "note", "text": "a"}"#],
    ));
    for row in [
        json!({"id": id}).to_string(),
        json!({"id": id, "note": " "}).to_string(),
        "{not json".to_string(),
    ] {
        let out = cli(&root)
            .args(["--error-format", "json", "inputs", "handle", "--by", "x"])
            .args(["--ndjson", "-"])
            .write_stdin(format!("\n\n{row}\n"))
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        let error = parse_json_error_envelope(&stderr);
        assert_eq!(error["kind"], "validation", "{row}: {stderr}");
        assert_eq!(error["arg"], "ndjson", "{row}: {stderr}");
        assert!(
            error["message"]
                .as_str()
                .is_some_and(|message| message.starts_with("line 3: ")),
            "{row}: {stderr}"
        );
    }
    assert_eq!(record(&root, &id)["status"], "new");
}

#[test]
fn inputs_list_on_a_missing_store() {
    let (_dir, root) = sandbox();
    let out = inputs(&root, &["list", "--verify-integrity"]);
    assert_eq!(out["inputs"], json!([]));
    assert!(out["revision"].is_null());
    cli(&root)
        .args(["inputs", "list", "--strict-read"])
        .write_stdin("")
        .assert()
        .failure();
}

#[test]
fn a_record_naming_a_dropped_ledger_is_refused() {
    let (_dir, root) = sandbox();
    for ledger in ["review", "optimise", "plan-review"] {
        let record =
            json!({"kind": "note", "text": "x", "ledger": ledger, "flow": "demo"}).to_string();
        let out = cli(&root)
            .args(["--error-format", "json", "inputs", "add", "--json"])
            .arg(&record)
            .write_stdin("")
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        let error = parse_json_error_envelope(&stderr);
        assert_eq!(error["kind"], "validation", "{ledger}: {stderr}");
    }
}
