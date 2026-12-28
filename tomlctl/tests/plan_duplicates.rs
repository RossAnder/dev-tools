//! Black-box coverage for `plan run duplicates`: a note's `toml duplicates`
//! block joined with the outcomes given, stored as one `[[duplicates]]` row; and
//! for `plan duplicates`, which prints the figures and folders those rows give.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, TASKS_SLUG, cli, empty_commit, flow_review_store_path, git_available,
    git_command, parse_json_error_envelope, sandbox, seed_tasks, stdout_json, tasks_store,
};

const NOTE: &str = "docs/flows/fixture-tasks-flow/notes/run/duplicates-A.md";

/// Four duplicates, behind a fence that only quotes a block.
const FOUR: &str = r#"Verdict: four

````markdown
```toml duplicates
[[duplicate]]
what = "quoted, never read"
```
````

```toml duplicates
[[duplicate]]
what = "parsing an ISO date"
copies = ["src/a.rs:40", "src/b.rs:112"]
home = "src/dates.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "the retry rule"
copies = ["src/a.rs:9", "src/c.rs:3"]
class = "rule-twice"
shipped = true
older = false

[[duplicate]]
what = "a fixture"
copies = ["tests/a.rs:9", "tests/c.rs:3"]
home = ""
class = "other"
shipped = false
older = false

[[duplicate]]
what = "joining paths"
copies = ["src/d.rs:1", "src/paths.rs:7"]
home = "src/paths.rs"
class = "passed-over"
shipped = true
older = true
```
"#;

fn flow() -> (tempfile::TempDir, PathBuf) {
    let (dir, root) = sandbox();
    seed_tasks(&root, &tasks_store(&["A", "B"], &[(1, "A"), (2, "A")]));
    fs::write(plan_path(&root), "schema_version = 2\n").unwrap();
    write_note(&root, FOUR);
    (dir, root)
}

fn plan_path(root: &Path) -> PathBuf {
    common::flow_dir(root, TASKS_SLUG).join("plan.toml")
}

fn plan_text(root: &Path) -> String {
    fs::read_to_string(plan_path(root)).unwrap()
}

fn stored(root: &Path) -> Vec<toml::Value> {
    let doc: toml::Value = toml::from_str(&plan_text(root)).expect("the store parses");
    doc.get("duplicates")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn write_note(root: &Path, text: &str) {
    let path = root.join(NOTE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn outcomes() -> Vec<Value> {
    vec![
        json!({ "n": 1, "outcome": "fixed", "tasks": [1, 2] }),
        json!({ "n": 2, "outcome": "deferred", "item": "B-1a2b3c4d" }),
        json!({ "n": 3, "outcome": "dropped", "why": "the two tests differ" }),
        json!({ "n": 4, "outcome": "left", "why": "goes with milestone B" }),
    ]
}

fn duplicates(root: &Path, flags: &[&str], rows: Option<&[Value]>) -> assert_cmd::assert::Assert {
    let mut command = cli(root);
    command
        .args(["--error-format", "json"])
        .args(["plan", "run", "duplicates", "--slug", TASKS_SLUG])
        .args(["--milestone", "A"])
        .args(flags);
    if let Some(rows) = rows {
        let lines: Vec<String> = rows.iter().map(Value::to_string).collect();
        command
            .args(["--ndjson", "-"])
            .write_stdin(lines.join("\n"));
    }
    command.assert()
}

const CHECK: [&str; 4] = ["--source", "check", "--note", NOTE];

/// Refused with every one of `needles` in the message, and nothing stored.
fn refused(root: &Path, flags: &[&str], rows: Option<&[Value]>, needles: &[&str]) {
    let before = plan_text(root);
    let assert = duplicates(root, flags, rows).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    for needle in needles {
        assert!(message.contains(needle), "`{needle}` not in: {message}");
    }
    assert_eq!(plan_text(root), before);
}

#[test]
fn record_stores_every_duplicate_with_its_outcome() {
    let (_dir, root) = flow();
    let mut rows = outcomes();
    rows.reverse();
    let out = stdout_json(&duplicates(&root, &CHECK, Some(&rows)).success());
    assert_eq!(
        out,
        json!({
            "ok": true, "milestone": "A", "source": "check",
            "found": 4, "fixed": 1, "deferred": 1, "dropped": 1, "left": 1,
        })
    );

    let stored = stored(&root);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["milestone"].as_str(), Some("A"));
    assert_eq!(stored[0]["source"].as_str(), Some("check"));
    assert_eq!(stored[0]["folder"].as_str(), Some(""));
    assert_eq!(stored[0]["note"].as_str(), Some(NOTE));
    assert!(stored[0]["at"].as_datetime().is_some());
    let found = serde_json::to_value(&stored[0]["found"]).unwrap();
    assert_eq!(
        found[0],
        json!({
            "what": "parsing an ISO date",
            "copies": ["src/a.rs:40", "src/b.rs:112"],
            "home": "src/dates.rs",
            "class": "differs",
            "shipped": true,
            "older": true,
            "outcome": "fixed",
            "tasks": [1, 2],
            "item": "",
            "why": "",
        })
    );
    assert_eq!(found[1]["item"], json!("B-1a2b3c4d"));
    assert_eq!(found[2]["shipped"], json!(false));
    assert_eq!(found[2]["why"], json!("the two tests differ"));
    assert_eq!(found[3]["outcome"], json!("left"));
}

#[test]
fn record_refuses_a_missing_or_doubled_outcome() {
    let (_dir, root) = flow();
    refused(
        &root,
        &CHECK,
        Some(&outcomes()[..3]),
        &["duplicate 4 has no outcome"],
    );
    refused(&root, &CHECK, None, &["duplicate 1 has", "duplicate 4 has"]);

    let mut rows = outcomes();
    rows[3]["n"] = json!(1);
    rows.push(json!({ "n": 5, "outcome": "dropped", "why": "no such place" }));
    refused(
        &root,
        &CHECK,
        Some(&rows),
        &[
            "line 4: duplicate 1 already has an outcome",
            "line 5: `n` is `5`",
            "duplicate 4 has no outcome",
        ],
    );
}

#[test]
fn record_refuses_every_faulty_outcome_at_once() {
    let (_dir, root) = flow();
    let rows = [
        json!({ "n": 1, "outcome": "fixed" }),
        json!({ "n": 2, "outcome": "deferred", "item": " " }),
        json!({ "n": 3, "outcome": "dropped" }),
        json!({ "n": 4, "outcome": "left" }),
    ];
    refused(
        &root,
        &CHECK,
        Some(&rows),
        &[
            "line 1: `fixed` needs `tasks`",
            "line 2: `deferred` needs `item`",
            "line 3: `dropped` needs `why`",
            "line 4: `left` needs `why`",
        ],
    );

    let mut rows = outcomes();
    rows[0]["tasks"] = json!([1, 77]);
    rows[1]["outcome"] = json!("postponed");
    rows[2]["reason"] = json!("a key it does not take");
    refused(
        &root,
        &CHECK,
        Some(&rows),
        &[
            "the task store has no task 77",
            "fixed, deferred, dropped, left",
            "unknown key `reason`",
        ],
    );
}

#[test]
fn record_refuses_a_faulty_block_entry() {
    let (_dir, root) = flow();
    write_note(
        &root,
        &FOUR
            .replace("class = \"differs\"", "class = \"minor\"")
            .replace("shipped = false\n", ""),
    );
    refused(
        &root,
        &CHECK,
        Some(&outcomes()),
        &[
            "duplicate 1 in the note: its `class` is `minor`",
            "duplicate 3 in the note: its `shipped`",
        ],
    );

    write_note(
        &root,
        &FOUR
            .replace("copies = [\"src/a.rs:40\", \"src/b.rs:112\"]\n", "")
            .replace("[\"src/a.rs:9\", \"src/c.rs:3\"]", "[]")
            .replace("[\"tests/a.rs:9\", \"tests/c.rs:3\"]", "\"tests/a.rs:9\""),
    );
    refused(
        &root,
        &CHECK,
        Some(&outcomes()),
        &[
            "duplicate 1 in the note: it has no `copies`",
            "duplicate 2 in the note: it has no `copies`",
            "duplicate 3 in the note: `copies` is not an array of strings",
        ],
    );
}

#[test]
fn record_names_every_fault_of_one_entry_and_of_one_row() {
    let (_dir, root) = flow();
    write_note(
        &root,
        &FOUR.replacen(
            "class = \"differs\"\nshipped = true\n",
            "class = \"minor\"\nsize = 3\nowner = \"src/dates.rs\"\n",
            1,
        ),
    );
    let mut rows = outcomes();
    rows[0] = json!({
        "n": 1, "outcome": "fixed", "tasks": [77], "reason": "no such key", "by": "no such key",
    });
    rows[3] = json!({ "n": 9, "outcome": "left" });
    refused(
        &root,
        &CHECK,
        Some(&rows),
        &[
            "duplicate 1 in the note: its `shipped` must be true or false",
            "duplicate 1 in the note: its `class` is `minor`",
            "unknown key `duplicate.size`",
            "unknown key `duplicate.owner`",
            "line 1: unknown keys `reason`, `by`",
            "line 1: the task store has no task 77",
            "line 4: `n` is `9`",
            "line 4: `left` needs `why`",
            "duplicate 4 has no outcome",
        ],
    );
}

#[test]
fn record_takes_a_folder_with_a_survey_alone() {
    let (_dir, root) = flow();
    let rows = outcomes();
    let survey = ["--source", "survey", "--note", NOTE];
    refused(&root, &survey, Some(&rows), &["needs `--folder`"]);
    let foldered = [&CHECK[..], &["--folder", "src"]].concat();
    refused(&root, &foldered, Some(&rows), &["--source survey"]);
    let unknown = ["--source", "look", "--note", NOTE];
    refused(&root, &unknown, Some(&rows), &["check, survey"]);
}

#[test]
fn record_again_replaces_the_row_of_the_same_check() {
    let (_dir, root) = flow();
    duplicates(&root, &CHECK, Some(&outcomes())).success();
    let mut rows = outcomes();
    rows[3] = json!({ "n": 4, "outcome": "fixed", "tasks": [2] });
    duplicates(&root, &CHECK, Some(&rows)).success();
    let once = stored(&root);
    assert_eq!(once.len(), 1);
    assert_eq!(once[0]["found"][3]["outcome"].as_str(), Some("fixed"));

    for folder in [
        "src/forms",
        "./src//forms/",
        "src/./forms",
        "src/import",
        "./",
        ".",
    ] {
        let survey = ["--source", "survey", "--folder", folder, "--note", NOTE];
        duplicates(&root, &survey, Some(&rows)).success();
    }
    let folders: Vec<String> = stored(&root)
        .iter()
        .map(|row| row["folder"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(folders, ["", "src/forms", "src/import", "."]);
}

#[test]
fn record_refuses_a_folder_outside_the_repository() {
    let (_dir, root) = flow();
    let absolute = root.join("src/forms");
    for (folder, reason) in [
        (absolute.to_str().unwrap(), "is absolute"),
        ("/", "is absolute"),
        ("../x", "has a `..` segment"),
    ] {
        let survey = ["--source", "survey", "--folder", folder, "--note", NOTE];
        refused(&root, &survey, Some(&outcomes()), &[folder, reason]);
    }
}

#[test]
fn record_reads_no_note_from_outside_the_flow() {
    let (_dir, root) = flow();
    fs::write(root.join("docs/elsewhere.md"), FOUR).unwrap();
    for note in [
        "docs/elsewhere.md",
        "docs/flows/fixture-tasks-flow/../../elsewhere.md",
    ] {
        let flags = ["--source", "check", "--note", note];
        refused(&root, &flags, Some(&outcomes()), &["resolves outside"]);
    }
}

#[test]
fn empty_block_is_stored_as_a_check_that_found_none() {
    let (_dir, root) = flow();
    write_note(&root, "Verdict: none\n\n```toml duplicates\n```\n");
    let out = stdout_json(&duplicates(&root, &CHECK, None).success());
    assert_eq!(out["found"], json!(0));
    let stored = stored(&root);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0]["found"].as_array().unwrap().len(), 0);
}

#[test]
fn no_block_in_the_note_is_refused() {
    let (_dir, root) = flow();
    write_note(&root, "Verdict: none\n\nNo duplicates were found.\n");
    refused(&root, &CHECK, None, &["no `toml duplicates` block"]);
}

#[test]
fn a_block_with_another_array_is_refused() {
    let (_dir, root) = flow();
    write_note(&root, &FOUR.replace("[[duplicate]]", "[[duplicates]]"));
    // No outcomes: were the array overlooked, this would store a check that
    // found none.
    refused(&root, &CHECK, None, &["unknown key `duplicates`"]);
}

#[test]
fn stamp_rises_only_for_a_store_holding_duplicates() {
    let (_dir, root) = flow();
    let version = |root: &Path| {
        let doc: toml::Value = toml::from_str(&plan_text(root)).unwrap();
        doc["schema_version"].as_integer().unwrap()
    };
    cli(&root)
        .args(["plan", "run", "skip", "--slug", TASKS_SLUG])
        .args(["--step", "review", "--reason", "low risk"])
        .assert()
        .success();
    assert_eq!(version(&root), 2);
    assert!(stored(&root).is_empty());

    duplicates(&root, &CHECK, Some(&outcomes())).success();
    assert_eq!(version(&root), 13);
}

/// [`FOUR`] with `own` added after `older`: false on the two older copies, true
/// on one shipped duplicate and on the one in tests.
fn four_with_own() -> String {
    FOUR.replace("older = true", "older = true\nown = false")
        .replace("older = false", "older = false\nown = true")
}

#[test]
fn own_copies_in_shipped_code_are_counted() {
    let (_dir, root) = flow();
    write_note(&root, &four_with_own());
    duplicates(&root, &CHECK, Some(&outcomes())).success();
    let found = serde_json::to_value(&stored(&root)[0]["found"]).unwrap();
    assert_eq!(found[0]["own"], json!(false));
    assert_eq!(found[1]["own"], json!(true));

    let text = lines(&root, &["--milestone", "A"]);
    assert!(
        text.starts_with("Milestone A: 4 found, 1 its own in shipped code, 1 fixed,"),
        "{text}"
    );
    assert_eq!(
        digest(&root)["milestones"][0]["duplicates"]["own"],
        json!(1)
    );

    write_note(&root, &four_with_own().replace("own = false\n", ""));
    duplicates(&root, &CHECK, Some(&outcomes())).success();
    let found = serde_json::to_value(&stored(&root)[0]["found"]).unwrap();
    assert_eq!(found[0].get("own"), None);
    let text = lines(&root, &["--milestone", "A"]);
    assert!(text.starts_with("Milestone A: 4 found, 1 fixed,"), "{text}");
    let counted = digest(&root)["milestones"][0]["duplicates"].clone();
    assert_eq!(counted.get("own"), None, "{counted}");

    write_note(
        &root,
        &four_with_own().replace("own = true", "own = \"yes\""),
    );
    refused(
        &root,
        &CHECK,
        Some(&outcomes()),
        &["its `own` must be true or false"],
    );
}

#[test]
fn own_key_alone_raises_the_stamp() {
    let (_dir, root) = flow();
    let version = |root: &Path| {
        let doc: toml::Value = toml::from_str(&plan_text(root)).unwrap();
        doc["schema_version"].as_integer().unwrap()
    };
    write_note(&root, &four_with_own());
    duplicates(&root, &CHECK, Some(&outcomes())).success();
    assert_eq!(version(&root), 16);

    write_note(&root, FOUR);
    duplicates(&root, &CHECK, Some(&outcomes())).success();
    assert_eq!(version(&root), 13);
}

/// An approved plan holding `extra`.
fn write_plan(root: &Path, extra: Value) {
    let mut doc = json!({
        "schema_version": 13,
        "approval": [{
            "commit": "abc", "at": "2026-12-27T08:00:00Z", "by": "user", "review": "ran",
        }],
    });
    let Value::Object(extra) = extra else {
        panic!("the extra plan tables are an object");
    };
    doc.as_object_mut().unwrap().extend(extra);
    fs::write(plan_path(root), toml::to_string(&doc).unwrap()).unwrap();
}

fn write_review(root: &Path, runs: Value, cells: Value, findings: Value) {
    let doc = json!({
        "schema_version": 3, "runs": runs, "cells": cells, "findings": findings,
    });
    fs::write(
        flow_review_store_path(root, TASKS_SLUG),
        toml::to_string(&doc).unwrap(),
    )
    .unwrap();
}

/// A finished code review covering exactly `stamps`.
fn review(id: &str, stamps: &[&str], picks: &[&str]) -> Value {
    json!({
        "id": id, "family": "code", "depth": "quick", "base": "abc", "stamps": stamps,
        "started": "2026-12-27T14:00:00Z", "finished": "2026-12-27T15:00:00Z",
        "apply_picks": picks,
    })
}

fn cell(id: &str, run: &str, concern: &str) -> Value {
    json!({ "id": id, "run": run, "concerns": [concern], "status": "covered", "sealed": true })
}

fn copy_found(id: &str, run: &str, file: &str, status: &str) -> Value {
    json!({
        "id": id, "run": run, "family": "code", "kind": "cleanup", "lens": "duplication",
        "file": file, "status": status, "route": "checker",
    })
}

/// `count` open findings of run U1, each on a file of its own in `src/store`.
fn open_copies(count: usize) -> Vec<Value> {
    (1..=count)
        .map(|n| {
            copy_found(
                &format!("F{n}"),
                "U1",
                &format!("src/store/f{n}.rs"),
                "open",
            )
        })
        .collect()
}

fn ran(step: &str, from: &str, to: &str, tasks: &[u32]) -> Value {
    json!({
        "step": step, "started": format!("2026-12-27T{from}:00Z"),
        "finished": format!("2026-12-27T{to}:00Z"), "outcome": "ok", "tasks": tasks,
    })
}

fn check_row(milestone: &str, found: Vec<Value>) -> Value {
    json!({
        "milestone": milestone, "source": "check", "folder": "", "note": NOTE,
        "at": "2026-12-27T12:00:00Z", "found": found,
    })
}

fn stored_copy(copies: &[&str], outcome: &str) -> Value {
    json!({
        "what": "a parser", "copies": copies, "home": "", "class": "rule-twice",
        "shipped": true, "older": true, "outcome": outcome, "tasks": [], "item": "", "why": "",
    })
}

/// `inside` older shipped copies with a site in `src/store`, two sites on one
/// entry counting once, and the rest of `total` scattered.
fn copies(total: usize, inside: usize) -> Vec<Value> {
    (0..total)
        .map(|n| {
            let elsewhere = format!("src/d{n}/b.rs:3");
            if n < inside {
                let copies = [
                    "src/store/a.rs:1",
                    "./src/store/b.rs:4-9",
                    elsewhere.as_str(),
                ];
                stored_copy(&copies, "dropped")
            } else {
                let deeper = format!("src/store/deep{n}/a.rs:1");
                stored_copy(&[&deeper, &elsewhere], "dropped")
            }
        })
        .collect()
}

fn show(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "duplicates", "--slug", TASKS_SLUG])
        .args(flags)
        .assert()
}

fn lines(root: &Path, flags: &[&str]) -> String {
    let assert = show(root, flags).success();
    String::from_utf8_lossy(&assert.get_output().stdout).to_string()
}

fn digest(root: &Path) -> Value {
    stdout_json(&show(root, &["--for", "digest"]).success())
}

fn due(root: &Path) -> Value {
    digest(root)["due"].clone()
}

/// Milestones A and B, committed as the two shas returned.
fn committed_flow(root: &Path) -> (String, String) {
    let (a, b) = (empty_commit(root, "a"), empty_commit(root, "b"));
    seed_stamped(root, [&a, &a, &a], &b);
    (a, b)
}

/// Milestones A and B with the commit stamps given, `a` those of A's rows 1, 3
/// and 4. Row 3 is one the duplicate check minted.
fn seed_stamped(root: &Path, a: [&str; 3], b: &str) {
    let row = |id: u32, milestone: &str, commit: &str, file: &str| {
        json!({
            "id": id, "ref": format!("task-{id}"), "title": format!("Task {id}"), "effort": "S",
            "status": "done", "milestone": milestone, "files": [file],
            "agent": "plan-worker-deep", "commit": commit,
        })
    };
    let doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": [
            { "id": "A", "rationale": "first" }, { "id": "B", "rationale": "second" },
        ],
        "items": [
            row(1, "A", a[0], "src/a.rs"), row(2, "B", b, "src/b.rs"),
            row(3, "A", a[1], "src/c.rs"), row(4, "A", a[2], "src/d.rs"),
        ],
        "changes": [{
            "at": "2026-12-27T12:06:00Z", "ref": "task-3", "field": "*", "old": "", "new": "new",
            "actor": "orchestrator", "reason": "duplicates A: one parser",
        }],
    });
    seed_tasks(root, &toml::to_string(&doc).unwrap());
}

/// Commits every change under `src`.
fn commit_src(root: &Path, message: &str) -> String {
    let staged = git_command(root)
        .args(["add", "--all", "src"])
        .status()
        .expect("git runs");
    assert!(staged.success());
    empty_commit(root, message)
}

#[test]
fn size_of_a_milestones_change_is_read_from_its_commits() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    let src = root.join("src");
    fs::create_dir_all(&src).unwrap();
    let write = |file: &str, count: usize| {
        let text: String = (0..count).map(|n| format!("{file} {n}\n")).collect();
        fs::write(src.join(file), text).unwrap();
    };
    write("old.rs", 40);
    write("gone.rs", 3);
    commit_src(&root, "before");

    write("a.rs", 10);
    write("DateSpec.cs", 533);
    write("test-gaps.md", 100);
    write("scratch.rs", 2);
    fs::write(src.join("logo.bin"), b"\0\x01\n\0").unwrap();
    fs::rename(src.join("old.rs"), src.join("moved.rs")).unwrap();
    fs::remove_file(src.join("gone.rs")).unwrap();
    let first = commit_src(&root, "first");
    write("a.rs", 765);
    fs::remove_file(src.join("scratch.rs")).unwrap();
    let second = commit_src(&root, "second");
    write("later.rs", 9);
    commit_src(&root, "after");

    // One commit under two spellings counts once, and row 2 has no stamp.
    seed_stamped(&root, [&first, &first[..12], &second], "");
    write_plan(&root, json!({}));
    let text = lines(&root, &["--milestone", "A"]);
    let expected = "Later reviews: not reviewed yet\n\
         +1,395 lines net, 4 new files, 1 deleted, 38% of the added lines are tests\n\n";
    assert!(text.contains(expected), "{text}");
    let milestones = digest(&root)["milestones"].clone();
    assert_eq!(
        milestones[0]["size"],
        json!({
            "added": 1400, "deleted": 5, "net": 1395, "new_files": 4, "deleted_files": 1,
            "test_percent": 38,
        })
    );
    assert_eq!(milestones[1].get("size"), Some(&json!(null)));
}

#[test]
fn no_size_is_given_for_a_stamp_git_cannot_read() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    let known = empty_commit(&root, "a");
    let unknown = "0123456789abcdef0123456789abcdef01234567";
    seed_stamped(&root, [&known, unknown, &known], unknown);
    write_plan(&root, json!({}));
    let text = lines(&root, &[]);
    assert!(!text.contains("lines net"), "{text}");
    for figures in digest(&root)["milestones"].as_array().unwrap() {
        assert_eq!(figures.get("size"), Some(&json!(null)), "{figures}");
    }
}

#[test]
fn figures_of_a_recorded_check_are_printed() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    let (a, _) = committed_flow(&root);
    let mut abandoned = ran("duplicates:A", "11:00", "11:50", &[]);
    abandoned["outcome"] = json!("abandoned");
    let plan = |fix_tasks: &[u32]| {
        json!({
            "run": [
                ran("implement:A", "10:00", "11:00", &[1, 4]),
                abandoned,
                ran("duplicates:A", "12:00", "12:05", &[]),
                ran("implement:A", "12:06", "12:18", fix_tasks),
            ],
            "duplicates": [check_row("A", vec![
                stored_copy(&["src/a.rs:1", "src/c.rs:2"], "fixed"),
                stored_copy(&["src/a.rs:5", "src/c.rs:9"], "deferred"),
                stored_copy(&["src/a.rs:7", "src/c.rs:8"], "dropped"),
            ])],
            "gate_round": [
                {
                    "milestone": "A", "round": 1, "seq": 1, "at": "2026-12-27T14:00:00Z",
                    "outcome": "pass", "commands": [],
                },
                {
                    "milestone": "A", "round": 0, "seq": 1, "at": "2026-12-27T12:35:00Z",
                    "outcome": "fail", "commands": [],
                },
            ],
        })
    };
    write_plan(&root, plan(&[3]));
    let mut same = copy_found("F4", "U1", "src/a.rs", "open");
    same["same_as"] = json!("F1");
    let mut other_lens = copy_found("F5", "U1", "src/a.rs", "open");
    other_lens["lens"] = json!("hygiene");
    write_review(
        &root,
        json!([review("U1", &[&a], &[])]),
        json!([cell("C1", "U1", "duplication"), cell("C2", "U1", "hygiene")]),
        json!([
            copy_found("F1", "U1", "src/a.rs", "resolved"),
            copy_found("F2", "U1", "src/a.rs", "refuted"),
            copy_found("F3", "U1", "src/elsewhere.rs", "open"),
            same,
            other_lens,
        ]),
    );

    assert_eq!(
        lines(&root, &["--milestone", "A"]),
        "Milestone A: 3 found, 1 fixed, 1 deferred, 1 dropped\n\
         Check 5 min, fixes 12 min, 11% of the time to the first gate\n\
         Later reviews: 1 more duplication finding on these files\n\
         0 lines net, no new files\n\
         \n\
         Heavy duplication: none\n"
    );
    assert_eq!(
        digest(&root)["milestones"][0],
        json!({
            "id": "A",
            "duplicates": { "found": 3, "fixed": 1, "deferred": 1, "dropped": 1, "left": 0 },
            "check_s": 300, "fix_s": 720, "fix_shared": false, "share_percent": 11,
            "later_findings": 1,
            "size": {
                "added": 0, "deleted": 0, "net": 0, "new_files": 0, "deleted_files": 0,
                "test_percent": null,
            },
        })
    );

    write_plan(&root, plan(&[3, 4]));
    let shared = lines(&root, &[]);
    assert!(
        shared.contains("fixes 12 min (shared with other fixes), 11%"),
        "{shared}"
    );
}

#[test]
fn figures_with_no_source_are_said_to_be_missing() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    let a = empty_commit(&root, "a");
    seed_stamped(&root, [&a, &a, &a], "");
    write_plan(&root, json!({}));
    assert_eq!(
        lines(&root, &["--milestone", "B"]),
        "Milestone B: duplicates not recorded\n\
         Check and fix times not recorded\n\
         Later reviews: not reviewed yet\n\
         \n\
         Heavy duplication: not known, no check or code review is recorded\n"
    );
    let out = digest(&root);
    assert_eq!(out["due"], json!(null));
    assert_eq!(
        out["milestones"][1],
        json!({
            "id": "B", "duplicates": null, "check_s": null, "fix_s": null, "fix_shared": false,
            "share_percent": null, "later_findings": null, "size": null,
        })
    );

    // An empty check is a check that found none; a review of A says nothing of B.
    write_plan(
        &root,
        json!({
            "run": [ran("duplicates:B", "12:00", "12:05", &[])],
            "duplicates": [check_row("B", Vec::new())],
        }),
    );
    write_review(
        &root,
        json!([review("U1", &[&a], &[])]),
        json!([]),
        json!([]),
    );
    let text = lines(&root, &["--milestone", "B"]);
    assert!(
        text.starts_with(
            "Milestone B: 0 found, 0 fixed, 0 deferred, 0 dropped\n\
             Check 5 min, no fixes, share of the time to the first gate not known\n\
             Later reviews: not reviewed yet\n"
        ),
        "{text}"
    );

    // Without a recorded check nothing says whether a fix was called for.
    write_plan(
        &root,
        json!({
            "run": [
                ran("implement:B", "10:00", "11:00", &[2]),
                ran("duplicates:B", "12:00", "12:05", &[]),
            ],
            "gate_round": [gate_round("B")],
        }),
    );
    assert_eq!(digest(&root)["milestones"][1]["duplicates"], json!(null));
    assert_fix_time_missing(&root, "B");
}

fn gate_round(milestone: &str) -> Value {
    json!({
        "milestone": milestone, "round": 1, "seq": 1, "at": "2026-12-27T14:00:00Z",
        "outcome": "pass", "commands": [],
    })
}

/// `milestone`, whose check took 5 minutes, has no fix time and so no share.
fn assert_fix_time_missing(root: &Path, milestone: &str) {
    let out = digest(root);
    let figures = out["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .find(|figures| figures["id"] == json!(milestone))
        .unwrap();
    assert_eq!(figures["fix_s"], json!(null), "{figures}");
    assert_eq!(figures["share_percent"], json!(null), "{figures}");
    let text = lines(root, &["--milestone", milestone]);
    let expected =
        "Check 5 min, fix time not recorded, share of the time to the first gate not known\n";
    assert!(text.contains(expected), "{text}");
}

#[test]
fn a_fix_that_was_not_timed_is_said_to_be_missing() {
    if !git_available() {
        return;
    }
    let (_dir, root) = sandbox();
    committed_flow(&root);
    let mut open = ran("implement:A", "12:06", "12:18", &[3]);
    open["finished"] = json!("");
    open.as_object_mut().unwrap().remove("outcome");
    for (milestone, launched, fix_run) in [
        ("A", &[1, 4][..], None),
        ("A", &[1, 4], Some(open)),
        ("B", &[2], None),
    ] {
        let mut runs = vec![
            ran(
                &format!("implement:{milestone}"),
                "10:00",
                "11:00",
                launched,
            ),
            ran(&format!("duplicates:{milestone}"), "12:00", "12:05", &[]),
        ];
        runs.extend(fix_run);
        let fixed = stored_copy(&["src/a.rs:1", "src/c.rs:2"], "fixed");
        write_plan(
            &root,
            json!({
                "run": runs,
                "duplicates": [check_row(milestone, vec![fixed])],
                "gate_round": [gate_round(milestone)],
            }),
        );
        assert_fix_time_missing(&root, milestone);
    }
}

#[test]
fn figures_refuse_an_unknown_milestone_or_role() {
    let (_dir, root) = flow();
    for (flags, needle) in [
        (["--milestone", "Z"], "names no milestone"),
        (["--for", "worker"], "expected one of human, digest"),
    ] {
        let assert = show(&root, &flags).failure();
        let err = parse_json_error_envelope(&String::from_utf8_lossy(&assert.get_output().stderr));
        assert_eq!(err["kind"], json!("validation"), "{err}");
        assert!(err["message"].as_str().unwrap().contains(needle), "{err}");
    }
}

#[test]
fn a_shaping_flag_on_the_text_form_names_the_json_form() {
    let (_dir, root) = flow();
    let assert = show(&root, &["--select", "x"]).failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&assert.get_output().stderr));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(
        err["message"]
            .as_str()
            .is_some_and(|m| m.contains("for JSON use `plan duplicates --for digest`")),
        "{err}"
    );
}

#[test]
fn due_from_a_check_needs_six_older_copies_and_four_in_one_folder() {
    let (_dir, root) = flow();
    for (total, inside) in [(5, 5), (6, 3)] {
        write_plan(
            &root,
            json!({ "duplicates": [check_row("A", copies(total, inside))] }),
        );
        assert_eq!(due(&root), json!([]), "{total} with {inside} inside");
    }

    let six = copies(6, 4);
    for key in ["shipped", "older"] {
        let mut found = six.clone();
        found[5][key] = json!(false);
        write_plan(&root, json!({ "duplicates": [check_row("A", found)] }));
        assert_eq!(due(&root), json!([]), "one is not {key}");
    }

    write_plan(&root, json!({ "duplicates": [check_row("A", six)] }));
    assert_eq!(
        due(&root),
        json!([{ "folder": "src/store", "count": 4, "by": "check", "milestone": "A" }])
    );
    let text = lines(&root, &["--milestone", "B"]);
    assert!(
        text.ends_with("Heavy duplication: src/store (4 copies of older code)\n"),
        "{text}"
    );
}

#[test]
fn due_lists_a_folder_once_with_its_highest_count() {
    let (_dir, root) = flow();
    let by_review = json!([{ "folder": "src/store", "count": 5, "by": "review", "run": "U1" }]);
    let by_check = json!([{ "folder": "src/store", "count": 5, "by": "check", "milestone": "A" }]);
    for (inside, n, expected) in [(4, 5, by_review), (5, 4, by_check)] {
        write_plan(
            &root,
            json!({ "duplicates": [check_row("A", copies(6, inside))] }),
        );
        write_review(
            &root,
            json!([review("U1", &[], &[])]),
            json!([cell("C1", "U1", "duplication"), cell("C2", "U1", "hygiene")]),
            json!(open_copies(n)),
        );
        assert_eq!(
            due(&root),
            expected,
            "{inside} by the check, {n} by the review"
        );
    }
}

#[test]
fn due_never_from_a_cleanup_milestones_own_check() {
    let (_dir, root) = flow();
    let store = tasks_store(&["A", "B"], &[(1, "A")]).replace(
        "rationale = \"milestone A\"",
        "rationale = \"milestone A\"\nsupport = \"cleanup\"",
    );
    seed_tasks(&root, &store);
    write_plan(
        &root,
        json!({ "duplicates": [check_row("A", copies(6, 4))] }),
    );
    assert_eq!(due(&root), json!([]));
}

#[test]
fn due_no_more_once_the_folder_was_surveyed() {
    let (_dir, root) = flow();
    let survey = |outcome: &str| {
        let mut run = ran("survey:src/store/", "13:00", "13:20", &[]);
        run["outcome"] = json!(outcome);
        json!({ "run": [run], "duplicates": [check_row("A", copies(6, 4))] })
    };
    write_plan(&root, survey("abandoned"));
    assert_eq!(due(&root).as_array().unwrap().len(), 1);
    write_plan(&root, survey("ok"));
    assert_eq!(due(&root), json!([]));
}

#[test]
fn due_from_a_review_counts_only_undecided_findings() {
    let (_dir, root) = flow();
    let four = || open_copies(4);
    let cells = |concerns: &[&str]| -> Value {
        concerns
            .iter()
            .enumerate()
            .map(|(n, concern)| cell(&format!("C{n}"), "U1", concern))
            .collect()
    };
    let whole = cells(&["duplication", "hygiene"]);
    let tripped = json!([{ "folder": "src/store", "count": 4, "by": "review", "run": "U1" }]);

    write_review(
        &root,
        json!([review("U1", &[], &[])]),
        whole.clone(),
        json!(four()),
    );
    assert_eq!(due(&root), tripped);
    let text = lines(&root, &[]);
    assert!(
        text.ends_with("Heavy duplication: src/store (4 open review findings)\n"),
        "{text}"
    );

    for (key, value) in [
        ("status", "dismissed"),
        ("status", "deferred"),
        ("same_as", "F1"),
        ("lens", "hygiene"),
        ("file", "src/store/deeper/f4.rs"),
    ] {
        let mut findings = four();
        findings[3][key] = json!(value);
        write_review(
            &root,
            json!([review("U1", &[], &[])]),
            whole.clone(),
            json!(findings),
        );
        assert_eq!(due(&root), json!([]), "{key} = {value}");
    }

    write_review(
        &root,
        json!([review("U1", &[], &["F4"])]),
        whole,
        json!(four()),
    );
    assert_eq!(due(&root), json!([]), "a picked finding is decided");

    for (concerns, expected) in [
        (&["duplication", "probe:old-parsers"][..], json!([])),
        (&["duplication", "doc-consolidation"], json!([])),
        (&["duplication", "doc-drift"], tripped.clone()),
        (&["probe:old-parsers"], tripped.clone()),
    ] {
        write_review(
            &root,
            json!([review("U1", &[], &[])]),
            cells(concerns),
            json!(four()),
        );
        assert_eq!(due(&root), expected, "{concerns:?}");
    }
}

#[test]
fn an_open_survey_holds_up_no_step() {
    let (_dir, root) = flow();
    let read = |verb: &str| {
        stdout_json(
            &cli(&root)
                .args(["plan", verb, "--slug", TASKS_SLUG])
                .assert()
                .success(),
        )
    };
    write_plan(&root, json!({}));
    let (stage, next) = (read("stage"), read("next"));

    write_plan(
        &root,
        json!({ "run": [{
            "step": "survey:src/store", "started": "2026-12-27T13:00:00Z", "finished": "",
        }] }),
    );
    let surveyed = read("stage");
    assert_eq!(surveyed["open_runs"], json!(["survey:src/store"]));
    for key in ["stage", "next", "blockers"] {
        assert_eq!(surveyed[key], stage[key], "{key}");
    }
    assert_eq!(read("next"), next);
}
