//! Black-box coverage for the `tomlctl tasks` write verbs — `add`,
//! `add-many`, `update` and `remove`.
//!
//! Every case drives the built binary against a throwaway `TOMLCTL_ROOT`
//! carrying a staged flow tree, so the store is reached exactly the way a
//! carrier reaches it: `--slug` resolution, the exclusive lock, the sidecar
//! refresh and the containment guard all run.
//!
//! Refusals are asserted through the JSON error envelope rather than on
//! message prose alone, because the `kind` tag is what a carrier branches on:
//! a refusal that degrades to `other` is invisible to it.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{
    OWNERS_STORE, TASKS_SLUG, assert_sidecar_matches, cli, owner_rows, parse_json_error_envelope,
    sandbox, seed_tasks,
};

/// Two rows, 2 behind 1, both inside the one milestone — so a write's own
/// refusal is the only finding any assertion here can be reading.
const WRITE_FIXTURE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "the store and its engine"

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
commit = ""

[[items]]
id = 2
ref = "wire-the-graph-engine"
title = "Wire the graph engine"
effort = "M"
status = "pending"
milestone = "A"
files = ["tomlctl/src/tasks/graph.rs"]
needs = [1]
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;

/// [`WRITE_FIXTURE`] plus the two rows that make a removal cost something: 3
/// waits on 2 through `needs`, 4 through `coupling`. Removing 2 therefore has
/// to answer both edge kinds, and 2's own `needs = [1]` is what a dependent
/// inherits in its place.
const REMOVE_FIXTURE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "the store and its engine"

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
commit = ""

[[items]]
id = 2
ref = "wire-the-graph-engine"
title = "Wire the graph engine"
effort = "M"
status = "pending"
milestone = "A"
files = ["tomlctl/src/tasks/graph.rs"]
needs = [1]
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 3
ref = "write-the-importer"
title = "Write the importer"
effort = "M"
status = "pending"
milestone = "A"
files = ["tomlctl/src/tasks/import_plan.rs"]
needs = [2]
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 4
ref = "wire-the-renderer"
title = "Wire the renderer"
effort = "L"
status = "pending"
milestone = "A"
files = ["tomlctl/src/tasks/render.rs"]
needs = [1]
coupling = [2]
action = ""
detail = ""
agent = ""
commit = ""
"#;

/// `N` empty commits in the sandbox's repository, oldest first, as full shas:
/// a stamped `commit` must name one.
fn commits<const N: usize>(root: &Path) -> [String; N] {
    std::array::from_fn(|index| common::empty_commit(root, &format!("c{index}")))
}

fn sidecar_of(store: &Path) -> Vec<u8> {
    fs::read(store.with_extension("toml.sha256")).unwrap()
}

/// Store and sidecar bytes together — the pair a refused write must leave
/// untouched.
fn snapshot(store: &Path) -> (Vec<u8>, Vec<u8>) {
    (fs::read(store).unwrap(), sidecar_of(store))
}

fn read_store(store: &Path) -> toml::Value {
    toml::from_str(&fs::read_to_string(store).unwrap()).unwrap()
}

fn rows(doc: &toml::Value) -> &[toml::Value] {
    doc.get("items")
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

/// Run `tomlctl tasks <args…>`, require success, and parse stdout as JSON.
fn tasks(root: &Path, args: &[&str], stdin: &str) -> Value {
    let out = cli(root)
        .arg("tasks")
        .args(args)
        .write_stdin(stdin.to_string())
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!(
            "`tasks {}` stdout must be JSON: {e}; got: {stdout}",
            args.join(" ")
        )
    })
}

/// Run `tomlctl --error-format json tasks <args…>`, require exit 1, and hand
/// back the parsed `error` object.
fn tasks_err(root: &Path, args: &[&str], stdin: &str) -> Value {
    let out = cli(root)
        .args(["--error-format", "json", "tasks"])
        .args(args)
        .write_stdin(stdin.to_string())
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    parse_json_error_envelope(&stderr)
}

// ---------------------------------------------------------------------------
// add / add-many
// ---------------------------------------------------------------------------

/// `add` mints the next id, derives the `ref` from the title, reports the Kahn
/// round the row lands in, and leaves a sidecar over the new bytes.
#[test]
fn add_appends_a_row_and_refreshes_the_sidecar() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);

    let envelope = tasks(
        &root,
        &[
            "add",
            "--slug",
            TASKS_SLUG,
            "--title",
            "Import the plan",
            "--effort",
            "M",
            "--files",
            "tomlctl/src/tasks/import_plan.rs",
            "--needs",
            "2",
            "--milestone",
            "A",
        ],
        "",
    );

    // 1 → 2 → 3 is a chain, so the new row is the third round.
    assert_eq!(
        envelope,
        json!({"ok": true, "id": 3, "ref": "import-the-plan", "batch": 2})
    );

    let doc = read_store(&store);
    assert_eq!(rows(&doc).len(), 3, "{doc}");
    let row = &rows(&doc)[2];
    assert_eq!(row["id"], toml::Value::Integer(3));
    assert_eq!(row["status"], toml::Value::String("pending".into()));
    assert_eq!(row["effort"], toml::Value::String("M".into()));
    assert_eq!(row["milestone"], toml::Value::String("A".into()));
    assert_eq!(
        row["needs"].as_array().unwrap(),
        &vec![toml::Value::Integer(2)]
    );
    assert_eq!(row["agent"], toml::Value::String(String::new()));

    assert_sidecar_matches(&store);
}

/// `--title-file` stores the file's text less a leading BOM and one trailing
/// newline, shell metacharacters intact, and derives the `ref` from it.
#[test]
fn add_reads_the_title_from_a_file() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let title = "Guard the `reader` against $(input) it's given";
    let title_file = root.join("title.txt");
    fs::write(&title_file, format!("\u{feff}{title}\r\n")).unwrap();
    let title_file = title_file.to_string_lossy().into_owned();

    let envelope = tasks(
        &root,
        &[
            "add",
            "--slug",
            TASKS_SLUG,
            "--title-file",
            &title_file,
            "--effort",
            "S",
            "--milestone",
            "A",
        ],
        "",
    );
    assert_eq!(envelope["id"], json!(3), "{envelope}");

    let doc = read_store(&store);
    let row = &rows(&doc)[2];
    assert_eq!(row["title"], toml::Value::String(title.into()));
    assert_eq!(row["ref"].as_str(), envelope["ref"].as_str());
    assert_sidecar_matches(&store);

    let before = snapshot(&store);
    let out = cli(&root)
        .args([
            "tasks",
            "add",
            "--slug",
            TASKS_SLUG,
            "--title",
            "Inline",
            "--title-file",
            &title_file,
            "--effort",
            "S",
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(2);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("cannot be used with"), "{stderr:?}");
    assert_eq!(snapshot(&store), before, "a refused add writes nothing");
}

/// `--action-file` and `--detail-file` drop a leading BOM and one trailing
/// newline, and a file that cannot be read is named with its flag.
#[test]
fn a_body_file_is_read_like_a_title_file() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let add = ["add", "--slug", TASKS_SLUG, "--effort", "S"];
    let staged = |name: &str, text: &str| {
        let path = root.join(name);
        fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    };
    let action = staged("action.md", "\u{feff}Do the thing\n");
    let detail = staged("detail.md", "\u{feff}One line\n\nand another\n\n");

    let bodies = ["--action-file", &action, "--detail-file", &detail];
    tasks(
        &root,
        &[&add[..], &["--title", "Staged"], &bodies].concat(),
        "",
    );
    let doc = read_store(&store);
    let row = &rows(&doc)[2];
    assert_eq!(row["action"].as_str(), Some("Do the thing"));
    assert_eq!(row["detail"].as_str(), Some("One line\n\nand another\n"));

    let before = snapshot(&store);
    for flag in ["--action-file", "--detail-file"] {
        let args = [&add[..], &["--title", "Unstaged", flag, "nope.md"]].concat();
        let err = tasks_err(&root, &args, "");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains(flag), "{message}");
        assert!(message.contains("nope.md"), "{message}");
    }
    assert_eq!(snapshot(&store), before, "a refused add writes nothing");
}

/// One kind for one mistake, so a caller can branch on it whichever verb it
/// ran.
#[test]
fn an_unknown_task_is_not_found_from_every_verb() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    for args in [
        &["update", "99", "--status", "done"][..],
        &["remove", "99"],
        &["show", "99"],
        &["show", "99", "--with", "dependents"],
        &["closure", "--task", "99", "--up"],
        &["closure", "--task", "99", "--down"],
        &["ready", "--in-flight", "99"],
    ] {
        let err = tasks_err(&root, &[args, &["--slug", TASKS_SLUG]].concat(), "");
        assert_eq!(err["kind"], json!("not_found"), "{args:?}: {err}");
        assert_eq!(
            err["message"],
            json!("no task 99 in the store"),
            "{args:?}: {err}"
        );
    }
    let ndjson = ["update", "--slug", TASKS_SLUG, "--ndjson", "-"];
    let err = tasks_err(&root, &ndjson, "{\"id\":99,\"status\":\"done\"}\n");
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    assert_eq!(snapshot(&store), before);
}

/// `add-many` reports one object per line — id, ref and round — not a bare
/// count, so a caller can bind the ids it just minted without re-reading.
#[test]
fn add_many_reports_id_ref_and_batch_per_row() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);

    let ndjson = "{\"title\":\"Alpha row\",\"effort\":\"S\"}\n\
                  {\"title\":\"Beta row\",\"effort\":\"M\",\"needs\":[3],\"files\":[\"b.rs\"]}\n";
    let envelope = tasks(
        &root,
        &["add-many", "--slug", TASKS_SLUG, "--ndjson", "-"],
        ndjson,
    );

    assert_eq!(
        envelope,
        json!({
            "ok": true,
            "added": 2,
            "rows": [
                {"id": 3, "ref": "alpha-row", "batch": 0},
                {"id": 4, "ref": "beta-row", "batch": 1},
            ],
        })
    );

    assert_eq!(rows(&read_store(&store)).len(), 4);
    assert_sidecar_matches(&store);
}

/// A mistyped key is a hard refusal naming the row and the accepted set — a
/// dropped `neds` would silently discard an edge, and the store would look
/// well-formed afterwards.
#[test]
fn add_many_refuses_an_unknown_row_key_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    let ndjson = "{\"title\":\"Alpha row\",\"effort\":\"S\"}\n\
                  {\"title\":\"Beta row\",\"effort\":\"S\",\"neds\":[1]}\n";
    let err = tasks_err(
        &root,
        &["add-many", "--slug", TASKS_SLUG, "--ndjson", "-"],
        ndjson,
    );

    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 2: "), "{message}");
    assert!(message.contains("neds"), "{message}");
    assert!(message.contains("coupling"), "{message}");

    assert_eq!(
        snapshot(&store),
        before,
        "an all-or-nothing batch must not half-land"
    );
}

/// The dependency check runs before the write, so the file and its digest are
/// both still the pre-call bytes after a refusal.
#[test]
fn a_write_closing_a_cycle_is_refused_and_leaves_the_store_untouched() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    // The next id is 3, so `--needs 3` closes a loop onto the row being added.
    let err = tasks_err(
        &root,
        &[
            "add",
            "--slug",
            TASKS_SLUG,
            "--title",
            "Self referential",
            "--effort",
            "S",
            "--needs",
            "3",
        ],
        "",
    );

    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("cycle"), "{message}");
    assert!(message.contains('3'), "{message}");

    assert_eq!(snapshot(&store), before, "validation runs before the write");
}

/// A dependency naming no row is refused for the same reason and names the
/// absent id.
#[test]
fn a_dangling_dependency_target_is_refused_by_id() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    let err = tasks_err(
        &root,
        &[
            "add", "--slug", TASKS_SLUG, "--title", "Dangling", "--effort", "S", "--needs", "99",
        ],
        "",
    );

    assert_eq!(err["kind"], json!("validation"));
    assert!(
        err["message"].as_str().unwrap().contains("99"),
        "{}",
        err["message"]
    );
    assert_eq!(snapshot(&store), before);
}

// ---------------------------------------------------------------------------
// update
// ---------------------------------------------------------------------------

/// `changed` is what moved, not what was passed: the second identical call
/// reports nothing even though the write still happens.
#[test]
fn update_reports_only_the_fields_that_moved() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);

    let first = tasks(
        &root,
        &[
            "update",
            "2",
            "--slug",
            TASKS_SLUG,
            "--status",
            "in-progress",
            "--agent",
            "implement-deep",
        ],
        "",
    );
    assert_eq!(
        first,
        json!({"ok": true, "id": 2, "ref": "wire-the-graph-engine", "changed": ["agent", "status"]})
    );
    assert_sidecar_matches(&store);

    let doc = read_store(&store);
    let row = &rows(&doc)[1];
    assert_eq!(row["status"], toml::Value::String("in-progress".into()));
    assert_eq!(row["agent"], toml::Value::String("implement-deep".into()));

    // Re-issued through the other target arm, so `--file` is exercised on a
    // write too.
    let repeat = tasks(
        &root,
        &[
            "update",
            "2",
            "--file",
            store.to_str().unwrap(),
            "--status",
            "in-progress",
            "--agent",
            "implement-deep",
        ],
        "",
    );
    assert_eq!(
        repeat,
        json!({"ok": true, "id": 2, "ref": "wire-the-graph-engine", "changed": []})
    );
    assert_sidecar_matches(&store);
}

/// The envelope's `ref` is the key the write left, so a rename reports the
/// new one rather than the key the caller looked the row up by.
#[test]
fn update_reports_the_renamed_ref() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, WRITE_FIXTURE);

    let out = tasks(
        &root,
        &[
            "update",
            "2",
            "--slug",
            TASKS_SLUG,
            "--ref",
            "wire-the-graph",
        ],
        "",
    );
    assert_eq!(
        out,
        json!({"ok": true, "id": 2, "ref": "wire-the-graph", "changed": ["ref"]})
    );
}

/// A patch against an id no row carries is a refusal, not a silent no-op.
#[test]
fn update_refuses_an_id_the_store_does_not_carry() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    let err = tasks_err(
        &root,
        &["update", "99", "--slug", TASKS_SLUG, "--status", "done"],
        "",
    );
    assert_eq!(err["kind"], json!("not_found"));
    assert!(
        err["message"].as_str().unwrap().contains("no task 99"),
        "{}",
        err["message"]
    );
    assert_eq!(snapshot(&store), before);
}

/// A commit value git cannot resolve to a commit is refused, naming it, on
/// every channel that sets one; nothing is written.
#[test]
fn update_refuses_a_commit_unresolved_by_git() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let [_] = commits(&root);
    let before = snapshot(&store);

    let positional = ["update", "1", "--slug", TASKS_SLUG];
    for (extra, stdin) in [
        (&["--commit", "0d1bf49"][..], ""),
        (&["--set", "commit=0d1bf49"][..], ""),
        (&["--commit=--not-a-sha"][..], ""),
        (&["--commit", "HEAD"][..], ""),
        (&["--commit", "main"][..], ""),
        (&["--set", "commit=HEAD~1"][..], ""),
        (
            &["--ndjson", "-"][..],
            "{\"id\":1,\"commit\":\"0d1bf49\"}\n",
        ),
        (
            &["--ndjson", "-"][..],
            "{\"id\":1,\"set\":{\"commit\":\"0d1bf49\"}}\n",
        ),
    ] {
        let args: Vec<&str> = if extra[0] == "--ndjson" {
            ["update", "--slug", TASKS_SLUG]
                .iter()
                .chain(extra)
                .copied()
                .collect()
        } else {
            positional.iter().chain(extra).copied().collect()
        };
        let err = tasks_err(&root, &args, stdin);
        assert_eq!(err["kind"], json!("validation"), "{extra:?}: {err}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains("names no commit"), "{extra:?}: {message}");
        assert!(
            ["0d1bf49", "--not-a-sha", "`HEAD`", "`main`", "`HEAD~1`"]
                .iter()
                .any(|value| message.contains(value)),
            "{extra:?}: {message}"
        );
        assert_eq!(snapshot(&store), before, "{extra:?}");
    }
}

/// A commit that exists lands, abbreviated or whole, and an empty value
/// still clears the stamp.
#[test]
fn commit_unresolved_check_passes_a_real_commit_and_an_empty_one() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let [sha] = commits(&root);

    let short = &sha[..10];
    let out = tasks(
        &root,
        &["update", "1", "--slug", TASKS_SLUG, "--commit", short],
        "",
    );
    assert_eq!(out["changed"], json!(["commit"]), "{out}");
    assert_eq!(field_of(&store, "commit")[0], short);

    let out = tasks(
        &root,
        &["update", "1", "--slug", TASKS_SLUG, "--commit", ""],
        "",
    );
    assert_eq!(out["changed"], json!(["commit"]), "{out}");
    assert_eq!(field_of(&store, "commit")[0], "");
}

const OWNER_NOTES: &str = r#"
[[file_notes]]
ref = "scaffold-the-module-tree"
file = "tomlctl/src/tasks/mod.rs"
note = "(new) (owns: ISO date parsing)"

[[file_notes]]
ref = "wire-the-graph-engine"
file = "tomlctl/src/tasks/graph.rs"
note = "(new)"
"#;

#[test]
fn owner_note_is_recorded_when_a_done_row_is_stamped() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, &format!("{WRITE_FIXTURE}{OWNER_NOTES}"));
    let [sha] = commits(&root);
    let stamp = ["update", "1", "--slug", TASKS_SLUG, "--commit", &sha];

    let preview = tasks(&root, &[&stamp[..], &["--dry-run"]].concat(), "");
    assert!(preview.get("owners").is_none(), "{preview}");
    assert!(!root.join(OWNERS_STORE).exists());

    let out = tasks(&root, &stamp, "");
    assert_eq!(out["changed"], json!(["commit"]), "{out}");
    assert_eq!(
        out["owners"],
        json!([{"task": 1, "id": "O1", "action": "added"}])
    );
    assert_eq!(out["owner_errors"], json!([]));
    let recorded = owner_rows(&root);
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    let field = |key: &str| recorded[0][key].as_str().unwrap().to_string();
    assert_eq!(field("concern"), "ISO date parsing");
    assert_eq!(field("owner"), "tomlctl/src/tasks/mod.rs");
    assert_eq!(
        field("source"),
        format!("{TASKS_SLUG} task scaffold-the-module-tree")
    );
    assert_eq!(
        recorded[0]["paths"],
        toml::Value::from(vec!["tomlctl/src/tasks/graph.rs"]),
        "the file of the row that needs it"
    );
    assert_sidecar_matches(&root.join(OWNERS_STORE));

    let before = snapshot(&store);
    let again = tasks(&root, &stamp, "");
    assert_eq!(
        again["owners"],
        json!([{"task": 1, "id": "O1", "action": "replaced"}])
    );
    assert_eq!(owner_rows(&root).len(), 1);
    assert_eq!(snapshot(&store), before);
}

/// Every row of a batch is judged as the write leaves it, so one row can turn
/// done, gain its note and be stamped together.
#[test]
fn owner_note_is_recorded_from_an_ndjson_batch() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, &format!("{WRITE_FIXTURE}{OWNER_NOTES}"));
    let [sha] = commits(&root);
    let batch = format!(
        "{}\n{}\n",
        json!({"id": 1, "commit": sha}),
        json!({"id": 2, "status": "done", "set": {"commit": sha},
               "file_notes": {"tomlctl/src/tasks/graph.rs": "(owns: graph walks)"}}),
    );
    let out = tasks(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        &batch,
    );
    assert_eq!(out["results"].as_array().unwrap().len(), 2, "{out}");
    assert_eq!(
        out["owners"],
        json!([
            {"task": 1, "id": "O1", "action": "added"},
            {"task": 2, "id": "O2", "action": "added"},
        ])
    );
    assert_eq!(
        owner_rows(&root)[1]["concern"].as_str(),
        Some("graph walks")
    );
}

#[test]
fn owner_note_is_left_alone_by_every_other_update() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, &format!("{WRITE_FIXTURE}{OWNER_NOTES}"));
    let [sha] = commits(&root);
    let file = store.to_str().unwrap();
    for args in [
        // Done and stamped, but its note declares no owner.
        &[
            "2", "--slug", TASKS_SLUG, "--status", "done", "--commit", &sha,
        ][..],
        &["1", "--slug", TASKS_SLUG, "--agent", "someone"][..],
        &[
            "1", "--slug", TASKS_SLUG, "--status", "failed", "--commit", &sha,
        ][..],
        &[
            "1", "--slug", TASKS_SLUG, "--status", "done", "--commit", "",
        ][..],
        &["1", "--file", file, "--commit", &sha][..],
    ] {
        let out = tasks(&root, &[&["update"], args].concat(), "");
        assert!(out.get("owners").is_none(), "{args:?}: {out}");
        assert!(out.get("owner_errors").is_none(), "{args:?}: {out}");
    }
    assert!(!root.join(OWNERS_STORE).exists());
}

#[test]
fn owner_note_refused_by_the_record_leaves_the_stamp() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, &format!("{WRITE_FIXTURE}{OWNER_NOTES}"));
    let [sha] = commits(&root);
    fs::write(root.join(OWNERS_STORE), "schema_version = 99\n").unwrap();

    let out = tasks(
        &root,
        &["update", "1", "--slug", TASKS_SLUG, "--commit", &sha],
        "",
    );
    assert_eq!(out["owners"], json!([]), "{out}");
    assert_eq!(out["owner_errors"][0]["task"], json!(1), "{out}");
    let error = out["owner_errors"][0]["error"].as_str().unwrap();
    assert!(error.contains("schema_version"), "{error}");
    assert_eq!(field_of(&store, "commit")[0], sha);
}

#[test]
fn owner_note_refused_does_not_stop_the_next() {
    const NOTES: &str = r#"
[[file_notes]]
ref = "scaffold-the-module-tree"
file = "tomlctl/src/tasks/mod.rs"
note = "(new) (owns: )"

[[file_notes]]
ref = "wire-the-graph-engine"
file = "tomlctl/src/tasks/graph.rs"
note = "(owns: graph walks)"
"#;
    let (_tmp, root) = sandbox();
    seed_tasks(&root, &format!("{WRITE_FIXTURE}{NOTES}"));
    let [sha] = commits(&root);
    let batch = format!(
        "{}\n{}\n",
        json!({"id": 1, "commit": sha}),
        json!({"id": 2, "status": "done", "set": {"commit": sha}}),
    );
    let out = tasks(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        &batch,
    );
    let refused = out["owner_errors"].as_array().unwrap();
    assert_eq!(refused.len(), 1, "{out}");
    assert_eq!(refused[0]["task"], json!(1), "{out}");
    assert_eq!(
        out["owners"],
        json!([{"task": 2, "id": "O1", "action": "added"}])
    );
    let recorded = owner_rows(&root);
    assert_eq!(recorded.len(), 1, "{recorded:?}");
    assert_eq!(recorded[0]["concern"].as_str(), Some("graph walks"));
}

#[test]
fn owner_note_stamp_keeps_the_held_paths() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, &format!("{WRITE_FIXTURE}{OWNER_NOTES}"));
    let [sha] = commits(&root);
    let row = json!({"concern": "ISO date parsing", "owner": "src/old.rs", "paths": ["src/**"]});
    cli(&root)
        .args(["owners", "add", "--json", &row.to_string()])
        .assert()
        .success();

    let out = tasks(
        &root,
        &["update", "1", "--slug", TASKS_SLUG, "--commit", &sha],
        "",
    );
    assert_eq!(
        out["owners"],
        json!([{"task": 1, "id": "O1", "action": "replaced"}])
    );
    let recorded = owner_rows(&root);
    assert_eq!(
        recorded[0]["owner"].as_str(),
        Some("tomlctl/src/tasks/mod.rs")
    );
    assert_eq!(
        recorded[0]["paths"],
        toml::Value::from(vec!["src/**", "tomlctl/src/tasks/graph.rs"])
    );
}

#[test]
fn owner_note_records_the_files_its_owner_is_seen_from() {
    const NOTES: &str = r#"
[[file_notes]]
ref = "scaffold-the-module-tree"
file = "tomlctl/src/tasks/mod.rs"
note = "(new) (owns: ISO date parsing)"

[[file_notes]]
ref = "wire-the-graph-engine"
file = "src/old.rs"
note = "(delete)"
"#;
    let (_tmp, root) = sandbox();
    fs::create_dir_all(root.join("src/v1.2")).unwrap();
    let fixture = WRITE_FIXTURE
        .replace(
            r#"files = ["tomlctl/src/tasks/mod.rs"]"#,
            r#"files = ["tomlctl/src/tasks/mod.rs", "src/[id]/page.rs"]"#,
        )
        .replace(
            r#"files = ["tomlctl/src/tasks/graph.rs"]"#,
            r#"files = ["src/[id]/page.rs", "src/old.rs", "src/{a}/", "src/v1.2", "tomlctl/src/tasks/mod.rs"]"#,
        );
    seed_tasks(&root, &format!("{fixture}{NOTES}"));
    let [sha] = commits(&root);
    let stamp = ["update", "1", "--slug", TASKS_SLUG, "--commit", &sha];
    let out = tasks(&root, &stamp, "");
    assert_eq!(out["owner_errors"], json!([]), "{out}");
    assert_eq!(
        owner_rows(&root)[0]["paths"],
        toml::Value::from(vec![
            "src/[[]id[]]/page.rs",
            "src/[{]a[}]/**",
            "src/v1.2/**"
        ])
    );

    for (file, seen) in [
        ("src/[id]/page.rs", true),
        ("src/{a}/new.rs", true),
        ("src/v1.2/deep/x.rs", true),
        ("src/old.rs", false),
        ("src/i/page.rs", false),
        ("docs/readme.md", false),
    ] {
        let listed = cli(&root)
            .args(["owners", "list", "--touching", file])
            .assert()
            .success();
        let listed: Value = serde_json::from_slice(&listed.get_output().stdout).unwrap();
        let hits = listed["owners"].as_array().unwrap().len();
        assert_eq!(hits, usize::from(seen), "{file}: {listed}");
    }
}

#[test]
fn owner_note_wrapped_over_lines_is_recorded_as_one() {
    let (_tmp, root) = sandbox();
    let notes = OWNER_NOTES.replace("ISO date parsing", "ISO date\\n  parsing");
    assert_ne!(notes, OWNER_NOTES);
    seed_tasks(&root, &format!("{WRITE_FIXTURE}{notes}"));
    let [sha] = commits(&root);
    let stamp = ["update", "1", "--slug", TASKS_SLUG, "--commit", &sha];
    let out = tasks(&root, &stamp, "");
    assert_eq!(out["owner_errors"], json!([]), "{out}");
    assert_eq!(
        owner_rows(&root)[0]["concern"].as_str(),
        Some("ISO date parsing")
    );
}

/// A dotted spec key is named back with the nested form it should take,
/// whether given as a row key, inside `set`, or to `--set`.
#[test]
fn update_names_a_dotted_spec_key_and_its_nested_form() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    for (args, stdin) in [
        (
            &["update", "--slug", TASKS_SLUG, "--ndjson", "-"][..],
            "{\"id\":1,\"spec.outcome\":\"x\"}\n",
        ),
        (
            &["update", "--slug", TASKS_SLUG, "--ndjson", "-"][..],
            "{\"id\":1,\"set\":{\"spec.outcome\":\"x\"}}\n",
        ),
        (
            &[
                "update",
                "1",
                "--slug",
                TASKS_SLUG,
                "--set",
                "spec.outcome=x",
            ][..],
            "",
        ),
    ] {
        let err = tasks_err(&root, args, stdin);
        let message = err["message"].as_str().unwrap();
        assert!(message.contains("`spec.outcome`"), "{args:?}: {message}");
        assert!(
            message.contains(r#""spec":{"outcome":…}"#),
            "{args:?}: {message}"
        );
        assert_eq!(snapshot(&store), before, "{args:?}");
    }
}

fn statuses(store: &Path) -> Vec<String> {
    rows(&read_store(store))
        .iter()
        .map(|row| row["status"].as_str().unwrap().to_string())
        .collect()
}

/// A comma list and a space list both patch every named row, reporting each
/// id's own changes in the order given.
#[test]
fn update_patches_every_id_in_a_comma_or_space_list() {
    for ids in [&["3,2"][..], &["3", "2"][..]] {
        let (_tmp, root) = sandbox();
        let store = seed_tasks(&root, REMOVE_FIXTURE);

        let mut args = vec!["update"];
        args.extend_from_slice(ids);
        args.extend_from_slice(&["--slug", TASKS_SLUG, "--status", "done"]);
        let out = tasks(&root, &args, "");
        assert_eq!(
            out,
            json!({"ok": true, "results": [
                {"id": 3, "ref": "write-the-importer", "changed": ["status"]},
                {"id": 2, "ref": "wire-the-graph-engine", "changed": ["status"]},
            ]}),
            "ids {ids:?}"
        );
        assert_sidecar_matches(&store);
        assert_eq!(statuses(&store), ["done", "done", "done", "pending"]);
    }
}

/// Every id is resolved before any row moves: an unknown id among valid ones
/// aborts the call with the store and sidecar untouched.
#[test]
fn update_with_an_unknown_id_among_valid_ones_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let before = snapshot(&store);

    let err = tasks_err(
        &root,
        &["update", "2,99,3", "--slug", TASKS_SLUG, "--status", "done"],
        "",
    );
    assert_eq!(err["kind"], json!("not_found"));
    assert!(
        err["message"].as_str().unwrap().contains("no task 99"),
        "{}",
        err["message"]
    );
    assert_eq!(snapshot(&store), before);
}

// ---------------------------------------------------------------------------
// update --ndjson
// ---------------------------------------------------------------------------

fn field_of(store: &Path, key: &str) -> Vec<String> {
    rows(&read_store(store))
        .iter()
        .map(|row| row[key].as_str().unwrap().to_string())
        .collect()
}

/// A commit train lands a different SHA per row from a file source, with no
/// positional ids on the command line.
#[test]
fn update_ndjson_lands_a_commit_train_without_positional_ids() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let [first, second] = commits(&root);
    let source = root.join("train.ndjson");
    fs::write(
        &source,
        format!(
            "{{\"id\":1,\"commit\":\"{first}\"}}\n\n{{\"ids\":[2,3],\"commit\":\"{second}\",\"status\":\"done\"}}\n"
        ),
    )
    .unwrap();

    let out = tasks(
        &root,
        &[
            "update",
            "--slug",
            TASKS_SLUG,
            "--ndjson",
            source.to_str().unwrap(),
        ],
        "",
    );
    assert_eq!(
        out,
        json!({"ok": true, "results": [
            {"id": 1, "ref": "scaffold-the-module-tree", "changed": ["commit"]},
            {"id": 2, "ref": "wire-the-graph-engine", "changed": ["commit", "status"]},
            {"id": 3, "ref": "write-the-importer", "changed": ["commit", "status"]},
        ]})
    );
    assert_eq!(
        field_of(&store, "commit"),
        [first.as_str(), &second, &second, ""]
    );
    assert_eq!(statuses(&store), ["done", "done", "done", "pending"]);
    assert_sidecar_matches(&store);
}

/// A dispatch sweep: per-row status and agent, an `ids` string list, and a
/// `set` table reaching the `--set` fields.
#[test]
fn update_ndjson_sweeps_status_and_agent_per_row() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);

    let ndjson = "{\"ids\":\"2, 3\",\"status\":\"in-progress\",\"agent\":\"implement-deep\"}\n\
                  {\"id\":4,\"status\":\"in-progress\",\"agent\":\"implement-lite\",\"set\":{\"effort\":\"M\"}}\n";
    let out = tasks(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        ndjson,
    );
    assert_eq!(
        out["results"],
        json!([
            {"id": 2, "ref": "wire-the-graph-engine", "changed": ["agent", "status"]},
            {"id": 3, "ref": "write-the-importer", "changed": ["agent", "status"]},
            {"id": 4, "ref": "wire-the-renderer", "changed": ["agent", "effort", "status"]},
        ])
    );
    assert_eq!(
        statuses(&store),
        ["done", "in-progress", "in-progress", "in-progress"]
    );
    assert_eq!(
        field_of(&store, "agent"),
        ["", "implement-deep", "implement-deep", "implement-lite"]
    );
    assert_eq!(field_of(&store, "effort")[3], "M");
    assert_sidecar_matches(&store);
}

/// A task named by two rows is refused before anything is written: only one
/// row's value could land.
#[test]
fn update_ndjson_refuses_a_task_named_by_two_rows() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let before = snapshot(&store);

    let ndjson = "{\"ids\":[2,3],\"commit\":\"aaa\"}\n{\"id\":3,\"commit\":\"bbb\"}\n";
    let err = tasks_err(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        ndjson,
    );
    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("line 2"), "{message}");
    assert!(message.contains("task 3"), "{message}");
    assert_eq!(snapshot(&store), before);
}

/// A bad value on the second row aborts the whole batch, so the first row's
/// valid patch does not land either.
#[test]
fn update_ndjson_writes_nothing_when_any_row_is_refused() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let before = snapshot(&store);

    let ndjson = "{\"id\":2,\"status\":\"done\"}\n{\"id\":3,\"status\":\"Done\"}\n";
    let err = tasks_err(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        ndjson,
    );
    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("line 2"), "{message}");
    assert!(message.contains("in-progress"), "{message}");
    assert_eq!(snapshot(&store), before, "the batch is all-or-nothing");
}

/// An unknown row key names the accepted set; `ref` on a multi-id row and a
/// `set` key outside the allowlist are refused the way the flags refuse them.
#[test]
fn update_ndjson_refuses_unknown_keys_and_a_shared_ref() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let before = snapshot(&store);

    for (ndjson, expected) in [
        ("{\"id\":2,\"stauts\":\"done\"}\n", "stauts"),
        (
            "{\"id\":2,\"stauts\":\"done\"}\n",
            "agent, commit, ref, set",
        ),
        ("{\"ids\":[2,3],\"ref\":\"shared\"}\n", "single task id"),
        ("{\"id\":2,\"set\":{\"ref\":\"renamed\"}}\n", "row key"),
    ] {
        let err = tasks_err(
            &root,
            &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
            ndjson,
        );
        assert_eq!(err["kind"], json!("validation"), "{ndjson}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains(expected), "{ndjson}: {message}");
    }
    assert_eq!(snapshot(&store), before);
}

/// `--ndjson` replaces both the positional ids and the per-value flags, so
/// combining them is a parse error rather than one silently winning.
#[test]
fn update_ndjson_conflicts_with_positional_ids_and_value_flags() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let before = snapshot(&store);

    for extra in [
        &["2"][..],
        &["--status", "done"][..],
        &["--milestone", "A"][..],
    ] {
        let mut args = vec!["tasks", "update", "--slug", TASKS_SLUG, "--ndjson", "-"];
        args.extend_from_slice(extra);
        let out = cli(&root)
            .args(&args)
            .write_stdin("{\"id\":2,\"status\":\"done\"}\n")
            .assert()
            .failure()
            .code(2);
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(
            stderr.contains("cannot be used with"),
            "{extra:?}: {stderr}"
        );
    }
    assert_eq!(snapshot(&store), before);
}

/// The same commit train from a TOML record file, prose in a `'''` literal
/// and a list field written as a TOML array.
#[test]
fn update_ndjson_reads_a_toml_record_file() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let [first, second] = commits(&root);
    let source = root.join("train.toml");
    fs::write(
        &source,
        format!(
            "[[record]]\r\nid = 1\r\ncommit = \"{first}\"\r\n\r\n\
             [[record]]\r\nids = [2, 3]\r\ncommit = \"{second}\"\r\nstatus = \"done\"\r\n\
             set.detail = '''\r\nKeep `$vars` and \"quotes\".\r\n'''\r\n\
             set.coupling = [1]\r\n"
        ),
    )
    .unwrap();

    let out = tasks(
        &root,
        &[
            "update",
            "--slug",
            TASKS_SLUG,
            "--ndjson",
            source.to_str().unwrap(),
        ],
        "",
    );
    assert_eq!(
        out,
        json!({"ok": true, "results": [
            {"id": 1, "ref": "scaffold-the-module-tree", "changed": ["commit"]},
            {"id": 2, "ref": "wire-the-graph-engine", "changed": ["commit", "coupling", "detail", "status"]},
            {"id": 3, "ref": "write-the-importer", "changed": ["commit", "coupling", "detail", "status"]},
        ]})
    );
    assert_eq!(
        field_of(&store, "commit"),
        [first.as_str(), &second, &second, ""]
    );
    assert_eq!(
        field_of(&store, "detail")[1],
        "Keep `$vars` and \"quotes\"."
    );
    assert_sidecar_matches(&store);
}

/// An array element is one entry, so one carrying a comma is refused rather
/// than split into two paths on its way to the row.
#[test]
fn update_ndjson_refuses_a_list_element_holding_a_comma() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    let err = tasks_err(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        "{\"id\":2,\"set\":{\"files\":[\"src/a.rs\",\"src/b.rs,src/c.rs\"]}}\n",
    );
    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("line 1"), "{message}");
    assert!(message.contains("set.files"), "{message}");
    assert!(message.contains("src/b.rs,src/c.rs"), "{message}");
    assert_eq!(snapshot(&store), before);
}

/// A batch is judged on the graph it leaves: reversing 2's edge on 1 passes
/// whichever row comes first, though the first row alone would cycle.
#[test]
fn update_ndjson_reversing_an_edge_passes_in_either_row_order() {
    let reverse = "{\"id\":1,\"set\":{\"needs\":[2]}}";
    let clear = "{\"id\":2,\"set\":{\"needs\":[]}}";
    for ndjson in [
        format!("{reverse}\n{clear}\n"),
        format!("{clear}\n{reverse}\n"),
    ] {
        let (_tmp, root) = sandbox();
        let store = seed_tasks(&root, WRITE_FIXTURE);
        tasks(
            &root,
            &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
            &ndjson,
        );
        let doc = read_store(&store);
        assert_eq!(edge_ids(&rows(&doc)[0], "needs"), [2], "{ndjson}");
        assert!(edge_ids(&rows(&doc)[1], "needs").is_empty(), "{ndjson}");
        assert_sidecar_matches(&store);
    }
}

/// A batch whose end state cycles is refused, names the cycle, and writes
/// nothing.
#[test]
fn update_ndjson_refuses_a_batch_ending_in_a_cycle() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);
    let before = snapshot(&store);

    let err = tasks_err(
        &root,
        &["update", "--slug", TASKS_SLUG, "--ndjson", "-"],
        "{\"id\":1,\"set\":{\"needs\":[2]}}\n{\"id\":2,\"status\":\"in-progress\"}\n",
    );
    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("cycle through tasks 1, 2"), "{message}");
    assert_eq!(snapshot(&store), before);
}

// ---------------------------------------------------------------------------
// remove
// ---------------------------------------------------------------------------

/// One edge list as plain ids, so a splice assertion reads as the edge set it
/// names rather than as a `toml::Value` comparison.
fn edge_ids(row: &toml::Value, key: &str) -> Vec<i64> {
    row[key]
        .as_array()
        .unwrap_or_else(|| panic!("`{key}` must be an array; got {row}"))
        .iter()
        .map(|target| target.as_integer().expect("an integer edge target"))
        .collect()
}

/// Both default refusals. A row past `pending` holds work that has started or
/// landed; a row other rows wait on carries an ordering they still need.
/// Neither costs a byte on its way to being refused.
#[test]
fn remove_refuses_a_settled_row_and_a_depended_on_row_without_force() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);
    let before = snapshot(&store);

    let settled = tasks_err(&root, &["remove", "1", "--slug", TASKS_SLUG], "");
    assert_eq!(settled["kind"], json!("validation"));
    let message = settled["message"].as_str().unwrap();
    assert!(message.contains("scaffold-the-module-tree"), "{message}");
    assert!(message.contains("--force"), "{message}");

    // 3 waits on 2 through `needs` and 4 through `coupling`. Both are named,
    // or the caller cannot tell which edges are in the way.
    let claimed = tasks_err(&root, &["remove", "2", "--slug", TASKS_SLUG], "");
    assert_eq!(claimed["kind"], json!("validation"));
    let message = claimed["message"].as_str().unwrap();
    assert!(message.contains("tasks 3, 4"), "{message}");

    assert_eq!(
        snapshot(&store),
        before,
        "a refused removal must leave the store and its sidecar untouched"
    );
}

/// `--force` takes the row out and re-points every dependent at what that row
/// itself waited on. Dropping the edges instead would make 3 dispatchable
/// ahead of 1; leaving them pointing at 2 would make the store error-class.
/// `rewired` names the rows that moved, so a caller need not re-read to find
/// them.
#[test]
fn a_forced_removal_splices_its_dependencies_into_every_dependent() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, REMOVE_FIXTURE);

    let envelope = tasks(&root, &["remove", "2", "--slug", TASKS_SLUG, "--force"], "");
    assert_eq!(
        envelope,
        json!({
            "ok": true,
            "id": 2,
            "ref": "wire-the-graph-engine",
            "rewired": [3, 4],
        })
    );

    let doc = read_store(&store);
    assert_eq!(
        rows(&doc)
            .iter()
            .map(|row| row["id"].as_integer().unwrap())
            .collect::<Vec<_>>(),
        vec![1, 3, 4],
        "{doc}"
    );

    // 3 inherits 2's own dependency; 4 loses the coupling edge and keeps the
    // `needs = [1]` it already carried, so the splice adds no duplicate.
    assert_eq!(edge_ids(&rows(&doc)[1], "needs"), vec![1], "{doc}");
    assert_eq!(edge_ids(&rows(&doc)[2], "needs"), vec![1], "{doc}");
    assert_eq!(
        edge_ids(&rows(&doc)[2], "coupling"),
        Vec::<i64>::new(),
        "{doc}"
    );

    assert_sidecar_matches(&store);

    // The store the removal leaves is still one the graph verbs will read: a
    // dependent left pointing at the removed id is exactly the `dag/` finding
    // the splice exists to avoid, and it would surface here.
    let check = tasks(&root, &["check", "--slug", TASKS_SLUG], "");
    assert_eq!(check["ok"], json!(true), "{check}");
    assert_eq!(check["findings"], json!([]), "{check}");
}

// ---------------------------------------------------------------------------
// target resolution
// ---------------------------------------------------------------------------

/// The `--slug | --file` group is not `required`, so an empty target must be
/// refused in post-parse validation: clap's own missing-argument error would
/// exit 2 with usage prose that `command_lint` cannot see and a carrier cannot
/// branch on.
#[test]
fn every_write_verb_refuses_an_empty_target_as_validation() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, WRITE_FIXTURE);

    let cases: [(&[&str], &str); 4] = [
        (&["add", "--title", "Untargeted", "--effort", "S"], "add"),
        (&["add-many", "--ndjson", "-"], "add-many"),
        (&["update", "1", "--status", "done"], "update"),
        (&["remove", "1", "--force"], "remove"),
    ];

    for (args, verb) in cases {
        let err = tasks_err(&root, args, "{\"title\":\"x\",\"effort\":\"S\"}\n");
        assert_eq!(err["kind"], json!("validation"), "{verb}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains("--slug"), "{verb}: {message}");
        assert!(message.contains("--file"), "{verb}: {message}");
    }
}

// ---------------------------------------------------------------------------
// concurrency
// ---------------------------------------------------------------------------

/// Four `add` invocations racing on ONE store. Ids are minted from the rows
/// already present, so without the exclusive lock two writers would read the
/// same `next_id` and the later `persist` would drop the earlier row. The
/// fixture is staged first so every process canonicalises the same parent and
/// therefore rendezvouses on the same lock file.
#[test]
fn concurrent_adds_serialise_with_no_row_loss() {
    use std::thread;

    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, WRITE_FIXTURE);

    let handles: Vec<_> = ["Alpha", "Bravo", "Charlie", "Delta"]
        .iter()
        .map(|title| {
            let root = root.clone();
            let title = (*title).to_string();
            thread::spawn(move || {
                let mut cmd = common::tomlctl_process();
                cmd.env("TOMLCTL_ROOT", &root)
                    .env("TOMLCTL_LOCK_TIMEOUT", "30")
                    .args(["tasks", "add", "--slug", TASKS_SLUG, "--title"])
                    .arg(&title)
                    .args(["--effort", "S"]);
                cmd.write_stdin("").assert().success();
            })
        })
        .collect();
    for handle in handles {
        handle.join().expect("every writer must succeed");
    }

    let doc = read_store(&store);
    let mut ids: Vec<i64> = rows(&doc)
        .iter()
        .map(|row| row["id"].as_integer().unwrap())
        .collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        vec![1, 2, 3, 4, 5, 6],
        "all four concurrent adds must survive: {doc}"
    );

    let mut refs: Vec<&str> = rows(&doc)
        .iter()
        .map(|row| row["ref"].as_str().unwrap())
        .collect();
    refs.sort_unstable();
    assert_eq!(
        refs,
        vec![
            "alpha",
            "bravo",
            "charlie",
            "delta",
            "scaffold-the-module-tree",
            "wire-the-graph-engine",
        ]
    );

    assert_sidecar_matches(&store);
}

/// A `--slug` naming no flow directory is refused rather than starting a stray
/// flow, by `add` and `add-many` alike; `--file` still creates its store.
#[test]
fn an_add_to_a_slug_with_no_flow_directory_is_refused() {
    let (_tmp, root) = sandbox();
    let flow = root.join(".claude").join("flows").join("no-such-flow");
    let err = tasks_err(
        &root,
        &[
            "add",
            "--slug",
            "no-such-flow",
            "--title",
            "Stray",
            "--effort",
            "S",
        ],
        "",
    );
    assert_eq!(err["kind"], "not_found", "{err}");
    assert!(
        err["message"]
            .as_str()
            .unwrap_or_default()
            .contains("no-such-flow"),
        "{err}"
    );
    let err = tasks_err(
        &root,
        &["add-many", "--slug", "no-such-flow", "--ndjson", "-"],
        "{\"title\":\"Stray\",\"effort\":\"S\"}\n",
    );
    assert_eq!(err["kind"], "not_found", "{err}");
    assert!(!flow.exists(), "no flow directory is created");

    let file = root.join(".claude").join("elsewhere").join("tasks.toml");
    cli(&root)
        .args(["tasks", "add", "--file"])
        .arg(&file)
        .args(["--title", "Kept", "--effort", "S"])
        .assert()
        .success();
    assert!(file.is_file());
}

/// A dropped milestone takes no more rows: `add`, `add-many` and `update
/// --milestone` refuse it as a validation error naming it, and write nothing.
/// A milestone that is merely deferred still takes rows.
#[test]
fn a_dropped_milestone_takes_no_task() {
    let (_tmp, root) = sandbox();
    let fixture = WRITE_FIXTURE.replacen(
        "\n[[items]]\nid = 1\n",
        "\n[[milestones]]\nid = \"B\"\nrationale = \"no longer wanted\"\n\
         elaboration = \"dropped\"\ndrop_reason = \"not needed\"\n\n\
         [[milestones]]\nid = \"C\"\nrationale = \"later\"\nelaboration = \"deferred\"\n\n\
         [[items]]\nid = 1\n",
        1,
    );
    let store = seed_tasks(&root, &fixture);
    let before = snapshot(&store);

    let errors = [
        tasks_err(
            &root,
            &[
                "add",
                "--slug",
                TASKS_SLUG,
                "--title",
                "Stray",
                "--effort",
                "S",
                "--milestone",
                "B",
            ],
            "",
        ),
        tasks_err(
            &root,
            &["add-many", "--slug", TASKS_SLUG, "--ndjson", "-"],
            "{\"title\":\"Stray\",\"effort\":\"S\",\"milestone\":\"B\"}\n",
        ),
        tasks_err(
            &root,
            &["update", "2", "--slug", TASKS_SLUG, "--milestone", "B"],
            "",
        ),
    ];
    for err in errors {
        assert_eq!(err["kind"], json!("validation"), "{err}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains("`B`"), "{message}");
        assert!(
            message.contains("a dropped milestone takes no more tasks"),
            "{message}"
        );
    }
    assert_eq!(snapshot(&store), before, "a refused write changes nothing");

    tasks(
        &root,
        &[
            "add",
            "--slug",
            TASKS_SLUG,
            "--title",
            "Later work",
            "--effort",
            "S",
            "--milestone",
            "C",
        ],
        "",
    );
}
