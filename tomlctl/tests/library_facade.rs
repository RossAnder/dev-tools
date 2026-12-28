//! The library facade against the CLI verbs it stands in for. glimpse calls
//! the facade in-process instead of spawning `tomlctl`, so each wrapper must
//! hand back exactly the JSON the matching verb prints.

use serde_json::{Map, Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SLUG, assert_sidecar_matches, cli, pin_root, sandbox, seed_ledger_in, seed_tasks,
};

/// Two rows, 1 → 2, with one milestone.
const STORE: &str = r#"schema_version = 8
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
commit = "aaaa111"

[[items]]
id = 2
ref = "wire-the-graph-engine"
title = "Wire the graph engine"
effort = "M"
status = "in-progress"
milestone = "A"
files = ["tomlctl/src/tasks/graph.rs"]
needs = [1]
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
task_id = 2
state = "running"
"#;

/// A second flow whose `context.toml` has no `.sha256` sidecar, so any
/// integrity check on the listing path skips it.
fn stage_unsealed_flow(root: &Path) {
    let flow = root.join(".claude").join("flows").join("unsealed-flow");
    fs::create_dir_all(&flow).unwrap();
    fs::write(
        flow.join("context.toml"),
        "slug = \"unsealed-flow\"\n\
         plan_path = \"docs/plans/unsealed-flow.md\"\n\
         status = \"draft\"\n\
         created = 2026-09-08\n\
         updated = 2026-09-08\n\
         scope = []\n",
    )
    .unwrap();
}

fn cli_json(root: &Path, args: &[&str]) -> Value {
    let out = cli(root).args(args).write_stdin("").assert().success();
    serde_json::from_slice(&out.get_output().stdout).expect("stdout must be JSON")
}

#[test]
fn snapshot_matches_the_cli() {
    let (_dir, root) = sandbox();
    let store = seed_tasks(&root, STORE);
    let flow = store.parent().unwrap();
    fs::write(flow.join("agents.toml"), AGENTS).unwrap();

    let facade = tomlctl::snapshot(&root, TASKS_SLUG).expect("facade snapshot");
    let verb = cli_json(&root, &["tasks", "snapshot", "--slug", TASKS_SLUG]);
    assert_eq!(facade, verb);
    assert_eq!(
        tomlctl::SNAPSHOT_INPUTS,
        ["tasks.toml", "agents.toml", "plan.toml"]
    );
    assert_eq!(
        store.file_name().and_then(|name| name.to_str()),
        Some(tomlctl::SNAPSHOT_INPUTS[0])
    );
}

#[test]
fn snapshot_refuses_a_slug_the_cli_would_refuse() {
    let (_dir, root) = sandbox();
    seed_tasks(&root, STORE);
    for slug in ["../x", "Foo"] {
        let err = tomlctl::snapshot(&root, slug).expect_err("the slug is invalid");
        let message = format!("{err:#}");
        assert!(
            message.contains(&format!("invalid slug: {slug}")),
            "unexpected error for {slug}: {message}"
        );
        assert!(tomlctl::validate_slug(slug).is_err(), "{slug} validates");
    }
    tomlctl::validate_slug("live-flow-demo").expect("a valid slug passes");
}

#[test]
fn flow_list_matches_the_cli() {
    let (_dir, root) = sandbox();
    seed_tasks(&root, STORE);
    stage_unsealed_flow(&root);

    let facade = tomlctl::flow_list(&root).expect("facade flow list");
    let verb = cli_json(&root, &["flow", "list"]);
    assert_eq!(facade, verb);
    assert_eq!(facade["flows"].as_array().map(Vec::len), Some(2));
}

#[test]
fn record_agent_refuses_a_harness_without_an_adapter() {
    let err = tomlctl::record_agent("manual", &json!({})).expect_err("manual has no adapter");
    let message = format!("{err:#}");
    assert!(
        message.contains("manual payload adapter is not implemented"),
        "unexpected error: {message}"
    );
}

/// A `#[global_allocator]` in the library compiles cleanly and silently
/// becomes the allocator of every crate that links it, so only the binary's
/// `main.rs` may name one.
#[test]
fn only_the_binary_declares_a_global_allocator() {
    fn walk(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }

    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let main = src.join("main.rs");
    let mut files = Vec::new();
    walk(&src, &mut files);
    assert!(files.contains(&main), "the walk must reach src/main.rs");

    let offenders: Vec<_> = files
        .iter()
        .filter(|path| **path != main)
        .filter(|path| {
            fs::read_to_string(path)
                .unwrap()
                .contains("global_allocator")
        })
        .collect();
    assert!(
        offenders.is_empty(),
        "only src/main.rs may declare a global allocator; also found in {offenders:?}"
    );
}

#[test]
fn record_agent_refuses_an_unknown_harness() {
    let err = tomlctl::record_agent("Codex", &json!({})).expect_err("harness is case-sensitive");
    let message = format!("{err:#}");
    assert!(
        message.contains("unknown harness `Codex`"),
        "unexpected error: {message}"
    );
}

const BACKLOG: &str = r#"schema_version = 1
last_updated = 2026-09-30

[[backlog]]
id = "B-0001"
kind = "bug"
status = "open"
summary = "a captured bug"
"#;

fn ids(read: &Value) -> Vec<&str> {
    read["items"]
        .as_array()
        .expect("items is an array")
        .iter()
        .map(|row| row["id"].as_str().expect("id is a string"))
        .collect()
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[test]
fn ledger_read_returns_rows_and_revision() {
    let (_dir, root) = sandbox();
    seed_ledger_in(&root, "backlog.toml", BACKLOG);
    let backlog = tomlctl::LedgerRef::Backlog;

    let first = tomlctl::ledger_read(&root, &backlog).expect("read the backlog");
    assert_eq!(ids(&first), ["B-0001"]);
    assert_eq!(first["kind"], "backlog");
    assert_eq!(first["path"], ".claude/backlog.toml");
    assert_eq!(first["revision"], sha256_hex(BACKLOG.as_bytes()));
    let again = tomlctl::ledger_read(&root, &backlog).expect("re-read the backlog");
    assert_eq!(again["revision"], first["revision"]);
}

#[test]
fn ledger_read_of_a_missing_file_is_empty() {
    let (_dir, root) = sandbox();
    let read =
        tomlctl::ledger_read(&root, &tomlctl::LedgerRef::Backlog).expect("a missing ledger reads");
    assert_eq!(read["items"], json!([]));
    assert_eq!(read["revision"], Value::Null);
    assert_eq!(read["kind"], "backlog");
    assert_eq!(read["path"], ".claude/backlog.toml");
}

fn obj(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        other => panic!("not an object: {other}"),
    }
}

fn strings(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

fn row(root: &Path, ledger: &tomlctl::LedgerRef, id: &str) -> Value {
    let read = tomlctl::ledger_read(root, ledger).expect("read the ledger");
    read["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("no row {id}"))
}

fn last_updated(path: &Path) -> String {
    let doc: toml::Value = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    doc["last_updated"].to_string()
}

#[test]
fn ledger_restore_many_restores_rows_in_one_write_and_skips_a_stale_one() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_WRITE);
    let _env = pin_root(&root);
    let backlog = tomlctl::LedgerRef::Backlog;
    let original = row(&root, &backlog, "B-aaaaaaaa");
    tomlctl::backlog_triage(
        &root,
        &strings(&["B-aaaaaaaa"]),
        tomlctl::BacklogTriage::Dismiss {
            reason: "stale capture".into(),
        },
        "open",
    )
    .expect("dismiss");
    let dismissed = row(&root, &backlog, "B-aaaaaaaa");

    let undo = |id: &str| tomlctl::RestoreRow {
        id: id.to_string(),
        set: obj(json!({"status": "open"})),
        unset: strings(&["dismissed", "dismiss_reason"]),
        expect: obj(json!({
            "status": "dismissed",
            "dismiss_reason": "stale capture",
            "dismissed": dismissed["dismissed"],
        })),
    };
    let mut refused = undo("B-bbbbbbbb");
    refused.set.insert("status".into(), json!("promoted"));
    let before = fs::read(&path).unwrap();
    let err = tomlctl::ledger_restore_many(&root, &backlog, vec![undo("B-aaaaaaaa"), refused])
        .expect_err("one refused row refuses the call");
    assert!(format!("{err:#}").contains("cannot set status"));
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "a refused call writes nothing"
    );

    let out = tomlctl::ledger_restore_many(
        &root,
        &backlog,
        vec![undo("B-aaaaaaaa"), undo("B-bbbbbbbb")],
    )
    .expect("restore");
    assert_eq!(out["applied"], json!(["B-aaaaaaaa"]));
    let stale = out["skipped_stale"].as_array().unwrap();
    assert_eq!(stale.len(), 1, "{stale:?}");
    assert_eq!(stale[0]["id"], "B-bbbbbbbb");
    assert_eq!(row(&root, &backlog, "B-aaaaaaaa"), original);
    assert_eq!(
        row(&root, &backlog, "B-bbbbbbbb")["dismiss_reason"],
        "not ours"
    );
    assert_sidecar_matches(&path);
}

#[test]
fn ledger_writes_refuse_a_mismatched_root() {
    let (_pinned_dir, pinned) = sandbox();
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_QUEUE);
    let before = fs::read(&path).unwrap();
    let _env = pin_root(&pinned);

    let errors = [
        tomlctl::backlog_set_tier(
            &root,
            &strings(&["B-aaaaaaaa"]),
            Some("lite"),
            obj(json!({"tier": null})),
        ),
        tomlctl::ledger_restore(
            &root,
            &tomlctl::LedgerRef::Backlog,
            "B-bbbbbbbb",
            obj(json!({"tier": "lite"})),
            Vec::new(),
            obj(json!({"tier": "deep"})),
        ),
    ];
    for result in errors {
        let err = result.expect_err("the roots differ");
        assert!(
            format!("{err:#}").contains("root mismatch"),
            "unexpected error: {err:#}"
        );
    }
    assert_eq!(fs::read(&path).unwrap(), before);
}

const BACKLOG_WRITE: &str = r#"schema_version = 1
last_updated = 2026-09-30

[[backlog]]
id = "B-aaaaaaaa"
kind = "bug"
summary = "first"
area = "src/a.rs"
status = "open"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
dedup_id = "aaaaaaaaaaaaaaaa"

[[backlog]]
id = "B-bbbbbbbb"
kind = "debt"
summary = "second"
area = ""
status = "dismissed"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
dedup_id = "bbbbbbbbbbbbbbbb"
dismissed = 2026-09-02
dismiss_reason = "not ours"
"#;

/// Each facade write on an old store persists the conversion and keeps the
/// original bytes aside; a read alone changes nothing on disk.
#[test]
fn a_facade_write_converts_and_backs_up() {
    type Write = fn(&Path) -> anyhow::Result<Value>;
    let writes: [(&str, Write); 4] = [
        ("tier", |root| {
            tomlctl::backlog_set_tier(
                root,
                &strings(&["B-aaaaaaaa"]),
                Some("lite"),
                obj(json!({"tier": null})),
            )
        }),
        ("focus", |root| {
            tomlctl::backlog_focus(
                root,
                tomlctl::BacklogFocus::Add {
                    ids: strings(&["B-cccccccc"]),
                    at: None,
                },
                displayed_queue(),
            )
        }),
        ("triage", |root| {
            tomlctl::backlog_triage(
                root,
                &strings(&["B-aaaaaaaa"]),
                tomlctl::BacklogTriage::Dismiss {
                    reason: "stale capture".into(),
                },
                "open",
            )
        }),
        ("restore", |root| {
            tomlctl::ledger_restore(
                root,
                &tomlctl::LedgerRef::Backlog,
                "B-bbbbbbbb",
                obj(json!({"tier": "lite"})),
                Vec::new(),
                obj(json!({"tier": "deep"})),
            )
        }),
    ];
    for (name, write) in writes {
        let (_dir, root) = sandbox();
        let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_QUEUE);
        let _env = pin_root(&root);

        let read = row(&root, &tomlctl::LedgerRef::Backlog, "B-aaaaaaaa");
        assert_eq!(read["kind"], "defect", "{name}: a read shows current rows");
        assert_eq!(fs::read_to_string(&path).unwrap(), BACKLOG_QUEUE, "{name}");

        let out = write(&root).unwrap_or_else(|e| panic!("{name}: {e:#}"));
        assert_ne!(out["applied"], json!([]), "{name}: {out}");

        let stored: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(stored["schema_version"].as_integer(), Some(2), "{name}");
        for stored in stored["backlog"].as_array().unwrap() {
            assert!(stored.get("dedup_id").is_none(), "{name}: {stored}");
            assert!(stored.get("fingerprints").is_some(), "{name}: {stored}");
        }
        assert_sidecar_matches(&path);

        let git = root.join(".git").join("backlog-backup");
        let dir = if git.is_dir() {
            git
        } else {
            root.join(".claude").join("backlog-backup")
        };
        let kept: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
            .collect();
        assert_eq!(kept, [BACKLOG_QUEUE], "{name}");
    }
}

#[test]
fn backlog_triage_dismisses_with_a_reason() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_WRITE);
    let _env = pin_root(&root);

    let out = tomlctl::backlog_triage(
        &root,
        &strings(&["B-aaaaaaaa"]),
        tomlctl::BacklogTriage::Dismiss {
            reason: "stale capture".into(),
        },
        "open",
    )
    .expect("dismiss an open capture");
    assert_eq!(out, json!({"applied": ["B-aaaaaaaa"], "skipped_stale": []}));
    let r = row(&root, &tomlctl::LedgerRef::Backlog, "B-aaaaaaaa");
    assert_eq!(r["status"], "dismissed");
    assert_eq!(r["dismiss_reason"], "stale capture");
    assert!(r["dismissed"].is_string(), "the dismissal is dated: {r}");
    assert_sidecar_matches(&path);
}

#[test]
fn backlog_triage_skips_a_changed_status() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_WRITE);
    let _env = pin_root(&root);
    let resolve = || tomlctl::BacklogTriage::Resolve {
        resolution: "fixed".into(),
    };

    let out = tomlctl::backlog_triage(
        &root,
        &strings(&["B-aaaaaaaa", "B-bbbbbbbb", "B-zzzzzzzz"]),
        resolve(),
        "open",
    )
    .expect("the fresh row lands");
    assert_eq!(out["applied"], json!(["B-aaaaaaaa"]));
    assert_eq!(
        out["skipped_stale"],
        json!([
            {"id": "B-bbbbbbbb", "field": "status", "expected": "open", "found": "dismissed"},
            {"id": "B-zzzzzzzz", "field": "id", "expected": "B-zzzzzzzz", "found": null},
        ])
    );
    let backlog = tomlctl::LedgerRef::Backlog;
    assert_eq!(row(&root, &backlog, "B-aaaaaaaa")["status"], "resolved");
    assert_eq!(row(&root, &backlog, "B-bbbbbbbb")["status"], "dismissed");

    let before = fs::read(&path).unwrap();
    let out = tomlctl::backlog_triage(&root, &strings(&["B-bbbbbbbb"]), resolve(), "open")
        .expect("an all-stale call succeeds");
    assert_eq!(out["applied"], json!([]));
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "an all-stale call writes nothing"
    );
}

/// A queued direction already taken, and a parked one that waited on a release.
const BACKLOG_DIRECTIONS: &str = r#"schema_version = 2
last_updated = 2026-09-30

[[backlog]]
id = "B-aaaaaaaa"
kind = "direction"
need = "ready"
summary = "first"
area = ""
status = "open"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
fingerprints = ["aaaaaaaaaaaaaaaa"]
focus = 2
taken = 2026-09-03

[[backlog]]
id = "B-bbbbbbbb"
kind = "direction"
need = "waiting"
waits_on = "the next release"
summary = "second"
area = ""
status = "parked"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
fingerprints = ["bbbbbbbbbbbbbbbb"]
parked = 2026-09-02
park_reason = "not this quarter"
"#;

#[test]
fn take_and_park_can_be_undone() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_DIRECTIONS);
    let _env = pin_root(&root);
    let backlog = tomlctl::LedgerRef::Backlog;
    let stored = || -> toml::Value {
        let doc: toml::Value = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        doc["backlog"].clone()
    };
    let original = stored();

    let out = tomlctl::backlog_triage(
        &root,
        &strings(&["B-bbbbbbbb"]),
        tomlctl::BacklogTriage::Take,
        "parked",
    )
    .expect("take a parked direction");
    assert_eq!(out["applied"], json!(["B-bbbbbbbb"]));
    let taken = row(&root, &backlog, "B-bbbbbbbb");
    assert_eq!(
        (&taken["status"], &taken["need"]),
        (&json!("open"), &json!("ready"))
    );
    assert!(taken["taken"].is_string(), "{taken}");
    for gone in ["waits_on", "parked", "park_reason"] {
        assert_eq!(taken.get(gone), None, "{gone}");
    }

    let out = tomlctl::backlog_triage(
        &root,
        &strings(&["B-aaaaaaaa"]),
        tomlctl::BacklogTriage::Park {
            reason: "the goal moved".into(),
        },
        "open",
    )
    .expect("park an open direction");
    assert_eq!(out["applied"], json!(["B-aaaaaaaa"]));
    let parked = row(&root, &backlog, "B-aaaaaaaa");
    assert_eq!(parked["status"], "parked");
    assert_eq!(parked["park_reason"], "the goal moved");
    for gone in ["focus", "taken"] {
        assert_eq!(parked.get(gone), None, "{gone}");
    }

    let undo_take = tomlctl::RestoreRow {
        id: "B-bbbbbbbb".into(),
        set: obj(json!({
            "status": "parked",
            "parked": "2026-09-02",
            "park_reason": "not this quarter",
            "need": "waiting",
            "waits_on": "the next release",
        })),
        unset: strings(&["taken"]),
        expect: obj(json!({"status": "open", "taken": taken["taken"]})),
    };
    let undo_park = tomlctl::RestoreRow {
        id: "B-aaaaaaaa".into(),
        set: obj(json!({"status": "open", "taken": "2026-09-03", "focus": 2})),
        unset: strings(&["parked", "park_reason"]),
        expect: obj(json!({"status": "parked", "park_reason": "the goal moved"})),
    };
    let out = tomlctl::ledger_restore_many(&root, &backlog, vec![undo_take, undo_park])
        .expect("undo both moves");
    assert_eq!(out["skipped_stale"], json!([]));
    assert_eq!(stored(), original, "dates come back as dates");
    assert_sidecar_matches(&path);
}

#[test]
fn backlog_kinds_are_the_kinds_a_row_may_hold() {
    assert_eq!(
        tomlctl::BACKLOG_KINDS,
        ["defect", "debt", "direction", "question", "unsorted"]
    );
}

/// Three live rows, two queued with a gap (1, 3), one tiered.
const BACKLOG_QUEUE: &str = r#"schema_version = 1
last_updated = 2026-09-30

[[backlog]]
id = "B-aaaaaaaa"
kind = "bug"
summary = "first"
area = ""
status = "open"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
dedup_id = "aaaaaaaaaaaaaaaa"
focus = 1

[[backlog]]
id = "B-bbbbbbbb"
kind = "debt"
summary = "second"
area = ""
status = "open"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
dedup_id = "bbbbbbbbbbbbbbbb"
focus = 3
tier = "deep"

[[backlog]]
id = "B-cccccccc"
kind = "question"
summary = "third"
area = ""
status = "promoted"
created = 2026-09-01
last_seen = 2026-09-01
seen_count = 1
dedup_id = "cccccccccccccccc"
promoted = 2026-09-02
promoted_to = "some-flow"
"#;

fn queue(rows: &[(&str, Option<i64>)]) -> Vec<(String, Option<i64>)> {
    rows.iter().map(|(id, f)| (id.to_string(), *f)).collect()
}

fn displayed_queue() -> Vec<(String, Option<i64>)> {
    queue(&[
        ("B-aaaaaaaa", Some(1)),
        ("B-bbbbbbbb", Some(3)),
        ("B-cccccccc", None),
    ])
}

#[test]
fn backlog_set_tier_sets_clears_and_skips_a_stale_row() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_QUEUE);
    let _env = pin_root(&root);
    let backlog = tomlctl::LedgerRef::Backlog;

    let out = tomlctl::backlog_set_tier(
        &root,
        &strings(&["B-aaaaaaaa", "B-bbbbbbbb", "B-zzzzzzzz"]),
        Some("lite"),
        obj(json!({"tier": null})),
    )
    .expect("the untiered row lands");
    assert_eq!(out["applied"], json!(["B-aaaaaaaa"]));
    assert_eq!(
        out["skipped_stale"],
        json!([
            {"id": "B-zzzzzzzz", "field": "id", "expected": "B-zzzzzzzz", "found": null},
            {"id": "B-bbbbbbbb", "field": "tier", "expected": null, "found": "deep"},
        ])
    );
    assert_eq!(row(&root, &backlog, "B-aaaaaaaa")["tier"], "lite");
    assert_eq!(row(&root, &backlog, "B-bbbbbbbb")["tier"], "deep");
    assert_eq!(last_updated(&path), "2026-09-30");
    assert_sidecar_matches(&path);

    let out = tomlctl::backlog_set_tier(
        &root,
        &strings(&["B-bbbbbbbb"]),
        None,
        obj(json!({"tier": "deep"})),
    )
    .expect("clear the tier");
    assert_eq!(out, json!({"applied": ["B-bbbbbbbb"], "skipped_stale": []}));
    assert_eq!(row(&root, &backlog, "B-bbbbbbbb").get("tier"), None);

    let before = fs::read(&path).unwrap();
    let err = tomlctl::backlog_set_tier(
        &root,
        &strings(&["B-aaaaaaaa"]),
        Some("cheap"),
        obj(json!({"tier": "lite"})),
    )
    .expect_err("an off-vocabulary tier is refused");
    assert!(format!("{err:#}").contains("lite, deep, human"), "{err:#}");
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn backlog_focus_moves_and_adds_with_a_matching_expect() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_QUEUE);
    let _env = pin_root(&root);
    let backlog = tomlctl::LedgerRef::Backlog;

    let op = tomlctl::BacklogFocus::Add {
        ids: strings(&["B-cccccccc"]),
        at: Some(1),
    };
    let predicted = tomlctl::backlog_focus_plan(&displayed_queue(), &op).expect("plan");
    let out = tomlctl::backlog_focus(&root, op, displayed_queue()).expect("add at the top");
    assert_eq!(
        out,
        json!({
            "applied": ["B-cccccccc", "B-aaaaaaaa", "B-bbbbbbbb"],
            "skipped_stale": [],
            "changed": [
                {"id": "B-cccccccc", "before": null, "after": 1},
                {"id": "B-aaaaaaaa", "before": 1, "after": 2},
                {"id": "B-bbbbbbbb", "before": 3, "after": 4},
            ],
        })
    );
    let predicted: Vec<Value> = predicted
        .iter()
        .map(|c| json!({"id": c.id, "before": c.before, "after": c.after}))
        .collect();
    assert_eq!(
        out["changed"],
        json!(predicted),
        "the plan predicts the write"
    );
    assert_eq!(row(&root, &backlog, "B-cccccccc")["focus"], 1);
    assert_sidecar_matches(&path);

    let out = tomlctl::backlog_focus(
        &root,
        tomlctl::BacklogFocus::Move {
            id: "B-bbbbbbbb".into(),
            up: true,
        },
        queue(&[
            ("B-cccccccc", Some(1)),
            ("B-aaaaaaaa", Some(2)),
            ("B-bbbbbbbb", Some(4)),
        ]),
    )
    .expect("move up");
    assert_eq!(out["applied"], json!(["B-bbbbbbbb", "B-aaaaaaaa"]));
    assert_eq!(row(&root, &backlog, "B-bbbbbbbb")["focus"], 2);
    assert_eq!(row(&root, &backlog, "B-aaaaaaaa")["focus"], 4);
}

#[test]
fn backlog_focus_with_a_stale_expect_writes_nothing() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_QUEUE);
    let _env = pin_root(&root);
    let before = fs::read(&path).unwrap();

    let out = tomlctl::backlog_focus(
        &root,
        tomlctl::BacklogFocus::Move {
            id: "B-bbbbbbbb".into(),
            up: true,
        },
        queue(&[("B-aaaaaaaa", Some(1)), ("B-bbbbbbbb", Some(2))]),
    )
    .expect("a stale call succeeds");
    assert_eq!(
        out,
        json!({
            "applied": [],
            "skipped_stale": [
                {"id": "B-bbbbbbbb", "field": "focus", "expected": 2, "found": 3},
            ],
            "changed": [],
        })
    );

    let out = tomlctl::backlog_focus(
        &root,
        tomlctl::BacklogFocus::Remove {
            ids: strings(&["B-aaaaaaaa"]),
        },
        queue(&[("B-aaaaaaaa", Some(1))]),
    )
    .expect("a stale call succeeds");
    assert_eq!(
        out["skipped_stale"],
        json!([{"id": "B-bbbbbbbb", "field": "focus", "expected": null, "found": 3}])
    );
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "a stale call writes nothing"
    );
}

#[test]
fn backlog_focus_refuses_a_missing_store_and_a_mismatched_root() {
    let (_dir, root) = sandbox();
    let _env = pin_root(&root);
    let op = || tomlctl::BacklogFocus::Remove {
        ids: strings(&["B-aaaaaaaa"]),
    };
    tomlctl::backlog_focus(&root, op(), Vec::new()).expect_err("no store to write");
    assert!(!root.join(".claude").join("backlog.toml").exists());

    let other = tempfile::tempdir().unwrap();
    let err = tomlctl::backlog_focus(other.path(), op(), Vec::new())
        .expect_err("another root is refused");
    assert!(format!("{err:#}").contains("root mismatch"), "{err:#}");
}

#[test]
fn ledger_restore_puts_back_focus_and_tier() {
    let (_dir, root) = sandbox();
    let path = seed_ledger_in(&root, "backlog.toml", BACKLOG_QUEUE);
    let _env = pin_root(&root);
    let backlog = tomlctl::LedgerRef::Backlog;

    tomlctl::backlog_focus(
        &root,
        tomlctl::BacklogFocus::Remove {
            ids: strings(&["B-bbbbbbbb"]),
        },
        displayed_queue(),
    )
    .expect("dequeue");
    tomlctl::backlog_set_tier(
        &root,
        &strings(&["B-bbbbbbbb"]),
        Some("human"),
        obj(json!({"tier": "deep"})),
    )
    .expect("retier");

    let out = tomlctl::ledger_restore(
        &root,
        &backlog,
        "B-bbbbbbbb",
        obj(json!({"focus": 3, "tier": "deep"})),
        Vec::new(),
        obj(json!({"focus": null, "tier": "human"})),
    )
    .expect("restore focus and tier");
    assert_eq!(out, json!({"applied": ["B-bbbbbbbb"], "skipped_stale": []}));
    let r = row(&root, &backlog, "B-bbbbbbbb");
    assert_eq!(
        (r["focus"].clone(), r["tier"].clone()),
        (json!(3), json!("deep"))
    );

    let out = tomlctl::ledger_restore(
        &root,
        &backlog,
        "B-aaaaaaaa",
        Map::new(),
        strings(&["focus"]),
        obj(json!({"focus": 1})),
    )
    .expect("unset focus");
    assert_eq!(out["applied"], json!(["B-aaaaaaaa"]));
    assert_sidecar_matches(&path);
}

fn inputs_path(root: &Path) -> PathBuf {
    root.join(".claude").join("inputs.toml")
}

/// The records of an `inputs list` envelope without the stamps that differ
/// between two runs of the same writes.
fn undated(read: &Value) -> Vec<Value> {
    read["inputs"]
        .as_array()
        .expect("inputs is an array")
        .iter()
        .map(|row| {
            let mut row = row.clone();
            let fields = row.as_object_mut().expect("a record is an object");
            for stamp in ["created", "acknowledged", "handled"] {
                fields.remove(stamp);
            }
            row
        })
        .collect()
}

fn question_record() -> Value {
    json!({
        "kind": "question",
        "author": "review",
        "ledger": "plan",
        "flow": "write-flow",
        "items": ["R3"],
        "prompt": "Defer R3?",
        "choice": "multi",
        "options": ["yes", "later"],
    })
}

#[test]
fn inputs_read_matches_the_cli() {
    let (_dir, root) = sandbox();
    let missing = tomlctl::inputs_read(&root).expect("a missing store reads");
    assert_eq!(missing, cli_json(&root, &["inputs", "list"]));
    assert_eq!(missing["revision"], Value::Null);

    let store = r#"schema_version = 1
last_updated = 2026-10-02

[[inputs]]
id = "I1"
kind = "note"
author = "user"
status = "new"
created = 2026-10-02T08:00:00Z
ledger = "backlog"
text = "look at B-0001"
"#;
    seed_ledger_in(&root, "inputs.toml", store);
    let read = tomlctl::inputs_read(&root).expect("read the store");
    assert_eq!(read, cli_json(&root, &["inputs", "list"]));
    assert_eq!(read["revision"], sha256_hex(store.as_bytes()));
    assert_eq!(read["inputs"][0]["created"], "2026-10-02T08:00:00Z");
}

#[test]
fn inputs_add_matches_the_cli() {
    let record = json!({
        "kind": "capture",
        "ledger": "backlog",
        "text": "the watcher leaks a handle",
        "capture_kind": "bug",
        "area": "glimpse/src/watch.rs",
    });
    let (_cli_dir, cli_root) = sandbox();
    let by_cli = cli_json(&cli_root, &["inputs", "add", "--json", &record.to_string()]);

    let (_dir, root) = sandbox();
    let _env = pin_root(&root);
    let by_facade = tomlctl::inputs_add(&root, &record).expect("add a capture");
    assert_eq!(by_facade, by_cli);
    assert_eq!(by_facade, json!({"id": "I1"}));

    let read = tomlctl::inputs_read(&root).expect("read back");
    assert_eq!(read, cli_json(&root, &["inputs", "list"]));
    assert_eq!(
        undated(&read),
        undated(&cli_json(&cli_root, &["inputs", "list"]))
    );
    assert_eq!(read["inputs"][0]["status"], "new");
    assert_eq!(read["inputs"][0]["author"], "user");
    assert_sidecar_matches(&inputs_path(&root));
}

#[test]
fn inputs_answer_and_withdraw_match_the_cli() {
    let (_cli_dir, cli_root) = sandbox();
    let asked = question_record().to_string();
    cli_json(&cli_root, &["inputs", "add", "--json", &asked]);
    let answered_by_cli = cli_json(
        &cli_root,
        &[
            "inputs", "answer", "I1", "--pick", "yes", "--pick", "later", "--text", "both",
        ],
    );
    let withdrawn_by_cli = cli_json(&cli_root, &["inputs", "withdraw", "I2"]);

    let (_dir, root) = sandbox();
    let _env = pin_root(&root);
    tomlctl::inputs_add(&root, &question_record()).expect("post a question");
    let answered = tomlctl::inputs_answer(&root, "I1", &strings(&["yes", "later"]), Some("both"))
        .expect("answer it");
    assert_eq!(answered, answered_by_cli);
    assert_eq!(answered, json!({"id": "I2", "question": "I1"}));
    let read = tomlctl::inputs_read(&root).expect("read the answer");
    assert_eq!(read["inputs"][0]["status"], "handled");
    assert_eq!(read["inputs"][1]["picked"], json!(["yes", "later"]));

    let withdrawn = tomlctl::inputs_withdraw(&root, &strings(&["I2"])).expect("withdraw it");
    assert_eq!(withdrawn, withdrawn_by_cli);
    assert_eq!(withdrawn, json!({"applied": ["I2"], "reopened": ["I1"]}));
    assert_eq!(
        undated(&tomlctl::inputs_read(&root).expect("read after withdraw")),
        undated(&cli_json(&cli_root, &["inputs", "list"]))
    );
    assert_sidecar_matches(&inputs_path(&root));
}

#[test]
fn inputs_writes_refuse_a_mismatched_root() {
    let (_pinned_dir, pinned) = sandbox();
    let (_dir, root) = sandbox();
    let _env = pin_root(&pinned);

    let errors = [
        tomlctl::inputs_add(&root, &question_record()),
        tomlctl::inputs_answer(&root, "I1", &strings(&["yes"]), None),
        tomlctl::inputs_withdraw(&root, &strings(&["I1"])),
    ];
    for result in errors {
        let err = result.expect_err("the roots differ");
        assert!(
            format!("{err:#}").contains("root mismatch"),
            "unexpected error: {err:#}"
        );
    }
    assert!(
        !inputs_path(&root).exists(),
        "a refused write creates nothing"
    );
    assert!(!inputs_path(&pinned).exists());
}

const AUTHORED_SLUG: &str = "authored-flow";

/// Writes `text` at `relative` under the flow's authored directory.
fn author(root: &Path, relative: &str, text: &str) {
    let path = root
        .join("docs")
        .join("flows")
        .join(AUTHORED_SLUG)
        .join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn listed<'a>(list: &'a Value, path: &str) -> &'a Value {
    list["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["path"] == path)
        .unwrap_or_else(|| panic!("{path} is not listed: {list:#}"))
}

/// One file of every kind, a research note citing sources inline and one
/// citing them in a block, and files the listing leaves out.
fn stage_authored(root: &Path) {
    fs::create_dir_all(root.join("glimpse").join("src")).unwrap();
    fs::write(root.join("glimpse").join("src").join("surface.rs"), "").unwrap();
    author(root, "brief.md", "# The flow\r\n\r\n## Intent\r\n");
    author(root, "design/records.md", "# Records\n\nshapes\n");
    author(
        root,
        "notes/surface-nav.md",
        "Verdict: a new surface (glimpse/src/surface.rs:16, gone/file.rs:3)\n",
    );
    author(
        root,
        "notes/structure-challenge.md",
        "Verdict: restructure\n\n```toml sources\nread_at = \"abc123\"\n\n\
         [[source]]\npath = \"glimpse/src/app.rs\"\nline = 902\nclaim = \"keeps the cursor\"\n```\n",
    );
    author(root, "notes/cold-read-A.md", "Verdict: actionable\n");
    author(
        root,
        "notes/backlog-B4.md",
        "\n\nA flaky test in glimpse (glimpse/src/surface.rs:2)\n",
    );
    author(
        root,
        "notes/run/task-12.md",
        "Status: parked — waiting on a person\n\nprose\n",
    );
    author(root, "notes/settle/F3.md", "Proposal: widen the check\n");
    author(root, "notes/scratch.txt", "left out\n");
    author(root, "notes/run/summary.md", "left out\n");
    author(root, "other/stray.md", "left out\n");
}

#[test]
fn authored_list_names_every_kind_sorted() {
    let (_dir, root) = sandbox();
    stage_authored(&root);
    let list = tomlctl::authored_list(&root, AUTHORED_SLUG).expect("list the flow's files");

    let paths: Vec<&str> = list["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["path"].as_str().unwrap())
        .collect();
    assert_eq!(
        paths,
        [
            "brief.md",
            "design/records.md",
            "notes/backlog-B4.md",
            "notes/cold-read-A.md",
            "notes/run/task-12.md",
            "notes/settle/F3.md",
            "notes/structure-challenge.md",
            "notes/surface-nav.md",
        ]
    );

    let kinds = [
        ("brief.md", "brief", "brief", "The flow"),
        ("design/records.md", "design", "records", "Records"),
        (
            "notes/backlog-B4.md",
            "backlog",
            "B4",
            "A flaky test in glimpse (glimpse/src/surface.rs:2)",
        ),
        ("notes/cold-read-A.md", "cold-read", "A", "actionable"),
        (
            "notes/run/task-12.md",
            "run-note",
            "task-12",
            "waiting on a person",
        ),
        (
            "notes/settle/F3.md",
            "settle",
            "F3",
            "Proposal: widen the check",
        ),
        (
            "notes/structure-challenge.md",
            "challenge",
            "structure-challenge",
            "restructure",
        ),
        (
            "notes/surface-nav.md",
            "note",
            "surface-nav",
            "a new surface (glimpse/src/surface.rs:16, gone/file.rs:3)",
        ),
    ];
    for (path, kind, id, headline) in kinds {
        let file = listed(&list, path);
        assert_eq!(file["kind"], kind, "{path}");
        assert_eq!(file["id"], id, "{path}");
        assert_eq!(file["headline"], headline, "{path}");
    }

    let run = listed(&list, "notes/run/task-12.md");
    assert_eq!(run["task"], 12);
    assert_eq!(run["state"], "parked");
    assert_eq!(listed(&list, "notes/surface-nav.md")["task"], 0);
    assert_eq!(listed(&list, "notes/surface-nav.md")["state"], "");

    assert_eq!(
        listed(&list, "notes/surface-nav.md")["sources"],
        json!([{"path": "glimpse/src/surface.rs", "line": 16, "claim": "", "url": "",
                "read_at": "", "dirty": false, "origin": "inline"}])
    );
    assert_eq!(
        listed(&list, "notes/structure-challenge.md")["sources"],
        json!([{"path": "glimpse/src/app.rs", "line": 902, "claim": "keeps the cursor",
                "url": "", "read_at": "abc123", "dirty": false, "origin": "block"}])
    );
    for path in [
        "brief.md",
        "design/records.md",
        "notes/backlog-B4.md",
        "notes/run/task-12.md",
        "notes/settle/F3.md",
    ] {
        assert_eq!(listed(&list, path)["sources"], json!([]), "{path}");
    }
}

#[test]
fn authored_list_of_a_missing_directory_is_empty() {
    let (_dir, root) = sandbox();
    let list = tomlctl::authored_list(&root, AUTHORED_SLUG).expect("list nothing");
    assert_eq!(list, json!({"files": []}));
}

#[test]
fn authored_reads_refuse_a_bad_slug() {
    let (_dir, root) = sandbox();
    stage_authored(&root);
    for slug in ["../x", "Foo"] {
        assert!(
            tomlctl::authored_list(&root, slug).is_err(),
            "{slug} listed"
        );
        assert!(
            tomlctl::authored_read(&root, slug, "brief.md").is_err(),
            "{slug} read"
        );
    }
}

#[test]
fn authored_read_returns_lf_text_and_refuses_an_unlisted_path() {
    let (_dir, root) = sandbox();
    stage_authored(&root);
    fs::write(
        root.join("docs").join("flows").join("secret.md"),
        "outside\n",
    )
    .unwrap();

    let read = tomlctl::authored_read(&root, AUTHORED_SLUG, "brief.md").expect("read the brief");
    assert_eq!(
        read,
        json!({"path": "brief.md", "text": "# The flow\n\n## Intent\n"})
    );
    for path in [
        "notes/scratch.txt",
        "notes/run/summary.md",
        "other/stray.md",
        "../secret.md",
        "notes/../../secret.md",
        "notes\\..\\..\\secret.md",
        "notes/missing.md",
    ] {
        let err = tomlctl::authored_read(&root, AUTHORED_SLUG, path).expect_err(path);
        assert!(format!("{err:#}").contains(path), "{path}: {err:#}");
    }
}

#[test]
fn authored_files_linking_outside_the_flow_are_refused() {
    let (_dir, root) = sandbox();
    stage_authored(&root);
    let outside = root.join("outside.md");
    fs::write(&outside, "Verdict: leaked\n").unwrap();
    let link = root
        .join("docs")
        .join("flows")
        .join(AUTHORED_SLUG)
        .join("notes")
        .join("escape.md");
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(&outside, &link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(&outside, &link);
    if made.is_err() {
        // Creating a symlink needs a privilege this platform may withhold.
        return;
    }

    let list = tomlctl::authored_list(&root, AUTHORED_SLUG).expect("list the flow's files");
    assert!(
        list["files"]
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["path"] != "notes/escape.md"),
        "{list:#}"
    );
    assert!(tomlctl::authored_read(&root, AUTHORED_SLUG, "notes/escape.md").is_err());
}

const REVIEW_STORE: &str = ".claude/review/facade.toml";

const REVIEW: &str = r#"schema_version = 3

[[runs]]
id = "U1"
command = "review"
family = "code"
depth = "standard"
started = "2026-10-12T10:00:00Z"
catalogue = { builtin = "catalogue" }

[[findings]]
id = "F1"
run = "U1"
cell = "C1"
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/lib.rs"
line = 30
summary = "the limit is off by one"
severity = "major"
failure_scenario = "a nine-row input returns eight rows"
fix = "compare with <= instead of <"
status = "open"

[[verdicts]]
finding = "F1"
run = "U1"
by = "verifier"
seat = 1
verdict = "confirmed"
citation = "src/lib.rs:30"
rationale = "reproduced with nine rows"
"#;

fn stage_review(root: &Path) {
    let path = root.join(REVIEW_STORE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, REVIEW).unwrap();
}

#[test]
fn review_finding_matches_the_report_projection() {
    let (_dir, root) = sandbox();
    stage_review(&root);

    let facade = tomlctl::review_finding(&root, REVIEW_STORE, "F1").expect("read the finding");
    assert_eq!(facade["summary"], "the limit is off by one");
    assert_eq!(facade["status"], "open");

    let out = cli(&root)
        .current_dir(&root)
        .args([
            "review", "show", "F1", "--for", "report", "--scope", "facade",
        ])
        .assert()
        .success();
    let verb: Value = serde_json::from_slice(&out.get_output().stdout).expect("show prints JSON");
    assert_eq!(facade, verb["items"][0]);
}

#[test]
fn review_finding_of_an_unknown_id_or_store_names_it() {
    let (_dir, root) = sandbox();
    stage_review(&root);

    let err = tomlctl::review_finding(&root, REVIEW_STORE, "F9").expect_err("unknown id");
    assert!(format!("{err:#}").contains("F9"), "{err:#}");
    let missing = ".claude/review/absent.toml";
    let err = tomlctl::review_finding(&root, missing, "F1").expect_err("unknown store");
    assert!(format!("{err:#}").contains("absent.toml"), "{err:#}");
}

#[test]
fn review_finding_refuses_a_store_outside_claude() {
    let (_dir, root) = sandbox();
    stage_review(&root);
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs").join("review.toml"), REVIEW).unwrap();
    let absolute = root.join(REVIEW_STORE).to_string_lossy().into_owned();

    for store in [
        "docs/review.toml",
        ".claude/../docs/review.toml",
        "../review.toml",
        absolute.as_str(),
    ] {
        assert!(
            tomlctl::review_finding(&root, store, "F1").is_err(),
            "{store} was read"
        );
    }
}

#[test]
fn one_line_folds_like_the_cli() {
    for (text, folded) in [
        (
            "Check the cache.\nThen retry.",
            "Check the cache. Then retry.",
        ),
        ("  a \r\n\t b   c\n", "a b c"),
        ("one line", "one line"),
        (" \n ", ""),
    ] {
        assert_eq!(tomlctl::one_line(text), folded, "{text:?}");
    }
}

#[test]
fn epoch_seconds_and_utc_text_round_trip() {
    for (seconds, text) in [
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (1_790_000_000, "2026-09-21T14:13:20Z"),
    ] {
        assert_eq!(tomlctl::utc_text(seconds), text);
        assert_eq!(tomlctl::epoch_seconds(text), Some(seconds), "{text}");
    }
    for (text, seconds) in [
        ("2026-09-21T14:13:20.517Z", Some(1_790_000_000)),
        ("2026-09-21T16:13:20+02:00", Some(1_790_000_000)),
        ("1969-12-31T23:59:59Z", None),
        ("1969-12-31T23:59:59.5Z", None),
        ("2026-09-21", None),
        ("", None),
    ] {
        assert_eq!(tomlctl::epoch_seconds(text), seconds, "{text:?}");
    }
}

#[test]
fn precedent_path_is_the_path_an_entry_names_or_none() {
    for (entry, path) in [
        ("extend src/a.rs::fetch, the retry loop", Some("src/a.rs")),
        ("src/a.rs, fn fetch", Some("src/a.rs")),
        ("none found: rg -n retry src", None),
        ("the retry helper", None),
    ] {
        assert_eq!(tomlctl::precedent_path(entry), path, "{entry}");
    }
}
