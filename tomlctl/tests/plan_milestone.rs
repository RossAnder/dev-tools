//! Black-box coverage for `plan milestone add`, `update` and `drop`:
//! the milestone row lands in one write, the declared id is accepted by
//! `tasks add --milestone`, and an audited store records and demands a reason.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, TASKS_SLUG, cli, parse_json_error_envelope, sandbox, seed_tasks,
};

const FIXTURE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[items]]
id = 1
ref = "seed-the-store"
title = "Seed the store"
effort = "S"
status = "pending"
milestone = ""
files = ["src/seed.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;

fn audited_fixture() -> String {
    FIXTURE.replacen(
        "schema_version = 8\n",
        "schema_version = 8\naudit = true\n",
        1,
    )
}

/// The fixture context records a plan document, which `plan open` refuses, so
/// the flow gets its empty plan store directly.
fn seed_flow(root: &Path, toml: &str) -> std::path::PathBuf {
    let store = seed_tasks(root, toml);
    fs::write(store.with_file_name("plan.toml"), "").unwrap();
    store
}

fn read_store(store: &Path) -> toml::Value {
    toml::from_str(&fs::read_to_string(store).unwrap()).unwrap()
}

fn table<'a>(doc: &'a toml::Value, key: &str) -> &'a [toml::Value] {
    doc.get(key)
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

fn text<'a>(row: &'a toml::Value, key: &str) -> &'a str {
    row.get(key)
        .and_then(toml::Value::as_str)
        .unwrap_or_else(|| panic!("no string `{key}` in {row}"))
}

fn milestone(root: &Path, op: &str, args: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args(["--error-format", "json"])
        .args(["plan", "milestone", op, "--slug", TASKS_SLUG])
        .args(args)
        .assert()
}

fn refused(root: &Path, op: &str, args: &[&str]) -> Value {
    let out = milestone(root, op, args).failure().code(1);
    parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr))
}

#[test]
fn add_writes_the_rationale_and_the_gates_in_one_milestone_row() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);

    let out = milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "the store lands",
            "--gate",
            "cargo test",
        ],
    )
    .success();
    let printed: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(printed, json!({"ok": true, "id": "A"}));

    let doc = read_store(&store);
    let milestones = table(&doc, "milestones");
    assert_eq!(milestones.len(), 1);
    assert_eq!(text(&milestones[0], "id"), "A");
    assert_eq!(text(&milestones[0], "rationale"), "the store lands");
    assert_eq!(text(&milestones[0], "elaboration"), "upfront");
    assert_eq!(milestones[0]["gates"][0].as_str(), Some("cargo test"));
}

#[test]
fn a_declared_milestone_is_accepted_as_a_task_milestone() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let add_task = |root: &Path| {
        cli(root)
            .args(["tasks", "add", "--slug", TASKS_SLUG])
            .args([
                "--title",
                "Grouped row",
                "--effort",
                "S",
                "--milestone",
                "A",
            ])
            .assert()
    };

    add_task(&root).failure();

    milestone(&root, "add", &["--id", "A", "--goal", "g"]).success();
    add_task(&root).success();

    let doc = read_store(&store);
    let grouped = table(&doc, "items")
        .iter()
        .find(|row| text(row, "title") == "Grouped row")
        .expect("the grouped row landed");
    assert_eq!(text(grouped, "milestone"), "A");
}

#[test]
fn deferring_without_a_reason_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let before = fs::read(&store).unwrap();

    let err = refused(&root, "add", &["--id", "B", "--goal", "g", "--defer"]);

    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(err["message"].as_str().unwrap().contains("--reason"));
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn a_deferred_add_records_its_reason() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);

    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "g",
            "--defer",
            "--reason",
            "depends on A",
        ],
    )
    .success();

    let doc = read_store(&store);
    let spec = &table(&doc, "milestones")[0];
    assert_eq!(text(spec, "elaboration"), "deferred");
    assert_eq!(text(spec, "defer_reason"), "depends on A");
}

#[test]
fn an_id_the_workflows_cannot_run_is_refused() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let before = fs::read(&store).unwrap();

    for (arg, id) in [
        ("--id=v1.2", "v1.2"),
        ("--id=a_b", "a_b"),
        ("--id=-a", "-a"),
        ("--id=  ", ""),
    ] {
        let err = refused(&root, "add", &[arg, "--goal", "g"]);

        assert_eq!(err["kind"], json!("validation"), "{err}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains(&format!("`{id}`")), "{message}");
        assert!(message.contains("letters, digits and `-`"), "{message}");
    }
    assert_eq!(fs::read(&store).unwrap(), before);

    milestone(&root, "add", &["--id", "cleanup-3", "--goal", "g"]).success();
}

#[test]
fn a_duplicate_id_is_refused() {
    let (_tmp, root) = sandbox();
    seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g"]).success();

    let err = refused(&root, "add", &["--id", "A", "--goal", "again"]);

    assert_eq!(err["kind"], json!("validation"), "{err}");
}

#[test]
fn update_on_an_unaudited_store_needs_no_reason_and_writes_no_change() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "old"]).success();

    milestone(&root, "update", &["--id", "A", "--goal", "new"]).success();

    let doc = read_store(&store);
    assert_eq!(text(&table(&doc, "milestones")[0], "rationale"), "new");
    assert!(table(&doc, "changes").is_empty());
}

#[test]
fn update_on_an_audited_store_demands_a_reason_and_records_the_change() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(
        &root,
        "add",
        &["--id", "A", "--goal", "old", "--reason", "scope grew"],
    )
    .success();
    let before = fs::read(&store).unwrap();

    let err = refused(&root, "update", &["--id", "A", "--goal", "new"]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);

    milestone(
        &root,
        "update",
        &["--id", "A", "--goal", "new", "--reason", "scope moved"],
    )
    .success();

    let doc = read_store(&store);
    assert_eq!(text(&table(&doc, "milestones")[0], "rationale"), "new");
    let changes = table(&doc, "changes");
    let goal = changes
        .iter()
        .find(|row| text(row, "field") == "goal")
        .expect("a goal change row");
    assert_eq!(text(goal, "ref"), "milestone:A");
    assert_eq!(text(goal, "old"), "old");
    assert_eq!(text(goal, "new"), "new");
    assert_eq!(text(goal, "actor"), "orchestrator");
    assert_eq!(text(goal, "reason"), "scope moved");
}

#[test]
fn an_update_to_the_same_value_writes_no_audit_row() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--defer",
            "--reason",
            "later",
        ],
    )
    .success();
    let rows_before = table(&read_store(&store), "changes").len();

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--defer",
            "--reason",
            "later",
        ],
    )
    .success();
    assert_eq!(table(&read_store(&store), "changes").len(), rows_before);

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--goal",
            "new",
            "--gate",
            "cargo test",
            "--reason",
            "moved",
        ],
    )
    .success();
    let doc = read_store(&store);
    let added = &table(&doc, "changes")[rows_before..];
    assert_eq!(added.len(), 1, "{doc}");
    assert_eq!(text(&added[0], "field"), "goal");
}

#[test]
fn updating_an_unknown_milestone_is_not_found() {
    let (_tmp, root) = sandbox();
    seed_flow(&root, FIXTURE);

    let err = refused(&root, "update", &["--id", "Z", "--goal", "g"]);

    assert_eq!(err["kind"], json!("not_found"), "{err}");
}

#[test]
fn both_verbs_refuse_a_flow_with_no_plan_toml_and_write_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_tasks(&root, FIXTURE);
    let before = fs::read(&store).unwrap();

    for (op, args) in [
        ("add", &["--id", "A", "--goal", "g"][..]),
        ("update", &["--id", "A", "--goal", "g"][..]),
    ] {
        let err = refused(&root, op, args);
        let message = err["message"].as_str().expect("a message");
        assert!(
            message.contains(&format!("tomlctl plan open --slug {TASKS_SLUG}")),
            "{op}: {err}"
        );
    }
    assert_eq!(fs::read(&store).unwrap(), before);
    assert!(!store.with_file_name("plan.toml").exists());
}

#[test]
fn adding_on_an_audited_store_demands_a_reason_and_records_it() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    let before = fs::read(&store).unwrap();

    for args in [
        &["--id", "A", "--goal", "g"][..],
        &["--id", "A", "--goal", "g", "--reason", "   "][..],
    ] {
        let err = refused(&root, "add", args);
        assert_eq!(err["kind"], json!("validation"), "{err}");
        assert!(
            err["message"].as_str().unwrap().contains("--reason"),
            "{err}"
        );
    }
    assert_eq!(fs::read(&store).unwrap(), before);

    milestone(
        &root,
        "add",
        &["--id", "A", "--goal", "g", "--reason", "scope grew"],
    )
    .success();
    let doc = read_store(&store);
    let row = &table(&doc, "changes")[0];
    assert_eq!(text(row, "ref"), "milestone:A");
    assert_eq!(text(row, "field"), "*");
    assert_eq!(text(row, "reason"), "scope grew");
}

#[test]
fn elaborating_a_deferred_milestone_moves_it_and_keeps_its_defer_reason() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "g",
            "--defer",
            "--reason",
            "waits on A",
        ],
    )
    .success();

    milestone(
        &root,
        "update",
        &["--id", "B", "--elaborated", "--reason", "A landed"],
    )
    .success();

    let doc = read_store(&store);
    let spec = &table(&doc, "milestones")[0];
    assert_eq!(text(spec, "elaboration"), "elaborated");
    assert_eq!(text(spec, "defer_reason"), "waits on A");
}

#[test]
fn elaborating_on_an_audited_store_writes_one_change_row() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "g",
            "--defer",
            "--reason",
            "waits on A",
        ],
    )
    .success();

    milestone(
        &root,
        "update",
        &["--id", "B", "--elaborated", "--reason", "A landed"],
    )
    .success();

    let doc = read_store(&store);
    let changes: Vec<_> = table(&doc, "changes")
        .iter()
        .filter(|row| text(row, "field") == "elaboration")
        .collect();
    assert_eq!(changes.len(), 1, "{doc}");
    assert_eq!(text(changes[0], "ref"), "milestone:B");
    assert_eq!(text(changes[0], "old"), "deferred");
    assert_eq!(text(changes[0], "new"), "elaborated");
    assert_eq!(text(changes[0], "reason"), "A landed");
}

#[test]
fn elaborating_is_refused_unless_the_milestone_is_deferred() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g"]).success();
    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "g",
            "--defer",
            "--reason",
            "waits on A",
        ],
    )
    .success();
    milestone(
        &root,
        "update",
        &["--id", "B", "--elaborated", "--reason", "A landed"],
    )
    .success();
    let before = fs::read(&store).unwrap();

    for id in ["A", "B"] {
        let err = refused(
            &root,
            "update",
            &["--id", id, "--elaborated", "--reason", "again"],
        );
        assert_eq!(err["kind"], json!("validation"), "{id}: {err}");
        assert!(
            err["message"].as_str().unwrap().contains("deferred"),
            "{err}"
        );
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

/// A deferred milestone's blank `check` passes; once elaborated it is an error.
#[test]
fn elaborating_makes_plan_check_require_each_accept_check() {
    let (_tmp, root) = sandbox();
    seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "g",
            "--defer",
            "--reason",
            "waits on A",
        ],
    )
    .success();
    cli(&root)
        .args(["tasks", "add-many", "--slug", TASKS_SLUG, "--ndjson", "-"])
        .write_stdin(
            "{\"title\":\"Later\",\"effort\":\"S\",\"milestone\":\"B\",\
             \"spec\":{\"outcome\":\"o\",\"accept\":[{\"behaviour\":\"b\"}]}}\n",
        )
        .assert()
        .success();
    let reports_blank_check = |root: &Path| {
        let out = cli(root)
            .args(["plan", "check", "--slug", TASKS_SLUG])
            .assert();
        String::from_utf8_lossy(&out.get_output().stdout).contains("plan/accept-no-check")
    };
    assert!(!reports_blank_check(&root));

    milestone(
        &root,
        "update",
        &["--id", "B", "--elaborated", "--reason", "A landed"],
    )
    .success();

    assert!(reports_blank_check(&root));
}

#[test]
fn elaborating_needs_a_reason_and_conflicts_with_deferring() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "g",
            "--defer",
            "--reason",
            "waits on A",
        ],
    )
    .success();
    let before = fs::read(&store).unwrap();

    let err = refused(&root, "update", &["--id", "B", "--elaborated"]);
    assert!(
        err["message"].as_str().unwrap().contains("--reason"),
        "{err}"
    );
    let err = refused(
        &root,
        "update",
        &["--id", "B", "--elaborated", "--defer", "--reason", "r"],
    );
    assert!(
        err["message"].as_str().unwrap().contains("--defer"),
        "{err}"
    );
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn audited_gates_are_stored_as_compact_json() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(
        &root,
        "add",
        &[
            "--id", "A", "--goal", "g", "--gate", "a", "--gate", "b", "--reason", "r",
        ],
    )
    .success();

    milestone(
        &root,
        "update",
        &[
            "--id", "A", "--gate", "c", "--gate", "d", "--reason", "moved",
        ],
    )
    .success();

    let doc = read_store(&store);
    let gates = table(&doc, "changes")
        .iter()
        .find(|row| text(row, "field") == "gates")
        .expect("a gates change row");
    assert_eq!(text(gates, "old"), "[\"a\",\"b\"]");
    assert_eq!(text(gates, "new"), "[\"c\",\"d\"]");
}

#[test]
fn clear_gate_empties_the_list_and_counts_as_a_change() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(
        &root,
        "add",
        &["--id", "A", "--goal", "g", "--gate", "a", "--reason", "r"],
    )
    .success();

    milestone(
        &root,
        "update",
        &["--id", "A", "--clear-gate", "--reason", "moved"],
    )
    .success();

    let doc = read_store(&store);
    let gates = table(&doc, "milestones")[0]
        .get("gates")
        .and_then(toml::Value::as_array);
    assert!(gates.is_none_or(Vec::is_empty), "{doc}");
    let change = table(&doc, "changes")
        .iter()
        .find(|row| text(row, "field") == "gates")
        .expect("a gates change row");
    assert_eq!(text(change, "old"), "[\"a\"]");
    assert_eq!(text(change, "new"), "[]");
}

#[test]
fn clear_gate_beside_gate_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--gate", "a"]).success();
    let before = fs::read(&store).unwrap();

    let err = refused(
        &root,
        "update",
        &["--id", "A", "--clear-gate", "--gate", "b"],
    );

    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);
}

fn gate_probes(doc: &toml::Value) -> Vec<(String, String)> {
    table(doc, "milestones")[0]
        .get("gate_probes")
        .and_then(toml::Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| {
                    (
                        text(entry, "gate").to_string(),
                        text(entry, "probe").to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn milestone_gate_probe_round_trips() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "bash scripts/link.sh",
            "--gate",
            "cargo test",
            "--gate-probe",
            "bash scripts/link.sh :: bash scripts/link.sh --dry-run :: twice",
        ],
    )
    .success();

    let doc = read_store(&store);
    assert_eq!(
        gate_probes(&doc),
        vec![(
            "bash scripts/link.sh".to_string(),
            "bash scripts/link.sh --dry-run :: twice".to_string()
        )],
        "the value splits at its first ` :: `"
    );
    let entry = &table(&doc, "milestones")[0]["gate_probes"][0];
    assert_eq!((text(entry, "verdict"), text(entry, "at")), ("", ""));

    // An update that leaves the probe list alone keeps it byte for byte.
    milestone(&root, "update", &["--id", "A", "--goal", "g2"]).success();
    assert_eq!(gate_probes(&read_store(&store)), gate_probes(&doc));

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--gate-probe",
            "cargo test :: cargo test --no-run",
        ],
    )
    .success();
    assert_eq!(
        gate_probes(&read_store(&store)),
        vec![("cargo test".to_string(), "cargo test --no-run".to_string())],
        "update replaces the whole probe list"
    );

    // A milestone with no probe writes no `gate_probes` key.
    milestone(&root, "add", &["--id", "B", "--goal", "g", "--gate", "x"]).success();
    let doc = read_store(&store);
    assert!(
        table(&doc, "milestones")[1].get("gate_probes").is_none(),
        "{doc}"
    );
}

#[test]
fn gate_probe_must_name_a_gate() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    for bad in [
        "cargo build :: cargo build --dry-run",
        "cargo test",
        "cargo test :: ",
        "cargo test :: cargo test",
    ] {
        let err = refused(
            &root,
            "add",
            &[
                "--id",
                "A",
                "--goal",
                "g",
                "--gate",
                "cargo test",
                "--gate-probe",
                bad,
            ],
        );
        assert_eq!(err["kind"], json!("validation"), "{bad}: {err}");
    }
    assert!(table(&read_store(&store), "milestones").is_empty());

    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--gate-probe",
            "cargo test :: cargo test --no-run",
        ],
    )
    .success();
    let before = fs::read(&store).unwrap();
    let err = refused(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--gate-probe",
            "cargo nextest run :: cargo nextest list",
        ],
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);

    let reports_unknown = |root: &Path| {
        let out = cli(root)
            .args(["plan", "check", "--slug", TASKS_SLUG])
            .assert();
        String::from_utf8_lossy(&out.get_output().stdout).contains("plan/gate-probe-unknown")
    };
    assert!(!reports_unknown(&root));

    // A probe naming a gate no longer the milestone's, written by hand, is reported.
    let mut doc = read_store(&store);
    doc["milestones"][0]["gates"] = toml::Value::Array(vec!["cargo nextest run".into()]);
    fs::write(&store, toml::to_string(&doc).unwrap()).unwrap();
    assert!(
        reports_unknown(&root),
        "a probe whose gate was replaced is reported"
    );
}

#[test]
fn replacing_the_gate_list_drops_the_probe_of_a_removed_gate() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--gate",
            "bash scripts/link.sh",
            "--gate-probe",
            "cargo test :: cargo test --no-run",
            "--gate-probe",
            "bash scripts/link.sh :: bash scripts/link.sh --dry-run",
        ],
    )
    .success();

    milestone(
        &root,
        "update",
        &["--id", "A", "--gate", "bash scripts/link.sh"],
    )
    .success();
    assert_eq!(
        gate_probes(&read_store(&store)),
        vec![(
            "bash scripts/link.sh".to_string(),
            "bash scripts/link.sh --dry-run".to_string()
        )],
        "the kept gate's probe stays and the removed gate's goes"
    );
    let out = cli(&root)
        .args(["plan", "check", "--slug", TASKS_SLUG])
        .assert();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).into_owned();
    assert!(!stdout.contains("plan/gate-probe-unknown"), "{stdout}");
}

fn after_of(doc: &toml::Value, index: usize) -> Vec<String> {
    table(doc, "milestones")[index]
        .get("after")
        .and_then(toml::Value::as_array)
        .map_or_else(Vec::new, |list| {
            list.iter()
                .map(|entry| entry.as_str().unwrap().to_string())
                .collect()
        })
}

fn two_milestones(root: &Path) -> std::path::PathBuf {
    let store = seed_flow(root, FIXTURE);
    milestone(root, "add", &["--id", "A", "--goal", "g"]).success();
    milestone(root, "add", &["--id", "B", "--goal", "g", "--after", "A"]).success();
    store
}

#[test]
fn add_with_after_stores_the_list() {
    let (_tmp, root) = sandbox();
    let store = two_milestones(&root);

    let doc = read_store(&store);
    assert_eq!(after_of(&doc, 1), vec!["A".to_string()]);
}

#[test]
fn after_naming_a_later_or_unknown_milestone_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = two_milestones(&root);
    let before = fs::read(&store).unwrap();

    let unknown = refused(
        &root,
        "add",
        &["--id", "C", "--goal", "g", "--after", "nope"],
    );
    assert_eq!(unknown["kind"], json!("validation"), "{unknown}");
    let later = refused(&root, "update", &["--id", "A", "--after", "B"]);
    assert_eq!(later["kind"], json!("validation"), "{later}");
    let itself = refused(&root, "update", &["--id", "A", "--after", "A"]);
    assert_eq!(itself["kind"], json!("validation"), "{itself}");

    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn update_after_replaces_and_clear_after_empties() {
    let (_tmp, root) = sandbox();
    let store = two_milestones(&root);
    milestone(&root, "add", &["--id", "C", "--goal", "g"]).success();

    milestone(
        &root,
        "update",
        &["--id", "C", "--after", "A", "--after", "B"],
    )
    .success();
    assert_eq!(
        after_of(&read_store(&store), 2),
        vec!["A".to_string(), "B".to_string()]
    );

    milestone(&root, "update", &["--id", "C", "--after", "B"]).success();
    assert_eq!(after_of(&read_store(&store), 2), vec!["B".to_string()]);

    milestone(&root, "update", &["--id", "C", "--clear-after"]).success();
    assert!(after_of(&read_store(&store), 2).is_empty());
}

fn add_task_in(root: &Path, milestone: &str) {
    cli(root)
        .args(["tasks", "add", "--slug", TASKS_SLUG])
        .args([
            "--title",
            milestone,
            "--effort",
            "S",
            "--milestone",
            milestone,
        ])
        .assert()
        .success();
}

fn ids_of(doc: &toml::Value, key: &str) -> Vec<String> {
    table(doc, key)
        .iter()
        .map(|row| text(row, "id").to_string())
        .collect()
}

#[test]
fn a_milestone_added_before_another_is_stored_ahead_and_scheduled_first() {
    let (_tmp, root) = sandbox();
    let store = two_milestones(&root);
    fs::write(store.with_file_name("plan.toml"), "schema_version = 2\n").unwrap();

    milestone(
        &root,
        "add",
        &["--id", "C", "--goal", "g", "--after", "A", "--before", "B"],
    )
    .success();
    for id in ["A", "C", "B"] {
        add_task_in(&root, id);
    }

    let doc = read_store(&store);
    assert_eq!(ids_of(&doc, "milestones"), ["A", "C", "B"]);
    assert_eq!(after_of(&doc, 1), vec!["A".to_string()]);
    assert_eq!(after_of(&doc, 2), vec!["A".to_string(), "C".to_string()]);

    let out = cli(&root)
        .args(["plan", "emit", "schedule", "--slug", TASKS_SLUG])
        .assert()
        .success();
    let schedule: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    let on_of = |id: &str| {
        schedule["milestones"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == id)
            .unwrap_or_else(|| panic!("no milestone {id} in {schedule}"))["on"]
            .clone()
    };
    assert_eq!(on_of("B"), json!(["A", "C"]), "{schedule}");
    assert_eq!(on_of("C"), json!(["A"]), "{schedule}");
}

#[test]
fn before_naming_an_unknown_or_committed_milestone_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let committed = FIXTURE
        .replacen("status = \"pending\"", "status = \"done\"", 1)
        .replacen("milestone = \"\"", "milestone = \"A\"", 1)
        .replacen("commit = \"\"", "commit = \"abc1234\"", 1)
        + "\n[[milestones]]\nid = \"A\"\nrationale = \"g\"\n";
    let store = seed_flow(&root, &committed);
    let before = fs::read(&store).unwrap();

    for target in ["nope", "A", "C"] {
        let err = refused(
            &root,
            "add",
            &["--id", "C", "--goal", "g", "--before", target],
        );
        assert_eq!(err["kind"], json!("validation"), "{target}: {err}");
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn before_on_an_audited_store_records_the_named_milestones_after_edit() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--reason", "r"]).success();

    milestone(
        &root,
        "add",
        &[
            "--id",
            "Z",
            "--goal",
            "g",
            "--before",
            "A",
            "--reason",
            "runs first",
        ],
    )
    .success();

    let doc = read_store(&store);
    assert_eq!(ids_of(&doc, "milestones"), ["Z", "A"]);
    let after_row = table(&doc, "changes")
        .iter()
        .find(|row| text(row, "ref") == "milestone:A" && text(row, "field") == "after")
        .expect("an after change for the named milestone");
    assert_eq!(text(after_row, "old"), "[]");
    assert_eq!(text(after_row, "new"), "[\"Z\"]");
    assert_eq!(text(after_row, "reason"), "runs first");
}

#[test]
fn clear_after_beside_after_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = two_milestones(&root);
    let before = fs::read(&store).unwrap();

    let err = refused(
        &root,
        "update",
        &["--id", "B", "--clear-after", "--after", "A"],
    );

    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);
}

fn names_of(doc: &toml::Value, index: usize, key: &str) -> Option<Vec<String>> {
    table(doc, "milestones")[index]
        .get(key)
        .and_then(toml::Value::as_array)
        .map(|list| {
            list.iter()
                .map(|entry| entry.as_str().unwrap().to_string())
                .collect()
        })
}

fn stamp(doc: &toml::Value) -> i64 {
    doc["schema_version"].as_integer().unwrap()
}

/// The first line of a store written at the one version a tasks store holds.
fn version_line() -> String {
    format!("schema_version = {TASKS_SCHEMA_VERSION}\n")
}

fn strings(names: &[&str]) -> Option<Vec<String>> {
    Some(names.iter().map(|name| (*name).to_string()).collect())
}

#[test]
fn milestone_ui_lists_are_set_replaced_and_cleared() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--ui-state",
            "empty-cart",
            "--ui-state",
            "full-cart",
            "--ui-control",
            "clipped-label",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION, "{doc}");
    assert_eq!(
        names_of(&doc, 0, "ui_states"),
        strings(&["empty-cart", "full-cart"])
    );
    assert_eq!(
        names_of(&doc, 0, "ui_controls"),
        strings(&["clipped-label"])
    );

    milestone(&root, "update", &["--id", "A", "--ui-state", "checkout"]).success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "ui_states"), strings(&["checkout"]));
    assert_eq!(
        names_of(&doc, 0, "ui_controls"),
        strings(&["clipped-label"]),
        "a --ui-state update leaves the control list alone"
    );

    milestone(&root, "update", &["--id", "A", "--ui-control", "0-overlap"]).success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "ui_states"), strings(&["checkout"]));
    assert_eq!(names_of(&doc, 0, "ui_controls"), strings(&["0-overlap"]));

    milestone(&root, "update", &["--id", "A", "--clear-ui"]).success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "ui_states"), None, "{doc}");
    assert_eq!(names_of(&doc, 0, "ui_controls"), None, "{doc}");
    assert_eq!(
        stamp(&doc),
        TASKS_SCHEMA_VERSION,
        "a store left with no ui list keeps the one version"
    );
}

#[test]
fn milestone_ui_refuses_a_bad_or_doubled_name_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let too_long = "a".repeat(65);
    for bad in [
        vec!["--ui-state", "Upper"],
        vec!["--ui-state=-leading-dash"],
        vec!["--ui-state", "has space"],
        vec!["--ui-state", "under_score"],
        vec!["--ui-state", ""],
        vec!["--ui-control", too_long.as_str()],
        vec!["--ui-state", "same", "--ui-state", "same"],
        vec!["--ui-control", "same", "--ui-control", "same"],
        vec!["--ui-state", "both", "--ui-control", "both"],
    ] {
        let mut args = vec!["--id", "A", "--goal", "g"];
        args.extend(bad.iter().copied());
        let err = refused(&root, "add", &args);
        assert_eq!(err["kind"], json!("validation"), "{bad:?}: {err}");
    }
    assert!(table(&read_store(&store), "milestones").is_empty());

    let longest = "a".repeat(64);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--ui-state",
            longest.as_str(),
            "--ui-control",
            "clipped",
        ],
    )
    .success();
    let before = fs::read(&store).unwrap();
    for bad in [
        vec!["--ui-state", "clipped"],
        vec!["--ui-control", longest.as_str()],
        vec!["--ui-state", "x", "--ui-state", "x"],
        vec!["--clear-ui", "--ui-state", "x"],
        vec!["--clear-ui", "--ui-control", "x"],
    ] {
        let mut args = vec!["--id", "A"];
        args.extend(bad.iter().copied());
        let err = refused(&root, "update", &args);
        assert_eq!(err["kind"], json!("validation"), "{bad:?}: {err}");
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn milestone_ui_absent_leaves_the_store_as_it_was() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--gate", "x"]).success();
    let before = fs::read_to_string(&store).unwrap();
    assert!(!before.contains("ui_"), "{before}");
    assert!(before.starts_with(&version_line()), "{before}");

    milestone(&root, "update", &["--id", "A", "--ui-state", "home"]).success();
    milestone(&root, "update", &["--id", "A", "--clear-ui"]).success();
    assert_eq!(fs::read_to_string(&store).unwrap(), before);
}

#[test]
fn milestone_ui_update_is_audited_on_an_audited_store() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--reason", "r"]).success();
    let rows_before = table(&read_store(&store), "changes").len();

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--ui-state",
            "home",
            "--ui-control",
            "broken-home",
            "--reason",
            "the visual pass",
        ],
    )
    .success();
    let doc = read_store(&store);
    let added: Vec<&str> = table(&doc, "changes")[rows_before..]
        .iter()
        .map(|row| text(row, "field"))
        .collect();
    assert_eq!(added, vec!["ui_states", "ui_controls"], "{doc}");
}

#[test]
fn add_external_gate_stores_the_command_once_and_marks_it() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--external-gate",
            "bun run deploy",
            "--gate",
            "cargo test",
            "--gate",
            "cargo install --path x",
            "--external-gate",
            "cargo install --path x",
            "--gate-probe",
            "bun run deploy :: bun run deploy --dry-run",
        ],
    )
    .success();

    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION, "{doc}");
    assert_eq!(
        names_of(&doc, 0, "gates"),
        strings(&["cargo test", "cargo install --path x", "bun run deploy"]),
        "external gates follow the --gate commands, and a command given both ways is stored once"
    );
    assert_eq!(
        names_of(&doc, 0, "external_gates"),
        strings(&["bun run deploy", "cargo install --path x"])
    );
    assert_eq!(
        gate_probes(&doc),
        vec![(
            "bun run deploy".to_string(),
            "bun run deploy --dry-run".to_string()
        )],
        "a probe may name an external gate"
    );

    milestone(&root, "add", &["--id", "B", "--goal", "g", "--gate", "x"]).success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 1, "external_gates"), None, "{doc}");
}

#[test]
fn update_external_gate_replaces_the_gates_and_the_marks_together() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "a",
            "--external-gate",
            "deploy",
            "--reason",
            "r",
        ],
    )
    .success();

    milestone(
        &root,
        "update",
        &["--id", "A", "--goal", "g2", "--reason", "x"],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "gates"), strings(&["a", "deploy"]));
    assert_eq!(
        names_of(&doc, 0, "external_gates"),
        strings(&["deploy"]),
        "an update passing neither gate flag keeps both lists"
    );

    let rows_before = table(&doc, "changes").len();
    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--gate",
            "b",
            "--external-gate",
            "install",
            "--reason",
            "moved",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "gates"), strings(&["b", "install"]));
    assert_eq!(names_of(&doc, 0, "external_gates"), strings(&["install"]));
    let marks = table(&doc, "changes")[rows_before..]
        .iter()
        .find(|row| text(row, "field") == "external_gates")
        .expect("an external_gates change row");
    assert_eq!(text(marks, "old"), "[\"deploy\"]");
    assert_eq!(text(marks, "new"), "[\"install\"]");

    milestone(
        &root,
        "update",
        &["--id", "A", "--gate", "install", "--reason", "y"],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "gates"), strings(&["install"]));
    assert_eq!(
        names_of(&doc, 0, "external_gates"),
        None,
        "--gate alone leaves no gate marked"
    );
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION, "{doc}");

    milestone(
        &root,
        "update",
        &["--id", "A", "--external-gate", "install", "--reason", "z"],
    )
    .success();
    milestone(
        &root,
        "update",
        &["--id", "A", "--clear-gate", "--reason", "w"],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(
        names_of(&doc, 0, "gates"),
        None,
        "a milestone left with no gate is written as its id and rationale: {doc}"
    );
    assert_eq!(names_of(&doc, 0, "external_gates"), None, "{doc}");
}

#[test]
fn clear_gate_beside_external_gate_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &["--id", "A", "--goal", "g", "--external-gate", "deploy"],
    )
    .success();
    let before = fs::read(&store).unwrap();

    let err = refused(
        &root,
        "update",
        &["--id", "A", "--clear-gate", "--external-gate", "install"],
    );

    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn a_lone_gate_flag_dropping_a_gate_of_the_other_kind_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--external-gate",
            "deploy",
            "--gate-probe",
            "cargo test :: cargo test --no-run",
        ],
    )
    .success();
    let before = fs::read(&store).unwrap();

    for (args, names) in [
        (["--external-gate", "install"], "--gate 'cargo test'"),
        (["--gate", "cargo nextest run"], "--external-gate 'deploy'"),
    ] {
        let mut call = vec!["--id", "A"];
        call.extend(args);
        let err = refused(&root, "update", &call);
        assert_eq!(err["kind"], json!("validation"), "{args:?}: {err}");
        assert!(
            err["message"].as_str().unwrap().contains(names),
            "the refusal names the flag to repeat: {err}"
        );
    }
    assert_eq!(fs::read(&store).unwrap(), before);

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--external-gate",
            "install",
            "--external-gate",
            "deploy",
            "--gate",
            "cargo test",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(
        names_of(&doc, 0, "gates"),
        strings(&["cargo test", "install", "deploy"])
    );
    assert_eq!(
        names_of(&doc, 0, "external_gates"),
        strings(&["install", "deploy"])
    );
    assert_eq!(
        gate_probes(&doc),
        vec![("cargo test".to_string(), "cargo test --no-run".to_string())],
        "restating every gate keeps the probes"
    );
}

/// Milestone `A` holds two gates and three rows: row 1 with an accept entry,
/// row 2 with none, and row 3, with an accept entry, outside the milestone.
const BASELINE_FIXTURE: &str = r#"schema_version = 8
last_updated = 2026-09-07

[[milestones]]
id = "A"
rationale = "g"
gates = ["cargo test", "bun run parity"]
elaboration = "upfront"
defer_reason = ""

[[specs]]
ref = "build-the-parity-tool"
outcome = "the tool compares two trees"

[[specs.accept]]
behaviour = "the base matches itself"
check = "bun run parity --base HEAD --against HEAD"
kind = "forward"
writes_build = false
run_by = "worker"

[[specs]]
ref = "outside-row"
outcome = "elsewhere"

[[specs.accept]]
behaviour = "runs"
check = "true"
kind = "forward"
writes_build = false
run_by = "worker"

[[items]]
id = 1
ref = "build-the-parity-tool"
title = "Build the parity tool"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/parity.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 2
ref = "plain-row"
title = "Plain row"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/plain.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""

[[items]]
id = 3
ref = "outside-row"
title = "Outside row"
effort = "S"
status = "pending"
milestone = ""
files = ["src/outside.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#;

fn proofs_of(doc: &toml::Value) -> Vec<&toml::Value> {
    table(doc, "milestones")[0]
        .get("baseline_proofs")
        .and_then(toml::Value::as_array)
        .map(|entries| entries.iter().collect())
        .unwrap_or_default()
}

#[test]
fn add_and_update_record_baseline_gates_and_the_ui_call() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--external-gate",
            "bun run snapshot",
            "--baseline-gate",
            "bun run snapshot",
            "--ui",
            "yes",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION, "{doc}");
    assert_eq!(
        names_of(&doc, 0, "baseline_gates"),
        strings(&["bun run snapshot"]),
        "an external gate may be a baseline gate"
    );
    assert_eq!(table(&doc, "milestones")[0]["ui"].as_bool(), Some(true));

    milestone(
        &root,
        "update",
        &["--id", "A", "--baseline-gate", "cargo test", "--ui", "no"],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(
        names_of(&doc, 0, "baseline_gates"),
        strings(&["cargo test"]),
        "update replaces the whole baseline list"
    );
    assert_eq!(table(&doc, "milestones")[0]["ui"].as_bool(), Some(false));

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--gate",
            "cargo nextest run",
            "--external-gate",
            "bun run snapshot",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(
        names_of(&doc, 0, "baseline_gates"),
        None,
        "a baseline gate replaced as a gate is dropped: {doc}"
    );
    assert_eq!(
        stamp(&doc),
        TASKS_SCHEMA_VERSION,
        "the ui call alone keeps the stamp"
    );

    let err = refused(&root, "update", &["--id", "A", "--ui", "maybe"]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
}

#[test]
fn a_baseline_gate_naming_no_gate_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let err = refused(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "cargo test",
            "--baseline-gate",
            "bun run parity",
        ],
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(
        err.to_string().contains("bun run parity"),
        "the refusal names the command: {err}"
    );
    assert!(table(&read_store(&store), "milestones").is_empty());

    milestone(
        &root,
        "add",
        &["--id", "A", "--goal", "g", "--gate", "cargo test"],
    )
    .success();
    let before = fs::read(&store).unwrap();
    let err = refused(
        &root,
        "update",
        &["--id", "A", "--baseline-gate", "bun run parity"],
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn a_baseline_proof_upserts_by_gate_and_a_null_control_stores_its_task() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, BASELINE_FIXTURE);
    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--baseline-gate",
            "cargo test",
            "--baseline-gate",
            "bun run parity",
            "--baseline-proof",
            "cargo test :: fail",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION, "{doc}");
    let proofs = proofs_of(&doc);
    assert_eq!(proofs.len(), 1, "{doc}");
    assert_eq!(text(proofs[0], "verdict"), "fail");
    assert!(proofs[0]["at"].as_datetime().is_some(), "{doc}");

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--baseline-proof",
            "cargo test :: pass",
            "--baseline-proof",
            "bun run parity :: null-control :: 1",
        ],
    )
    .success();
    let doc = read_store(&store);
    let proofs = proofs_of(&doc);
    assert_eq!(proofs.len(), 2, "a proof upserts by gate: {doc}");
    assert_eq!(
        (text(proofs[0], "gate"), text(proofs[0], "verdict")),
        ("cargo test", "pass")
    );
    assert!(proofs[0].get("task").is_none(), "{doc}");
    assert_eq!(
        (text(proofs[1], "gate"), text(proofs[1], "verdict")),
        ("bun run parity", "null-control")
    );
    assert_eq!(proofs[1]["task"].as_integer(), Some(1));
}

#[test]
fn a_bad_baseline_proof_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, BASELINE_FIXTURE);
    milestone(
        &root,
        "update",
        &["--id", "A", "--baseline-gate", "bun run parity"],
    )
    .success();
    let before = fs::read(&store).unwrap();
    for (bad, names) in [
        ("bun run parity :: maybe", "maybe"),
        ("bun run parity", "` :: `"),
        ("bun run parity :: pass :: 1", "third part"),
        ("bun run parity :: null-control", "task"),
        ("bun run parity :: null-control :: one", "one"),
        ("bun run parity :: null-control :: 2", "no accept entry"),
        (
            "bun run parity :: null-control :: 3",
            "no task of milestone",
        ),
        ("cargo test :: pass", "no baseline gate"),
    ] {
        let err = refused(&root, "update", &["--id", "A", "--baseline-proof", bad]);
        assert_eq!(err["kind"], json!("validation"), "{bad}: {err}");
        assert!(err.to_string().contains(names), "{bad}: {err}");
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn a_store_without_a_baseline_gate_keeps_its_stamp() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &["--id", "A", "--goal", "g", "--external-gate", "deploy"],
    )
    .success();
    let before = fs::read_to_string(&store).unwrap();
    assert!(before.starts_with(&version_line()), "{before}");
    assert!(
        !before.contains("baseline") && !before.contains("ui ="),
        "{before}"
    );

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--gate",
            "bun run snapshot",
            "--external-gate",
            "deploy",
            "--baseline-gate",
            "bun run snapshot",
        ],
    )
    .success();
    assert_eq!(stamp(&read_store(&store)), TASKS_SCHEMA_VERSION);
    milestone(&root, "update", &["--id", "A", "--clear-gate"]).success();
    milestone(&root, "update", &["--id", "A", "--external-gate", "deploy"]).success();
    assert_eq!(
        fs::read_to_string(&store).unwrap(),
        before,
        "a gate update dropping the baseline gate returns the store to its old stamp and bytes"
    );
}

fn gate_meta_pairs(
    doc: &toml::Value,
    index: usize,
    key: &str,
    value: &str,
) -> Vec<(String, String)> {
    table(doc, "milestones")[index]
        .get(key)
        .and_then(toml::Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .map(|entry| {
                    (
                        text(entry, "gate").to_string(),
                        text(entry, value).to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(gate, value)| ((*gate).to_string(), (*value).to_string()))
        .collect()
}

const META_ADD: [&str; 18] = [
    "--id",
    "A",
    "--goal",
    "g",
    "--gate",
    "cargo nextest run",
    "--gate",
    "bun test",
    "--gate-rerun",
    "cargo nextest run :: cargo nextest run -E {ids_regex}",
    "--gate-lock",
    "bun test :: .bun/lock",
    "--base-link",
    "node_modules",
    "--base-link",
    "packages/core/node_modules",
    "--base-copy",
    ".env",
];

#[test]
fn gate_meta_add_stores_each_flag_and_stamps_version_6() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &META_ADD).success();

    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION);
    assert_eq!(
        gate_meta_pairs(&doc, 0, "gate_reruns", "rerun"),
        pairs(&[("cargo nextest run", "cargo nextest run -E {ids_regex}")])
    );
    assert_eq!(
        gate_meta_pairs(&doc, 0, "gate_locks", "lock"),
        pairs(&[("bun test", ".bun/lock")])
    );
    assert_eq!(
        names_of(&doc, 0, "base_links"),
        strings(&["node_modules", "packages/core/node_modules"])
    );
    assert_eq!(names_of(&doc, 0, "base_copies"), strings(&[".env"]));
}

#[test]
fn gate_meta_update_replaces_each_list_and_leaves_absent_flags_alone() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &META_ADD).success();
    let before = fs::read_to_string(&store).unwrap();

    milestone(&root, "update", &["--id", "A", "--goal", "g"]).success();
    assert_eq!(fs::read_to_string(&store).unwrap(), before);

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--gate-rerun",
            "bun test :: bun test {ids}",
            "--gate-lock",
            "cargo nextest run :: target/.lock",
            "--base-link",
            "vendor",
            "--base-copy",
            ".env.local",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(
        gate_meta_pairs(&doc, 0, "gate_reruns", "rerun"),
        pairs(&[("bun test", "bun test {ids}")])
    );
    assert_eq!(
        gate_meta_pairs(&doc, 0, "gate_locks", "lock"),
        pairs(&[("cargo nextest run", "target/.lock")])
    );
    assert_eq!(names_of(&doc, 0, "base_links"), strings(&["vendor"]));
    assert_eq!(names_of(&doc, 0, "base_copies"), strings(&[".env.local"]));
}

#[test]
fn gate_meta_naming_an_unknown_gate_or_a_bad_value_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let base = ["--id", "A", "--goal", "g", "--gate", "cargo test"];
    for (flag, bad) in [
        ("--gate-rerun", "cargo build :: cargo build {ids}"),
        ("--gate-lock", "cargo build :: target/.lock"),
        ("--gate-rerun", "cargo test"),
        ("--gate-rerun", "cargo test :: "),
        ("--gate-lock", "cargo test :: ../outside.lock"),
        ("--gate-lock", "cargo test :: /abs.lock"),
        ("--base-link", "../node_modules"),
        ("--base-copy", "C:/secrets/.env"),
        ("--base-copy", ""),
    ] {
        let mut args = base.to_vec();
        args.extend([flag, bad]);
        let err = refused(&root, "add", &args);
        assert_eq!(err["kind"], json!("validation"), "{flag} {bad}: {err}");
    }
    let mut twice = base.to_vec();
    twice.extend([
        "--gate-rerun",
        "cargo test :: cargo test {ids}",
        "--gate-rerun",
        "cargo test :: cargo test -- {ids}",
    ]);
    assert_eq!(refused(&root, "add", &twice)["kind"], json!("validation"));
    assert!(table(&read_store(&store), "milestones").is_empty());

    milestone(&root, "add", &base).success();
    let before = fs::read(&store).unwrap();
    for (flag, bad) in [
        (
            "--gate-rerun",
            "cargo nextest run :: cargo nextest run {ids}",
        ),
        ("--gate-lock", "cargo nextest run :: target/.lock"),
    ] {
        let err = refused(&root, "update", &["--id", "A", flag, bad]);
        assert_eq!(err["kind"], json!("validation"), "{flag} {bad}: {err}");
        let message = err.to_string();
        assert!(
            message.contains("which is no gate of milestone `A`"),
            "{message}"
        );
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn gate_meta_an_old_row_without_the_fields_round_trips_with_its_old_stamp() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--gate", "x"]).success();
    let before = fs::read_to_string(&store).unwrap();
    assert!(before.starts_with(&version_line()), "{before}");
    assert!(
        !before.contains("gate_reruns")
            && !before.contains("gate_locks")
            && !before.contains("base_links")
            && !before.contains("base_copies"),
        "{before}"
    );

    milestone(&root, "update", &["--id", "A", "--goal", "g"]).success();
    assert_eq!(fs::read_to_string(&store).unwrap(), before);

    milestone(&root, "update", &["--id", "A", "--base-copy", ".env"]).success();
    assert_eq!(stamp(&read_store(&store)), TASKS_SCHEMA_VERSION);

    milestone(&root, "add", &["--id", "B", "--goal", "g", "--gate", "y"]).success();
    let doc = read_store(&store);
    let row = &table(&doc, "milestones")[1];
    for key in ["gate_reruns", "gate_locks", "base_links", "base_copies"] {
        assert!(row.get(key).is_none(), "{key}: {doc}");
    }
}

#[test]
fn base_overlay_and_cleanup_are_stored_at_the_one_version() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "x",
            "--base-overlay",
            "web",
            "--base-overlay",
            "tools/gen",
            "--base-cleanup",
            "rm -rf web/dist",
        ],
    )
    .success();

    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION);
    assert_eq!(
        names_of(&doc, 0, "base_overlays"),
        strings(&["web", "tools/gen"])
    );
    assert_eq!(
        text(&table(&doc, "milestones")[0], "base_cleanup"),
        "rm -rf web/dist"
    );
}

#[test]
fn base_overlay_update_replaces_the_list_and_an_empty_cleanup_clears_it() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--gate", "x"]).success();
    let before = fs::read_to_string(&store).unwrap();
    assert!(before.starts_with(&version_line()), "{before}");
    assert!(!before.contains("base_"), "{before}");

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--base-overlay",
            "web",
            "--base-cleanup",
            "make clean",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(stamp(&doc), TASKS_SCHEMA_VERSION);
    assert_eq!(names_of(&doc, 0, "base_overlays"), strings(&["web"]));
    assert_eq!(
        text(&table(&doc, "milestones")[0], "base_cleanup"),
        "make clean"
    );

    milestone(&root, "update", &["--id", "A", "--base-overlay", "site"]).success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "base_overlays"), strings(&["site"]));
    assert_eq!(
        text(&table(&doc, "milestones")[0], "base_cleanup"),
        "make clean"
    );

    milestone(&root, "update", &["--id", "A", "--base-cleanup", ""]).success();
    let doc = read_store(&store);
    assert!(
        table(&doc, "milestones")[0].get("base_cleanup").is_none(),
        "{doc}"
    );
}

#[test]
fn base_overlay_bad_path_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let base = ["--id", "A", "--goal", "g", "--gate", "x"];
    for bad in ["../web", "/abs", ""] {
        let mut args = base.to_vec();
        args.extend(["--base-overlay", bad]);
        let err = refused(&root, "add", &args);
        assert_eq!(err["kind"], json!("validation"), "{bad}: {err}");
    }
    let mut twice = base.to_vec();
    twice.extend(["--base-overlay", "web", "--base-overlay", "web"]);
    assert_eq!(refused(&root, "add", &twice)["kind"], json!("validation"));
    assert!(table(&read_store(&store), "milestones").is_empty());
}

#[test]
fn the_repository_itself_is_no_base_path() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    let base = ["--id", "A", "--goal", "g", "--gate", "x"];
    let cases = ["--base-link", "--base-copy", "--base-overlay"]
        .into_iter()
        .flat_map(|flag| [".", "./"].map(|path| (flag, path)));
    let refuses = |op: &str, args: &[&str], flag: &str, path: &str| {
        let err = refused(&root, op, &[args, &[flag, path]].concat());
        assert_eq!(err["kind"], json!("validation"), "{flag} {path}: {err}");
        let message = err.to_string();
        assert!(
            message.contains(&format!("`{flag} {path}`"))
                && message.contains("names nothing below the repository root"),
            "{message}"
        );
    };
    for (flag, path) in cases.clone() {
        refuses("add", &base, flag, path);
    }
    assert!(table(&read_store(&store), "milestones").is_empty());

    milestone(&root, "add", &base).success();
    let before = fs::read(&store).unwrap();
    for (flag, path) in cases {
        refuses("update", &["--id", "A"], flag, path);
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

fn view(root: &Path, role: &str) -> String {
    let out = cli(root)
        .args(["plan", "view", "--slug", TASKS_SLUG, "--for", role])
        .assert()
        .success();
    String::from_utf8(out.get_output().stdout.clone()).unwrap()
}

#[test]
fn serves_and_support_round_trip() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--gate", "x"]).success();
    let without = fs::read_to_string(&store).unwrap();
    assert!(without.starts_with(&version_line()), "{without}");
    milestone(&root, "update", &["--id", "A", "--goal", "g"]).success();
    assert_eq!(fs::read_to_string(&store).unwrap(), without);
    let digest: Value = serde_json::from_str(&view(&root, "digest")).unwrap();
    assert_eq!(digest.get("milestones"), None, "{digest}");

    milestone(&root, "update", &["--id", "A", "--serves", "S1, S12"]).success();
    milestone(&root, "update", &["--id", "A", "--support", "cleanup"]).success();
    milestone(
        &root,
        "add",
        &[
            "--id",
            "B",
            "--goal",
            "later",
            "--serves",
            "S3",
            "--support",
            "settle",
            "--defer",
            "--reason",
            "depends on A",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "serves"), strings(&["S1", "S12"]));
    assert_eq!(text(&table(&doc, "milestones")[0], "support"), "cleanup");
    assert_eq!(names_of(&doc, 1, "serves"), strings(&["S3"]));

    let human = view(&root, "human");
    assert!(human.contains("**Serves:** S1, S12\n"), "{human}");
    assert!(human.contains("**Support:** cleanup\n"), "{human}");
    let digest: Value = serde_json::from_str(&view(&root, "digest")).unwrap();
    assert_eq!(
        digest["milestones"],
        json!([
            { "id": "A", "serves": ["S1", "S12"], "support": "cleanup" },
            { "id": "B", "serves": ["S3"], "support": "settle" },
        ])
    );
    assert_eq!(
        digest["open_items"]["deferred_milestones"],
        json!([{ "id": "B", "reason": "depends on A", "serves": ["S3"], "support": "settle" }])
    );

    milestone(&root, "update", &["--id", "A", "--serves", ""]).success();
    let doc = read_store(&store);
    assert_eq!(names_of(&doc, 0, "serves"), None, "{doc}");
    assert_eq!(text(&table(&doc, "milestones")[0], "support"), "cleanup");
    milestone(&root, "update", &["--id", "A", "--support", ""]).success();
    let doc = read_store(&store);
    assert!(
        table(&doc, "milestones")[0].get("support").is_none(),
        "{doc}"
    );
}

#[test]
fn serves_refuses_a_malformed_or_doubled_id_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    milestone(&root, "add", &["--id", "A", "--goal", "g"]).success();
    let before = fs::read(&store).unwrap();
    for bad in ["1", "S", "s1", "S1a", "S1,,S2", "S1,S1", "S-1"] {
        let update = refused(&root, "update", &["--id", "A", "--serves", bad]);
        assert_eq!(update["kind"], json!("validation"), "{bad}: {update}");
        let add = refused(&root, "add", &["--id", "B", "--goal", "g", "--serves", bad]);
        assert_eq!(add["kind"], json!("validation"), "{bad}: {add}");
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn serves_and_support_changes_are_audited_on_an_audited_store() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &audited_fixture());
    milestone(&root, "add", &["--id", "A", "--goal", "g", "--reason", "r"]).success();
    let rows_before = table(&read_store(&store), "changes").len();

    milestone(
        &root,
        "update",
        &[
            "--id",
            "A",
            "--serves",
            "S2",
            "--support",
            "apply",
            "--reason",
            "the brief is numbered",
        ],
    )
    .success();
    let doc = read_store(&store);
    let added: Vec<(&str, &str)> = table(&doc, "changes")[rows_before..]
        .iter()
        .map(|row| (text(row, "field"), text(row, "new")))
        .collect();
    assert_eq!(added, [("serves", r#"["S2"]"#), ("support", "apply")]);
}

/// Stages `rel` so `git ls-files` lists it, or returns false when git is absent.
fn track(root: &Path, rel: &str) -> bool {
    if !common::git_available() {
        eprintln!("skipping: no git found");
        return false;
    }
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{}\n").unwrap();
    let out = common::git_command(root)
        .args(["add", "--", rel])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    true
}

#[test]
fn base_link_tracked_path_is_refused_naming_base_overlay() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    if !track(&root, "web/package.json") {
        return;
    }
    fs::create_dir_all(root.join("node_modules")).unwrap();

    let err = refused(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "x",
            "--base-link",
            "node_modules",
            "--base-link",
            "web",
        ],
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err.to_string();
    assert!(
        message.contains("--base-link web") && message.contains("--base-overlay web"),
        "{message}"
    );
    assert!(table(&read_store(&store), "milestones").is_empty());

    milestone(&root, "add", &["--id", "A", "--goal", "g", "--gate", "x"]).success();
    let before = fs::read(&store).unwrap();
    let err = refused(&root, "update", &["--id", "A", "--base-link", "web"]);
    assert!(err.to_string().contains("--base-overlay web"), "{err}");
    assert_eq!(fs::read(&store).unwrap(), before);
}

#[test]
fn a_base_link_over_tracked_files_is_refused_under_an_exported_index() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    if !track(&root, "web/package.json") {
        return;
    }

    let out = cli(&root)
        .env("GIT_INDEX_FILE", root.join("no-such-index"))
        .args(["--error-format", "json"])
        .args(["plan", "milestone", "add", "--slug", TASKS_SLUG])
        .args(["--id", "A", "--goal", "g", "--gate", "x"])
        .args(["--base-link", "web"])
        .assert()
        .failure()
        .code(1);
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(err.to_string().contains("--base-overlay web"), "{err}");
    assert!(table(&read_store(&store), "milestones").is_empty());
}

#[test]
fn base_link_tracked_check_passes_an_untracked_folder() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, FIXTURE);
    if !track(&root, "web/package.json") {
        return;
    }
    fs::create_dir_all(root.join("web/node_modules")).unwrap();
    fs::write(root.join("web/node_modules/x.js"), "").unwrap();

    milestone(
        &root,
        "add",
        &[
            "--id",
            "A",
            "--goal",
            "g",
            "--gate",
            "x",
            "--base-link",
            "web/node_modules",
            "--base-overlay",
            "web",
        ],
    )
    .success();
    let doc = read_store(&store);
    assert_eq!(
        names_of(&doc, 0, "base_links"),
        strings(&["web/node_modules"])
    );
    assert_eq!(names_of(&doc, 0, "base_overlays"), strings(&["web"]));
}

/// A committed, B deferred with row 2 and any `rows` adds, C waiting on B by its
/// `after` alone, in an audited store.
fn droppable(rows: &str) -> String {
    format!(
        r#"schema_version = 8
last_updated = 2026-09-07
audit = true

[[backlog_links]]
ref = "t2"
closes = ["B-7"]
refs = ["B-8"]

[[milestones]]
id = "A"
rationale = "first"

[[milestones]]
id = "B"
rationale = "second"
gates = []
elaboration = "deferred"
defer_reason = "waits on what A shows"

[[milestones]]
id = "C"
rationale = "third"
gates = []
after = ["B"]
{}{}{}{rows}"#,
        extra_row(1, "A", "status = \"done\"\ncommit = \"abc1234\""),
        extra_row(2, "B", "status = \"pending\"\nneeds = [1]"),
        extra_row(4, "C", "status = \"pending\""),
    )
}

/// A row of `milestone` with `rest` as its further keys.
fn extra_row(id: u32, milestone: &str, rest: &str) -> String {
    format!(
        "\n[[items]]\nid = {id}\nref = \"t{id}\"\ntitle = \"T{id}\"\neffort = \"S\"\n\
         milestone = \"{milestone}\"\nfiles = [\"src/t{id}.rs\"]\n{rest}\n"
    )
}

fn schedule_of(root: &Path) -> Value {
    let out = cli(root)
        .args(["plan", "emit", "schedule", "--slug", TASKS_SLUG])
        .assert()
        .success();
    serde_json::from_slice(&out.get_output().stdout).unwrap()
}

#[test]
fn drop_frees_what_waited_on_it_and_lets_the_flow_close() {
    let (_tmp, root) = sandbox();
    let parked = extra_row(3, "B", "status = \"parked\"\nneeds = [2]");
    let store = seed_flow(&root, &droppable(&parked));
    fs::write(
        store.with_file_name("plan.toml"),
        "schema_version = 8\n\n[[decision]]\nid = \"D1\"\ndecision = \"Split it.\"\n\
         provenance = \"agent-assumed\"\ndoor = \"two-way\"\nbinds = [\"2\", \"4\"]\n",
    )
    .unwrap();
    assert_eq!(schedule_of(&root)["pick"], json!(""));

    let out = milestone(
        &root,
        "drop",
        &["--id", "B", "--reason", "the goal no longer needs it"],
    )
    .success();
    let printed: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(
        printed,
        json!({
            "ok": true,
            "id": "B",
            "dropped_rows": [2, 3],
            "dropped_files": ["src/t2.rs", "src/t3.rs"],
            "backlog": ["B-7"],
            "reopened": [],
            "plan_refs": [{"task": 2, "kind": "decision", "id": "D1", "field": "binds"}],
            "warnings": [],
        })
    );
    assert!(!common::store_path(&root).exists(), "a backlog was created");

    let doc = read_store(&store);
    assert_eq!(ids_of(&doc, "milestones"), ["A", "B", "C"]);
    let dropped = &table(&doc, "milestones")[1];
    assert_eq!(text(dropped, "rationale"), "second");
    assert_eq!(text(dropped, "elaboration"), "dropped");
    assert_eq!(text(dropped, "defer_reason"), "waits on what A shows");
    assert_eq!(text(dropped, "drop_reason"), "the goal no longer needs it");
    let refs: Vec<&str> = table(&doc, "items")
        .iter()
        .map(|row| text(row, "ref"))
        .collect();
    assert_eq!(refs, ["t1", "t4"]);
    let trail: Vec<(&str, &str)> = table(&doc, "changes")
        .iter()
        .map(|row| (text(row, "ref"), text(row, "field")))
        .collect();
    assert_eq!(
        trail,
        [
            ("t2", "*"),
            ("t2", "milestone"),
            ("t3", "*"),
            ("t3", "milestone"),
            ("milestone:B", "elaboration"),
            ("milestone:B", "drop_reason"),
            ("milestone:B", "dropped_rows"),
            ("milestone:B", "dropped_files"),
            ("milestone:C", "after"),
        ]
    );

    let schedule = schedule_of(&root);
    assert_eq!(schedule["pick"], json!("C"), "{schedule}");
    assert_eq!(schedule["milestones"][1]["state"], json!("dropped"));

    let committed = fs::read_to_string(&store)
        .unwrap()
        .replace("status = \"pending\"", "status = \"done\"")
        .replace("commit = \"\"", "commit = \"abc1234\"");
    fs::write(&store, committed).unwrap();
    cli(&root)
        .args(["plan", "close", "--slug", TASKS_SLUG])
        .assert()
        .success();
}

#[test]
fn drop_keeps_what_waited_on_it_behind_its_unfinished_upstream() {
    let unfinished = droppable("").replace(
        "status = \"done\"\ncommit = \"abc1234\"",
        "status = \"parked\"",
    );
    let by_after = unfinished.replace("\nneeds = [1]", "").replace(
        "elaboration = \"deferred\"",
        "elaboration = \"deferred\"\nafter = [\"A\"]",
    );
    for fixture in [unfinished, by_after] {
        let (_tmp, root) = sandbox();
        let store = seed_flow(&root, &fixture);
        milestone(&root, "drop", &["--id", "B", "--reason", "not wanted"]).success();

        let doc = read_store(&store);
        assert_eq!(names_of(&doc, 2, "after"), strings(&["B", "A"]));
        let moved = table(&doc, "changes").last().unwrap();
        assert_eq!(text(moved, "ref"), "milestone:C");
        assert_eq!(text(moved, "old"), r#"["B"]"#);
        assert_eq!(text(moved, "new"), r#"["B","A"]"#);
        assert_eq!(text(moved, "reason"), "not wanted");

        let schedule = schedule_of(&root);
        assert_eq!(schedule["pick"], json!(""), "{schedule}");
        assert_eq!(schedule["milestones"][2]["state"], json!("waiting"));
        assert_eq!(schedule["milestones"][2]["on"], json!(["A"]));
    }
}

#[test]
fn drop_removes_a_deferred_row() {
    let (_tmp, root) = sandbox();
    seed_flow(
        &root,
        &droppable(&extra_row(3, "B", "status = \"deferred\"")),
    );
    let out = milestone(&root, "drop", &["--id", "B", "--reason", "r"]).success();
    let printed: Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(printed["dropped_rows"], json!([2, 3]));
}

/// A backlog holding each `(id, flow)` as an item promoted to that flow.
fn seed_claims(root: &Path, claims: &[(&str, &str)]) -> std::path::PathBuf {
    let mut backlog = "schema_version = 2\nlast_updated = 2026-08-01\n".to_string();
    for (id, flow) in claims {
        backlog.push_str(&format!(
            "\n[[backlog]]\nid = \"{id}\"\nkind = \"defect\"\nsummary = \"{id}\"\narea = \"\"\n\
             status = \"promoted\"\ncreated = 2026-08-01\nlast_seen = 2026-08-01\n\
             seen_count = 1\npromoted = 2026-08-02\npromoted_to = \"{flow}\"\n"
        ));
    }
    let path = common::store_path(root);
    fs::write(&path, backlog).unwrap();
    path
}

/// [`droppable`] with row 2 closing `closes` and row 4, which stays, closing `kept`.
fn droppable_closing(closes: &[&str], kept: &[&str]) -> String {
    droppable("").replace(
        "closes = [\"B-7\"]\nrefs = [\"B-8\"]\n",
        &format!("closes = {closes:?}\n\n[[backlog_links]]\nref = \"t4\"\ncloses = {kept:?}\n"),
    )
}

fn drop_b(root: &Path) -> Value {
    let out = milestone(root, "drop", &["--id", "B", "--reason", "not wanted"]).success();
    serde_json::from_slice(&out.get_output().stdout).unwrap()
}

#[test]
fn a_dropped_milestone_hands_back_the_items_its_rows_claimed() {
    let (_tmp, root) = sandbox();
    seed_flow(
        &root,
        &droppable_closing(&["B-00000001", "B-00000002"], &["B-00000003"]),
    );
    let backlog = seed_claims(
        &root,
        &[
            ("B-00000001", TASKS_SLUG),
            ("B-00000002", "another-flow"),
            ("B-00000003", TASKS_SLUG),
        ],
    );

    let printed = drop_b(&root);
    assert_eq!(printed["backlog"], json!(["B-00000001", "B-00000002"]));
    assert_eq!(printed["reopened"], json!(["B-00000001"]));
    assert_eq!(printed["warnings"], json!([]));

    let doc = read_store(&backlog);
    let rows = table(&doc, "backlog");
    assert_eq!(text(&rows[0], "status"), "open");
    assert_eq!(text(&rows[0], "reopen_rationale"), "not wanted");
    assert!(rows[0].get("promoted_to").is_none(), "{doc}");
    assert_eq!(text(&rows[1], "status"), "promoted");
    assert_eq!(text(&rows[1], "promoted_to"), "another-flow");
    assert_eq!(text(&rows[2], "status"), "promoted");
}

#[test]
fn an_item_another_row_still_closes_stays_claimed() {
    let (_tmp, root) = sandbox();
    seed_flow(&root, &droppable_closing(&["B-00000001"], &["B-00000001"]));
    let backlog = seed_claims(&root, &[("B-00000001", TASKS_SLUG)]);
    let before = fs::read(&backlog).unwrap();

    let printed = drop_b(&root);
    assert_eq!(printed["backlog"], json!(["B-00000001"]));
    assert_eq!(printed["reopened"], json!([]));
    assert_eq!(printed["warnings"], json!([]));
    assert_eq!(fs::read(&backlog).unwrap(), before);
}

#[test]
fn a_backlog_that_cannot_be_written_leaves_a_warning() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &droppable_closing(&["B-00000001"], &[]));
    let backlog = common::store_path(&root);
    fs::write(&backlog, "[[backlog]\n").unwrap();

    let printed = drop_b(&root);
    assert_eq!(printed["dropped_rows"], json!([2]));
    assert_eq!(printed["reopened"], json!([]));
    let warnings = printed["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 1, "{printed}");
    assert_eq!(warnings[0]["kind"], json!("backlog"));
    assert_eq!(warnings[0]["ids"], json!(["B-00000001"]));
    assert!(!warnings[0]["reason"].as_str().unwrap().is_empty());

    let doc = read_store(&store);
    assert_eq!(
        text(&table(&doc, "milestones")[1], "elaboration"),
        "dropped"
    );
    assert_eq!(fs::read_to_string(&backlog).unwrap(), "[[backlog]\n");
}

#[test]
fn drop_refuses_started_or_needed_work_by_name() {
    let held = "status = \"pending\"\nagent = \"plan-worker-lite\"";
    let premise = "\n[[specs]]\nref = \"t4\"\noutcome = \"o\"\n\
                   premises = [{ claim = \"c\", check = \"true\", at = \"after:2\" }]\n";
    let cases = [
        (extra_row(3, "B", "status = \"in-progress\""), "task 3"),
        (extra_row(3, "B", "status = \"failed\""), "task 3"),
        (extra_row(3, "B", "status = \"done\""), "task 3"),
        (extra_row(3, "B", held), "held by `plan-worker-lite`"),
        (
            extra_row(3, "B", "status = \"pending\"\ncommit = \"abc1234\""),
            "task 3",
        ),
        (
            extra_row(5, "C", "status = \"pending\"\nneeds = [2]"),
            "task 5 (`t5`, milestone `C`) needs task 2",
        ),
        (
            extra_row(5, "C", "status = \"pending\"\ncoupling = [2]"),
            "task 5 (`t5`, milestone `C`) needs task 2",
        ),
        (
            premise.to_string(),
            "task 4 (`t4`, milestone `C`) has a premise after task 2",
        ),
    ];
    for (extra, named) in cases {
        let (_tmp, root) = sandbox();
        let store = seed_flow(&root, &droppable(&extra));
        let before = fs::read(&store).unwrap();
        let err = refused(&root, "drop", &["--id", "B", "--reason", "r"]);
        assert_eq!(err["kind"], json!("validation"), "{err}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains(named), "`{named}` not in {message}");
        assert_eq!(fs::read(&store).unwrap(), before);
    }
}

#[test]
fn a_dropped_milestone_is_final() {
    let (_tmp, root) = sandbox();
    let store = seed_flow(&root, &droppable(""));
    let blank = refused(&root, "drop", &["--id", "B", "--reason", " "]);
    assert_eq!(blank["kind"], json!("validation"), "{blank}");
    let unknown = refused(&root, "drop", &["--id", "Z", "--reason", "r"]);
    assert_eq!(unknown["kind"], json!("not_found"), "{unknown}");

    milestone(&root, "drop", &["--id", "B", "--reason", "not wanted"]).success();
    let before = fs::read(&store).unwrap();
    let attempts: [(&str, &[&str]); 5] = [
        ("drop", &["--id", "B", "--reason", "r"]),
        ("update", &["--id", "B", "--defer", "--reason", "r"]),
        ("update", &["--id", "B", "--goal", "g", "--reason", "r"]),
        ("add", &["--id", "B", "--goal", "g", "--reason", "r"]),
        (
            "add",
            &["--id", "D", "--goal", "g", "--before", "B", "--reason", "r"],
        ),
    ];
    for (op, args) in attempts {
        let err = refused(&root, op, args);
        assert_eq!(err["kind"], json!("validation"), "{op} {args:?}: {err}");
    }
    assert_eq!(fs::read(&store).unwrap(), before);
}
