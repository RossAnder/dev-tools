//! Black-box coverage for `plan emit`: which rows of a milestone reach the
//! Workflow's args, the reason each other member is left out, and the digest
//! printed beside the args; which commands the milestone's gate runs; and the
//! reproduce check's launches, built from the finding links and review stores.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, TASKS_SLUG, cli, git_available, git_command, hex_digest,
    parse_json_error_envelope, sandbox, seed_tasks, stdout_json,
};

const MILESTONE: &str = "M";
const OTHER: &str = "N";

/// Commits an empty tree and returns the head, or `None` when there is no git.
fn committed(root: &Path) -> Option<String> {
    if !git_available() {
        eprintln!("skipping: no git found");
        return None;
    }
    let commit = git_command(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(["commit", "--allow-empty", "-q", "-m", "fixture"])
        .output()
        .unwrap();
    assert!(
        commit.status.success(),
        "{}",
        String::from_utf8_lossy(&commit.stderr)
    );
    let head = git_command(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    Some(String::from_utf8_lossy(&head.stdout).trim().to_string())
}

fn row(id: u32, status: &str, milestone: &str, needs: &[u32], files: &[&str]) -> Value {
    json!({
        "id": id,
        "ref": format!("row-{id}"),
        "title": format!("Row {id}"),
        "effort": "S",
        "status": status,
        "milestone": milestone,
        "needs": needs,
        "files": files,
    })
}

fn spec(id: u32, executor: &str, premises: Value) -> Value {
    json!({
        "ref": format!("row-{id}"),
        "outcome": "it holds",
        "premises": premises,
        "executor": executor,
    })
}

/// `verdict` is the recorded one with the content digest it was recorded on.
fn premise(check: &str, at: &str, verdict: Option<(&str, &str)>) -> Value {
    let mut premise = json!({ "claim": "it is there", "check": check, "at": at });
    if let Some((verdict, tree)) = verdict {
        premise["probe"] = json!({ "at": "abc", "neg_rc": 0, "verdict": verdict, "tree": tree });
    }
    premise
}

/// The content digest `plan probes --emit --premises` prints for the tree now.
/// It seeds a bare store, for the caller to write its own over.
fn content_tree(root: &Path) -> String {
    seed_tasks(root, &store(vec![], vec![], json!({})));
    let out = cli(root)
        .args(["plan", "probes", "--slug", TASKS_SLUG])
        .args(["--emit", "--premises"])
        .assert()
        .success();
    String::from_utf8_lossy(&out.get_output().stdout)
        .lines()
        .find_map(|line| line.strip_prefix("printf 'tree\\t%s\\n' "))
        .expect("the script prints the content digest")
        .to_string()
}

fn store(items: Vec<Value>, specs: Vec<Value>, extra: Value) -> String {
    let milestones = json!([
        { "id": MILESTONE, "rationale": "this one" },
        { "id": OTHER, "rationale": "a later one" },
    ]);
    store_in(milestones, items, specs, extra)
}

/// A store whose `[[milestones]]` are `milestones`, with `extra` merged over
/// it: each of its `milestones` entries extends the entry with its id, or
/// follows the list when no entry has it.
fn store_in(milestones: Value, items: Vec<Value>, specs: Vec<Value>, extra: Value) -> String {
    let mut doc = json!({
        "schema_version": TASKS_SCHEMA_VERSION,
        "milestones": milestones,
        "items": items,
        "specs": specs,
    });
    if let Value::Object(mut extra) = extra {
        if let Some(Value::Array(given)) = extra.remove("milestones") {
            let list = doc["milestones"].as_array_mut().unwrap();
            for entry in given {
                match list.iter_mut().find(|m| m["id"] == entry["id"]) {
                    Some(Value::Object(known)) => {
                        known.extend(entry.as_object().unwrap().clone());
                    }
                    _ => list.push(entry),
                }
            }
        }
        doc.as_object_mut().unwrap().extend(extra);
    }
    toml::to_string(&doc).expect("the fixture serialises")
}

fn launch_args(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "launch-args", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE])
        .args(flags)
        .assert()
}

fn dropped(out: &Value) -> Vec<(u64, String)> {
    out["dropped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["id"].as_u64().unwrap(),
                entry["reason"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn launch_args_apply_the_dispatch_rules() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let tree = content_tree(&root);
    let holds = Some(("holds", tree.as_str()));
    let fails = Some(("fails", tree.as_str()));
    let anchor = "tomlctl review anchor F1 --scope fixture";
    let items = vec![
        row(1, "done", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", MILESTONE, &[1], &["src/two.rs"]),
        row(3, "pending", MILESTONE, &[], &["src/three.rs"]),
        row(4, "pending", MILESTONE, &[3], &["src/four.rs"]),
        row(5, "pending", MILESTONE, &[], &["src/five.rs"]),
        row(6, "pending", MILESTONE, &[], &[]),
        row(7, "pending", MILESTONE, &[6], &["src/seven.rs"]),
        row(8, "pending", MILESTONE, &[9], &["src/eight.rs"]),
        row(9, "pending", OTHER, &[], &["src/nine.rs"]),
        row(10, "pending", MILESTONE, &[2], &["src/ten.rs"]),
        row(11, "in-progress", MILESTONE, &[], &["src/eleven.rs"]),
        row(12, "pending", MILESTONE, &[], &["src/twelve.rs"]),
        row(13, "pending", MILESTONE, &[], &["src/thirteen.rs"]),
    ];
    let mut items = items;
    items[11]["agent"] = json!("plan-worker-deep");
    let specs = vec![
        spec(1, "lite", json!([])),
        spec(2, "lite", json!([premise("true", "base", holds)])),
        spec(3, "lite", json!([premise("false", "base", fails)])),
        spec(4, "deep", json!([])),
        spec(5, "tool", json!([])),
        spec(6, "lite", json!([])),
        spec(7, "lite", json!([])),
        spec(8, "lite", json!([])),
        spec(9, "lite", json!([])),
        spec(10, "deep", json!([premise("true", "after:1", holds)])),
        spec(11, "lite", json!([])),
        spec(12, "deep", json!([premise(anchor, "base", fails)])),
        spec(13, "deep", json!([premise(anchor, "base", fails)])),
    ];
    let links = json!({ "finding_links": [
        { "ref": "row-12", "store": ".claude/review/fixture.toml", "fixes": ["F1"], "settles": [] },
        { "ref": "row-13", "store": ".claude/review/fixture.toml", "fixes": ["F1"], "settles": [] },
    ]});
    seed_tasks(&root, &store(items, specs, links));

    let out = stdout_json(&launch_args(&root, &[]).success());

    let tasks = out["args"]["tasks"].as_array().unwrap();
    let ids: Vec<u64> = tasks.iter().map(|t| t["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [2, 10, 12], "{out}");
    assert_eq!(
        tasks[0],
        json!({
            "id": 2,
            "title": "Row 2",
            "executor": "lite",
            "needs": [],
            "after": [],
            "files": ["src/two.rs"],
            "conflicts": [],
        }),
        "a need that is done leaves the list"
    );
    assert_eq!(tasks[1]["needs"], json!([2]), "a dispatched need stays");
    assert_eq!(tasks[1]["executor"], "deep");
    assert_eq!(
        dropped(&out),
        [
            (1, "not-pending".to_string()),
            (3, "withheld:3:0:fails".to_string()),
            (4, "needs-withheld:3".to_string()),
            (5, "executor:tool".to_string()),
            (6, "no-files".to_string()),
            (7, "need-not-done:6:pending".to_string()),
            (8, "need-not-done:9:pending".to_string()),
            (11, "not-pending".to_string()),
            (13, "withheld:13:0:fails".to_string()),
        ],
        "a failing anchor premise withholds only a row no worker has started: {out}"
    );
    assert_eq!(out["after_checks"], json!([]));
    assert!(out["args"].get("max_parallel").is_none(), "{out}");
    assert_eq!(out["args"]["milestone"], MILESTONE);
    assert_eq!(out["args"]["slug"], TASKS_SLUG);
}

#[test]
fn launch_conflicts_name_each_dispatched_task_sharing_a_file() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["src/a"]),
        row(2, "pending", MILESTONE, &[], &["docs/b.md", "SRC/A/b.rs"]),
        row(3, "pending", MILESTONE, &[], &["src/ab.rs"]),
        row(4, "pending", MILESTONE, &[1], &["src/a/c.rs"]),
        row(5, "done", MILESTONE, &[], &["src/a/b.rs"]),
    ];
    let specs = (1..=5).map(|id| spec(id, "lite", json!([]))).collect();
    seed_tasks(&root, &store(items, specs, json!({})));

    let out = stdout_json(&launch_args(&root, &[]).success());

    let tasks: Vec<(&Value, &Value, &Value)> = out["args"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|task| (&task["id"], &task["title"], &task["conflicts"]))
        .collect();
    assert_eq!(
        tasks,
        [
            (&json!(1), &json!("Row 1"), &json!([2, 4])),
            (&json!(2), &json!("Row 2"), &json!([1])),
            (&json!(3), &json!("Row 3"), &json!([])),
            (&json!(4), &json!("Row 4"), &json!([1])),
        ],
        "a task left out of the launch conflicts with none: {out}"
    );
}

#[test]
fn launch_args_keep_an_after_task_whose_target_is_dispatched() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", MILESTONE, &[], &["src/two.rs"]),
        row(3, "pending", MILESTONE, &[], &["src/three.rs"]),
        row(4, "pending", OTHER, &[], &["src/four.rs"]),
        row(5, "pending", MILESTONE, &[], &["src/five.rs"]),
        row(6, "pending", MILESTONE, &[], &[]),
    ];
    let specs = vec![
        spec(1, "lite", json!([])),
        spec(
            2,
            "deep",
            json!([premise("grep -q landed src/one.rs", "after:1", None)]),
        ),
        spec(3, "lite", json!([premise("true", "after:4", None)])),
        spec(4, "lite", json!([])),
        spec(5, "lite", json!([premise("true", "after:6", None)])),
        spec(6, "lite", json!([])),
    ];
    seed_tasks(&root, &store(items, specs, json!({})));

    let out = stdout_json(&launch_args(&root, &[]).success());

    let tasks = out["args"]["tasks"].as_array().unwrap();
    let ids: Vec<u64> = tasks.iter().map(|t| t["id"].as_u64().unwrap()).collect();
    assert_eq!(ids, [1, 2], "{out}");
    assert_eq!(tasks[1]["after"], json!([1]));
    assert_eq!(tasks[1]["needs"], json!([]));
    assert_eq!(
        out["after_checks"],
        json!([{ "task": 2, "premise": 0, "after": 1, "check": "grep -q landed src/one.rs" }])
    );
    assert_eq!(
        dropped(&out),
        [
            (3, "withheld:3:0:unchecked".to_string()),
            (5, "withheld:5:0:unchecked".to_string()),
            (6, "no-files".to_string()),
        ],
        "an after: task whose task is neither done nor dispatched is withheld: {out}"
    );
}

#[test]
fn launch_args_refuse_a_stale_premise_verdict() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let stale = "0123456789abcdef0123456789abcdef01234567";
    let items = vec![
        row(1, "done", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", MILESTONE, &[], &["src/two.rs"]),
    ];
    let specs = vec![
        spec(1, "lite", json!([])),
        spec(
            2,
            "lite",
            json!([
                premise("true", "base", Some(("holds", stale))),
                premise("true", "after:1", None),
            ]),
        ),
    ];
    seed_tasks(&root, &store(items, specs, json!({})));

    let assert = launch_args(&root, &[]).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let error = parse_json_error_envelope(&stderr);
    assert_eq!(error["kind"], "validation", "{stderr}");
    let message = error["message"].as_str().unwrap();
    assert!(message.contains("2:0, 2:1"), "{message}");
    assert!(
        message.contains("plan probes --emit --premises --milestone M"),
        "{message}"
    );
}

#[test]
fn launch_args_take_a_standing_premise_from_an_earlier_commit_until_its_code_changes() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let file = root.join("src/two.rs");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "fn two() {}\n").unwrap();
    let tree = content_tree(&root);
    let premises = json!([premise("true", "base", Some(("holds", tree.as_str())))]);
    seed_tasks(
        &root,
        &store(
            vec![row(2, "pending", MILESTONE, &[], &["src/two.rs"])],
            vec![spec(2, "lite", premises)],
            json!({}),
        ),
    );
    let commit_all = || {
        let added = git_command(&root).args(["add", "-A"]).status().unwrap();
        assert!(added.success());
        committed(&root).expect("a commit");
    };
    let taken = |when: &str| {
        let out = stdout_json(&launch_args(&root, &[]).success());
        assert_eq!(out["args"]["tasks"][0]["id"], 2, "{when}: {out}");
    };
    let refused = |when: &str| {
        let assert = launch_args(&root, &[]).failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("premises 2:0 carry"), "{when}: {stderr}");
    };

    commit_all();
    taken("the checked files are committed since");
    fs::write(&file, "fn three() {}\n").unwrap();
    refused("an uncommitted edit");
    commit_all();
    refused("a committed edit");
    fs::write(&file, "fn two() {}\n").unwrap();
    taken("the file reads as it was checked again");
}

#[test]
fn launch_args_hash_matches_the_args() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![spec(1, "lite", json!([]))];
    seed_tasks(&root, &store(items, specs, json!({})));

    let out = stdout_json(&launch_args(&root, &[]).success());

    let args = &out["args"];
    let keys: Vec<&str> = args
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["slug", "milestone", "root", "tasks"]);
    let compact = serde_json::to_string(args).unwrap();
    assert_eq!(
        out["args_sha256"],
        hex_digest(compact.as_bytes()),
        "{compact}"
    );
}

#[test]
fn launch_args_carry_a_compile_cap_inside_the_hash() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![spec(1, "lite", json!([]))];
    seed_tasks(&root, &store(items, specs, json!({})));

    let out = stdout_json(&launch_args(&root, &["--max-compile-parallel", "2"]).success());
    let args = &out["args"];
    let keys: Vec<&str> = args
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["slug", "milestone", "root", "max_compile_parallel", "tasks"]
    );
    assert_eq!(args["max_compile_parallel"], 2);
    let compact = serde_json::to_string(args).unwrap();
    assert_eq!(out["args_sha256"], hex_digest(compact.as_bytes()));

    let assert = launch_args(&root, &["--max-compile-parallel", "0"]).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let error = parse_json_error_envelope(&stderr);
    assert_eq!(error["kind"], "validation", "{stderr}");
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("--max-compile-parallel"),
        "{stderr}"
    );

    let out = stdout_json(&launch_args(&root, &["--max-compile-parallel", "12"]).success());
    assert_eq!(out["args"]["max_compile_parallel"], 12);
}

fn lane_check(root: &Path) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "lane-check", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE])
        .assert()
}

fn tasks_update(root: &Path, args: &[&str]) {
    cli(root)
        .args(["tasks", "update"])
        .args(args)
        .args(["--slug", TASKS_SLUG])
        .assert()
        .success();
}

/// A committed tree holding a two-row milestone, row 2 in another lane, and an
/// empty plan store; `None` when there is no git.
fn lane_fixture(root: &Path) -> Option<std::path::PathBuf> {
    lane_fixture_with(root, &["src/two.rs"])
}

/// `lane_fixture` with row 2 holding `two`.
fn lane_fixture_with(root: &Path, two: &[&str]) -> Option<std::path::PathBuf> {
    lane_fixture_rows(
        root,
        vec![
            row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
            row(2, "pending", OTHER, &[], two),
        ],
    )
}

/// `lane_fixture` with `items` as the rows, each with its spec.
fn lane_fixture_rows(root: &Path, items: Vec<Value>) -> Option<std::path::PathBuf> {
    let ignore = root.join(".gitignore");
    let mut ignored = fs::read_to_string(&ignore).unwrap();
    ignored.push_str("\n.claude/.locks/\n");
    fs::write(&ignore, ignored).unwrap();
    if git_available() {
        git_command(root)
            .args(["add", ".gitignore", tomlctl::layout::LAYOUT_STAMP])
            .output()
            .unwrap();
    }
    committed(root)?;
    let specs = items
        .iter()
        .map(|item| spec(item["id"].as_u64().unwrap() as u32, "lite", json!([])))
        .collect();
    seed_tasks(root, &store(items, specs, json!({})));
    let flow = root.join(".claude").join("flows").join(TASKS_SLUG);
    fs::write(flow.join("plan.toml"), "schema_version = 2\n").unwrap();
    Some(flow)
}

fn run_start(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "run", "start", "--slug", TASKS_SLUG])
        .args(["--tasks", "1", "--run-id", "wf_9"])
        .args(flags)
        .assert()
}

#[test]
fn lane_check_reports_paths_and_store_writes_outside_the_run() {
    let (_dir, root) = sandbox();
    let Some(flow) = lane_fixture(&root) else {
        return;
    };

    let assert = lane_check(&root).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert_eq!(parse_json_error_envelope(&stderr)["kind"], "not_found");

    run_start(&root, &["--step", "implement:M"]).success();
    let plan = fs::read_to_string(flow.join("plan.toml")).unwrap();
    assert!(plan.contains("store_digest"), "{plan}");
    assert!(!plan.contains("digest_at"), "{plan}");

    assert_eq!(
        stdout_json(&lane_check(&root).success()),
        json!({
            "clean": true,
            "run_id": "wf_9",
            "out_of_lane": [],
            "other_flows": [],
            "elaborating": [],
            "store_writes": [],
            "digest": "matched",
        })
    );

    tasks_update(
        &root,
        &["1", "--status", "done", "--agent", "plan-worker-lite"],
    );
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/one.rs"), "fn main() {}\n").unwrap();
    fs::write(root.join(".claude/backlog.toml"), "").unwrap();
    fs::write(root.join(".claude/inputs.toml"), "").unwrap();
    fs::write(root.join(".claude/inputs.toml.sha256"), "").unwrap();
    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(
        out["clean"], true,
        "the worker's own row and file, and the backlog and inputs stores: {out}"
    );

    fs::write(root.join("src/two.rs"), "fn two() {}\n").unwrap();
    fs::write(root.join("stray.txt"), "x\n").unwrap();
    tasks_update(&root, &["2", "--status", "done"]);
    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(out["clean"], false);
    assert_eq!(
        out["out_of_lane"],
        json!([
            { "path": "src/two.rs", "rows": [2] },
            { "path": "stray.txt", "rows": [] },
        ])
    );
    assert_eq!(
        out["store_writes"],
        json!([{ "source": "digest", "section": "rows" }])
    );
    assert_eq!(out["digest"], "changed");
}

const OTHER_FLOW_PLAN: &str = ".claude/flows/other/plan.toml";

#[test]
fn lane_check_sets_another_flows_records_apart() {
    let (_dir, root) = sandbox();
    if lane_fixture(&root).is_none() {
        return;
    }
    run_start(&root, &["--step", "implement:M"]).success();
    fs::create_dir_all(root.join(".claude/flows/other")).unwrap();
    fs::write(root.join(OTHER_FLOW_PLAN), "schema_version = 2\n").unwrap();

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(out["other_flows"], json!([OTHER_FLOW_PLAN]), "{out}");
    assert_eq!(out["out_of_lane"], json!([]), "{out}");
    assert_eq!(out["clean"], true, "{out}");
}

#[test]
fn lane_check_keeps_another_flows_path_a_row_names_out_of_lane() {
    let (_dir, root) = sandbox();
    if lane_fixture_with(&root, &["src/two.rs", OTHER_FLOW_PLAN]).is_none() {
        return;
    }
    run_start(&root, &["--step", "implement:M"]).success();
    fs::create_dir_all(root.join(".claude/flows/other")).unwrap();
    fs::write(root.join(OTHER_FLOW_PLAN), "schema_version = 2\n").unwrap();

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(out["other_flows"], json!([]), "{out}");
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": OTHER_FLOW_PLAN, "rows": [2] }]),
        "{out}"
    );
    assert_eq!(out["clean"], false, "{out}");
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn lane_folder_entry_holds_the_files_beneath_it() {
    let (_dir, root) = sandbox();
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["pkg/"]),
        row(2, "pending", OTHER, &[], &["src/two.rs"]),
    ];
    if lane_fixture_rows(&root, items).is_none() {
        return;
    }
    run_start(&root, &["--step", "implement:M"]).success();
    write(&root, "pkg/a/b.ts", "x\n");
    write(&root, "pkgX/a.ts", "x\n");

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": "pkgX/a.ts", "rows": [] }]),
        "{out}"
    );
}

#[test]
fn lane_folder_out_of_lane_path_names_every_row_owning_it() {
    let (_dir, root) = sandbox();
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", OTHER, &[], &["lib"]),
        row(3, "pending", OTHER, &[], &["lib/x.rs"]),
    ];
    if lane_fixture_rows(&root, items).is_none() {
        return;
    }
    run_start(&root, &["--step", "implement:M"]).success();
    write(&root, "lib/x.rs", "x\n");

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": "lib/x.rs", "rows": [2, 3] }]),
        "{out}"
    );
    assert_eq!(out["clean"], false, "{out}");
}

fn brief(root: &Path) -> String {
    let rel = format!("docs/flows/{TASKS_SLUG}/brief.md");
    write(root, &rel, "# Brief\n");
    rel
}

/// Appends a `[[run]]` row to the flow's plan store.
fn plan_run(flow: &Path, step: &str, started: &str, finished: &str) {
    let path = flow.join("plan.toml");
    let mut text = fs::read_to_string(&path).unwrap();
    let finished = match finished {
        "" => "\"\"".to_string(),
        at => at.to_string(),
    };
    text.push_str(&format!(
        "\n[[run]]\nstep = \"{step}\"\nrun_id = \"{step}-run\"\nstarted = {started}\nfinished = {finished}\n"
    ));
    fs::write(path, text).unwrap();
}

#[test]
fn lane_flow_doc_edit_is_out_of_lane_and_a_run_note_is_never_listed() {
    let (_dir, root) = sandbox();
    if lane_fixture(&root).is_none() {
        return;
    }
    run_start(&root, &["--step", "implement:M"]).success();
    let brief = brief(&root);
    write(
        &root,
        &format!("docs/flows/{TASKS_SLUG}/notes/run/task-1.md"),
        "Status: done\n",
    );

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": brief, "rows": [] }]),
        "{out}"
    );
    assert_eq!(out["elaborating"], json!([]), "{out}");
    assert_eq!(out["clean"], false, "{out}");
}

#[test]
fn lane_flow_doc_edit_is_elaborating_while_a_plan_session_overlaps() {
    for session in ["elaborate", "review", "review-store"] {
        let (_dir, root) = sandbox();
        let Some(flow) = lane_fixture(&root) else {
            return;
        };
        run_start(&root, &["--step", "implement:M"]).success();
        match session {
            "elaborate" => plan_run(&flow, "elaborate:N", "2000-01-01T00:00:00Z", ""),
            "review" => plan_run(&flow, "review", "2000-01-01T00:00:00Z", ""),
            _ => fs::write(
                flow.join(tomlctl::layout::REVIEW_STORE_FILE),
                "schema_version = 3\n\n[[runs]]\nid = \"R1\"\nfamily = \"plan\"\n\
                 started = \"2000-01-01T00:00:00Z\"\nfinished = \"\"\n",
            )
            .unwrap(),
        }
        let brief = brief(&root);

        let out = stdout_json(&lane_check(&root).success());
        assert_eq!(out["elaborating"], json!([brief]), "{session}: {out}");
        assert_eq!(out["out_of_lane"], json!([]), "{session}: {out}");
        assert_eq!(out["clean"], true, "{session}: {out}");
    }
}

#[test]
fn lane_flow_doc_edit_is_out_of_lane_once_the_elaboration_finished_before_the_run() {
    let (_dir, root) = sandbox();
    let Some(flow) = lane_fixture(&root) else {
        return;
    };
    run_start(&root, &["--step", "implement:M"]).success();
    plan_run(
        &flow,
        "elaborate:N",
        "2000-01-01T00:00:00Z",
        "2000-01-01T01:00:00Z",
    );
    let brief = brief(&root);

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": brief, "rows": [] }]),
        "{out}"
    );
    assert_eq!(out["elaborating"], json!([]), "{out}");
}

fn lane_preflight(root: &Path) -> Value {
    stdout_json(
        &cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "emit", "lane-check", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE, "--preflight"])
            .assert()
            .success(),
    )
}

#[test]
fn lane_preflight_reports_a_clean_and_a_dirty_tree_without_a_run() {
    let (_dir, root) = sandbox();
    if lane_fixture(&root).is_none() {
        return;
    }
    tasks_update(
        &root,
        &[
            "1",
            "--status",
            "in-progress",
            "--agent",
            "plan-worker-lite",
        ],
    );
    write(&root, "src/one.rs", "fn main() {}\n");
    assert_eq!(
        lane_preflight(&root),
        json!({
            "ok": true,
            "out_of_lane": [],
            "other_flows": [],
            "elaborating": [],
            "clean": true,
        })
    );

    write(&root, "src/two.rs", "fn two() {}\n");
    let out = lane_preflight(&root);
    assert_eq!(out["clean"], false, "{out}");
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": "src/two.rs", "rows": [2] }]),
        "{out}"
    );
}

#[test]
fn lane_preflight_lists_a_flow_doc_under_elaborating_only_while_a_session_is_open() {
    let (_dir, root) = sandbox();
    let Some(flow) = lane_fixture(&root) else {
        return;
    };
    plan_run(
        &flow,
        "elaborate:N",
        "2000-01-01T00:00:00Z",
        "2000-01-01T01:00:00Z",
    );
    let brief = brief(&root);
    let out = lane_preflight(&root);
    assert_eq!(
        out["out_of_lane"],
        json!([{ "path": brief, "rows": [] }]),
        "{out}"
    );

    plan_run(&flow, "review", "2000-01-02T00:00:00Z", "");
    let out = lane_preflight(&root);
    assert_eq!(out["elaborating"], json!([brief]), "{out}");
    assert_eq!(out["clean"], true, "{out}");
}

#[test]
fn launch_args_print_a_digest_run_start_takes() {
    let (_dir, root) = sandbox();
    let Some(flow) = lane_fixture(&root) else {
        return;
    };
    let out = stdout_json(&launch_args(&root, &[]).success());
    let token = out["store_digest"].as_str().expect("a digest token");
    let sections: Vec<&str> = token
        .split(',')
        .map(|pair| pair.split_once(':').expect("section:hex").0)
        .collect();
    assert_eq!(
        sections,
        ["changes", "milestones", "rest", "rows", "specs"],
        "{out}"
    );
    let at = out["digest_at"].as_str().expect("a timestamp");
    assert!(at.ends_with('Z'), "{out}");
    assert!(
        out["args"].get("store_digest").is_none(),
        "outside the args"
    );

    run_start(
        &root,
        &[
            "--step",
            "implement:M",
            "--store-digest",
            token,
            "--digest-at",
            at,
        ],
    )
    .success();
    let plan = fs::read_to_string(flow.join("plan.toml")).unwrap();
    assert!(plan.contains(&format!("digest_at = {at}")), "{plan}");
    assert_eq!(
        stdout_json(&lane_check(&root).success())["digest"],
        "matched"
    );
}

#[test]
fn a_store_write_before_run_start_is_reported_against_the_launch_digest() {
    let (_dir, root) = sandbox();
    if lane_fixture(&root).is_none() {
        return;
    }
    let out = stdout_json(&launch_args(&root, &[]).success());
    let token = out["store_digest"].as_str().unwrap().to_string();
    let at = out["digest_at"].as_str().unwrap().to_string();

    tasks_update(&root, &["2", "--status", "done"]);
    run_start(
        &root,
        &[
            "--step",
            "implement:M",
            "--store-digest",
            &token,
            "--digest-at",
            &at,
        ],
    )
    .success();

    let out = stdout_json(&lane_check(&root).success());
    assert_eq!(out["clean"], false, "{out}");
    assert_eq!(out["digest"], "changed");
    assert_eq!(
        out["store_writes"],
        json!([{ "source": "digest", "section": "rows" }])
    );
}

#[test]
fn a_store_write_before_a_digest_run_start_takes_itself_is_absorbed() {
    let (_dir, root) = sandbox();
    if lane_fixture(&root).is_none() {
        return;
    }
    tasks_update(&root, &["2", "--status", "done"]);
    run_start(&root, &["--step", "implement:M"]).success();
    assert_eq!(
        stdout_json(&lane_check(&root).success())["digest"],
        "matched"
    );
}

#[test]
fn run_start_refuses_a_malformed_launch_digest() {
    let (_dir, root) = sandbox();
    if lane_fixture(&root).is_none() {
        return;
    }
    let out = stdout_json(&launch_args(&root, &[]).success());
    let token = out["store_digest"].as_str().unwrap().to_string();
    let at = out["digest_at"].as_str().unwrap().to_string();
    let short = token.replacen(',', ";", 1);
    let cases: [(&[&str], &str); 5] = [
        (
            &[
                "--step",
                "implement:M",
                "--store-digest",
                &short,
                "--digest-at",
                &at,
            ],
            "--store-digest",
        ),
        (
            &[
                "--step",
                "implement:M",
                "--store-digest",
                &token,
                "--digest-at",
                "yesterday",
            ],
            "--digest-at",
        ),
        (
            &[
                "--step",
                "implement:M",
                "--store-digest",
                &token,
                "--digest-at",
                "2999-01-01T00:00:00Z",
            ],
            "later than now",
        ),
        (
            &[
                "--step",
                "review",
                "--store-digest",
                &token,
                "--digest-at",
                &at,
            ],
            "implement:",
        ),
        (
            &["--step", "implement:M", "--store-digest", &token],
            "--digest-at",
        ),
    ];
    for (flags, expected) in cases {
        let assert = run_start(&root, flags).failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains(expected), "{flags:?}: {stderr}");
    }
}

const SUITE: &str = "cargo nextest run --manifest-path x/Cargo.toml";
const LINT: &str = "cargo clippy --manifest-path x/Cargo.toml";

fn accept(check: &str, writes_build: bool, owner: Option<(&str, &str)>) -> Value {
    let mut entry = json!({
        "behaviour": "it holds",
        "check": check,
        "kind": "forward",
        "writes_build": writes_build,
    });
    if let Some((run_by, covered_by)) = owner {
        entry["run_by"] = json!(run_by);
        if !covered_by.is_empty() {
            entry["covered_by"] = json!(covered_by);
        }
    }
    entry
}

fn accept_spec(id: u32, accept: Vec<Value>) -> Value {
    json!({ "ref": format!("row-{id}"), "outcome": "it holds", "accept": accept, "executor": "lite" })
}

fn gate_store(items: Vec<Value>, specs: Vec<Value>) -> String {
    store(
        items,
        specs,
        json!({ "milestones": [
            { "id": MILESTONE, "gates": [SUITE, LINT] },
            { "id": OTHER, "gates": ["cargo build --manifest-path y/Cargo.toml"] },
        ]}),
    )
}

fn gate_list(root: &Path) -> Value {
    stdout_json(
        &cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE])
            .assert()
            .success(),
    )
}

/// `entries` less the runner facts each command carries, for a test about
/// which commands a list holds.
fn without_facts(entries: &Value) -> Value {
    let mut entries = entries.clone();
    for entry in entries.as_array_mut().unwrap() {
        let map = entry.as_object_mut().unwrap();
        for key in ["tier", "rerun", "report", "timeout_s", "build_lock"] {
            map.remove(key);
        }
    }
    entries
}

/// Each entry's `(command, tier)`.
fn tiers(entries: &Value) -> Vec<(String, String)> {
    entries
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["command"].as_str().unwrap().to_string(),
                entry["tier"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

#[test]
fn gate_list_orders_gates_then_gate_owned_checks() {
    let (_dir, root) = sandbox();
    let items = vec![
        row(3, "pending", MILESTONE, &[], &["src/three.rs"]),
        row(1, "done", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", OTHER, &[], &["src/two.rs"]),
    ];
    let specs = vec![
        accept_spec(
            3,
            vec![
                accept("cargo test --test three", true, None),
                accept("grep -q three src/three.rs", false, None),
                accept("tomlctl review reproduce-status", false, Some(("gate", ""))),
            ],
        ),
        accept_spec(
            1,
            vec![
                accept("grep -q one src/one.rs", false, Some(("worker", ""))),
                accept("cargo test --test one", true, None),
            ],
        ),
        accept_spec(2, vec![accept("cargo test --test two", true, None)]),
    ];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    assert_eq!(
        without_facts(&out["commands"]),
        json!([
            { "command": "grep -q one src/one.rs", "source": "task:1:c1", "kind": "accept" },
            { "command": "grep -q three src/three.rs", "source": "task:3:c1", "kind": "accept" },
            { "command": LINT, "source": "gate" },
            { "command": SUITE, "source": "gate" },
            { "command": "cargo test --test one", "source": "accept:1:1" },
            { "command": "cargo test --test three", "source": "accept:3:0" },
            { "command": "tomlctl review reproduce-status", "source": "accept:3:2" },
        ]),
        "worker checks no task check recorded first, then the cheap gate, then within the \
         suite tier gates before gate-owned checks by row id and entry, other milestones left \
         out: {out}"
    );
    assert_eq!(out["skipped"], json!([]));
    let keys: Vec<&str> = out
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        ["commands", "skipped"],
        "no option or hold is printed"
    );
}

#[test]
fn gate_list_skips_a_covered_check() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![
            accept("cargo test --test one", true, Some(("covered", SUITE))),
            accept("cargo test --test two", true, None),
        ],
    )];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    let commands: Vec<&str> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["command"].as_str().unwrap())
        .collect();
    assert_eq!(commands, [LINT, SUITE, "cargo test --test two"], "{out}");
    assert_eq!(
        out["skipped"],
        json!([{ "task": 1, "accept": 0, "reason": format!("covered_by {SUITE}") }]),
        "a covered check the runner module cannot translate stays skipped"
    );
    assert!(out.get("proofs").is_none(), "{out}");
}

#[test]
fn gate_list_skips_a_duplicate_command() {
    let (_dir, root) = sandbox();
    let reproduce = "tomlctl review reproduce-status --flow f --milestone M --expect gone";
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", MILESTONE, &[], &["src/two.rs"]),
    ];
    let specs = vec![
        accept_spec(
            1,
            vec![
                accept(reproduce, false, Some(("gate", ""))),
                accept(LINT, true, None),
            ],
        ),
        accept_spec(2, vec![accept(reproduce, false, Some(("gate", "")))]),
    ];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    assert_eq!(
        without_facts(&out["commands"]),
        json!([
            { "command": LINT, "source": "gate" },
            { "command": SUITE, "source": "gate" },
            { "command": reproduce, "source": "accept:1:0" },
        ]),
        "{out}"
    );
    assert_eq!(
        out["skipped"],
        json!([
            { "task": 1, "accept": 1, "reason": "duplicate" },
            { "task": 2, "accept": 0, "reason": "duplicate" },
        ])
    );
}

fn look(behaviour: &str, states: &[&str]) -> Value {
    json!({
        "behaviour": behaviour,
        "check": "",
        "kind": "forward",
        "writes_build": false,
        "run_by": "look",
        "states": states,
    })
}

#[test]
fn gate_list_visual_holds_states_controls_and_looks() {
    let (_dir, root) = sandbox();
    let items = vec![
        row(2, "pending", MILESTONE, &[], &["src/two.rs"]),
        row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
    ];
    let specs = vec![
        accept_spec(
            2,
            vec![
                look("the list fits the panel", &["empty", "full"]),
                accept("cargo test --test two", true, None),
                look("the badge is legible", &["full"]),
            ],
        ),
        accept_spec(1, vec![look("the header aligns", &["empty"])]),
    ];
    let doc = store(
        items,
        specs,
        json!({
            "milestones": [{
                "id": MILESTONE,
                "gates": [SUITE],
                "ui_states": ["empty", "full"],
                "ui_controls": ["clipped"],
            }],
        }),
    );
    seed_tasks(&root, &doc);

    let out = gate_list(&root);

    assert_eq!(
        without_facts(&out["commands"]),
        json!([
            { "command": SUITE, "source": "gate" },
            { "command": "cargo test --test two", "source": "accept:2:1" },
        ]),
        "a look entry never enters commands: {out}"
    );
    assert_eq!(out["skipped"], json!([]), "nor skipped: {out}");
    assert_eq!(
        out["visual"],
        json!({
            "states": ["empty", "full"],
            "controls": ["clipped"],
            "looks": [
                { "task": 1, "accept": 0, "behaviour": "the header aligns", "states": ["empty"] },
                {
                    "task": 2,
                    "accept": 0,
                    "behaviour": "the list fits the panel",
                    "states": ["empty", "full"],
                },
                { "task": 2, "accept": 2, "behaviour": "the badge is legible", "states": ["full"] },
            ],
        }),
        "looks in row order then accept order: {out}"
    );
}

#[test]
fn gate_list_holds_marked_gates_and_checks() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let mut deploy = accept("bun run preview:deploy", false, Some(("gate", "")));
    deploy["effect"] = json!("external");
    let specs = vec![accept_spec(
        1,
        vec![accept("cargo test --test one", true, None), deploy],
    )];
    let doc = store(
        items,
        specs,
        json!({
            "milestones": [
                { "id": MILESTONE, "gates": [SUITE, LINT], "external_gates": [LINT] },
                { "id": OTHER, "gates": ["cargo build --manifest-path y/Cargo.toml"] },
            ],
        }),
    );
    seed_tasks(&root, &doc);

    let out = gate_list(&root);

    assert_eq!(
        without_facts(&out["commands"]),
        json!([
            { "command": SUITE, "source": "gate" },
            { "command": "cargo test --test one", "source": "accept:1:0" },
        ]),
        "{out}"
    );
    assert_eq!(
        without_facts(&out["held"]),
        json!([
            { "command": LINT, "source": "gate" },
            { "command": "bun run preview:deploy", "source": "accept:1:1" },
        ]),
        "{out}"
    );
}

fn gate_meta_list(meta: Value) -> Value {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![accept("cargo test --test one", true, None)],
    )];
    let mut milestone =
        json!({ "id": MILESTONE, "gates": [SUITE, LINT], "external_gates": [LINT] });
    if let Value::Object(meta) = meta {
        milestone.as_object_mut().unwrap().extend(meta);
    }
    let doc = store(
        items,
        specs,
        json!({
            "milestones": [
                milestone,
                { "id": OTHER, "gates": ["cargo build --manifest-path y/Cargo.toml"] },
            ],
        }),
    );
    seed_tasks(&root, &doc);
    gate_list(&root)
}

#[test]
fn gate_meta_rerun_and_lock_are_copied_onto_the_entry_they_name() {
    let out = gate_meta_list(json!({
        "gate_reruns": [{ "gate": SUITE, "rerun": "cargo nextest run -E {ids_regex}" }],
        "gate_locks": [
            { "gate": SUITE, "lock": "target/.suite.lock" },
            { "gate": LINT, "lock": "target/.lint.lock" },
            { "gate": SUITE, "lock": "target/.cache.lock" },
        ],
    }));

    assert_eq!(
        out["commands"],
        json!([
            {
                "command": SUITE,
                "source": "gate",
                "rerun": "cargo nextest run -E {ids_regex}",
                "locks": ["target/.suite.lock", "target/.cache.lock"],
                "tier": "suite",
                "build_lock": true,
            },
            {
                "command": "cargo test --test one",
                "source": "accept:1:0",
                "tier": "suite",
                "rerun": "cargo test -- --exact {ids}",
                "build_lock": true,
            },
        ]),
        "every lock a gate declares is copied, in store order, and a stored rerun wins: {out}"
    );
    assert_eq!(
        out["held"],
        json!([{
            "command": LINT,
            "source": "gate",
            "locks": ["target/.lint.lock"],
            "tier": "cheap",
            "build_lock": true,
        }]),
        "a held gate carries its lock too: {out}"
    );
    assert!(out.get("base").is_none(), "{out}");
}

#[test]
fn gate_meta_base_prints_links_and_copies() {
    let out = gate_meta_list(json!({ "base_links": ["node_modules", "web/node_modules"] }));
    assert_eq!(
        out["base"],
        json!({ "links": ["node_modules", "web/node_modules"], "copies": [] }),
        "{out}"
    );

    let out = gate_meta_list(json!({ "base_copies": [".env"] }));
    assert_eq!(
        out["base"],
        json!({ "links": [], "copies": [".env"] }),
        "{out}"
    );
}

#[test]
fn base_overlay_and_cleanup_print_under_base() {
    let out = gate_meta_list(json!({
        "base_links": ["node_modules"],
        "base_overlays": ["web", "tools/gen"],
        "base_cleanup": "rm -rf web/dist",
    }));
    assert_eq!(
        out["base"],
        json!({
            "links": ["node_modules"],
            "copies": [],
            "overlays": ["web", "tools/gen"],
            "cleanup": "rm -rf web/dist",
        }),
        "{out}"
    );
}

#[test]
fn base_overlay_alone_makes_a_base_object() {
    let out = gate_meta_list(json!({ "base_overlays": ["web"] }));
    assert_eq!(
        out["base"],
        json!({ "links": [], "copies": [], "overlays": ["web"] }),
        "{out}"
    );

    let out = gate_meta_list(json!({ "base_cleanup": "make clean" }));
    assert_eq!(
        out["base"],
        json!({ "links": [], "copies": [], "cleanup": "make clean" }),
        "{out}"
    );
}

#[test]
fn base_overlay_absent_leaves_the_base_object_as_it_was() {
    let out = gate_meta_list(json!({ "base_copies": [".env"] }));
    assert_eq!(
        out["base"],
        json!({ "links": [], "copies": [".env"] }),
        "no overlays or cleanup key without them: {out}"
    );
}

#[test]
fn gate_meta_absent_leaves_the_list_unchanged() {
    let out = gate_meta_list(json!({}));

    assert_eq!(
        out,
        json!({
            "commands": [
                {
                    "command": SUITE,
                    "source": "gate",
                    "tier": "suite",
                    "rerun": format!("{SUITE} -- --exact {{ids}}"),
                    "build_lock": true,
                },
                {
                    "command": "cargo test --test one",
                    "source": "accept:1:0",
                    "tier": "suite",
                    "rerun": "cargo test -- --exact {ids}",
                    "build_lock": true,
                },
            ],
            "skipped": [],
            "held": [{
                "command": LINT,
                "source": "gate",
                "tier": "cheap",
                "build_lock": true,
            }],
        }),
        "no stored rerun, lock or base key without metadata, only the runner's facts: {out}"
    );
}

#[test]
fn gate_list_visual_is_absent_without_ui_states() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![accept("cargo test --test one", true, None)],
    )];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    assert!(out.get("visual").is_none(), "{out}");
    let keys: Vec<&str> = out
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["commands", "skipped"], "{out}");
}

const PROOF_CHECK: &str = "cargo nextest run --manifest-path x/Cargo.toml -E 'test(/^one::/)'";
const PROOF_COVERED: &str =
    "cargo nextest run --manifest-path x/Cargo.toml --no-tests=fail -- --exact two::a";

#[test]
fn proof_replaces_a_narrowed_gate_owned_or_covered_check() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![
            accept(PROOF_CHECK, true, None),
            accept(PROOF_COVERED, true, Some(("covered", SUITE))),
            accept("cargo test --test one", true, None),
            accept("cargo test --test two", true, Some(("covered", SUITE))),
        ],
    )];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    assert_eq!(
        out["proofs"],
        json!([
            { "task": 1, "accept": 0, "gate": SUITE, "pattern": "test(/^one::/)" },
            { "task": 1, "accept": 1, "gate": SUITE, "pattern": "test(=two::a)" },
        ]),
        "{out}"
    );
    let commands: Vec<&str> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["tier"] != "task")
        .map(|entry| entry["command"].as_str().unwrap())
        .collect();
    assert_eq!(
        commands,
        [LINT, SUITE, "cargo test --test one"],
        "a proved check is no command outside the pending task tier, an untranslatable one \
         stays: {out}"
    );
    assert_eq!(
        out["skipped"],
        json!([{ "task": 1, "accept": 3, "reason": format!("covered_by {SUITE}") }]),
        "an untranslatable covered check stays skipped: {out}"
    );
}

#[test]
fn proof_needs_a_suite_gate_of_the_same_runner_and_scope() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let other_scope = "cargo nextest run --manifest-path y/Cargo.toml -E 'test(/^one::/)'";
    let specs = vec![accept_spec(1, vec![accept(other_scope, true, None)])];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    assert!(out.get("proofs").is_none(), "{out}");
    assert!(
        out["commands"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["command"] == other_scope),
        "{out}"
    );
}

#[test]
fn proof_trailing_operator_keeps_the_check_a_command() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let and = format!("{PROOF_CHECK} &&");
    let piped = format!("{PROOF_CHECK} | grep -q PASS");
    let specs = vec![accept_spec(
        1,
        vec![accept(&and, true, None), accept(&piped, true, None)],
    )];
    seed_tasks(&root, &gate_store(items, specs));

    let out = gate_list(&root);

    assert!(out.get("proofs").is_none(), "{out}");
    let sources: Vec<(&str, &str)> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["command"].as_str().unwrap(),
                entry["source"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sources,
        [
            (LINT, "gate"),
            (SUITE, "gate"),
            (and.as_str(), "accept:1:0"),
            (piped.as_str(), "accept:1:1"),
        ],
        "{out}"
    );
}

#[test]
fn tier_orders_cheap_commands_before_suites_keeping_stored_order() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![
            accept("make check", true, None),
            accept(
                "cargo fmt --manifest-path x/Cargo.toml -- --check",
                true,
                None,
            ),
        ],
    )];
    let doc = store(
        items,
        specs,
        json!({ "milestones": [{ "id": MILESTONE, "gates": [SUITE, LINT, "cargo test"] }] }),
    );
    seed_tasks(&root, &doc);

    let out = gate_list(&root);

    let expected: Vec<(String, String)> = [
        (LINT, "cheap"),
        ("cargo fmt --manifest-path x/Cargo.toml -- --check", "cheap"),
        (SUITE, "suite"),
        ("cargo test", "suite"),
        ("make check", "suite"),
    ]
    .iter()
    .map(|(command, tier)| ((*command).to_string(), (*tier).to_string()))
    .collect();
    assert_eq!(
        tiers(&out["commands"]),
        expected,
        "an unrecognised command is a suite: {out}"
    );
    let fmt = &out["commands"][1];
    assert!(
        fmt.get("build_lock").is_none() && fmt.get("rerun").is_none(),
        "cargo fmt takes no build lock and has no rerun: {out}"
    );
    assert_eq!(out["commands"][0]["build_lock"], true, "{out}");
}

#[test]
fn rerun_default_comes_from_the_runner_unless_stored_or_declared() {
    let (_dir, root) = sandbox();
    fs::write(
        root.join(".claude/gates.toml"),
        "[[gate]]\nmatch = '^just test'\nrunner = \"nextest\"\ntimeout_s = 600\n\n\
         [[gate]]\nmatch = '^just web'\nrunner = \"vitest\"\nrerun = \"just web -- {ids}\"\n",
    )
    .unwrap();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    let doc = store(
        items,
        vec![accept_spec(1, vec![])],
        json!({
            "milestones": [{
                "id": MILESTONE,
                "gates": [SUITE, "cargo test --no-fail-fast", "just test", "just web"],
                "gate_reruns": [{ "gate": "cargo test --no-fail-fast", "rerun": "cargo test {ids}" }],
            }],
        }),
    );
    seed_tasks(&root, &doc);

    let out = gate_list(&root);

    let commands = out["commands"].as_array().unwrap();
    assert_eq!(
        commands[0]["rerun"],
        json!(format!("{SUITE} -- --exact {{ids}}")),
        "a suite with no stored rerun carries its runner's default: {out}"
    );
    assert_eq!(
        commands[1]["rerun"], "cargo test {ids}",
        "a stored rerun wins: {out}"
    );
    assert!(
        commands[2].get("rerun").is_none(),
        "a declared command gets no default rerun of its own: {out}"
    );
    assert_eq!(commands[2]["timeout_s"], 600, "{out}");
    assert_eq!(commands[2]["build_lock"], true, "{out}");
    assert_eq!(
        commands[3]["rerun"], "just web -- {ids}",
        "the declared entry's rerun: {out}"
    );
    assert_eq!(commands[3]["report"]["format"], "vitest-json", "{out}");
}

#[test]
fn gate_list_names_a_gates_config_it_cannot_read() {
    let (_dir, root) = sandbox();
    let items = vec![row(1, "pending", MILESTONE, &[], &["src/one.rs"])];
    seed_tasks(&root, &gate_store(items, vec![]));
    for bytes in [&b"\xff\xfeg\0"[..], b"nope = 1\n"] {
        write_files(&root, &[(".claude/gates.toml", bytes)]);
        let assert = cli(&root)
            .args(["--error-format", "json"])
            .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        let error = parse_json_error_envelope(&stderr);
        assert_eq!(error["kind"], "validation", "{stderr}");
        let message = error["message"].as_str().unwrap();
        assert!(message.starts_with(".claude/gates.toml: "), "{message}");
    }
}

/// Seeds a milestone gating `just test` whose row 1 holds `files`, with a
/// committed gates config declaring it a suite and a working-tree one
/// declaring it cheap.
fn gates_head_fixture(root: &Path, files: &[&str]) -> bool {
    if !git_available() {
        eprintln!("skipping: no git found");
        return false;
    }
    let config = root.join(".claude/gates.toml");
    fs::write(
        &config,
        "[[gate]]\nmatch = '^just test'\nrunner = \"nextest\"\n",
    )
    .unwrap();
    let add = git_command(root)
        .args(["add", "-f", ".claude/gates.toml"])
        .output()
        .unwrap();
    assert!(
        add.status.success(),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );
    committed(root).expect("git is available");
    fs::write(
        &config,
        "[[gate]]\nmatch = '^just test'\ntier = \"cheap\"\n",
    )
    .unwrap();
    let items = vec![
        row(1, "pending", MILESTONE, &[], files),
        row(2, "pending", OTHER, &[], &[".claude/gates.toml"]),
    ];
    let doc = store(
        items,
        vec![],
        json!({ "milestones": [
            { "id": MILESTONE, "gates": ["just test", LINT] },
            { "id": OTHER, "gates": ["just test"] },
        ]}),
    );
    seed_tasks(root, &doc);
    true
}

#[test]
fn gates_head_is_read_for_a_milestone_whose_row_holds_the_config() {
    let (_dir, root) = sandbox();
    if !gates_head_fixture(&root, &["src/one.rs", ".claude/gates.toml"]) {
        return;
    }

    let out = gate_list(&root);

    assert_eq!(out["gates_config"], "head", "{out}");
    assert_eq!(
        tiers(&out["commands"]),
        [
            (LINT.to_string(), "cheap".to_string()),
            ("just test".to_string(), "suite".to_string()),
        ],
        "the committed entry, not the working tree's, decides the tier: {out}"
    );
}

#[test]
fn a_gates_config_entry_with_a_doubled_slash_is_held() {
    let (_dir, root) = sandbox();
    if !gates_head_fixture(&root, &["src/one.rs", ".claude//gates.toml"]) {
        return;
    }

    let out = gate_list(&root);

    assert_eq!(out["gates_config"], "head", "{out}");
}

#[test]
fn gates_head_is_not_read_for_any_other_milestone() {
    let (_dir, root) = sandbox();
    if !gates_head_fixture(&root, &["src/one.rs"]) {
        return;
    }

    let out = gate_list(&root);

    assert!(out.get("gates_config").is_none(), "{out}");
    assert_eq!(
        tiers(&out["commands"]),
        [
            ("just test".to_string(), "cheap".to_string()),
            (LINT.to_string(), "cheap".to_string()),
        ],
        "the working tree's entry decides the tier, stored order kept inside it: {out}"
    );
}

const WORKER_ONE: &str = "grep -q one src/one.rs";
const WORKER_TWO: &str = "grep -q two src/one.rs";
const ONE_TEXT: &str = "one two\n";

/// Row 1 holds `src/one.rs` and owns two worker checks, its task-check's
/// `c1` and `c2`.
fn pending_fixture(root: &Path) {
    write(root, "src/one.rs", ONE_TEXT);
    let items = vec![row(1, "done", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![
            accept(WORKER_ONE, false, None),
            accept(WORKER_TWO, false, None),
        ],
    )];
    seed_tasks(root, &gate_store(items, specs));
}

/// The digest `plan task-check` takes over row 1's one file holding `text`.
fn one_digest(text: &str) -> String {
    hex_digest(format!("src/one.rs\0{text}\0").as_bytes())
}

/// Writes task `task`'s `task-result.json` with one worker check per
/// `(command, outcome)`.
fn write_task_result(root: &Path, task: u32, digest: &str, checks: &[(&str, &str)]) {
    let outcome = if checks.is_empty() {
        "no_checks"
    } else if checks
        .iter()
        .all(|(_, outcome)| ["pass", "fixed", "flaky", "noise"].contains(outcome))
    {
        "pass"
    } else {
        "fail"
    };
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
    write(
        root,
        &format!(".implement-runs/{TASKS_SLUG}/checks/task-{task}/task-result.json"),
        &json!({ "task": task, "digest": digest, "outcome": outcome, "checks": checks })
            .to_string(),
    );
}

/// Each tier `task` entry's `(command, source)`.
fn task_tier(out: &Value) -> Vec<(String, String)> {
    out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["tier"] == "task")
        .map(|entry| {
            (
                entry["command"].as_str().unwrap().to_string(),
                entry["source"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
        .collect()
}

#[test]
fn pending_missing_result_lists_every_check_first() {
    let (_dir, root) = sandbox();
    pending_fixture(&root);

    let out = gate_list(&root);

    assert_eq!(
        task_tier(&out),
        pairs(&[(WORKER_ONE, "task:1:c1"), (WORKER_TWO, "task:1:c2")]),
        "a row whose worker never made the call has every check pending: {out}"
    );
    assert_eq!(out["commands"][0]["kind"], "accept", "{out}");
    assert_eq!(
        tiers(&out["commands"])[2..],
        pairs(&[(LINT, "cheap"), (SUITE, "suite")]),
        "the task tier runs before every other: {out}"
    );
}

#[test]
fn pending_failed_check_is_listed_and_a_passed_fresh_one_is_not() {
    let (_dir, root) = sandbox();
    pending_fixture(&root);
    write_task_result(
        &root,
        1,
        &one_digest(ONE_TEXT),
        &[(WORKER_ONE, "pass"), (WORKER_TWO, "fail")],
    );

    let out = gate_list(&root);

    assert_eq!(
        task_tier(&out),
        pairs(&[(WORKER_TWO, "task:1:c2")]),
        "{out}"
    );
}

#[test]
fn pending_noise_check_is_listed() {
    let (_dir, root) = sandbox();
    pending_fixture(&root);
    write_task_result(
        &root,
        1,
        &one_digest(ONE_TEXT),
        &[(WORKER_ONE, "noise"), (WORKER_TWO, "flaky")],
    );

    let out = gate_list(&root);

    assert_eq!(
        task_tier(&out),
        pairs(&[(WORKER_ONE, "task:1:c1")]),
        "a check that failed on another row's file still runs; a flaky pass does not: {out}"
    );
}

#[test]
fn pending_stale_result_lists_every_check() {
    let (_dir, root) = sandbox();
    pending_fixture(&root);
    write_task_result(
        &root,
        1,
        &one_digest(ONE_TEXT),
        &[(WORKER_ONE, "pass"), (WORKER_TWO, "pass")],
    );
    write(&root, "src/one.rs", "one two three\n");

    let out = gate_list(&root);

    assert_eq!(
        task_tier(&out),
        pairs(&[(WORKER_ONE, "task:1:c1"), (WORKER_TWO, "task:1:c2")]),
        "a pass taken before a later edit runs again: {out}"
    );
}

#[test]
fn pending_passed_and_fresh_checks_are_left_out() {
    let (_dir, root) = sandbox();
    pending_fixture(&root);
    write_task_result(
        &root,
        1,
        &one_digest(ONE_TEXT),
        &[(WORKER_ONE, "pass"), (WORKER_TWO, "fixed")],
    );

    let out = gate_list(&root);

    assert!(task_tier(&out).is_empty(), "{out}");
    assert_eq!(
        tiers(&out["commands"]),
        pairs(&[(LINT, "cheap"), (SUITE, "suite")]),
        "{out}"
    );
}

#[test]
fn pending_task_result_file_keeps_its_credit_beside_a_runner_result() {
    let (_dir, root) = sandbox();
    pending_fixture(&root);
    write_task_result(
        &root,
        1,
        &one_digest(ONE_TEXT),
        &[(WORKER_ONE, "pass"), (WORKER_TWO, "pass")],
    );
    let runner = json!({
        "counts": { "pass": 0, "fixed": 0, "flaky": 0, "fail": 0, "timeout": 0, "not_run": 2 },
        "stopped_after_tier": null,
        "commands": [
            { "id": "c1", "command": WORKER_ONE, "outcome": "not_run", "reason": "stopped" },
            { "id": "c2", "command": WORKER_TWO, "outcome": "not_run", "reason": "stopped" },
        ],
    });
    write(
        &root,
        &format!(".implement-runs/{TASKS_SLUG}/checks/task-1/result.json"),
        &runner.to_string(),
    );

    let out = gate_list(&root);

    assert!(
        task_tier(&out).is_empty(),
        "the runner's own result.json takes no credit from the task's record: {out}"
    );
}

#[test]
fn pending_files_form_carries_its_fix_and_a_listed_command_is_not_repeated() {
    let (_dir, root) = sandbox();
    write(
        &root,
        ".claude/gates.toml",
        "[[gate]]\nmatch = '^sh fmt\\.sh --all$'\ntier = \"cheap\"\n\
         files = \"sh fmt.sh --check {files}\"\nfix = \"sh fmt.sh --apply {files}\"\n\
         paths = [\"src/*.rs\"]\n",
    );
    write(&root, "src/one.rs", ONE_TEXT);
    let items = vec![row(1, "done", MILESTONE, &[], &["src/one.rs"])];
    let specs = vec![accept_spec(
        1,
        vec![accept("cargo test --test one", true, None)],
    )];
    let doc = store(
        items,
        specs,
        json!({ "milestones": [{ "id": MILESTONE, "gates": ["sh fmt.sh --all", SUITE] }] }),
    );
    seed_tasks(&root, &doc);

    let out = gate_list(&root);

    let first = &out["commands"][0];
    assert_eq!(first["command"], "sh fmt.sh --check src/one.rs", "{out}");
    assert_eq!(first["source"], "task:1:c1", "{out}");
    assert_eq!(first["kind"], "format", "{out}");
    assert_eq!(first["fix"], "sh fmt.sh --apply src/one.rs", "{out}");
    let commands: Vec<&str> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["command"].as_str().unwrap())
        .collect();
    assert_eq!(
        commands
            .iter()
            .filter(|command| **command == "cargo test --test one")
            .count(),
        1,
        "a gate-owned check the list already runs is not added to the task tier: {out}"
    );
}

const SCOPE: &str = "fixture";
const SCOPE_STORE: &str = ".claude/review/fixture.toml";

fn flow_store() -> String {
    format!(
        ".claude/flows/{TASKS_SLUG}/{}",
        tomlctl::layout::REVIEW_STORE_FILE
    )
}

fn link(row: u32, store: &str, fixes: &[&str]) -> Value {
    json!({ "ref": format!("row-{row}"), "store": store, "fixes": fixes, "settles": [] })
}

fn finding(id: &str, kind: &str) -> Value {
    json!({
        "id": id, "family": "code", "kind": kind, "status": "scheduled", "route": "verifier",
    })
}

fn defect(id: &str) -> Value {
    finding(id, "defect")
}

fn reproduction(finding: &str, milestone: &str, round: u32, verdict: &str) -> Value {
    json!({
        "finding": finding, "flow": TASKS_SLUG, "milestone": milestone, "round": round,
        "task": "row-1", "verdict": verdict, "by": "verifier",
    })
}

fn seed_review(root: &Path, rel: &str, findings: Vec<Value>, reproductions: Vec<Value>) {
    let mut doc = json!({ "schema_version": 3, "findings": findings });
    if !reproductions.is_empty() {
        doc["reproductions"] = json!(reproductions);
    }
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, toml::to_string(&doc).unwrap()).unwrap();
}

fn plain_spec(id: u32) -> Value {
    spec(id, "lite", json!([]))
}

/// Seeds the milestone's rows, each with a spec, and the given links.
fn seed_apply_rows(root: &Path, rows: Vec<Value>, links: Vec<Value>) {
    let specs = rows
        .iter()
        .map(|row| plain_spec(u32::try_from(row["id"].as_u64().unwrap()).unwrap()))
        .collect();
    seed_tasks(root, &store(rows, specs, json!({ "finding_links": links })));
}

fn reproduce_units(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "reproduce-units", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE])
        .args(flags)
        .assert()
}

fn launches(root: &Path, flags: &[&str]) -> Vec<Value> {
    let out = stdout_json(&reproduce_units(root, flags).success());
    out["launches"].as_array().unwrap().clone()
}

/// Each unit of a launch as `(task, findings)`.
fn unit_findings(launch: &Value) -> Vec<(String, Vec<String>)> {
    launch["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|unit| {
            let findings = unit["findings"]
                .as_array()
                .unwrap()
                .iter()
                .map(|f| f.as_str().unwrap().to_string())
                .collect();
            (unit["task"].as_str().unwrap().to_string(), findings)
        })
        .collect()
}

fn refusal(root: &Path, flags: &[&str]) -> String {
    let assert = reproduce_units(root, flags).failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    let error = parse_json_error_envelope(&stderr);
    assert_eq!(error["kind"], "validation", "{stderr}");
    error["message"].as_str().unwrap().to_string()
}

#[test]
fn reproduce_units_give_a_shared_finding_to_the_highest_row() {
    let (_dir, root) = sandbox();
    let rows = vec![
        row(3, "done", MILESTONE, &[], &["src/three.rs"]),
        row(1, "done", MILESTONE, &[], &["src/one.rs"]),
        row(2, "done", MILESTONE, &[], &["src/two.rs"]),
        row(4, "done", OTHER, &[], &["src/four.rs"]),
        row(5, "done", MILESTONE, &[], &["src/five.rs"]),
    ];
    let mut settle = link(5, SCOPE_STORE, &[]);
    settle["settles"] = json!(["F5"]);
    let links = vec![
        link(1, SCOPE_STORE, &["F1", "F2"]),
        link(3, SCOPE_STORE, &["F2"]),
        link(2, SCOPE_STORE, &["F3"]),
        link(4, SCOPE_STORE, &["F2", "F4"]),
        settle,
    ];
    seed_apply_rows(&root, rows, links);
    let findings = ["F1", "F2", "F3", "F4", "F5"]
        .iter()
        .map(|id| defect(id))
        .collect();
    seed_review(&root, SCOPE_STORE, findings, Vec::new());
    let before = fs::read(root.join(SCOPE_STORE)).unwrap();

    let launches = launches(&root, &[]);

    assert_eq!(launches.len(), 1, "{launches:?}");
    assert_eq!(
        unit_findings(&launches[0]),
        [
            ("row-1".to_string(), vec!["F1".to_string()]),
            ("row-2".to_string(), vec!["F3".to_string()]),
            ("row-3".to_string(), vec!["F2".to_string()]),
        ],
        "F2 goes to row 3 alone, another milestone's row is ignored and a settles link \
         makes no unit: {launches:?}"
    );
    assert_eq!(launches[0]["units"][2]["files"], json!(["src/three.rs"]));
    assert_eq!(
        fs::read(root.join(SCOPE_STORE)).unwrap(),
        before,
        "the verb writes nothing"
    );
}

#[test]
fn reproduce_units_one_launch_per_store() {
    let (_dir, root) = sandbox();
    let flow_store = flow_store();
    let rows = vec![
        row(1, "done", MILESTONE, &[], &["src/one.rs"]),
        row(2, "done", MILESTONE, &[], &["src/two.rs"]),
    ];
    let links = vec![
        link(1, SCOPE_STORE, &["F1"]),
        link(1, &flow_store, &["F7"]),
        link(2, &flow_store, &["F8"]),
    ];
    seed_apply_rows(&root, rows, links);
    seed_review(&root, SCOPE_STORE, vec![defect("F1")], Vec::new());
    seed_review(
        &root,
        &flow_store,
        vec![defect("F7"), defect("F8")],
        vec![reproduction("F7", MILESTONE, 1, "reproduces")],
    );

    let launches = launches(&root, &[]);

    let stores: Vec<&Value> = launches.iter().map(|l| &l["store"]).collect();
    assert_eq!(
        stores,
        [&json!({ "slug": TASKS_SLUG }), &json!({ "scope": SCOPE })],
        "{launches:?}"
    );
    assert_eq!(
        launches[0]["run_dir"],
        format!(".review-runs/apply-{TASKS_SLUG}-{MILESTONE}-2-{TASKS_SLUG}")
    );
    assert_eq!(
        launches[1]["run_dir"],
        format!(".review-runs/apply-{TASKS_SLUG}-{MILESTONE}-1-{SCOPE}"),
        "a second store gets its own directory and its own round"
    );
    assert_eq!(
        unit_findings(&launches[0]),
        [
            ("row-1".to_string(), vec!["F7".to_string()]),
            ("row-2".to_string(), vec!["F8".to_string()]),
        ]
    );
    assert_eq!(
        unit_findings(&launches[1]),
        [("row-1".to_string(), vec!["F1".to_string()])]
    );
}

#[test]
fn reproduce_units_round_follows_the_store() {
    let (_dir, root) = sandbox();
    seed_apply_rows(
        &root,
        vec![row(1, "done", MILESTONE, &[], &["src/one.rs"])],
        vec![link(1, SCOPE_STORE, &["F1"])],
    );
    let mut elsewhere = reproduction("F1", MILESTONE, 9, "gone");
    elsewhere["flow"] = json!("another-flow");
    seed_review(
        &root,
        SCOPE_STORE,
        vec![defect("F1")],
        vec![
            reproduction("F1", MILESTONE, 2, "reproduces"),
            reproduction("F1", MILESTONE, 1, "reproduces"),
            reproduction("F1", OTHER, 7, "gone"),
            elsewhere,
        ],
    );

    let launches = launches(&root, &[]);

    assert_eq!(
        launches[0]["round"], 3,
        "one past this flow and milestone's highest round"
    );
    assert_eq!(
        launches[0]["run_dir"],
        format!(".review-runs/apply-{TASKS_SLUG}-{MILESTONE}-3"),
        "a single store adds no suffix"
    );
}

#[test]
fn reproduce_units_leave_out_every_cleanup() {
    let (_dir, root) = sandbox();
    let flow_store = flow_store();
    let rows = (1..=3)
        .map(|id| row(id, "done", MILESTONE, &[], &["src/lib.rs"]))
        .collect();
    let links = vec![
        link(1, SCOPE_STORE, &["F1", "F2"]),
        link(2, SCOPE_STORE, &["F3"]),
        link(3, &flow_store, &["F7"]),
    ];
    seed_apply_rows(&root, rows, links);
    let mut minor = defect("F1");
    minor["severity"] = json!("minor");
    seed_review(
        &root,
        SCOPE_STORE,
        vec![minor, finding("F2", "cleanup"), finding("F3", "cleanup")],
        Vec::new(),
    );
    seed_review(
        &root,
        &flow_store,
        vec![finding("F7", "cleanup")],
        Vec::new(),
    );

    let mixed = launches(&root, &[]);

    assert_eq!(
        mixed.len(),
        1,
        "a store of cleanups gets no launch: {mixed:?}"
    );
    assert_eq!(
        unit_findings(&mixed[0]),
        [("row-1".to_string(), vec!["F1".to_string()])]
    );
    assert_eq!(
        mixed[0]["run_dir"],
        format!(".review-runs/apply-{TASKS_SLUG}-{MILESTONE}-1"),
        "a store with no unit adds no suffix"
    );
    let message = refusal(
        &root,
        &["--relaunch", "1", "--round", "1", "--task", "row-2"],
    );
    assert!(message.contains("row-2"), "{message}");

    seed_review(
        &root,
        SCOPE_STORE,
        ["F1", "F2", "F3"]
            .iter()
            .map(|id| finding(id, "cleanup"))
            .collect(),
        Vec::new(),
    );
    assert!(launches(&root, &[]).is_empty());
}

#[test]
fn reproduce_units_relaunch_gets_its_own_run_dir() {
    let (_dir, root) = sandbox();
    seed_apply_rows(
        &root,
        vec![row(1, "done", MILESTONE, &[], &["src/one.rs"])],
        vec![link(1, SCOPE_STORE, &["F1"])],
    );
    seed_review(&root, SCOPE_STORE, vec![defect("F1")], Vec::new());

    let first = launches(&root, &[]);
    let relaunch = launches(
        &root,
        &["--relaunch", "1", "--round", "1", "--task", "row-1"],
    );
    let second = launches(
        &root,
        &["--relaunch", "2", "--round", "1", "--task", "row-1"],
    );

    let dirs: Vec<&str> = [&first, &relaunch, &second]
        .iter()
        .map(|l| l[0]["run_dir"].as_str().unwrap())
        .collect();
    let base = format!(".review-runs/apply-{TASKS_SLUG}-{MILESTONE}-1");
    assert_eq!(
        dirs,
        [base.clone(), format!("{base}-r1"), format!("{base}-r2")],
        "no relaunch shares a directory with the launch before it"
    );
}

#[test]
fn reproduce_units_relaunch_keeps_its_round_and_named_units() {
    let (_dir, root) = sandbox();
    let rows = (1..=3)
        .map(|id| row(id, "done", MILESTONE, &[], &["src/lib.rs"]))
        .collect();
    let links = vec![
        link(1, SCOPE_STORE, &["F1"]),
        link(2, SCOPE_STORE, &["F2"]),
        link(3, SCOPE_STORE, &["F3"]),
    ];
    seed_apply_rows(&root, rows, links);
    seed_review(
        &root,
        SCOPE_STORE,
        vec![defect("F1"), defect("F2"), defect("F3")],
        vec![
            reproduction("F1", MILESTONE, 2, "gone"),
            reproduction("F2", MILESTONE, 3, "reproduces"),
        ],
    );

    let launches = launches(
        &root,
        &["--relaunch", "1", "--round", "2", "--task", "row-1,row-3"],
    );

    assert_eq!(
        launches[0]["round"], 2,
        "the relaunched round, not a new one"
    );
    assert_eq!(
        unit_findings(&launches[0]),
        [
            ("row-1".to_string(), vec!["F1".to_string()]),
            ("row-3".to_string(), vec!["F3".to_string()]),
        ]
    );

    let message = refusal(&root, &["--round", "2"]);
    assert!(message.contains("only with `--relaunch`"), "{message}");
    let message = refusal(&root, &["--task", "row-1"]);
    assert!(message.contains("only with `--relaunch`"), "{message}");
    let message = refusal(&root, &["--relaunch", "1", "--task", "row-1"]);
    assert!(message.contains("--round"), "{message}");
    let message = refusal(&root, &["--relaunch", "1", "--round", "2"]);
    assert!(message.contains("--task"), "{message}");
    let message = refusal(
        &root,
        &["--relaunch", "1", "--round", "2", "--task", "row-1,row-9"],
    );
    assert!(message.contains("row-9"), "{message}");
}

#[test]
fn reproduce_units_since_launch_filters() {
    let (_dir, root) = sandbox();
    let rows = vec![
        row(1, "done", MILESTONE, &[], &["src/one.rs"]),
        row(2, "done", MILESTONE, &[], &["src/two.rs"]),
        row(3, "done", MILESTONE, &[], &["src/three.rs"]),
        row(4, "done", MILESTONE, &[], &["src/four.rs"]),
        row(5, "done", MILESTONE, &[], &["src/four.rs", "tests/four.rs"]),
    ];
    let links = vec![
        link(1, SCOPE_STORE, &["F1"]),
        link(2, SCOPE_STORE, &["F2"]),
        link(3, SCOPE_STORE, &["F3"]),
        link(4, SCOPE_STORE, &["F4"]),
    ];
    seed_apply_rows(&root, rows, links);
    seed_review(
        &root,
        SCOPE_STORE,
        vec![defect("F1"), defect("F2"), defect("F3"), defect("F4")],
        vec![
            reproduction("F1", MILESTONE, 1, "reproduces"),
            reproduction("F1", MILESTONE, 2, "gone"),
            reproduction("F2", MILESTONE, 1, "gone"),
            reproduction("F2", MILESTONE, 2, "reproduces"),
            reproduction("F4", MILESTONE, 1, "gone"),
        ],
    );
    let plan = root
        .join(".claude")
        .join("flows")
        .join(TASKS_SLUG)
        .join("plan.toml");
    let run = |step: &str, hour: u32, extra: &str| {
        format!(
            "[[run]]\nstep = \"{step}:{MILESTONE}\"\nrun_id = \"\"\n\
             started = 2026-11-10T{hour:02}:00:00Z\nfinished = 2026-11-10T{hour:02}:30:00Z\n\
             skip_reason = \"\"\n{extra}\n"
        )
    };
    let skipped = format!(
        "[[run]]\nstep = \"implement:{MILESTONE}\"\nrun_id = \"\"\n\
         started = 2026-11-10T09:00:00Z\nfinished = \"\"\nskip_reason = \"nothing to run\"\n"
    );
    let kept = |runs: &[String]| -> Vec<String> {
        fs::write(
            &plan,
            format!("schema_version = 2\n\n{}\n{skipped}", runs.join("\n")),
        )
        .unwrap();
        launches(&root, &["--since-launch"])
            .iter()
            .flat_map(unit_findings)
            .map(|(task, _)| task)
            .collect()
    };
    let first = run("implement", 0, "tasks = [1, 2, 3]");
    let checked = run("reproduce", 1, "outcome = \"ok\"");

    assert_eq!(
        kept(&[
            first.clone(),
            checked.clone(),
            run("implement", 2, "tasks = [5]"),
        ]),
        ["row-2", "row-3", "row-4"],
        "row 1 is gone and untouched since the check; row 2 still reproduces, row 3 has no \
         verdict, and row 4 is gone but shares a file with a row dispatched since"
    );
    assert_eq!(
        kept(&[
            first.clone(),
            checked.clone(),
            run("implement", 2, "tasks = [1, 5]"),
            run("implement", 3, "tasks = [5]"),
        ]),
        ["row-1", "row-2", "row-3", "row-4"],
        "a relaunch of row 5 alone does not hide row 1, sent by the launch before it"
    );
    assert_eq!(
        kept(&[
            first.clone(),
            run(
                "reproduce",
                1,
                "outcome = \"abandoned\"\nreason = \"session lost\"",
            ),
            run("implement", 2, "tasks = [5]"),
        ]),
        ["row-1", "row-2", "row-3", "row-4"],
        "an abandoned check rules out no launch before it"
    );
    assert_eq!(
        kept(&[
            first.clone(),
            checked.clone(),
            run("implement", 2, "tasks = [5]"),
            run("reproduce", 3, "outcome = \"errors\""),
        ]),
        ["row-2", "row-3", "row-4"],
        "a check that finished `errors` does not hide row 4, dispatched since the last `ok` one"
    );
    assert_eq!(
        kept(&[run("implement", 0, "tasks = [1]")]),
        ["row-1", "row-2", "row-3"],
        "with no check, every launch counts"
    );
    assert_eq!(
        kept(&[
            first,
            checked,
            run("implement", 2, ""),
            run("implement", 3, "tasks = [5]"),
        ])
        .len(),
        4,
        "a counted run that stored no task ids rules no unit out"
    );
}

#[test]
fn reproduce_units_entry_matches_the_pipeline_args() {
    let (_dir, root) = sandbox();
    seed_apply_rows(
        &root,
        vec![row(1, "done", MILESTONE, &[], &["src/one.rs"])],
        vec![link(1, SCOPE_STORE, &["F1"])],
    );
    seed_review(&root, SCOPE_STORE, vec![defect("F1")], Vec::new());

    let launches = launches(&root, &[]);

    assert_eq!(
        launches,
        [json!({
            "mode": "reproduce",
            "store": { "scope": SCOPE },
            "flow": TASKS_SLUG,
            "milestone": MILESTONE,
            "round": 1,
            "run_dir": format!(".review-runs/apply-{TASKS_SLUG}-{MILESTONE}-1"),
            "units": [{
                "task": "row-1",
                "files": ["src/one.rs"],
                "findings": ["F1"],
            }],
        })],
        "the store is an object and the task the row's ref, as the reproduce mode \
         validates them"
    );
}

fn schedule(root: &Path) -> Value {
    stdout_json(
        &cli(root)
            .args(["plan", "emit", "schedule", "--slug", TASKS_SLUG])
            .assert()
            .success(),
    )
}

fn state_of(out: &Value, id: &str) -> Value {
    let entry = out["milestones"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
        .unwrap_or_else(|| panic!("no milestone {id} in {out}"));
    json!({ "state": entry["state"], "on": entry["on"] })
}

#[test]
fn schedule_picks_the_runnable_milestone_and_reports_why_the_rest_wait() {
    let (_dir, root) = sandbox();
    let mut items = vec![
        row(1, "done", "A", &[], &["src/one.rs"]),
        row(2, "pending", "B", &[1], &["src/two.rs"]),
        row(3, "pending", "C", &[1], &["src/three.rs"]),
        row(4, "pending", "D", &[2, 3], &["src/four.rs"]),
    ];
    items[0]["agent"] = json!("plan-worker-lite");
    items[0]["commit"] = json!("abc1234");
    let specs = (1..=4).map(|id| spec(id, "lite", json!([]))).collect();
    let milestones = json!([
        { "id": "A", "rationale": "first" },
        { "id": "B", "rationale": "deferred" },
        { "id": "C", "rationale": "ready" },
        { "id": "D", "rationale": "last" },
    ]);
    let extra = json!({
        "milestones": [
            { "id": "B", "elaboration": "deferred", "defer_reason": "later", "gates": [] },
        ],
    });
    let store_path = seed_tasks(&root, &store_in(milestones, items, specs, extra));
    fs::write(
        store_path.with_file_name("plan.toml"),
        "schema_version = 2\n",
    )
    .unwrap();

    let out = schedule(&root);
    assert_eq!(out["pick"], "C", "{out}");
    assert_eq!(state_of(&out, "A")["state"], "done");
    assert_eq!(
        state_of(&out, "B"),
        json!({ "state": "deferred", "on": [] })
    );
    assert_eq!(state_of(&out, "C")["state"], "runnable");
    assert_eq!(
        state_of(&out, "D"),
        json!({ "state": "waiting", "on": ["B", "C"] })
    );

    run_start(&root, &["--step", "elaborate:B"]).success();
    let out = schedule(&root);
    assert_eq!(state_of(&out, "B")["state"], "elaborating", "{out}");
    assert_eq!(out["pick"], "C", "{out}");

    cli(&root)
        .args(["plan", "milestone", "update", "--slug", TASKS_SLUG])
        .args(["--id", "C", "--after", "B"])
        .assert()
        .success();
    let out = schedule(&root);
    assert_eq!(out["pick"], "", "{out}");
    assert_eq!(
        state_of(&out, "C"),
        json!({ "state": "waiting", "on": ["B"] })
    );
}

#[test]
fn launch_args_need_a_commit_stamp_on_a_need_outside_the_milestone() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let build = |commit: &str| {
        let mut items = vec![
            row(1, "done", OTHER, &[], &["src/one.rs"]),
            row(2, "pending", MILESTONE, &[1], &["src/two.rs"]),
        ];
        items[0]["commit"] = json!(commit);
        let specs = vec![spec(1, "lite", json!([])), spec(2, "lite", json!([]))];
        store(items, specs, json!({}))
    };

    seed_tasks(&root, &build(""));
    let out = stdout_json(&launch_args(&root, &[]).success());
    assert_eq!(
        dropped(&out),
        [(2, "need-not-committed:1".to_string())],
        "{out}"
    );

    seed_tasks(&root, &build("abc1234"));
    let out = stdout_json(&launch_args(&root, &[]).success());
    let ids: Vec<u64> = out["args"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, [2], "{out}");
}

const GENERATORS: &str = r#"
[[generators]]
id = "tokens"
inputs = ["src/tokens.css"]
outputs = ["src/tokens.gen.ts"]
regenerate = "bun run tokens"
check = "bun run tokens --check"
"#;

fn seed_generators(root: &Path, text: &str) {
    fs::write(root.join(".claude/generated.toml"), text).unwrap();
}

fn generated_fixture(root: &Path, files: &[&str]) {
    let items = vec![row(1, "pending", MILESTONE, &[], files)];
    let specs = vec![accept_spec(1, vec![accept(LINT, true, None)])];
    seed_tasks(root, &gate_store(items, specs));
}

#[test]
fn gate_list_appends_a_touched_generators_check() {
    let (_dir, root) = sandbox();
    seed_generators(&root, GENERATORS);
    generated_fixture(&root, &["src/tokens.css"]);

    let out = gate_list(&root);

    assert_eq!(
        without_facts(&out["commands"]),
        json!([
            { "command": LINT, "source": "gate" },
            { "command": SUITE, "source": "gate" },
            { "command": "bun run tokens --check", "source": "generated:tokens" },
        ]),
        "{out}"
    );
}

#[test]
fn gate_list_omits_an_untouched_generators_check() {
    let (_dir, root) = sandbox();
    seed_generators(&root, GENERATORS);
    generated_fixture(&root, &["src/other.rs"]);

    let out = gate_list(&root);

    assert_eq!(without_facts(&out["commands"]), full_list(), "{out}");
}

fn plan_path(root: &Path) -> std::path::PathBuf {
    root.join(".claude")
        .join("flows")
        .join(TASKS_SLUG)
        .join("plan.toml")
}

/// Writes each `(path, bytes)` under the root.
fn write_files(root: &Path, files: &[(&str, &[u8])]) {
    for (path, bytes) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
}

/// Seeds row 1 of the milestone holding `paths`, and a plan store whose round 1
/// failed `SUITE`, passed `LINT`, and recorded `tree` as each path's bytes then.
fn seed_round(root: &Path, paths: &[&str], tree: &[(&str, &[u8])]) {
    let items = vec![row(1, "pending", MILESTONE, &[], paths)];
    let specs = vec![accept_spec(1, vec![accept(LINT, true, None)])];
    seed_tasks(root, &gate_store(items, specs));
    let mut plan = format!(
        "schema_version = 7\n\n[[gate_round]]\nmilestone = \"{MILESTONE}\"\nround = 1\nseq = 1\n\
         at = 2026-11-20T10:00:00Z\noutcome = \"fail\"\n\n\
         [[gate_round.commands]]\ncommand = \"{SUITE}\"\noutcome = \"fail\"\n\n\
         [[gate_round.commands]]\ncommand = \"{LINT}\"\noutcome = \"pass\"\n"
    );
    for (path, bytes) in tree {
        let stripped: Vec<u8> = bytes
            .iter()
            .copied()
            .filter(|byte| !byte.is_ascii_whitespace())
            .collect();
        plan.push_str(&format!(
            "\n[[gate_round.tree]]\npath = \"{path}\"\nraw = \"{}\"\nstripped = \"{}\"\n",
            common::hex_digest(bytes),
            common::hex_digest(&stripped)
        ));
    }
    fs::write(plan_path(root), plan).unwrap();
}

fn gate_list_after_round(root: &Path) -> Value {
    stdout_json(
        &cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE, "--after-round", "1"])
            .assert()
            .success(),
    )
}

/// The gate list of [`gate_store`]'s milestone, less its runner facts.
fn full_list() -> Value {
    json!([
        { "command": LINT, "source": "gate" },
        { "command": SUITE, "source": "gate" },
    ])
}

const BEFORE_RS: &[u8] = b"fn a() {\n    b();\n}\n";

#[test]
fn gate_list_after_a_whitespace_only_round_runs_only_what_failed() {
    let (_dir, root) = sandbox();
    let path = "src/a.rs";
    write_files(&root, &[(path, BEFORE_RS)]);
    seed_round(&root, &[path], &[(path, BEFORE_RS)]);
    write_files(&root, &[(path, b"fn a() {\n        b();\n}\n\n")]);

    let out = gate_list_after_round(&root);

    assert_eq!(
        without_facts(&out["commands"]),
        json!([{ "command": SUITE, "source": "gate" }]),
        "{out}"
    );
    assert_eq!(
        without_facts(&out["carried"]),
        json!([{ "command": LINT, "source": "gate" }]),
        "{out}"
    );
    assert_eq!(out["narrowed"], true, "{out}");
}

#[test]
fn gate_list_after_round_keeps_the_full_list_on_any_other_change() {
    let md = "docs/a.md";
    let cases: [(&str, &[&str], &[u8], bool); 4] = [
        (
            "a whitespace change to a markdown file",
            &[md],
            b"# A\n\n  b\n",
            true,
        ),
        (
            "a token change",
            &["src/a.rs"],
            b"fn a() {\n    c();\n}\n",
            true,
        ),
        (
            "a path with no tree entry",
            &["src/a.rs", "src/b.rs"],
            BEFORE_RS,
            true,
        ),
        ("a round with no tree", &["src/a.rs"], BEFORE_RS, false),
    ];
    for (case, paths, after, with_tree) in cases {
        let (_dir, root) = sandbox();
        let first = paths[0];
        let before: &[u8] = if first == md {
            b"# A\n\nb\n"
        } else {
            BEFORE_RS
        };
        write_files(&root, &[(first, before)]);
        let tree: Vec<(&str, &[u8])> = if with_tree {
            vec![(first, before)]
        } else {
            Vec::new()
        };
        seed_round(&root, paths, &tree);
        write_files(&root, &[(first, after)]);

        let out = gate_list_after_round(&root);

        assert_eq!(
            without_facts(&out["commands"]),
            full_list(),
            "{case}: {out}"
        );
        assert!(out.get("carried").is_none(), "{case}: {out}");
        assert_eq!(out["narrowed"], false, "{case}: {out}");
    }
}

#[test]
fn carry_folder_entry_keeps_the_full_list_when_a_file_beneath_it_changed() {
    for entry in ["pkg", "pkg/"] {
        let (_dir, root) = sandbox();
        write_files(&root, &[("pkg/a.rs", BEFORE_RS)]);
        seed_round(&root, &[entry], &[]);
        let mut plan = fs::read_to_string(plan_path(&root)).unwrap();
        plan.push_str(&format!(
            "\n[[gate_round.tree]]\npath = \"{entry}\"\nraw = \"deleted\"\nstripped = \"deleted\"\n"
        ));
        fs::write(plan_path(&root), plan).unwrap();
        write_files(&root, &[("pkg/a.rs", b"fn a() {\n    c();\n}\n")]);

        let out = gate_list_after_round(&root);

        assert_eq!(
            without_facts(&out["commands"]),
            full_list(),
            "{entry}: {out}"
        );
        assert!(out.get("carried").is_none(), "{entry}: {out}");
        assert_eq!(out["narrowed"], false, "{entry}: {out}");
    }
}

#[test]
fn launch_args_mark_a_task_whose_worker_runs_a_building_check() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", MILESTONE, &[], &["src/two.rs"]),
    ];
    let specs = vec![
        accept_spec(
            1,
            vec![accept(
                "cargo nextest run -E 'test(/^one::/)'",
                true,
                Some(("worker", "")),
            )],
        ),
        accept_spec(
            2,
            vec![
                accept("grep -q two src/two.rs", false, Some(("worker", ""))),
                accept("cargo test --test two", true, None),
            ],
        ),
    ];
    seed_tasks(&root, &store(items, specs, json!({})));

    let out = stdout_json(&launch_args(&root, &[]).success());

    let tasks = out["args"]["tasks"].as_array().unwrap();
    assert_eq!(tasks[0]["builds"], true, "{out}");
    assert!(
        tasks[1].get("builds").is_none(),
        "a worker check that builds nothing and a gate check that builds leave the key out: {out}"
    );
    let compact = serde_json::to_string(&out["args"]).unwrap();
    assert_eq!(out["args_sha256"], hex_digest(compact.as_bytes()));
}

#[test]
fn launch_args_withhold_a_task_an_undone_handover_blocks() {
    let (_dir, root) = sandbox();
    if committed(&root).is_none() {
        return;
    }
    let items = vec![
        row(1, "pending", MILESTONE, &[], &["src/one.rs"]),
        row(2, "pending", MILESTONE, &[], &["src/two.rs"]),
        row(3, "pending", MILESTONE, &[2], &["src/three.rs"]),
    ];
    let specs = vec![
        spec(1, "lite", json!([])),
        spec(2, "lite", json!([])),
        spec(3, "lite", json!([])),
    ];
    seed_tasks(&root, &store(items, specs, json!({})));
    fs::write(
        plan_path(&root),
        "schema_version = 7\n\n\
         [[handover]]\nid = \"H1\"\nreason = \"credentials\"\naction = \"Add the token.\"\n\
         when = \"Before task 2.\"\ndone_when = \"The token is set.\"\nsource_task = 2\n\
         done = true\nblocks = [1]\n\n\
         [[handover]]\nid = \"H2\"\nreason = \"credentials\"\naction = \"Add the key.\"\n\
         when = \"Before task 2.\"\ndone_when = \"The key is set.\"\nsource_task = 2\n\
         done = false\nblocks = [2]\n",
    )
    .unwrap();

    let out = stdout_json(&launch_args(&root, &[]).success());

    let ids: Vec<u64> = out["args"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, [1], "a done handover holds nothing: {out}");
    assert_eq!(
        dropped(&out),
        [
            (2, "handover:H2".to_string()),
            (3, "needs-withheld:2".to_string()),
        ],
        "{out}"
    );
}

#[test]
fn gate_list_does_not_repeat_a_generator_check_equal_to_a_gate() {
    let (_dir, root) = sandbox();
    seed_generators(&root, &GENERATORS.replace("bun run tokens --check", LINT));
    generated_fixture(&root, &["src/tokens.css"]);

    let out = gate_list(&root);

    assert_eq!(without_facts(&out["commands"]), full_list(), "{out}");
}

const RUN_AT: &str = "2026-11-20T10:00:00Z";

/// One recorded gate run: each command as `(command, outcome, failed ids)`.
fn gate_run(round: u32, seq: u32, narrow: bool, commands: &[(&str, &str, &[&str])]) -> toml::Value {
    let mut run = toml::map::Map::new();
    run.insert("milestone".into(), MILESTONE.into());
    run.insert("round".into(), i64::from(round).into());
    run.insert("seq".into(), i64::from(seq).into());
    run.insert("at".into(), toml::Value::Datetime(RUN_AT.parse().unwrap()));
    if narrow {
        run.insert("scope".into(), "narrow".into());
    }
    run.insert("outcome".into(), "fail".into());
    let commands: Vec<toml::Value> = commands
        .iter()
        .map(|(command, outcome, ids)| {
            let mut entry = toml::map::Map::new();
            entry.insert("command".into(), (*command).into());
            entry.insert("outcome".into(), (*outcome).into());
            entry.insert(
                "failed_ids".into(),
                toml::Value::Array(ids.iter().map(|id| (*id).into()).collect()),
            );
            toml::Value::Table(entry)
        })
        .collect();
    run.insert("commands".into(), toml::Value::Array(commands));
    toml::Value::Table(run)
}

/// The source of the tests the gate runs fail: a rerun names a test only while
/// the tree holds its name.
const NAMED_TESTS: &str = "fn a() {}\nfn b() {}\nfn A() {}\n";

fn seed_gate_runs(root: &Path, runs: Vec<toml::Value>) {
    write(root, "tests/named.rs", NAMED_TESTS);
    let mut doc = toml::map::Map::new();
    doc.insert("schema_version".into(), toml::Value::Integer(8));
    doc.insert("gate_round".into(), toml::Value::Array(runs));
    fs::write(plan_path(root), toml::to_string(&doc).unwrap()).unwrap();
}

/// A row added to the store with `reason`, at `at`.
fn added(id: u32, reason: &str, at: &str) -> Value {
    json!({
        "at": at,
        "ref": format!("row-{id}"),
        "field": "*",
        "old": "",
        "new": format!("Row {id}"),
        "actor": "implement",
        "reason": reason,
    })
}

/// A task store whose milestone gates `gates`, each `(gate, rerun template)`.
fn narrow_store(
    root: &Path,
    gates: &[(&str, Option<&str>)],
    items: Vec<Value>,
    specs: Vec<Value>,
    changes: Vec<Value>,
) {
    let reruns: Vec<Value> = gates
        .iter()
        .filter_map(|(gate, rerun)| rerun.map(|rerun| json!({ "gate": gate, "rerun": rerun })))
        .collect();
    let names: Vec<&str> = gates.iter().map(|(gate, _)| *gate).collect();
    let doc = store(
        items,
        specs,
        json!({
            "milestones": [{ "id": MILESTONE, "gates": names, "gate_reruns": reruns }],
            "changes": changes,
        }),
    );
    seed_tasks(root, &doc);
}

fn narrow_list(root: &Path, after: u32) -> Value {
    let out = stdout_json(
        &cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE, "--narrow", &after.to_string()])
            .assert()
            .success(),
    );
    assert_eq!(out["scope"], json!("narrow"), "{out}");
    out
}

const BY_IDS: &str = "cargo nextest run";
const BY_REGEX: &str = "bun test";
const BY_FLAG: &str = "dotnet test";

fn one_row() -> Vec<Value> {
    vec![row(1, "done", MILESTONE, &[], &["src/one.rs"])]
}

#[test]
fn narrow_fills_each_placeholder_with_quoted_ids() {
    let (_dir, root) = sandbox();
    let gates = [
        (BY_IDS, Some("cargo nextest run --exact {ids}")),
        (BY_REGEX, Some("bun test -t {ids_regex}")),
        (BY_FLAG, Some("dotnet test {ids_each:--filter-method}")),
    ];
    narrow_store(&root, &gates, one_row(), vec![], vec![]);
    let ids: &[&str] = &["a::b", "c > d.e"];
    seed_gate_runs(
        &root,
        vec![gate_run(
            0,
            1,
            false,
            &[
                (BY_IDS, "fail", ids),
                (BY_REGEX, "fail", ids),
                (BY_FLAG, "timeout", ids),
            ],
        )],
    );

    let out = narrow_list(&root, 0);

    assert_eq!(
        out["commands"],
        json!([
            {
                "command": "cargo nextest run --exact 'a::b' 'c > d.e'",
                "source": "gate",
                "narrows": BY_IDS,
                "rerun": "cargo nextest run --exact {ids}",
            },
            {
                "command": r"bun test -t 'a::b|c d\.e'",
                "source": "gate",
                "narrows": BY_REGEX,
                "rerun": "bun test -t {ids_regex}",
            },
            {
                "command": "dotnet test --filter-method 'a::b' --filter-method 'c > d.e'",
                "source": "gate",
                "narrows": BY_FLAG,
                "rerun": "dotnet test {ids_each:--filter-method}",
            },
        ]),
        "{out}"
    );
}

#[test]
fn narrow_runs_a_command_whole_without_a_template_ids_or_with_a_quote() {
    let (_dir, root) = sandbox();
    let gates = [
        ("make check", None),
        (BY_IDS, Some("cargo nextest run --exact {ids}")),
        (BY_REGEX, Some("bun test -t {ids_regex}")),
        (BY_FLAG, Some("dotnet test {ids_each:--filter-method}")),
    ];
    narrow_store(&root, &gates, one_row(), vec![], vec![]);
    seed_gate_runs(
        &root,
        vec![gate_run(
            0,
            1,
            false,
            &[
                ("make check", "fail", &["t1"]),
                (BY_IDS, "fail", &[]),
                (BY_REGEX, "fail", &["a", "it's"]),
                (BY_FLAG, "pass", &[]),
            ],
        )],
    );

    let out = narrow_list(&root, 0);

    let commands: Vec<(&str, &str)> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["command"].as_str().unwrap(),
                entry["narrows"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        commands,
        [
            ("make check", "make check"),
            (BY_IDS, BY_IDS),
            (BY_REGEX, BY_REGEX),
        ],
        "each runs whole, and a passing command is left out: {out}"
    );
}

#[test]
fn narrow_includes_the_gate_owned_checks_of_the_rounds_fix_rows_only() {
    let (_dir, root) = sandbox();
    let items: Vec<Value> = (1..=6)
        .map(|id| row(id, "done", MILESTONE, &[], &[]))
        .collect();
    let mut specs: Vec<Value> = (1..=6)
        .map(|id| accept_spec(id, vec![accept(&format!("check {id}"), true, None)]))
        .collect();
    specs[1]["accept"].as_array_mut().unwrap().push(accept(
        "grep -q two src/two.rs",
        false,
        Some(("worker", "")),
    ));
    let after = "2026-11-20T11:00:00Z";
    let changes = vec![
        added(1, "", "2026-11-19T10:00:00Z"),
        added(
            2,
            &format!("gate {MILESTONE} round 1: {SUITE} failed"),
            after,
        ),
        added(3, &format!("base {MILESTONE}: fails at base"), after),
        added(
            4,
            &format!("base {MILESTONE}: an earlier base fix"),
            "2026-11-20T09:00:00Z",
        ),
        added(
            5,
            &format!("gate {MILESTONE} round 0: an older round"),
            after,
        ),
        added(
            6,
            &format!("gate {MILESTONE} round 2: a later round"),
            after,
        ),
    ];
    narrow_store(&root, &[(SUITE, None), (LINT, None)], items, specs, changes);
    seed_gate_runs(
        &root,
        vec![gate_run(
            0,
            1,
            false,
            &[(SUITE, "fail", &["a"]), (LINT, "pass", &[])],
        )],
    );

    let out = narrow_list(&root, 0);

    assert_eq!(
        out["commands"],
        json!([
            {
                "command": format!("{SUITE} -- --exact 'a'"),
                "source": "gate",
                "narrows": SUITE,
                "rerun": format!("{SUITE} -- --exact {{ids}}"),
            },
            { "command": "check 2", "source": "accept:2:0", "narrows": "check 2" },
            { "command": "check 3", "source": "accept:3:0", "narrows": "check 3" },
        ]),
        "round 1's fix rows and the base fix added after the run, nothing earlier or later: {out}"
    );
}

#[test]
fn narrow_maps_a_narrowed_command_back_to_its_template() {
    let (_dir, root) = sandbox();
    let template = "cargo nextest run --exact {ids}";
    let narrowed = "cargo nextest run --exact 'a' 'b'";
    let items: Vec<Value> = (1..=3)
        .map(|id| row(id, "done", MILESTONE, &[], &[]))
        .collect();
    let specs: Vec<Value> = (1..=3)
        .map(|id| accept_spec(id, vec![accept(&format!("check {id}"), true, None)]))
        .collect();
    let changes = vec![
        added(
            2,
            &format!("gate {MILESTONE} round 1: first"),
            "2026-11-20T11:00:00Z",
        ),
        added(
            3,
            &format!("gate {MILESTONE} round 2: second"),
            "2026-11-20T12:00:00Z",
        ),
    ];
    narrow_store(
        &root,
        &[(BY_IDS, Some(template)), (LINT, None)],
        items,
        specs,
        changes,
    );
    seed_gate_runs(
        &root,
        vec![
            gate_run(
                0,
                1,
                false,
                &[(BY_IDS, "fail", &["a", "b"]), (LINT, "pass", &[])],
            ),
            gate_run(
                1,
                1,
                true,
                &[(narrowed, "fail", &["b"]), ("check 2", "pass", &[])],
            ),
        ],
    );

    assert_eq!(
        narrow_list(&root, 0)["commands"][0]["command"],
        json!(narrowed)
    );

    let out = narrow_list(&root, 1);

    assert_eq!(
        out["commands"],
        json!([
            {
                "command": "cargo nextest run --exact 'b'",
                "source": "gate",
                "narrows": BY_IDS,
                "rerun": template,
            },
            { "command": "check 3", "source": "accept:3:0", "narrows": "check 3" },
        ]),
        "{out}"
    );
}

#[test]
fn narrow_rerun_dedup_lists_one_entry_for_identical_filled_reruns() {
    let (_dir, root) = sandbox();
    let template = "cargo nextest run --exact {ids}";
    let scoped = "cargo nextest run -p one";
    let shared = "cargo nextest run --exact 'a'";
    let items: Vec<Value> = (1..=2)
        .map(|id| row(id, "done", MILESTONE, &[], &[]))
        .collect();
    let changes = vec![added(
        2,
        &format!("gate {MILESTONE} round 1: first"),
        "2026-11-20T11:00:00Z",
    )];
    narrow_store(
        &root,
        &[(BY_IDS, Some(template)), (scoped, Some(template))],
        items,
        vec![],
        changes,
    );
    seed_gate_runs(
        &root,
        vec![
            gate_run(
                0,
                1,
                false,
                &[(BY_IDS, "fail", &["a"]), (scoped, "fail", &["a"])],
            ),
            gate_run(1, 1, true, &[(shared, "fail", &["a"])]),
        ],
    );
    let expected = json!([{
        "command": shared,
        "source": "gate",
        "narrows": [BY_IDS, scoped],
        "rerun": template,
    }]);

    let out = narrow_list(&root, 0);
    assert_eq!(out["commands"], expected, "{out}");

    let out = narrow_list(&root, 1);
    assert_eq!(
        out["commands"], expected,
        "a narrow run's shared text still stands for both: {out}"
    );
}

const IDS_TEMPLATE: &str = "cargo nextest run --exact {ids}";

/// A milestone gating `BY_IDS` and `BY_FLAG`, whose round 0 failed both, the
/// first on `ids` and the second on `flag_ids`.
fn failed_tests(root: &Path, ids: &[&str], flag_ids: &[&str]) {
    let gates = [
        (BY_IDS, Some(IDS_TEMPLATE)),
        (BY_FLAG, Some("dotnet test {ids_each:--filter-method}")),
    ];
    narrow_store(root, &gates, one_row(), vec![], vec![]);
    seed_gate_runs(
        root,
        vec![gate_run(
            0,
            1,
            false,
            &[(BY_IDS, "fail", ids), (BY_FLAG, "fail", flag_ids)],
        )],
    );
}

fn listed_commands(out: &Value) -> Vec<(&str, &str)> {
    out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["command"].as_str().unwrap(),
                entry["narrows"].as_str().unwrap(),
            )
        })
        .collect()
}

#[test]
fn narrow_runs_a_command_whole_when_a_failed_tests_name_is_gone() {
    if !git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    let (_dir, root) = sandbox();
    failed_tests(&root, &["a::b", "a::old_name"], &["T.Adds(a: 1.5)"]);
    write(
        &root,
        "src/one.rs",
        "fn old_name_twice() {}\nvoid Adds(double a) {}\n",
    );
    write(&root, "docs/flows/x/notes/run.md", "a::old_name failed\n");
    write(&root, ".git/info/exclude", "/out/\n");
    write(&root, "out/log.txt", "a::old_name\n");

    let filled = "dotnet test --filter-method 'T.Adds(a: 1.5)'";
    let out = narrow_list(&root, 0);
    assert_eq!(
        listed_commands(&out),
        [(BY_IDS, BY_IDS), (filled, BY_FLAG)],
        "a longer name, a flow note and an ignored file do not hold the old name: {out}"
    );

    write(&root, "src/two.rs", "fn old_name() {}\n");
    let add = git_command(&root)
        .args(["add", "src/two.rs"])
        .output()
        .unwrap();
    assert!(add.status.success());
    let out = narrow_list(&root, 0);
    assert_eq!(
        listed_commands(&out),
        [
            ("cargo nextest run --exact 'a::b' 'a::old_name'", BY_IDS),
            (filled, BY_FLAG),
        ],
        "{out}"
    );
}

#[test]
fn narrow_keeps_the_filled_rerun_of_an_id_with_no_plain_name() {
    let (_dir, root) = sandbox();
    failed_tests(
        &root,
        &["cart > adds two zzz", "src/zzz.test.qqq"],
        &["T.Is<Zzz>"],
    );

    let out = narrow_list(&root, 0);

    assert_eq!(
        listed_commands(&out),
        [
            (
                "cargo nextest run --exact 'cart > adds two zzz' 'src/zzz.test.qqq'",
                BY_IDS
            ),
            ("dotnet test --filter-method 'T.Is<Zzz>'", BY_FLAG),
        ],
        "{out}"
    );
}

#[test]
fn narrow_keeps_the_filled_rerun_outside_a_git_work_tree() {
    let (_dir, root) = sandbox();
    failed_tests(&root, &["a::old_name"], &["T.A"]);
    let git_dir = root.join(".git");
    if git_dir.exists() {
        fs::remove_dir_all(git_dir).unwrap();
    }

    let out = narrow_list(&root, 0);

    assert_eq!(
        out["commands"][0]["command"],
        json!("cargo nextest run --exact 'a::old_name'"),
        "{out}"
    );
}

#[test]
fn narrow_maps_a_recorded_command_back_after_its_test_is_renamed() {
    if !git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    let (_dir, root) = sandbox();
    narrow_store(
        &root,
        &[(BY_IDS, Some(IDS_TEMPLATE))],
        one_row(),
        vec![],
        vec![],
    );
    let first = || gate_run(0, 1, false, &[(BY_IDS, "fail", &["a::old_name"])]);

    let filled = "cargo nextest run --exact 'a::old_name'";
    for (recorded, id, expected) in [
        (filled, "a::old_name", BY_IDS),
        (filled, "a::b", "cargo nextest run --exact 'a::b'"),
        (BY_IDS, "a::b", "cargo nextest run --exact 'a::b'"),
    ] {
        seed_gate_runs(
            &root,
            vec![first(), gate_run(1, 1, true, &[(recorded, "fail", &[id])])],
        );

        let out = narrow_list(&root, 1);

        assert_eq!(
            listed_commands(&out),
            [(expected, BY_IDS)],
            "`{recorded}` stands for the gate: {out}"
        );
        assert!(out.get("dropped").is_none(), "{out}");
    }
}

#[test]
fn narrow_owned_drops_a_gate_the_milestone_no_longer_lists() {
    let (_dir, root) = sandbox();
    let template = "cargo nextest run --exact {ids}";
    narrow_store(
        &root,
        &[(BY_IDS, Some(template))],
        one_row(),
        vec![],
        vec![],
    );
    seed_gate_runs(
        &root,
        vec![gate_run(
            0,
            1,
            false,
            &[(BY_IDS, "fail", &["a"]), ("make moved", "fail", &[])],
        )],
    );

    let out = narrow_list(&root, 0);

    assert_eq!(
        out["commands"],
        json!([{
            "command": "cargo nextest run --exact 'a'",
            "source": "gate",
            "narrows": BY_IDS,
            "rerun": template,
        }]),
        "{out}"
    );
    assert_eq!(
        out["dropped"],
        json!([{ "command": "make moved", "source": "round:0", "reason": "unowned" }]),
        "{out}"
    );
}

#[test]
fn narrow_owned_prints_no_dropped_key_when_every_command_is_owned() {
    let (_dir, root) = sandbox();
    narrow_store(&root, &[("make check", None)], one_row(), vec![], vec![]);
    seed_gate_runs(
        &root,
        vec![gate_run(0, 1, false, &[("make check", "fail", &[])])],
    );

    let out = narrow_list(&root, 0);

    assert!(out.get("dropped").is_none(), "{out}");
    assert_eq!(out["commands"][0]["command"], json!("make check"), "{out}");
}

const DOTNET_BUILD: &str = "dotnet build App.sln";
const DOTNET_TEST: &str = "dotnet test App.sln --no-build";

/// The milestone builds, then runs its tests `--no-build`; round 0 passed the
/// build and failed one test.
fn narrow_build_fixture(root: &Path) {
    narrow_store(
        root,
        &[
            (DOTNET_BUILD, None),
            (
                DOTNET_TEST,
                Some("dotnet test App.sln --no-build {ids_each:--filter-method}"),
            ),
        ],
        one_row(),
        vec![],
        vec![],
    );
    seed_gate_runs(
        root,
        vec![gate_run(
            0,
            1,
            false,
            &[(DOTNET_BUILD, "pass", &[]), (DOTNET_TEST, "fail", &["T.A"])],
        )],
    );
}

#[test]
fn narrow_build_puts_the_dotnet_build_before_a_no_build_test() {
    let (_dir, root) = sandbox();
    narrow_build_fixture(&root);

    let out = narrow_list(&root, 0);

    let commands: Vec<(&str, &str, &str)> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["command"].as_str().unwrap(),
                entry["source"].as_str().unwrap(),
                entry["narrows"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        commands,
        [
            (DOTNET_BUILD, "gate", DOTNET_BUILD),
            (
                "dotnet test App.sln --no-build --filter-method 'T.A'",
                "gate",
                DOTNET_TEST
            ),
        ],
        "{out}"
    );
}

#[test]
fn narrow_build_runs_first_in_a_setup_tier_at_base() {
    let (_dir, root) = sandbox();
    narrow_build_fixture(&root);

    let out = run_dir_out(&root, &["--narrow", "0", "--base"]);

    assert_eq!(
        base_rows(&root),
        [
            (DOTNET_BUILD.to_string(), false, "gate".to_string()),
            (
                "dotnet test App.sln --no-build --filter-method 'T.A'".to_string(),
                false,
                "gate".to_string()
            ),
        ],
        "{out}"
    );
    let rows = list_rows(&root);
    assert_eq!(list_text(&rows[0], "tier"), "setup", "{out}");
    assert!(rows[1].get("tier").is_none(), "{out}");
}

#[test]
fn narrow_and_after_round_conflict() {
    let (_dir, root) = sandbox();
    narrow_store(&root, &[(SUITE, None)], one_row(), vec![], vec![]);

    let assert = cli(&root)
        .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
        .args([
            "--milestone",
            MILESTONE,
            "--narrow",
            "0",
            "--after-round",
            "0",
        ])
        .assert()
        .failure();

    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert!(stderr.contains("--after-round"), "{stderr}");
}

#[test]
fn narrow_without_a_recorded_run_is_refused() {
    let (_dir, root) = sandbox();
    narrow_store(&root, &[(SUITE, None)], one_row(), vec![], vec![]);

    let assert = cli(&root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--narrow", "0"])
        .assert()
        .failure();

    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert_eq!(parse_json_error_envelope(&stderr)["kind"], "validation");
}

/// One recorded attempt of `task` in `run_id`: each check as `(command, result)`.
fn attempt(task: u32, run_id: &str, summary: &str, checks: &[(&str, &str)]) -> toml::Value {
    let mut entry = toml::map::Map::new();
    entry.insert("task".into(), i64::from(task).into());
    entry.insert("run_id".into(), run_id.into());
    entry.insert("milestone".into(), MILESTONE.into());
    entry.insert("status".into(), "done".into());
    entry.insert("summary".into(), summary.into());
    entry.insert("block".into(), "present".into());
    let checks: Vec<toml::Value> = checks
        .iter()
        .map(|(command, result)| {
            let mut check = toml::map::Map::new();
            check.insert("command".into(), (*command).into());
            check.insert("result".into(), (*result).into());
            toml::Value::Table(check)
        })
        .collect();
    entry.insert("checks".into(), toml::Value::Array(checks));
    toml::Value::Table(entry)
}

/// Seeds rows 1 to 3 in the milestone and row 4 in the other one, with a plan
/// store holding `attempts`.
fn seed_attempts(root: &Path, attempts: Vec<toml::Value>) {
    let items = vec![
        row(1, "done", MILESTONE, &[], &["a.rs"]),
        row(2, "done", MILESTONE, &[], &["b.rs"]),
        row(3, "pending", MILESTONE, &[], &["c.rs"]),
        row(4, "done", OTHER, &[], &["d.rs"]),
    ];
    seed_tasks(root, &store(items, vec![], json!({})));
    let mut doc = toml::map::Map::new();
    doc.insert("schema_version".into(), toml::Value::Integer(8));
    doc.insert("attempt".into(), toml::Value::Array(attempts));
    fs::write(plan_path(root), toml::to_string(&doc).unwrap()).unwrap();
}

fn commit_notes(root: &Path) -> Vec<Value> {
    let out = stdout_json(
        &cli(root)
            .args(["--error-format", "json"])
            .args(["plan", "emit", "commit-notes", "--slug", TASKS_SLUG])
            .args(["--milestone", MILESTONE])
            .assert()
            .success(),
    );
    out["tasks"].as_array().expect("a tasks array").clone()
}

fn notes_attempts() -> Vec<toml::Value> {
    vec![
        attempt(1, "run-1", "First try.", &[(SUITE, "not-run")]),
        attempt(4, "run-1", "Elsewhere.", &[(SUITE, "not-run")]),
        attempt(
            1,
            "run-2",
            "Second try.",
            &[(LINT, "pass"), (SUITE, "not-run"), ("bun test", "fail")],
        ),
        attempt(2, "run-1", "Clean.", &[(LINT, "pass"), (SUITE, "pass")]),
    ]
}

#[test]
fn commit_notes_list_the_newest_attempts_not_run_checks() {
    let (_dir, root) = sandbox();
    seed_attempts(&root, notes_attempts());

    let tasks = commit_notes(&root);

    let ids: Vec<u64> = tasks
        .iter()
        .map(|task| task["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids, vec![1, 2, 3], "{tasks:?}");
    assert_eq!(
        tasks[0],
        json!({
            "id": 1,
            "title": "Row 1",
            "summary": "Second try.",
            "not_run": [SUITE],
        })
    );
}

#[test]
fn commit_notes_list_an_empty_not_run_when_every_check_ran() {
    let (_dir, root) = sandbox();
    seed_attempts(&root, notes_attempts());

    let tasks = commit_notes(&root);

    assert_eq!(tasks[1]["summary"], json!("Clean."), "{tasks:?}");
    assert_eq!(tasks[1]["not_run"], json!([]), "{tasks:?}");
}

#[test]
fn commit_notes_give_a_row_with_no_attempt_an_empty_summary() {
    let (_dir, root) = sandbox();
    seed_attempts(&root, notes_attempts());

    let tasks = commit_notes(&root);

    assert_eq!(
        tasks[2],
        json!({ "id": 3, "title": "Row 3", "summary": "", "not_run": [] })
    );
}

#[test]
fn commit_notes_without_a_plan_store_list_every_row_empty() {
    let (_dir, root) = sandbox();
    seed_attempts(&root, vec![]);
    fs::remove_file(plan_path(&root)).unwrap();

    let tasks = commit_notes(&root);

    assert_eq!(tasks.len(), 3, "{tasks:?}");
    assert!(
        tasks
            .iter()
            .all(|task| task["summary"] == json!("") && task["not_run"] == json!([])),
        "{tasks:?}"
    );
}

const RUN_DIR: &str = ".implement-runs/fixture/gate-1";

fn emit_run_dir(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--run-dir", RUN_DIR])
        .args(flags)
        .assert()
}

fn run_dir_out(root: &Path, flags: &[&str]) -> Value {
    stdout_json(&emit_run_dir(root, flags).success())
}

/// The `[[command]]` rows of the run directory's `list.toml`.
fn list_rows(root: &Path) -> Vec<toml::Value> {
    let text = fs::read_to_string(root.join(RUN_DIR).join("list.toml")).unwrap();
    let doc: toml::Value = toml::from_str(&text).unwrap();
    doc.get("command")
        .and_then(toml::Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn list_text(row: &toml::Value, key: &str) -> String {
    row.get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_default()
        .to_string()
}

fn script(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(RUN_DIR).join(name)).unwrap()
}

fn seed_gates_config(root: &Path, text: &str) {
    fs::write(root.join(".claude/gates.toml"), text).unwrap();
}

/// A milestone gating `gates`, with row 1 holding one forward accept check
/// the gate owns.
fn run_dir_store(root: &Path, gates: &[&str]) {
    let doc = gate_store_with(gates, json!({}));
    seed_tasks(root, &doc);
}

fn gate_store_with(gates: &[&str], meta: Value) -> String {
    let mut milestone = json!({ "id": MILESTONE, "gates": gates });
    if let Value::Object(meta) = meta {
        milestone.as_object_mut().unwrap().extend(meta);
    }
    store(
        one_row(),
        vec![accept_spec(1, vec![accept("make check-one", true, None)])],
        json!({ "milestones": [milestone] }),
    )
}

#[test]
fn run_dir_writes_the_list_and_one_script_per_command() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &[LINT, "make check"]);

    let out = run_dir_out(&root, &[]);

    let ids: Vec<&str> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["c1", "c2", "c3"], "{out}");
    let dir = out["run_dir"].as_str().unwrap();
    assert!(
        Path::new(dir).is_absolute() && dir.ends_with(RUN_DIR),
        "{out}"
    );
    let rows = list_rows(&root);
    let stored: Vec<(String, String, String)> = rows
        .iter()
        .map(|row| {
            (
                list_text(row, "id"),
                list_text(row, "command"),
                list_text(row, "source"),
            )
        })
        .collect();
    assert_eq!(
        stored,
        [
            ("c1".into(), LINT.into(), "gate".into()),
            ("c2".into(), "make check".into(), "gate".into()),
            ("c3".into(), "make check-one".into(), "accept:1:0".into()),
        ],
        "the stored commands are written unchanged, in list order"
    );
    assert_eq!(list_text(&rows[0], "tier"), "cheap");
    assert_eq!(rows[0]["timeout_s"].as_integer(), Some(900));
    assert_eq!(rows[0]["build_lock"].as_bool(), Some(true));
    assert_eq!(script(&root, "c1.sh"), format!("{LINT}\n"));
    assert_eq!(script(&root, "c2.sh"), "make check\n");
    assert_eq!(script(&root, "c3.sh"), "make check-one\n");
    assert!(!root.join(RUN_DIR).join("c1.fix.sh").exists());
    assert!(rows.iter().all(|row| row.get("fix").is_none()));
}

#[test]
fn run_dir_timeout_s_sets_the_default_budget() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &["make check"]);

    run_dir_out(&root, &["--timeout-s", "60"]);

    assert_eq!(list_rows(&root)[0]["timeout_s"].as_integer(), Some(60));
}

#[test]
fn run_dir_report_path_is_absolute_under_the_directory() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &["cd web && vitest run"]);

    run_dir_out(&root, &[]);

    let rows = list_rows(&root);
    let report = rows[0]["report"].as_table().expect("a report table");
    let path = report["path"].as_str().unwrap();
    assert!(Path::new(path).is_absolute(), "{path}");
    assert!(path.ends_with(&format!("{RUN_DIR}/c1.report")), "{path}");
    assert_eq!(report["format"].as_str(), Some("vitest-json"));
    assert_eq!(list_text(&rows[0], "runner"), "vitest");
    assert_eq!(list_text(&rows[0], "command"), "cd web && vitest run");
    let text = script(&root, "c1.sh");
    assert!(text.starts_with("cd web && vitest run "), "{text}");
    // The script holds the platform's own separators; Path equality compares
    // components, so either spelling of the same path matches.
    let quoted = text
        .split_once("--outputFile.json='")
        .and_then(|(_, rest)| rest.split_once('\''))
        .map(|(argument, _)| argument);
    assert_eq!(
        quoted.map(Path::new),
        Some(Path::new(path)),
        "the report argument names the absolute path, quoted: {text}"
    );
}

#[test]
fn run_dir_refuses_a_directory_outside_the_repository_or_already_used() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &["make check"]);
    let outside = cli(&root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "gate-list", "--slug", TASKS_SLUG])
        .args(["--milestone", MILESTONE, "--run-dir", "../elsewhere"])
        .assert()
        .failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&outside.get_output().stderr));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(!root.parent().unwrap().join("elsewhere").exists());

    run_dir_out(&root, &[]);
    let again = emit_run_dir(&root, &[]).failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&again.get_output().stderr));
    assert!(
        err["message"].as_str().unwrap().contains("already holds"),
        "{err}"
    );
}

#[test]
fn run_dir_run_all_a_fail_fast_nextest_gate_runs_everything() {
    let (_dir, root) = sandbox();
    let profile = "cargo nextest run --manifest-path x/Cargo.toml --profile ci";
    let whole = "cargo nextest run --manifest-path y/Cargo.toml --no-fail-fast";
    run_dir_store(&root, &[SUITE, profile, whole]);

    let out = run_dir_out(&root, &[]);

    assert_eq!(script(&root, "c1.sh"), format!("{SUITE} --no-fail-fast\n"));
    assert_eq!(
        script(&root, "c2.sh"),
        format!("{profile} --no-fail-fast\n")
    );
    assert_eq!(script(&root, "c3.sh"), format!("{whole}\n"));
    let printed: Vec<&str> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["command"].as_str())
        .collect();
    assert_eq!(
        printed[..3],
        [SUITE, profile, whole],
        "the printed command never changes"
    );
    assert_eq!(list_text(&list_rows(&root)[0], "command"), SUITE);
}

#[test]
fn run_dir_run_all_a_wrapped_gate_changes_only_through_extra_args() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &[SUITE]);
    seed_gates_config(
        &root,
        "[[gate]]\nmatch = '^cargo nextest run'\nrunner = \"nextest\"\nextra_args = \"{args}\"\n",
    );

    run_dir_out(&root, &[]);

    assert_eq!(script(&root, "c1.sh"), format!("{SUITE} --no-fail-fast\n"));
    assert_eq!(list_text(&list_rows(&root)[0], "runner"), "nextest");
}

#[test]
fn run_dir_run_all_a_wrapped_gate_with_no_extra_args_runs_as_stored() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &[SUITE]);
    seed_gates_config(
        &root,
        "[[gate]]\nmatch = '^cargo nextest run'\nrunner = \"nextest\"\n",
    );

    run_dir_out(&root, &[]);

    assert_eq!(script(&root, "c1.sh"), format!("{SUITE}\n"));
}

#[test]
fn run_dir_narrow_writes_the_fix_rounds_list_with_filled_commands() {
    let (_dir, root) = sandbox();
    narrow_store(
        &root,
        &[
            (LINT, None),
            (BY_IDS, Some("cargo nextest run --exact {ids}")),
        ],
        one_row(),
        vec![],
        vec![],
    );
    seed_gate_runs(
        &root,
        vec![gate_run(
            0,
            1,
            false,
            &[(LINT, "fail", &[]), (BY_IDS, "fail", &["a::b"])],
        )],
    );

    let out = run_dir_out(&root, &["--narrow", "0"]);

    assert_eq!(out["scope"], json!("narrow"), "{out}");
    let rows = list_rows(&root);
    let stored: Vec<(String, String)> = rows
        .iter()
        .map(|row| (list_text(row, "command"), list_text(row, "tier")))
        .collect();
    assert_eq!(
        stored,
        [
            (LINT.to_string(), "cheap".to_string()),
            (
                "cargo nextest run --exact 'a::b'".to_string(),
                "suite".to_string()
            ),
        ],
        "{out}"
    );
    assert_eq!(list_text(&rows[1], "runner"), "nextest");
    assert_eq!(
        out["commands"][1]["command"],
        json!("cargo nextest run --exact 'a::b'")
    );
    assert_eq!(out["commands"][1]["id"], json!("c2"));
}

/// Refuses an unknown `--select`, `--get` and `--template` path under `flags`,
/// then makes the same call without one, over a directory each refusal must
/// have left as it was: absent, then empty.
fn assert_gate_list_refusal_writes_nothing(root: &Path, flags: &[&str]) {
    let dir = root.join(RUN_DIR);
    let refused = |flag: &str, value: &str| {
        let mut all = flags.to_vec();
        all.extend([flag, value]);
        let assert = emit_run_dir(root, &all).failure().code(1);
        assert!(assert.get_output().stdout.is_empty(), "{flag}");
        let err = parse_json_error_envelope(&String::from_utf8_lossy(&assert.get_output().stderr));
        let message = err["message"].as_str().unwrap();
        assert!(
            message.starts_with(&format!("{flag} path `nope` matches no field"))
                && message.contains("run_dir"),
            "{message}"
        );
    };
    let bad = [
        ("--select", "nope"),
        ("--get", "nope"),
        ("--template", "{nope}"),
    ];
    for (flag, value) in bad {
        refused(flag, value);
        assert!(!root.join(".implement-runs").exists(), "{flag}");
    }
    fs::create_dir_all(&dir).unwrap();
    for (flag, value) in bad {
        refused(flag, value);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 0, "{flag}");
    }

    let mut all = flags.to_vec();
    all.extend(["--select", "run_dir,commands"]);
    let out = run_dir_out(root, &all);
    let printed: Vec<&str> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| entry["id"].as_str().unwrap())
        .collect();
    let rows = list_rows(root);
    let written: Vec<String> = rows.iter().map(|row| list_text(row, "id")).collect();
    assert!(!written.is_empty());
    assert_eq!(printed, written, "{out}");
}

#[test]
fn gate_list_full_refuses_an_unknown_output_path_before_it_writes() {
    let (_dir, root) = sandbox();
    run_dir_store(&root, &[LINT, "make check"]);
    assert_gate_list_refusal_writes_nothing(&root, &[]);
}

#[test]
fn gate_list_narrow_refuses_an_unknown_output_path_before_it_writes() {
    let (_dir, root) = sandbox();
    base_fixture(&root, None);
    assert_gate_list_refusal_writes_nothing(&root, &["--narrow", "0"]);
}

#[test]
fn gate_list_base_refuses_an_unknown_output_path_before_it_writes() {
    let (_dir, root) = sandbox();
    base_fixture(&root, Some("rm -rf web/dist"));
    assert_gate_list_refusal_writes_nothing(&root, &["--narrow", "0", "--base"]);
}

/// A milestone whose `LINT` gate is marked external, so the list holds it.
fn held_store(root: &Path) {
    let doc = gate_store_with(&[SUITE, LINT], json!({ "external_gates": [LINT] }));
    seed_tasks(root, &doc);
}

#[test]
fn run_dir_held_rows_are_never_written_with_the_commands() {
    let (_dir, root) = sandbox();
    held_store(&root);

    let out = run_dir_out(&root, &[]);

    let commands: Vec<String> = list_rows(&root)
        .iter()
        .map(|row| list_text(row, "command"))
        .collect();
    assert_eq!(commands, [SUITE, "make check-one"], "{out}");
    assert_eq!(out["held"][0]["command"], json!(LINT), "{out}");
    assert!(out["held"][0].get("id").is_none(), "{out}");
}

#[test]
fn run_dir_held_writes_the_held_rows_instead() {
    let (_dir, root) = sandbox();
    held_store(&root);

    let out = run_dir_out(&root, &["--held", "--hold", "make check-one"]);

    let commands: Vec<String> = list_rows(&root)
        .iter()
        .map(|row| list_text(row, "command"))
        .collect();
    assert_eq!(commands, [LINT, "make check-one"], "{out}");
    assert_eq!(
        without_facts(&out["commands"]),
        json!([{ "command": SUITE, "source": "gate" }])
    );
    assert_eq!(out["held"][1]["id"], json!("c2"), "{out}");
}

/// `held_store`, with a plan store whose round 1 failed `SUITE` and was
/// accepted, its accept naming `accepted`, and a round 0 accept naming every
/// held command, which an earlier round's accept never settles.
fn accepted_held_store(root: &Path, accepted: &[&str]) {
    held_store(root);
    seed_gate_runs(root, vec![gate_run(1, 1, false, &[(SUITE, "fail", &[])])]);
    let accept = |round: i64, commands: &[&str]| {
        let mut table = toml::map::Map::new();
        table.insert("milestone".into(), MILESTONE.into());
        table.insert("round".into(), round.into());
        table.insert("at".into(), toml::Value::Datetime(RUN_AT.parse().unwrap()));
        table.insert("kind".into(), "accept".into());
        table.insert("why".into(), "known".into());
        table.insert("backlog".into(), "B-00000001".into());
        let commands = commands
            .iter()
            .map(|command| {
                let mut entry = toml::map::Map::new();
                entry.insert("command".into(), (*command).into());
                toml::Value::Table(entry)
            })
            .collect();
        table.insert("commands".into(), toml::Value::Array(commands));
        toml::Value::Table(table)
    };
    let path = plan_path(root);
    let mut doc: toml::Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    doc.insert(
        "gate_accept".into(),
        toml::Value::Array(vec![
            accept(0, &[LINT, "make check-one"]),
            accept(1, accepted),
        ]),
    );
    fs::write(&path, toml::to_string(&doc).unwrap()).unwrap();
}

#[test]
fn run_dir_held_leaves_out_a_held_command_the_latest_rounds_accept_names() {
    let (_dir, root) = sandbox();
    accepted_held_store(&root, &[SUITE, LINT]);

    let out = run_dir_out(&root, &["--held", "--hold", "make check-one"]);

    let commands: Vec<String> = list_rows(&root)
        .iter()
        .map(|row| list_text(row, "command"))
        .collect();
    assert_eq!(commands, ["make check-one"], "{out}");
    let held: Vec<&str> = out["held"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|entry| entry["command"].as_str())
        .collect();
    assert_eq!(held, ["make check-one"], "{out}");
}

#[test]
fn run_dir_held_leaves_out_a_hold_the_latest_rounds_accept_names() {
    let (_dir, root) = sandbox();
    accepted_held_store(&root, &[SUITE, "make check-one"]);

    let out = run_dir_out(&root, &["--held", "--hold", "make check-one"]);

    let commands: Vec<String> = list_rows(&root)
        .iter()
        .map(|row| list_text(row, "command"))
        .collect();
    assert_eq!(commands, [LINT], "{out}");
    assert_eq!(out["held"].as_array().map(Vec::len), Some(1), "{out}");
    assert!(
        out["commands"]
            .as_array()
            .unwrap()
            .iter()
            .all(|entry| entry["command"] != json!("make check-one")),
        "an accepted hold is not run in the commands either: {out}"
    );
}

#[test]
fn run_dir_held_hold_moves_a_listed_command_and_refuses_any_other() {
    let (_dir, root) = sandbox();
    held_store(&root);

    let out = run_dir_out(&root, &["--hold", "make check-one"]);

    let commands: Vec<String> = list_rows(&root)
        .iter()
        .map(|row| list_text(row, "command"))
        .collect();
    assert_eq!(commands, [SUITE], "{out}");
    assert_eq!(out["held"][1]["command"], json!("make check-one"), "{out}");

    fs::remove_dir_all(root.join(RUN_DIR)).unwrap();
    let refused = emit_run_dir(&root, &["--hold", "make check-one "]).failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&refused.get_output().stderr));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(!root.join(RUN_DIR).join("list.toml").exists());
}

/// Round 0 failed `SUITE` on one id, `LINT` whole with `base = "skip"`, and
/// row 1's forward check; `make check` timed out.
fn base_fixture(root: &Path, cleanup: Option<&str>) {
    let mut meta =
        json!({ "gate_reruns": [{ "gate": SUITE, "rerun": "cargo nextest run --exact {ids}" }] });
    if let Some(cleanup) = cleanup {
        meta["base_cleanup"] = json!(cleanup);
    }
    let doc = gate_store_with(&[SUITE, LINT, "make check"], meta);
    seed_tasks(root, &doc);
    let mut run = gate_run(
        0,
        1,
        false,
        &[
            (SUITE, "fail", &["a::b"]),
            (LINT, "fail", &[]),
            ("make check", "timeout", &[]),
            ("make check-one", "fail", &[]),
        ],
    );
    run["commands"].as_array_mut().unwrap()[1]
        .as_table_mut()
        .unwrap()
        .insert("base".into(), "skip".into());
    seed_gate_runs(root, vec![run]);
}

fn base_rows(root: &Path) -> Vec<(String, bool, String)> {
    list_rows(root)
        .iter()
        .map(|row| {
            (
                list_text(row, "command"),
                row.get("skip")
                    .and_then(toml::Value::as_bool)
                    .unwrap_or(false),
                list_text(row, "source"),
            )
        })
        .collect()
}

#[test]
fn run_dir_base_holds_each_failing_commands_place_and_runs_the_cleanup_last() {
    let (_dir, root) = sandbox();
    base_fixture(&root, Some("rm -rf web/dist"));

    let out = run_dir_out(&root, &["--narrow", "0", "--base"]);

    assert_eq!(
        base_rows(&root),
        [
            (
                "cargo nextest run --exact 'a::b'".to_string(),
                false,
                "gate".to_string()
            ),
            (LINT.to_string(), true, "gate".to_string()),
            ("make check-one".to_string(), true, "accept:1:0".to_string()),
            (
                "rm -rf web/dist".to_string(),
                false,
                "base-cleanup".to_string()
            ),
        ],
        "one entry per failing command in run order, the timed-out one left out: {out}"
    );
    let rows = list_rows(&root);
    assert_eq!(list_text(&rows[3], "tier"), "cleanup");
    assert!(
        rows[0].get("tier").is_none(),
        "every base entry runs: {out}"
    );
    assert!(root.join(RUN_DIR).join("c1.sh").exists());
    assert!(!root.join(RUN_DIR).join("c2.sh").exists());
    assert_eq!(script(&root, "c4.sh"), "rm -rf web/dist\n");
    assert_eq!(out["base"], json!(true), "{out}");
}

#[test]
fn run_dir_base_skips_a_held_command_and_writes_no_cleanup_without_one() {
    let (_dir, root) = sandbox();
    base_fixture(&root, None);

    run_dir_out(
        &root,
        &[
            "--narrow",
            "0",
            "--base",
            "--hold",
            "cargo nextest run --exact 'a::b'",
        ],
    );

    let rows = base_rows(&root);
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[0], (SUITE.to_string(), true, "gate".to_string()));
}

const SURFACE_DOCUMENT: &str = "## Look\nLook-marker.\n\n## Layout\nLayout-marker.\n\n\
    **Nothing scrolls sideways.** Firm-marker.\n\n## Tables\nTables-marker.\n\n\
    ## Shelves\nShelves-marker.\n\n## Character\nCharacter-marker.\n\n\
    ## Choosing a part\n\n| Job | Part | Not for | Use instead |\n|---|---|---|---|\n\
    | pick one of a few | `SegmentedControl` | many options | `Select` |\n\nInternal: `Portal`\n";

fn surface_home(grade: &str) -> String {
    format!(
        "document = \"docs/DESIGN.md\"\ngrade = \"{grade}\"\ngraded_on = 2026-01-31\n\
         reason = \"reason-marker\"\ncore = [\"Look\"]\nfirm = [\"Nothing scrolls sideways\"]\n\n\
         [[area]]\nname = \"shelves\"\ngrade = \"{grade}\"\nreason = \"open\"\n\
         passages = [\"Shelves\"]\n"
    )
}

const SURFACE_DIR: &str = ".implement-runs/fixture-tasks-flow/ui/M/library";

/// A surface with two states, laid out for the readings of rounds 1 and 2, the
/// second holding the first state alone.
fn surface_round_fixture(root: &Path, grade: &str) {
    let surface = json!({
        "id": "library",
        "job": "find one book",
        "replaces": true,
        "paths": ["web/library/**"],
        "direction": "docs/direction-marker.png",
        "patch": "runs/patch-marker.patch",
        "passages": ["Tables"],
        "states": [
            { "name": "library-01", "shows": "no books", "theme": "dark" },
            { "name": "library-02", "shows": "four hundred books", "size": "1280x800" },
        ],
        "must_haves": [
            { "text": "a count", "by": "drafter" },
            { "text": "the title stays readable", "by": "user" },
        ],
        "parts": [{ "use": "filter", "part": "Card", "how": "new", "why": "why-marker" }],
    });
    let extra = json!({ "milestones": [{ "id": MILESTONE, "surfaces": [surface] }] });
    seed_tasks(root, &store(vec![], vec![], extra));
    write(root, "docs/DESIGN.md", SURFACE_DOCUMENT);
    write(root, ".claude/design.toml", &surface_home(grade));
    write(
        root,
        ".claude/ui-capture.toml",
        "command = \"x\"\nthemes = [\"light\", \"dark\"]\n",
    );
    for (reading, letters, states) in [
        (
            "round-1/reading-1",
            &["a", "b"][..],
            &["library-01+dark", "library-02"][..],
        ),
        (
            "round-2/reading-1",
            &["a", "b", "c"][..],
            &["library-01+dark"][..],
        ),
        (
            "round-directions/reading-2",
            &["a", "b", "c", "d"][..],
            &["library-02"][..],
        ),
    ] {
        for letter in letters {
            for state in states {
                write(
                    root,
                    &format!("{SURFACE_DIR}/{reading}/{letter}/{state}.txt"),
                    "x\n",
                );
            }
        }
    }
    write(
        root,
        &format!("{SURFACE_DIR}/round-1/key.toml"),
        "a = \"before\"\n",
    );
}

fn surface_args(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "surface-args"])
        .args(flags)
        .assert()
}

fn surface_reading(root: &Path, round: &str, reading: &str) -> assert_cmd::assert::Assert {
    surface_args(
        root,
        &[
            "--slug",
            TASKS_SLUG,
            "--milestone",
            MILESTONE,
            "--surface",
            "library",
            "--round",
            round,
            "--reading",
            reading,
        ],
    )
}

fn names(list: &Value, key: &str) -> Vec<String> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|entry| entry[key].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn surface_args_round_gives_what_judging_needs_and_nothing_that_steers() {
    let (_dir, root) = sandbox();
    surface_round_fixture(&root, "settled");
    let out = stdout_json(&surface_reading(&root, "1", "1").success());

    assert_eq!(out["job"], json!("find one book"));
    assert_eq!(out["grade"], json!("settled"));
    assert_eq!(
        out["must_haves"],
        json!([
            { "text": "the title stays readable", "by": "user" },
            { "text": "a count", "by": "drafter" },
        ])
    );
    assert_eq!(
        names(&out["states"], "name"),
        ["library-01+dark", "library-02"]
    );
    assert_eq!(
        names(&out["states"], "shows"),
        ["no books", "four hundred books"]
    );
    let passages: Vec<(String, bool)> = out["passages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["name"].as_str().unwrap().to_string(),
                p["firm"] == json!(true),
            )
        })
        .collect();
    assert_eq!(
        passages,
        [
            ("Look".to_string(), false),
            ("Character".to_string(), false),
            ("Tables".to_string(), false),
            ("Nothing scrolls sideways.".to_string(), true),
        ]
    );
    assert_eq!(
        names(&out["outline"][0]["passages"], "name"),
        ["Layout", "Shelves", "Choosing a part"]
    );
    assert_eq!(
        out["shared_parts"],
        json!({
            "rows": [{
                "job": "pick one of a few",
                "parts": ["SegmentedControl"],
                "not_for": "many options",
                "use_instead": "`Select`",
            }],
            "internal": ["Portal"],
        })
    );
    assert_eq!(
        out["candidates"],
        json!([
            { "letter": "a", "dir": format!("{SURFACE_DIR}/round-1/reading-1/a") },
            { "letter": "b", "dir": format!("{SURFACE_DIR}/round-1/reading-1/b") },
        ])
    );
    assert_eq!(
        out["note"],
        json!(format!(
            "docs/flows/{TASKS_SLUG}/notes/run/ui-M-library-1-1.md"
        ))
    );

    let text = out.to_string();
    for absent in [
        "direction-marker",
        "patch-marker",
        "why-marker",
        "reason-marker",
        "before",
        "key.toml",
        "replaces",
        "Card",
    ] {
        assert!(!text.contains(absent), "{absent}: {text}");
    }
}

#[test]
fn surface_args_round_reads_letters_and_states_from_the_folders() {
    let (_dir, root) = sandbox();
    surface_round_fixture(&root, "forming");
    let second = stdout_json(&surface_reading(&root, "2", "1").success());
    assert_eq!(names(&second["candidates"], "letter"), ["a", "b", "c"]);
    assert_eq!(names(&second["states"], "name"), ["library-01+dark"]);
    let drawn = stdout_json(&surface_reading(&root, "directions", "2").success());
    assert_eq!(names(&drawn["candidates"], "letter"), ["a", "b", "c", "d"]);
    assert!(
        drawn["note"]
            .as_str()
            .unwrap()
            .ends_with("/ui-M-library-directions-2.md"),
        "{drawn}"
    );
}

#[test]
fn surface_args_round_under_a_placeholder_leaves_the_outline_empty() {
    let (_dir, root) = sandbox();
    surface_round_fixture(&root, "placeholder");
    let out = stdout_json(&surface_reading(&root, "1", "1").success());
    assert_eq!(out["outline"], json!([]));
    assert_eq!(out["passages"].as_array().unwrap().len(), 4);
}

#[test]
fn surface_args_round_takes_the_area_its_own_passage_stands_in() {
    let (_dir, root) = sandbox();
    surface_round_fixture(&root, "settled");
    let home = surface_home("settled")
        .replace(
            "name = \"shelves\"\ngrade = \"settled\"",
            "name = \"shelves\"\ngrade = \"forming\"",
        )
        .replace(
            "passages = [\"Shelves\"]",
            "passages = [\"Tables\", \"Shelves\"]",
        );
    write(&root, ".claude/design.toml", &home);
    let out = stdout_json(&surface_reading(&root, "1", "1").success());
    assert_eq!(out["grade"], json!("forming"));
    assert!(
        names(&out["passages"], "name").contains(&"Shelves".to_string()),
        "{out}"
    );
}

#[test]
fn surface_args_round_gives_a_long_passage_whole() {
    let (_dir, root) = sandbox();
    surface_round_fixture(&root, "settled");
    let long = format!("Look-marker. {}End-marker.", "word ".repeat(4000));
    write(
        &root,
        "docs/DESIGN.md",
        &SURFACE_DOCUMENT.replace("Look-marker.", &long),
    );
    let out = stdout_json(&surface_reading(&root, "1", "1").success());
    assert!(
        out["passages"][0]["text"]
            .as_str()
            .unwrap()
            .ends_with("End-marker."),
        "cut"
    );
}

#[test]
fn surface_args_round_refuses_what_it_cannot_give() {
    let (_dir, root) = sandbox();
    surface_round_fixture(&root, "settled");
    for (round, reading, kind) in [
        ("3", "1", "validation"),
        ("change-0", "1", "validation"),
        ("1", "3", "not_found"),
        ("after-0", "1", "not_found"),
    ] {
        let refused = surface_reading(&root, round, reading).failure();
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        assert_eq!(
            parse_json_error_envelope(&stderr)["kind"],
            json!(kind),
            "{round} {reading}: {stderr}"
        );
    }
    surface_args(
        &root,
        &[
            "--slug",
            TASKS_SLUG,
            "--pair",
            "pairs/07",
            "--out",
            "o",
            "--reading",
            "1",
        ],
    )
    .failure()
    .code(2);
}

const PAIR_BRIEF: &str = r#"job = "pick a train"
grade = "forming"
parts_table = """
| Job | Part | Not for | Use instead |
|---|---|---|---|
| pick one | `Row` | a menu | `Menu` |
"""
states = [{ name = "trains-01", shows = "nine trains" }]
must_haves = [{ text = "the time leads", by = "user" }]
passages = [
    { name = "Look", text = "Quiet." },
    { name = "Fit", text = "Nothing is cut.", firm = true },
]
"#;

fn pair_fixture(root: &Path, pair: &str) {
    write(root, &format!("{pair}/brief.toml"), PAIR_BRIEF);
    for side in ["one", "two"] {
        write(root, &format!("{pair}/{side}/index.html"), "<p>x</p>\n");
        write(root, &format!("{pair}/{side}/trains-01.png"), "x");
    }
}

fn pair_reading(root: &Path, pair: &str, reading: &str) -> assert_cmd::assert::Assert {
    surface_args(
        root,
        &["--pair", pair, "--reading", reading, "--out", "runs/set"],
    )
}

#[test]
fn surface_args_pair_has_a_surfaces_keys_and_swaps_its_sides() {
    let (_dir, root) = sandbox();
    pair_fixture(&root, "x/pairs/breaks/2");
    let first = stdout_json(&pair_reading(&root, "x/pairs/breaks/2/", "1").success());
    let second = stdout_json(&pair_reading(&root, "x/pairs/breaks/2", "2").success());
    let side = |letter: &str, side: &str| json!({ "letter": letter, "dir": format!("x/pairs/breaks/2/{side}") });
    assert_eq!(
        first["candidates"],
        json!([side("a", "one"), side("b", "two")])
    );
    assert_eq!(
        second["candidates"],
        json!([side("a", "two"), side("b", "one")])
    );
    assert_eq!(first["note"], json!("runs/set/breaks/2-1.md"));
    assert_eq!(second["note"], json!("runs/set/breaks/2-2.md"));
    assert_eq!(
        first["passages"],
        json!([
            { "name": "Look", "text": "Quiet.", "firm": false },
            { "name": "Fit", "text": "Nothing is cut.", "firm": true },
        ])
    );

    surface_round_fixture(&root, "settled");
    let surface = stdout_json(&surface_reading(&root, "1", "1").success());
    let keys =
        |value: &Value| -> Vec<String> { value.as_object().unwrap().keys().cloned().collect() };
    assert_eq!(keys(&first), keys(&surface));
    for list in ["passages", "must_haves", "states", "candidates"] {
        assert_eq!(keys(&first[list][0]), keys(&surface[list][0]), "{list}");
    }
    assert_eq!(
        keys(&first["shared_parts"]["rows"][0]),
        keys(&surface["shared_parts"]["rows"][0])
    );
}

#[test]
fn surface_args_pair_refuses_a_bad_folder_reading_or_brief() {
    let (_dir, root) = sandbox();
    pair_fixture(&root, "x/pairs/07");
    pair_fixture(&root, "x/07");
    pair_reading(&root, "x/07", "1").failure().code(1);
    pair_reading(&root, "x/pairs/07", "3").failure().code(1);
    pair_reading(&root, "x/pairs/08", "1").failure().code(1);
    for (from, to) in [
        ("grade = \"forming\"", "grade = \"good\""),
        ("job = ", "jobs = "),
        ("firm = true", "firm = \"yes\""),
        ("shows = ", "show = "),
    ] {
        write(
            &root,
            "x/pairs/07/brief.toml",
            &PAIR_BRIEF.replacen(from, to, 1),
        );
        let refused = pair_reading(&root, "x/pairs/07", "1").failure().code(1);
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        assert!(stderr.contains("brief.toml"), "{to}: {stderr}");
    }
}
