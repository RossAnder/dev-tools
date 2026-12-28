//! Black-box coverage for `plan emit commit-paths`: the changed files a
//! milestone's rows name, wherever they live, for the work commit, and the
//! flow's stores, run notes and linked review stores for the flow-store commit,
//! each with the paths the ignore rules hide.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{
    TASKS_SLUG, cli, git_available, git_command, parse_json_error_envelope, sandbox, seed_tasks,
    stdout_json,
};

const MILESTONE: &str = "M";
const OTHER: &str = "N";
const REVIEW_STORE: &str = ".claude/review/fixture.toml";
const UNLINKED_STORE: &str = ".claude/review/other.toml";

fn design_note() -> String {
    format!("docs/flows/{TASKS_SLUG}/notes/design.md")
}

fn flow_extra() -> String {
    format!(".claude/flows/{TASKS_SLUG}/extra.md")
}

fn git(root: &Path, args: &[&str]) {
    let out = git_command(root)
        .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A committed tree whose milestone `M` has row 1, naming a note under the
/// flow's docs directory, a file under its store directory, an unchanged file,
/// a file to delete and an ignored file, and row 2 in milestone `N`; row 1
/// links the review store at [`REVIEW_STORE`]. `None` when there is no git.
fn fixture(root: &Path) -> Option<()> {
    if !git_available() {
        eprintln!("skipping: no git found");
        return None;
    }
    let ignore = root.join(".gitignore");
    let mut rules = fs::read_to_string(&ignore).unwrap();
    rules.push_str(".claude/.locks/\n*.log\nhidden/\n");
    fs::write(&ignore, rules).unwrap();
    let row_one = [
        design_note(),
        flow_extra(),
        "src/unchanged.rs".to_string(),
        "src/gone.rs".to_string(),
        "hidden/out.txt".to_string(),
    ];
    let doc = json!({
        "schema_version": common::TASKS_SCHEMA_VERSION,
        "milestones": [
            { "id": MILESTONE, "rationale": "this one" },
            { "id": OTHER, "rationale": "a later one" },
        ],
        "items": [
            { "id": 1, "ref": "row-1", "title": "Row 1", "effort": "S", "status": "done",
              "milestone": MILESTONE, "files": row_one },
            { "id": 2, "ref": "row-2", "title": "Row 2", "effort": "S", "status": "pending",
              "milestone": OTHER, "files": ["src/other.rs"] },
        ],
        "specs": [
            { "ref": "row-1", "outcome": "it holds", "executor": "lite" },
            { "ref": "row-2", "outcome": "it holds", "executor": "lite" },
        ],
        "finding_links": [
            { "ref": "row-1", "store": REVIEW_STORE, "fixes": ["F1"], "settles": [] },
            { "ref": "row-2", "store": UNLINKED_STORE, "fixes": ["F2"], "settles": [] },
        ],
    });
    seed_tasks(root, &toml::to_string(&doc).unwrap());
    write(root, "src/unchanged.rs", "fn a() {}\n");
    write(root, "src/gone.rs", "fn b() {}\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    Some(())
}

fn commit_paths(root: &Path, milestone: &str, for_commit: &str) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "emit", "commit-paths", "--slug", TASKS_SLUG])
        .args(["--milestone", milestone, "--for", for_commit])
        .assert()
}

fn emit(root: &Path, for_commit: &str) -> Value {
    stdout_json(&commit_paths(root, MILESTONE, for_commit).success())
}

#[test]
fn work_lists_changed_row_files_wherever_they_live() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    write(&root, &design_note(), "a design note\n");
    write(&root, &flow_extra(), "extra\n");
    fs::remove_file(root.join("src/gone.rs")).unwrap();
    write(&root, "src/other.rs", "fn c() {}\n");
    write(&root, "hidden/out.txt", "hidden\n");

    let out = emit(&root, "work");
    let expected = json!([flow_extra(), design_note(), "src/gone.rs"]);
    assert_eq!(out["paths"], expected, "{out}");
    assert_eq!(out["stage"], expected, "{out}");
    assert_eq!(out["gone"], json!([]), "{out}");
    assert_eq!(out["unmatched"], json!(["src/unchanged.rs"]), "{out}");
    assert_eq!(
        out["ignored"],
        json!([{ "path": "hidden/out.txt", "rule": ".gitignore:6:hidden/" }]),
        "{out}"
    );
}

#[test]
fn flow_lists_the_stores_notes_and_linked_review_store_less_the_work_list() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    let flow = format!(".claude/flows/{TASKS_SLUG}");
    let run_note = format!("docs/flows/{TASKS_SLUG}/notes/run/task-1.md");
    write(&root, &flow_extra(), "extra\n");
    write(&root, &format!("{flow}/plan.toml"), "schema_version = 2\n");
    write(&root, &format!("{flow}/gate.log"), "gate output\n");
    write(&root, &run_note, "Status: done\n");
    for store in [
        ".claude/active-flow.toml",
        ".claude/backlog.toml",
        ".claude/inputs.toml",
        REVIEW_STORE,
        UNLINKED_STORE,
    ] {
        write(&root, store, "schema_version = 2\n");
        write(&root, &format!("{store}.sha256"), "0\n");
    }
    write(&root, "src/other.rs", "fn c() {}\n");

    let out = emit(&root, "flow");
    assert_eq!(
        out["paths"],
        json!([
            ".claude/backlog.toml",
            ".claude/backlog.toml.sha256",
            format!("{flow}/plan.toml"),
            ".claude/inputs.toml",
            ".claude/inputs.toml.sha256",
            REVIEW_STORE,
            format!("{REVIEW_STORE}.sha256"),
            run_note,
        ]),
        "{out}"
    );
    assert_eq!(
        out["ignored"],
        json!([{ "path": format!("{flow}/gate.log"), "rule": ".gitignore:5:*.log" }]),
        "{out}"
    );
}

#[test]
fn owner_note_stamp_puts_the_owner_store_in_the_flow_commit() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    let update = |args: &[&str], stdin: String| {
        cli(&root)
            .args(["tasks", "update", "--slug", TASKS_SLUG])
            .args(args)
            .write_stdin(stdin)
            .assert()
            .success();
    };
    let note = json!({ "id": 1, "file_notes": { "src/unchanged.rs": "(owns: dates)" } });
    update(&["--ndjson", "-"], format!("{note}\n"));
    let owners = [".claude/owners.toml", ".claude/owners.toml.sha256"].map(|path| json!(path));
    let listed = |out: &Value| {
        let paths = out["paths"].as_array().unwrap();
        owners.iter().filter(|path| paths.contains(path)).count()
    };
    assert_eq!(listed(&emit(&root, "flow")), 0);

    let sha = common::empty_commit(&root, "work");
    update(&["1", "--commit", &sha], String::new());
    assert_eq!(listed(&emit(&root, "flow")), 2, "untracked");

    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "stores"]);
    assert_eq!(listed(&emit(&root, "flow")), 0);

    for path in [".claude/owners.toml", ".claude/owners.toml.sha256"] {
        write(&root, path, "changed\n");
    }
    assert_eq!(listed(&emit(&root, "flow")), 2, "differs from HEAD");
}

#[test]
fn a_store_a_row_holds_is_listed_with_its_sidecar_in_both_commits() {
    const OWNERS: &str = ".claude/owners.toml";
    const SIDECAR: &str = ".claude/owners.toml.sha256";
    let (_dir, root) = sandbox();
    if !git_available() {
        eprintln!("skipping: no git found");
        return;
    }
    let doc = json!({
        "schema_version": common::TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": MILESTONE, "rationale": "this one" }],
        "items": [
            { "id": 1, "ref": "row-1", "title": "Row 1", "effort": "S", "status": "done",
              "milestone": MILESTONE, "files": [OWNERS, flow_extra()] },
            { "id": 2, "ref": "row-2", "title": "Row 2", "effort": "S", "status": "done",
              "milestone": MILESTONE, "files": ["src/a.rs"] },
        ],
        "specs": [
            { "ref": "row-1", "outcome": "it holds", "executor": "lite" },
            { "ref": "row-2", "outcome": "it holds", "executor": "lite" },
        ],
    });
    seed_tasks(&root, &toml::to_string(&doc).unwrap());
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    let work = json!([flow_extra(), OWNERS, SIDECAR]);
    let write_all = |text: &str| {
        for path in [OWNERS, SIDECAR, &flow_extra()] {
            write(&root, path, text);
        }
    };
    let flow_lists = |path: &str| {
        let out = emit(&root, "flow");
        out["paths"].as_array().unwrap().contains(&json!(path))
    };
    let stamp = |id: &str, sha: &str| {
        cli(&root)
            .args(["tasks", "update", id, "--slug", TASKS_SLUG])
            .args(["--commit", sha])
            .assert()
            .success();
    };

    write_all("first\n");
    let out = emit(&root, "work");
    assert_eq!(out["paths"], work, "{out}");
    assert_eq!(out["stage"], work, "{out}");
    assert_eq!(out["untracked_by_folder"], json!([]), "{out}");
    assert!(!flow_lists(OWNERS) && !flow_lists(SIDECAR), "unstamped");

    git(&root, &["add", "-A"]);
    let sha = common::empty_commit(&root, "work");
    stamp("1", &sha);
    write_all("again\n");
    assert!(!flow_lists(OWNERS) && !flow_lists(SIDECAR), "half stamped");

    stamp("2", &sha);
    write_all("last\n");
    assert!(flow_lists(OWNERS) && flow_lists(SIDECAR), "stamped");
    assert!(!flow_lists(&flow_extra()), "neither store nor sidecar");
}

#[test]
fn a_closed_flow_lists_the_registry_and_an_open_one_leaves_it_out() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    let registry = ".claude/active-flow.toml";
    let sidecar = format!("{registry}.sha256");
    let context = format!(".claude/flows/{TASKS_SLUG}/context.toml");
    write(&root, registry, "schema_version = 1\n");
    write(&root, &sidecar, "0\n");

    write(&root, &context, "status = \"in-progress\"\n");
    assert_eq!(emit(&root, "flow")["paths"], json!([context]));

    write(&root, &context, "status = \"complete\"\n");
    assert_eq!(
        emit(&root, "flow")["paths"],
        json!([registry, sidecar, context])
    );

    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "close"]);
    assert_eq!(emit(&root, "flow")["paths"], json!([]));
}

#[test]
fn local_mode_commit_paths_for_flow_lists_nothing_and_names_the_mode() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    cli(&root)
        .args(["flow", "tracking", "--set", "local"])
        .assert()
        .success();
    let flow = format!(".claude/flows/{TASKS_SLUG}");
    write(&root, &format!("{flow}/plan.toml"), "schema_version = 2\n");
    write(&root, &format!("{flow}/gate.log"), "gate output\n");
    write(&root, ".claude/backlog.toml", "schema_version = 2\n");

    let out = emit(&root, "flow");
    assert_eq!(
        out,
        json!({ "paths": [], "ignored": [], "mode": "local" }),
        "{out}"
    );

    let tracked = emit_after(&root, "tracked");
    assert!(tracked.get("mode").is_none(), "{tracked}");
    assert!(
        tracked["paths"]
            .as_array()
            .is_some_and(|paths| paths.contains(&json!(".claude/backlog.toml"))),
        "{tracked}"
    );
}

/// `--for flow` once the clone's mode is set to `mode`, without `--untrack`.
fn emit_after(root: &Path, mode: &str) -> Value {
    cli(root)
        .args(["flow", "tracking", "--set", mode])
        .assert()
        .success();
    emit(root, "flow")
}

/// A committed tree whose milestone `M` has row 1 holding the folder entry
/// `packages` and the file entry `src/named.rs`, with two committed files
/// under the folder. `None` when there is no git.
fn folder_fixture(root: &Path) -> Option<()> {
    if !git_available() {
        eprintln!("skipping: no git found");
        return None;
    }
    let doc = json!({
        "schema_version": common::TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": MILESTONE, "rationale": "this one" }],
        "items": [
            { "id": 1, "ref": "row-1", "title": "Row 1", "effort": "S", "status": "done",
              "milestone": MILESTONE, "files": ["packages", "src/named.rs"] },
        ],
        "specs": [{ "ref": "row-1", "outcome": "it holds", "executor": "lite" }],
    });
    seed_tasks(root, &toml::to_string(&doc).unwrap());
    write(root, "packages/a/one.ts", "one\n");
    write(root, "packages/two.ts", "two\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    Some(())
}

#[test]
fn folder_entry_owns_every_changed_file_beneath_it() {
    let (_dir, root) = sandbox();
    let Some(()) = folder_fixture(&root) else {
        return;
    };
    write(&root, "packages/a/one.ts", "one changed\n");
    fs::remove_file(root.join("packages/two.ts")).unwrap();
    write(&root, "packages/b/three.ts", "three\n");
    write(&root, "packagesX/stray.ts", "not beneath\n");

    let out = emit(&root, "work");
    assert_eq!(
        out["paths"],
        json!([
            "packages/a/one.ts",
            "packages/b/three.ts",
            "packages/two.ts"
        ]),
        "{out}"
    );
    assert_eq!(out["unmatched"], json!(["src/named.rs"]), "{out}");
}

#[test]
fn folder_entry_untracked_files_are_listed_for_a_look() {
    let (_dir, root) = sandbox();
    let Some(()) = folder_fixture(&root) else {
        return;
    };
    write(&root, "packages/a/one.ts", "one changed\n");
    write(&root, "packages/scratch.txt", "scratch\n");
    write(&root, "src/named.rs", "fn n() {}\n");

    let out = emit(&root, "work");
    assert_eq!(
        out["paths"],
        json!(["packages/a/one.ts", "packages/scratch.txt", "src/named.rs"]),
        "{out}"
    );
    assert_eq!(out["unmatched"], json!([]), "{out}");
    assert_eq!(
        out["untracked_by_folder"],
        json!(["packages/scratch.txt"]),
        "{out}"
    );
}

/// Stages the printed `stage` list and commits the printed `paths` list the
/// way the drain does, each through a pathspec file, and returns git's view of
/// `packages` afterwards: the paths `HEAD` holds and any left uncommitted.
fn commit_printed(root: &Path, out: &Value) -> (Vec<String>, String) {
    let list = |key: &str| -> String {
        out[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|path| format!("{}\n", path.as_str().unwrap()))
            .collect()
    };
    // Named relative to the repository, where git runs, since git cannot open
    // the verbatim `\\?\` form a canonicalised Windows path takes.
    let stage = ".git/commit-stage.txt";
    let paths = ".git/commit-paths.txt";
    fs::write(root.join(stage), list("stage")).unwrap();
    fs::write(root.join(paths), list("paths")).unwrap();
    let from = |file: &str| format!("--pathspec-from-file={file}");
    git(root, &["--literal-pathspecs", "add", &from(stage)]);
    git(
        root,
        &[
            "--literal-pathspecs",
            "commit",
            "-q",
            "-m",
            "work",
            &from(paths),
        ],
    );
    let read = |args: &[&str]| {
        let out = git_command(root).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let head = read(&["ls-tree", "-r", "--name-only", "HEAD", "--", "packages"])
        .lines()
        .map(str::to_string)
        .collect();
    let left = read(&["status", "--porcelain", "--", "packages"]);
    (head, left)
}

#[test]
fn a_staged_rename_commits_with_the_printed_lists() {
    let (_dir, root) = sandbox();
    let Some(()) = folder_fixture(&root) else {
        return;
    };
    git(&root, &["mv", "packages/two.ts", "packages/moved.ts"]);

    let out = emit(&root, "work");
    assert_eq!(out["stage"], json!(["packages/moved.ts"]), "{out}");
    assert_eq!(
        out["paths"],
        json!(["packages/moved.ts", "packages/two.ts"]),
        "{out}"
    );
    assert_eq!(out["gone"], json!([]), "{out}");

    let (head, left) = commit_printed(&root, &out);
    assert_eq!(head, ["packages/a/one.ts", "packages/moved.ts"]);
    assert_eq!(left, "");
}

#[test]
fn a_staged_deletion_commits_with_the_printed_lists() {
    let (_dir, root) = sandbox();
    let Some(()) = folder_fixture(&root) else {
        return;
    };
    git(&root, &["rm", "-q", "packages/a/one.ts"]);
    write(&root, "packages/two.ts", "two changed\n");

    let out = emit(&root, "work");
    assert_eq!(out["stage"], json!(["packages/two.ts"]), "{out}");
    assert_eq!(
        out["paths"],
        json!(["packages/a/one.ts", "packages/two.ts"]),
        "{out}"
    );

    let (head, left) = commit_printed(&root, &out);
    assert_eq!(head, ["packages/two.ts"]);
    assert_eq!(left, "");
}

#[test]
fn a_created_then_deleted_path_is_named_gone_and_left_out_of_the_commit() {
    let (_dir, root) = sandbox();
    let Some(()) = folder_fixture(&root) else {
        return;
    };
    write(&root, "packages/b/brief.ts", "brief\n");
    git(&root, &["add", "packages/b/brief.ts"]);
    fs::remove_file(root.join("packages/b/brief.ts")).unwrap();
    write(&root, "packages/two.ts", "two changed\n");

    let out = emit(&root, "work");
    assert_eq!(
        out["stage"],
        json!(["packages/b/brief.ts", "packages/two.ts"]),
        "{out}"
    );
    assert_eq!(out["paths"], json!(["packages/two.ts"]), "{out}");
    assert_eq!(out["gone"], json!(["packages/b/brief.ts"]), "{out}");

    let (head, left) = commit_printed(&root, &out);
    assert_eq!(head, ["packages/a/one.ts", "packages/two.ts"]);
    assert_eq!(left, "");
}

#[test]
fn every_shape_at_once_commits_with_the_printed_lists() {
    let (_dir, root) = sandbox();
    let Some(()) = folder_fixture(&root) else {
        return;
    };
    git(&root, &["mv", "packages/two.ts", "packages/moved.ts"]);
    git(&root, &["rm", "-q", "packages/a/one.ts"]);
    write(&root, "packages/b/brief.ts", "brief\n");
    git(&root, &["add", "packages/b/brief.ts"]);
    fs::remove_file(root.join("packages/b/brief.ts")).unwrap();
    write(&root, "packages/c/new.ts", "new\n");

    let out = emit(&root, "work");
    assert_eq!(out["gone"], json!(["packages/b/brief.ts"]), "{out}");

    let (head, left) = commit_printed(&root, &out);
    assert_eq!(head, ["packages/c/new.ts", "packages/moved.ts"]);
    assert_eq!(left, "");
}

#[test]
fn an_unknown_milestone_is_refused() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    let assert = commit_paths(&root, "Z", "work").failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert_eq!(parse_json_error_envelope(&stderr)["kind"], "validation");
}

#[test]
fn an_unknown_commit_is_refused() {
    let (_dir, root) = sandbox();
    let Some(()) = fixture(&root) else {
        return;
    };
    let assert = commit_paths(&root, MILESTONE, "both").failure();
    let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
    assert_eq!(parse_json_error_envelope(&stderr)["kind"], "validation");
}
