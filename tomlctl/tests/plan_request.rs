//! Black-box coverage for `plan request`: a running worker's one request of
//! its run for files it does not hold and corrections to its own spec, ruled
//! at once where a rule settles it and left open for the orchestrator where
//! none does.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{cli, stdout_json, write_tasks_store};

const SLUG: &str = "request-flow";
const MILESTONE: &str = "A";
const RUN_ID: &str = "wf_1";

struct Row {
    id: u32,
    needs: Vec<u32>,
    files: Vec<&'static str>,
    detail: &'static str,
}

fn row(id: u32, needs: &[u32], files: &[&'static str]) -> Row {
    Row {
        id,
        needs: needs.to_vec(),
        files: files.to_vec(),
        detail: "",
    }
}

fn tasks_toml(rows: &[Row]) -> String {
    let items: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "ref": format!("row-{}", r.id),
                "title": format!("Row {}", r.id),
                "effort": "S",
                "status": "pending",
                "milestone": MILESTONE,
                "needs": r.needs,
                "files": r.files,
                "detail": r.detail,
            })
        })
        .collect();
    let doc = json!({
        "schema_version": common::TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": MILESTONE, "rationale": "this one" }],
        "items": items,
    });
    toml::to_string(&doc).expect("the fixture serialises")
}

fn flow_dir(root: &Path) -> PathBuf {
    common::flow_dir(root, SLUG)
}

fn plan_text(root: &Path) -> String {
    fs::read_to_string(flow_dir(root).join("plan.toml")).unwrap()
}

/// A plan flow whose task store holds `rows` and whose plan carries an open
/// `implement:A` run dispatching `dispatched`, opened and started through the
/// verbs.
fn flow(rows: &[Row], dispatched: &[u32]) -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = common::sandbox();
    cli(&root)
        .args(["plan", "open", "--slug", SLUG])
        .assert()
        .success();
    write_tasks_store(&flow_dir(&root).join("tasks.toml"), &tasks_toml(rows));
    let tasks: Vec<String> = dispatched.iter().map(u32::to_string).collect();
    cli(&root)
        .args(["plan", "run", "start", "--slug", SLUG])
        .args(["--step", &format!("implement:{MILESTONE}")])
        .args(["--run-id", RUN_ID])
        .args(["--tasks", &tasks.join(",")])
        .assert()
        .success();
    (dir, root)
}

fn generators(root: &Path) {
    fs::create_dir_all(root.join(".claude")).unwrap();
    fs::write(
        root.join(".claude").join("generated.toml"),
        r#"[[generators]]
id = "canvas"
inputs = ["packages/x/tokens.css"]
outputs = ["packages/x/canvas.generated.css"]
regenerate = "bun run tokens"
check = "bun run tokens --check"
"#,
    )
    .unwrap();
}

fn add(root: &Path, task: u32, payload: &Value) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "request", "add", "--slug", SLUG])
        .args(["--task", &task.to_string()])
        .args(["--json", "-"])
        .write_stdin(payload.to_string())
        .assert()
}

fn add_paths(root: &Path, task: u32, paths: &[&str]) -> assert_cmd::assert::Assert {
    let items: Vec<Value> = paths
        .iter()
        .map(|p| json!({ "path": p, "why": "the task needs it" }))
        .collect();
    add(root, task, &json!({ "paths": items }))
}

fn rule(root: &Path, id: &str, rows: &[Value]) -> assert_cmd::assert::Assert {
    let ndjson: String = rows.iter().map(|r| format!("{r}\n")).collect();
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "request", "rule", id, "--slug", SLUG])
        .args(["--ndjson", "-"])
        .write_stdin(ndjson)
        .assert()
}

fn list(root: &Path) -> Vec<Value> {
    let out = cli(root)
        .args(["plan", "request", "list", "--slug", SLUG])
        .assert()
        .success();
    stdout_json(&out).as_array().expect("rows").clone()
}

fn stderr(assert: &assert_cmd::assert::Assert) -> String {
    String::from_utf8_lossy(&assert.get_output().stderr).to_string()
}

fn item<'a>(out: &'a Value, name: &str) -> &'a Value {
    out["items"]
        .as_array()
        .and_then(|items| items.iter().find(|i| i["item"] == name))
        .unwrap_or_else(|| panic!("no item {name} in {out}"))
}

fn grant(item: &str, reason: &str) -> Value {
    json!({ "item": item, "ruling": "granted", "reason": reason })
}

#[test]
fn a_generated_output_of_a_held_input_is_granted_by_tomlctl_and_ruled_at_once() {
    let (_dir, root) = flow(
        &[
            row(1, &[], &["packages/x/tokens.css"]),
            row(2, &[1], &["packages/x/canvas.generated.css"]),
        ],
        &[1, 2],
    );
    generators(&root);

    let out = stdout_json(&add_paths(&root, 1, &["packages/x/canvas.generated.css"]).success());

    assert_eq!(out["status"], "ruled", "{out}");
    let p1 = item(&out, "p1");
    assert_eq!(p1["ruling"], "granted", "{out}");
    assert_eq!(p1["by"], "tomlctl", "{out}");
}

#[test]
fn a_generated_output_held_by_an_unrelated_pending_row_is_denied_naming_it() {
    let (_dir, root) = flow(
        &[
            row(1, &[], &["packages/x/tokens.css"]),
            row(2, &[1], &["packages/x/canvas.generated.css"]),
            row(3, &[], &["packages/x/canvas.generated.css"]),
        ],
        &[1, 2, 3],
    );
    generators(&root);

    let out = stdout_json(&add_paths(&root, 1, &["packages/x/canvas.generated.css"]).success());

    let p1 = item(&out, "p1");
    assert_eq!(p1["ruling"], "denied", "{out}");
    assert_eq!(p1["by"], "tomlctl", "{out}");
    assert!(p1["reason"].as_str().unwrap().contains("task 3"), "{out}");
}

#[test]
fn a_letter_case_variant_of_another_rows_path_is_denied_naming_that_row() {
    let (_dir, root) = flow(
        &[row(1, &[], &["src/one.ts"]), row(2, &[], &["src/Foo.ts"])],
        &[1, 2],
    );

    let out = stdout_json(&add_paths(&root, 1, &["src/foo.ts"]).success());

    let p1 = item(&out, "p1");
    assert_eq!(p1["ruling"], "denied", "{out}");
    assert!(p1["reason"].as_str().unwrap().contains("task 2"), "{out}");
}

#[test]
fn a_path_under_the_claude_directory_is_denied_as_forbidden() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);

    let out = stdout_json(&add_paths(&root, 1, &[".claude/settings.json"]).success());

    let p1 = item(&out, "p1");
    assert_eq!(p1["ruling"], "denied", "{out}");
    assert_eq!(p1["by"], "tomlctl", "{out}");
    assert!(p1["reason"].as_str().unwrap().contains(".claude/"), "{out}");
}

#[test]
fn a_path_the_task_already_holds_in_another_case_is_denied_as_held() {
    let (_dir, root) = flow(&[row(1, &[], &["src/Bar.ts"])], &[1]);

    let out = stdout_json(&add_paths(&root, 1, &["src/bar.ts"]).success());

    let p1 = item(&out, "p1");
    assert_eq!(p1["ruling"], "denied", "{out}");
    assert_eq!(p1["reason"], "already held by this task", "{out}");
}

#[test]
fn an_ordinary_path_stays_open_and_a_later_request_for_it_names_the_grant() {
    let (_dir, root) = flow(
        &[row(1, &[], &["src/one.ts"]), row(2, &[], &["src/two.ts"])],
        &[1, 2],
    );

    let out = stdout_json(&add_paths(&root, 1, &["src/new.ts"]).success());
    assert_eq!(out["status"], "open", "{out}");
    assert_eq!(item(&out, "p1")["ruling"], "open", "{out}");
    let id = out["id"].as_str().unwrap().to_string();

    let ruled = stdout_json(&rule(&root, &id, &[grant("p1", "no other row edits it")]).success());
    assert_eq!(ruled["status"], "ruled", "{ruled}");

    let rows = list(&root);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["paths"][0]["ruling"], "granted", "{rows:?}");
    assert_eq!(rows[0]["paths"][0]["by"], "orchestrator", "{rows:?}");

    let later = stdout_json(&add_paths(&root, 2, &["src/new.ts"]).success());
    let p1 = item(&later, "p1");
    assert_eq!(p1["ruling"], "denied", "{later}");
    assert!(p1["reason"].as_str().unwrap().contains(&id), "{later}");
}

#[test]
fn rule_refuses_a_grant_once_another_row_holds_the_path() {
    let (_dir, root) = flow(
        &[row(1, &[], &["src/one.ts"]), row(3, &[], &["src/three.ts"])],
        &[1, 3],
    );
    let out = stdout_json(&add_paths(&root, 1, &["src/late.ts"]).success());
    let id = out["id"].as_str().unwrap().to_string();

    write_tasks_store(
        &flow_dir(&root).join("tasks.toml"),
        &tasks_toml(&[
            row(1, &[], &["src/one.ts"]),
            row(3, &[], &["src/three.ts", "src/late.ts"]),
        ]),
    );
    let refused = rule(&root, &id, &[grant("p1", "looked free")]).failure();

    let text = stderr(&refused);
    assert!(text.contains("cannot grant"), "{text}");
    assert!(text.contains("task 3"), "{text}");
    assert_eq!(list(&root)[0]["status"], "open");
}

#[test]
fn rule_refuses_an_item_that_is_already_ruled() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    let out =
        stdout_json(&add_paths(&root, 1, &[".claude/forbidden.json", "src/new.ts"]).success());
    assert_eq!(out["status"], "open", "{out}");
    let id = out["id"].as_str().unwrap().to_string();

    let refused = rule(&root, &id, &[grant("p1", "try anyway")]).failure();

    let text = stderr(&refused);
    assert!(text.contains("already ruled"), "{text}");
}

#[test]
fn a_partial_rule_leaves_the_request_open_and_rules_a_change_item_by_index() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    let out = stdout_json(
        &add(
            &root,
            1,
            &json!({
                "paths": [{ "path": "src/new.ts", "why": "w" }],
                "changes": [{ "field": "means", "what": "w", "evidence": "e" }],
            }),
        )
        .success(),
    );
    assert_eq!(out["status"], "open", "{out}");
    let c1 = item(&out, "c1");
    assert_eq!(c1["ruling"], "open", "{out}");
    assert_eq!(c1["by"], "", "{out}");
    let id = out["id"].as_str().unwrap().to_string();

    let partial = stdout_json(
        &rule(
            &root,
            &id,
            &[json!({ "item": "c1", "ruling": "denied", "reason": "r" })],
        )
        .success(),
    );
    assert_eq!(partial["status"], "open", "{partial}");
    let rows = list(&root);
    assert_eq!(rows[0]["ruled_at"], "", "{rows:?}");
    assert_eq!(rows[0]["changes"][0]["ruling"], "denied", "{rows:?}");
    assert_eq!(rows[0]["changes"][0]["by"], "orchestrator", "{rows:?}");
    assert_eq!(rows[0]["paths"][0]["ruling"], "open", "{rows:?}");

    let missing = rule(&root, &id, &[grant("p2", "no such item")]).failure();
    assert!(stderr(&missing).contains("has no item"), "{missing:?}");

    let done = stdout_json(&rule(&root, &id, &[grant("p1", "free")]).success());
    assert_eq!(done["status"], "ruled", "{done}");
    assert_ne!(list(&root)[0]["ruled_at"], "");
}

#[test]
fn rule_refuses_a_request_that_is_no_longer_open() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    let out = stdout_json(&add_paths(&root, 1, &["src/new.ts"]).success());
    let id = out["id"].as_str().unwrap().to_string();
    rule(&root, &id, &[grant("p1", "free")]).success();

    let refused = rule(&root, &id, &[grant("p1", "again")]).failure();

    assert!(
        stderr(&refused).contains("only an open request"),
        "{refused:?}"
    );
}

#[test]
fn applied_refuses_an_open_request_and_marks_a_ruled_one() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    let out = stdout_json(&add_paths(&root, 1, &["src/new.ts"]).success());
    let id = out["id"].as_str().unwrap().to_string();
    let applied = |root: &Path| {
        cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "request", "applied", &id, "--slug", SLUG])
            .assert()
    };

    let refused = applied(&root).failure();
    assert!(stderr(&refused).contains("still open"), "{refused:?}");
    assert_eq!(list(&root)[0]["applied"], false);

    rule(&root, &id, &[grant("p1", "free")]).success();
    let done = stdout_json(&applied(&root).success());

    assert_eq!(done["ids"], json!([id]), "{done}");
    assert_eq!(list(&root)[0]["applied"], true);
}

#[test]
fn a_second_request_from_the_same_task_in_a_run_is_refused() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    add_paths(&root, 1, &["src/a.ts"]).success();

    let refused = add_paths(&root, 1, &["src/b.ts"]).failure();

    let text = stderr(&refused);
    assert!(text.contains("already posted"), "{text}");
    assert_eq!(list(&root).len(), 1);
}

#[test]
fn a_task_may_post_again_in_a_later_run() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    add_paths(&root, 1, &["src/a.ts"]).success();
    cli(&root)
        .args(["plan", "run", "finish", "--slug", SLUG])
        .args(["--step", &format!("implement:{MILESTONE}")])
        .args(["--run-id", RUN_ID])
        .assert()
        .success();
    cli(&root)
        .args(["plan", "run", "start", "--slug", SLUG])
        .args(["--step", &format!("implement:{MILESTONE}")])
        .args(["--run-id", "wf_2"])
        .args(["--tasks", "1"])
        .assert()
        .success();

    add_paths(&root, 1, &["src/b.ts"]).success();

    let rows = list(&root);
    assert_eq!(rows.len(), 2, "{rows:?}");
    let runs: Vec<&str> = rows.iter().map(|r| r["run_id"].as_str().unwrap()).collect();
    assert!(runs.contains(&"wf_1") && runs.contains(&"wf_2"), "{rows:?}");
    assert!(rows.iter().all(|r| r["milestone"] == MILESTONE), "{rows:?}");
}

#[test]
fn a_request_from_a_task_no_open_run_lists_is_refused() {
    let (_dir, root) = flow(
        &[row(1, &[], &["src/one.ts"]), row(2, &[], &["src/two.ts"])],
        &[1],
    );

    let refused = add_paths(&root, 2, &["src/new.ts"]).failure();

    let text = stderr(&refused);
    assert!(text.contains("no open"), "{text}");
    assert!(list(&root).is_empty());
}

#[test]
fn an_unknown_key_in_the_payload_a_path_item_or_a_change_item_is_refused_naming_it() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    let path = json!({ "path": "src/a.ts", "why": "w" });
    let change = json!({ "field": "means", "what": "w", "evidence": "e" });

    let cases = [
        (json!({ "paths": [path.clone()], "extra": 1 }), "extra"),
        (
            json!({ "paths": [{ "path": "src/a.ts", "why": "w", "stray": 1 }] }),
            "stray",
        ),
        (
            json!({ "changes": [{ "field": "means", "what": "w", "evidence": "e", "odd": 1 }] }),
            "odd",
        ),
    ];
    for (payload, key) in cases {
        let refused = add(&root, 1, &payload).failure();
        let text = stderr(&refused);
        assert!(text.contains(key), "{key}: {text}");
    }
    // The same items without the stray key are accepted.
    add(&root, 1, &json!({ "paths": [path], "changes": [change] })).success();
}

#[test]
fn the_store_reads_schema_version_5_after_the_first_request() {
    let (_dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    assert!(
        !plan_text(&root).contains("schema_version = 5"),
        "{}",
        plan_text(&root)
    );

    add_paths(&root, 1, &["src/new.ts"]).success();

    assert!(
        plan_text(&root).contains("schema_version = 5"),
        "{}",
        plan_text(&root)
    );
}

/// A flow whose task 1 holds a runnable accept entry 0 and an entry 1 judged on
/// captures.
fn accept_flow() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = flow(&[row(1, &[], &["src/one.ts"])], &[1]);
    let store = flow_dir(&root).join("tasks.toml");
    let text = fs::read_to_string(&store).unwrap()
        + r#"
[[specs]]
ref = "row-1"
outcome = "It works."

[[specs.accept]]
behaviour = "it runs"
check = "sh old.sh"
kind = "forward"
writes_build = false

[[specs.accept]]
behaviour = "it looks right"
check = ""
kind = "forward"
run_by = "look"
states = ["list-full"]
"#;
    write_tasks_store(&store, &text);
    (dir, root)
}

fn accept_change(extra: Value) -> Value {
    let mut change = json!({ "field": "accept", "what": "w", "evidence": "e" });
    let fields = change.as_object_mut().unwrap();
    fields.extend(extra.as_object().unwrap().clone());
    change
}

#[test]
fn a_change_whose_accept_entry_does_not_fit_is_refused_by_name() {
    let (_dir, root) = accept_flow();
    let on_means = json!({ "field": "means", "accept": 0 });
    let check_on_means = json!({ "field": "means", "check": "sh new.sh" });
    let cases: [(Vec<Value>, &str); 9] = [
        (vec![json!({ "accept": 2 })], "no accept entry 2"),
        (vec![json!({ "accept": -1 })], "`accept` must be"),
        (vec![json!({ "accept": "0" })], "`accept` must be"),
        (
            vec![json!({ "check": "sh new.sh" })],
            "`check` needs `accept`",
        ),
        (
            vec![json!({ "accept": 0, "check": " " })],
            "`check` must be",
        ),
        (
            vec![json!({ "accept": 1, "check": "sh new.sh" })],
            "takes no `check`",
        ),
        (vec![on_means], "`accept` is allowed only"),
        (vec![check_on_means], "`check` is allowed only"),
        (
            vec![
                json!({ "accept": 0 }),
                json!({ "accept": 0, "check": "sh new.sh" }),
            ],
            "accept entry 0 is named twice",
        ),
    ];
    for (items, expected) in cases {
        let changes: Vec<Value> = items.into_iter().map(accept_change).collect();
        let refused = add(&root, 1, &json!({ "changes": changes })).failure();
        let text = stderr(&refused);
        assert!(text.contains(expected), "{expected}: {text}");
        assert!(text.contains("validation"), "{expected}: {text}");
    }
    assert!(list(&root).is_empty(), "a refusal costs no request");
}

#[test]
fn an_accept_entry_change_raises_the_schema_version_and_a_plain_one_keeps_it() {
    let (_dir, root) = accept_flow();
    let plain = accept_change(json!({}));
    add(&root, 1, &json!({ "changes": [plain] })).success();
    assert!(plan_text(&root).contains("schema_version = 5"));
    let change = list(&root)[0]["changes"][0].clone();
    assert!(change.get("accept").is_none() && change.get("check").is_none());

    for extra in [
        json!({ "accept": 0 }),
        json!({ "accept": 0, "check": "sh new.sh" }),
    ] {
        let (_dir, root) = accept_flow();
        let named = accept_change(extra.clone());
        add(&root, 1, &json!({ "changes": [named] })).success();
        assert!(
            plan_text(&root).contains("schema_version = 15"),
            "{}",
            plan_text(&root)
        );
        let change = list(&root)[0]["changes"][0].clone();
        assert_eq!(change["accept"], json!(0), "{change}");
        assert_eq!(change.get("check"), extra.get("check"), "{change}");
    }
}

const CAPTURE: &str = ".claude/ui-capture.toml";
const CAPTURE_TEXT: &str = "[capture]\ncommand = \"bun run capture\"\n";

fn ui_row() -> Row {
    Row {
        detail: "Declare the capture command in `.claude/ui-capture.toml`, beside \
                 .claude/a.toml, .claude/b.toml and .claude/ledger.toml.",
        ..row(1, &[], &["src/one.ts"])
    }
}

/// Stages `text` at `name` in the flow's run directory and returns its
/// repo-relative path.
fn stage(root: &Path, name: &str, text: &str) -> String {
    let dir = common::implement_runs_dir(root, SLUG);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(name), text).unwrap();
    format!("{}/{SLUG}/{name}", tomlctl::layout::IMPLEMENT_RUNS_DIR)
}

fn add_writes(root: &Path, task: u32, writes: &[(&str, &str)]) -> assert_cmd::assert::Assert {
    let items: Vec<Value> = writes
        .iter()
        .map(|(path, from)| json!({ "path": path, "from": from }))
        .collect();
    add(root, task, &json!({ "writes": items }))
}

#[test]
fn writes_a_staged_file_the_task_names_is_left_open_for_the_orchestrator() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "ui-capture.toml", CAPTURE_TEXT);

    let out = stdout_json(&add_writes(&root, 1, &[(CAPTURE, &from)]).success());

    assert_eq!(out["status"], "open", "{out}");
    let w1 = item(&out, "w1");
    assert_eq!(w1["ruling"], "open", "{out}");
    assert_eq!(w1["by"], "", "{out}");
    let rows = list(&root);
    assert_eq!(rows[0]["writes"][0]["path"], CAPTURE, "{rows:?}");
    assert_eq!(rows[0]["writes"][0]["from"], from.as_str(), "{rows:?}");
    assert!(!root.join(CAPTURE).exists(), "add copies nothing");
}

#[test]
fn writes_a_path_in_the_tasks_own_files_counts_as_named() {
    let (_dir, root) = flow(
        &[row(1, &[], &["src/one.ts", ".claude/review-lenses"])],
        &[1],
    );
    let from = stage(&root, "config.toml", "x = 1\n");

    let out = stdout_json(
        &add_writes(&root, 1, &[(".claude/review-lenses/config.toml", &from)]).success(),
    );

    assert_eq!(item(&out, "w1")["ruling"], "open", "{out}");
}

#[test]
fn writes_are_denied_by_tomlctl_for_each_rule() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "staged.toml", "x = 1\n");
    fs::write(root.join(".claude").join("ledger.toml"), "").unwrap();
    fs::write(root.join(".claude").join("ledger.toml.sha256"), "").unwrap();
    fs::create_dir_all(root.join("elsewhere")).unwrap();
    fs::write(root.join("elsewhere").join("x.toml"), "x = 1\n").unwrap();
    let missing = format!(
        "{}/{SLUG}/missing.toml",
        tomlctl::layout::IMPLEMENT_RUNS_DIR
    );

    let cases: [(&str, &str, &str); 12] = [
        (".claude/../escape.toml", &from, "`..`"),
        ("/etc/hosts", &from, "absolute"),
        ("src/one.ts", &from, "not a file under `.claude/`"),
        (
            ".claude/flows/request-flow/plan.toml",
            &from,
            "only tomlctl",
        ),
        (".claude/backlog.toml", &from, "only tomlctl"),
        (".claude/inputs.toml", &from, "only tomlctl"),
        (".claude/active-flow.toml", &from, "only tomlctl"),
        (".claude/ledger.toml", &from, "only tomlctl"),
        (".claude/Settings.json", &from, "settings file"),
        (".claude/other.toml", &from, "named neither"),
        (".claude/a.toml", "elsewhere/x.toml", "not a file under"),
        (".claude/b.toml", &missing, "does not exist"),
    ];
    let writes: Vec<(&str, &str)> = cases.iter().map(|(p, f, _)| (*p, *f)).collect();
    let out = stdout_json(&add_writes(&root, 1, &writes).success());

    assert_eq!(out["status"], "ruled", "{out}");
    for (index, (path, _, reason)) in cases.iter().enumerate() {
        let entry = item(&out, &format!("w{}", index + 1));
        assert_eq!(entry["ruling"], "denied", "{path}: {out}");
        assert_eq!(entry["by"], "tomlctl", "{path}: {out}");
        let text = entry["reason"].as_str().unwrap();
        assert!(text.contains(reason), "{path}: {text}");
    }
    assert!(!root.join(".claude").join("other.toml").exists());
}

#[test]
fn writes_the_settings_local_file_is_denied() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "s.json", "{}");

    let out =
        stdout_json(&add_writes(&root, 1, &[(".claude/settings.local.json", &from)]).success());

    let w1 = item(&out, "w1");
    assert_eq!(w1["ruling"], "denied", "{out}");
    assert!(w1["reason"].as_str().unwrap().contains("settings"), "{out}");
}

#[test]
fn writes_a_grant_copies_the_staged_file_and_reports_the_copy() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "ui-capture.toml", CAPTURE_TEXT);
    let out = stdout_json(&add_writes(&root, 1, &[(CAPTURE, &from)]).success());
    let id = out["id"].as_str().unwrap().to_string();

    let ruled = stdout_json(&rule(&root, &id, &[grant("w1", "the task declares it")]).success());

    assert_eq!(ruled["status"], "ruled", "{ruled}");
    assert_eq!(item(&ruled, "w1")["by"], "orchestrator", "{ruled}");
    assert_eq!(
        ruled["copied"],
        json!([{ "item": "w1", "from": from, "path": CAPTURE }]),
        "{ruled}"
    );
    assert_eq!(
        fs::read_to_string(root.join(CAPTURE)).unwrap(),
        CAPTURE_TEXT
    );
    assert_eq!(list(&root)[0]["writes"][0]["ruling"], "granted");
}

#[test]
fn writes_a_denial_copies_nothing() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "ui-capture.toml", CAPTURE_TEXT);
    let out = stdout_json(&add_writes(&root, 1, &[(CAPTURE, &from)]).success());
    let id = out["id"].as_str().unwrap().to_string();

    let ruled = stdout_json(
        &rule(
            &root,
            &id,
            &[json!({ "item": "w1", "ruling": "denied", "reason": "not now" })],
        )
        .success(),
    );

    assert_eq!(ruled["copied"], json!([]), "{ruled}");
    assert!(!root.join(CAPTURE).exists());
    assert_eq!(list(&root)[0]["writes"][0]["ruling"], "denied");
}

#[test]
fn writes_a_grant_is_refused_once_the_staged_file_is_gone() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "ui-capture.toml", CAPTURE_TEXT);
    let out = stdout_json(&add_writes(&root, 1, &[(CAPTURE, &from)]).success());
    let id = out["id"].as_str().unwrap().to_string();
    fs::remove_file(root.join(&from)).unwrap();

    let refused = rule(&root, &id, &[grant("w1", "looked fine")]).failure();

    let text = stderr(&refused);
    assert!(text.contains("cannot grant"), "{text}");
    assert!(!root.join(CAPTURE).exists());
    assert_eq!(list(&root)[0]["writes"][0]["ruling"], "open");
}

const DECLARED_CONFIGS: [&str; 3] = [
    ".claude/ui-capture.toml",
    ".claude/generated.toml",
    ".claude/gates.toml",
];

fn config_row() -> Row {
    Row {
        detail: "Declare `.claude/ui-capture.toml`, `.claude/generated.toml` and \
                 `.claude/gates.toml`.",
        ..row(1, &[], &["src/one.ts"])
    }
}

/// The `<hex>  <basename>\n` text a sidecar over `bytes` at `path` holds.
fn sidecar_text(path: &str, bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let hex: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let name = Path::new(path).file_name().unwrap().to_string_lossy();
    format!("{hex}  {name}\n")
}

#[test]
fn writes_declared_config_with_a_sidecar_is_granted_and_its_sidecar_refreshed() {
    let (_dir, root) = flow(&[config_row()], &[1]);
    let mut writes = Vec::new();
    for (n, path) in DECLARED_CONFIGS.iter().enumerate() {
        fs::write(root.join(path), "old = 1\n").unwrap();
        fs::write(root.join(format!("{path}.sha256")), "stale  x\n").unwrap();
        writes.push((*path, stage(&root, &format!("c{n}.toml"), CAPTURE_TEXT)));
    }
    let pairs: Vec<(&str, &str)> = writes.iter().map(|(p, f)| (*p, f.as_str())).collect();
    let out = stdout_json(&add_writes(&root, 1, &pairs).success());
    for n in 1..=3 {
        assert_eq!(item(&out, &format!("w{n}"))["ruling"], "open", "{out}");
    }
    let id = out["id"].as_str().unwrap().to_string();

    let rows: Vec<Value> = (1..=3)
        .map(|n| grant(&format!("w{n}"), "the task declares it"))
        .collect();
    let ruled = stdout_json(&rule(&root, &id, &rows).success());

    assert_eq!(ruled["status"], "ruled", "{ruled}");
    for path in DECLARED_CONFIGS {
        assert_eq!(fs::read_to_string(root.join(path)).unwrap(), CAPTURE_TEXT);
        assert_eq!(
            fs::read_to_string(root.join(format!("{path}.sha256"))).unwrap(),
            sidecar_text(path, CAPTURE_TEXT.as_bytes()),
            "{path}"
        );
    }
}

#[test]
fn writes_declared_config_without_a_sidecar_gains_none() {
    let (_dir, root) = flow(&[config_row()], &[1]);
    let from = stage(&root, "gates.toml", CAPTURE_TEXT);
    let out = stdout_json(&add_writes(&root, 1, &[(".claude/gates.toml", &from)]).success());
    let id = out["id"].as_str().unwrap().to_string();

    rule(&root, &id, &[grant("w1", "the task declares it")]).success();

    assert_eq!(
        fs::read_to_string(root.join(".claude/gates.toml")).unwrap(),
        CAPTURE_TEXT
    );
    assert!(!root.join(".claude/gates.toml.sha256").exists());
}

#[test]
fn writes_declared_config_leaves_every_other_sidecar_carrying_target_refused() {
    let (_dir, root) = flow(&[config_row()], &[1]);
    let from = stage(&root, "staged.toml", "x = 1\n");
    let ledger = ".claude/review/scope.toml";
    fs::create_dir_all(root.join(".claude/review")).unwrap();
    fs::write(root.join(ledger), "").unwrap();
    fs::write(root.join(format!("{ledger}.sha256")), "").unwrap();
    fs::write(root.join(".claude/gates.toml"), "").unwrap();
    fs::write(root.join(".claude/gates.toml.sha256"), "").unwrap();

    let cases: [&str; 4] = [
        ledger,
        ".claude/gates.toml.sha256",
        ".claude/flows/request-flow/tasks.toml",
        ".claude/backlog.toml",
    ];
    let writes: Vec<(&str, &str)> = cases.iter().map(|p| (*p, from.as_str())).collect();
    let out = stdout_json(&add_writes(&root, 1, &writes).success());

    assert_eq!(out["status"], "ruled", "{out}");
    for (index, path) in cases.iter().enumerate() {
        let entry = item(&out, &format!("w{}", index + 1));
        assert_eq!(entry["ruling"], "denied", "{path}: {out}");
        let text = entry["reason"].as_str().unwrap();
        assert!(text.contains("only tomlctl"), "{path}: {text}");
    }
    assert_eq!(fs::read_to_string(root.join(ledger)).unwrap(), "");
}

#[test]
fn writes_the_store_reads_schema_version_8_after_a_writes_item() {
    let (_dir, root) = flow(&[ui_row()], &[1]);
    let from = stage(&root, "ui-capture.toml", CAPTURE_TEXT);

    add_writes(&root, 1, &[(CAPTURE, &from)]).success();

    assert!(
        plan_text(&root).contains("schema_version = 8"),
        "{}",
        plan_text(&root)
    );
}
