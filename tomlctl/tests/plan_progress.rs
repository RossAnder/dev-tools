//! `plan progress` and `plan drain` over flows seeded on disk: the feed a
//! status write, a run's close and a drain request rewrite, and the gate run
//! it reads from the newest `list.toml` header.

use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

use crate::common;
use common::{
    TASKS_SCHEMA_VERSION, cli, implement_runs_dir, stage_tasks_flow, stamp_layout, stdout_json,
};

const SLUG: &str = "plan-progress";
const MILESTONE: &str = "A";
const STARTED: &str = "2026-11-06T10:00:00Z";

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Flow {
    /// Rows 1 and 2 in milestone A, row 3 in B, and an open run of A.
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().canonicalize().expect("canonical root");
        fs::create_dir_all(root.join(".claude")).expect(".claude");
        stamp_layout(&root);
        let flow = Self { _dir: dir, root };
        let tasks = json!({
            "schema_version": TASKS_SCHEMA_VERSION,
            "milestones": [
                { "id": "A", "rationale": "first", "gates": [] },
                { "id": "B", "rationale": "second", "gates": [] },
            ],
            "items": [row(1, "A"), row(2, "A"), row(3, "B")],
            "specs": [spec(1, "lite"), spec(2, "deep"), spec(3, "lite")],
        });
        stage_tasks_flow(
            &flow.root,
            SLUG,
            "docs/flows/plan-progress/brief.md",
            Some(&toml::to_string(&tasks).expect("the tasks fixture serialises")),
        );
        flow.plan(json!([{
            "step": "implement:A",
            "run_id": "wf-1",
            "session": "s-1",
            "started": STARTED,
        }]));
        flow
    }

    fn plan(&self, runs: Value) {
        let doc = json!({
            "schema_version": 8,
            "approval": [{
                "commit": "abc",
                "at": "2026-11-05T12:00:00Z",
                "by": "user",
                "review": "ran",
            }],
            "run": runs,
        });
        fs::write(
            self.flow_dir().join("plan.toml"),
            toml::to_string(&doc).expect("the plan fixture serialises"),
        )
        .expect("plan.toml");
    }

    fn flow_dir(&self) -> PathBuf {
        common::flow_dir(&self.root, SLUG)
    }

    fn runs(&self) -> PathBuf {
        implement_runs_dir(&self.root, SLUG)
    }

    fn ok(&self, args: &[&str]) -> Value {
        stdout_json(&cli(&self.root).args(args).assert().success())
    }

    fn set_status(&self, id: &str, status: &str) {
        cli(&self.root)
            .args(["tasks", "update", id, "--slug", SLUG, "--status", status])
            .args(["--agent", "plan-worker-deep"])
            .assert()
            .success();
    }

    fn feed(&self) -> Value {
        let text = fs::read_to_string(self.runs().join("progress.json")).expect("progress.json");
        serde_json::from_str(&text).expect("progress.json is JSON")
    }

    fn progress(&self) -> Value {
        self.ok(&["plan", "progress", "--slug", SLUG])
    }

    fn gate_dir(&self, name: &str, header: Option<(&str, u32, &str)>) {
        let dir = self.runs().join(name);
        fs::create_dir_all(&dir).unwrap();
        let mut text = String::new();
        if let Some((milestone, round, scope)) = header {
            text.push_str(&format!(
                "milestone = \"{milestone}\"\nround = {round}\nscope = \"{scope}\"\n"
            ));
        }
        text.push_str("keep_going = true\ntransient = []\ncommand = []\n");
        fs::write(dir.join("list.toml"), text).unwrap();
    }
}

fn row(id: u32, milestone: &str) -> Value {
    json!({
        "id": id,
        "ref": format!("row-{id}"),
        "title": format!("Row {id}"),
        "effort": "S",
        "status": "pending",
        "milestone": milestone,
        "files": [format!("src/r{id}.rs")],
    })
}

fn spec(id: u32, executor: &str) -> Value {
    json!({ "ref": format!("row-{id}"), "outcome": "it holds", "executor": executor })
}

fn without_clock(mut feed: Value) -> Value {
    feed.as_object_mut().unwrap().remove("updated_at");
    feed
}

#[test]
fn a_status_write_refreshes_the_feed_and_the_verb_prints_the_same_object() {
    let flow = Flow::new();
    flow.set_status("1", "in-progress");

    let feed = flow.feed();
    assert_eq!(feed["schema"], json!(1), "{feed}");
    assert_eq!(feed["kind"], json!("milestone"), "{feed}");
    assert_eq!(feed["state"], json!("running"), "{feed}");
    assert_eq!(feed["pid"], Value::Null, "{feed}");
    assert_eq!(feed["slug"], json!(SLUG), "{feed}");
    assert_eq!(feed["milestone"], json!(MILESTONE), "{feed}");
    assert_eq!(feed["run_id"], json!("wf-1"), "{feed}");
    assert_eq!(feed["started_at"], json!(STARTED), "{feed}");
    assert!(feed["updated_at"].as_str().is_some(), "{feed}");
    assert_eq!(feed["drain"], Value::Null, "{feed}");
    assert_eq!(feed["gate"], Value::Null, "{feed}");
    assert_eq!(
        feed["counts"],
        json!({
            "pending": 1, "in_progress": 1, "done": 0,
            "failed": 0, "deferred": 0, "parked": 0,
        }),
        "{feed}"
    );
    assert_eq!(
        feed["tasks"],
        json!([
            {
                "id": 1, "title": "Row 1", "status": "in-progress",
                "agent": "plan-worker-deep", "executor": "lite",
            },
            { "id": 2, "title": "Row 2", "status": "pending", "agent": "", "executor": "deep" },
        ]),
        "{feed}"
    );

    let printed = flow.progress();
    assert_eq!(
        without_clock(printed.clone()),
        without_clock(feed),
        "{printed}"
    );
    assert_eq!(flow.feed(), printed);
}

#[test]
fn a_drain_request_appears_in_the_feed_until_it_is_cleared() {
    let flow = Flow::new();
    let asked = flow.ok(&["plan", "drain", "--slug", SLUG, "--request", "--by", "user"]);
    assert_eq!(asked["requested"], json!(true), "{asked}");
    assert_eq!(asked["by"], json!("user"), "{asked}");
    assert!(flow.runs().join("drain.json").is_file());

    let feed = flow.feed();
    assert_eq!(feed["state"], json!("draining"), "{feed}");
    assert_eq!(feed["drain"]["requested"], json!(true), "{feed}");
    assert_eq!(feed["drain"]["by"], json!("user"), "{feed}");
    assert_eq!(feed["drain"]["at"], asked["requested_at"], "{feed}");

    let read = flow.ok(&["plan", "drain", "--slug", SLUG]);
    assert_eq!(read, asked);

    let cleared = flow.ok(&["plan", "drain", "--slug", SLUG, "--clear"]);
    assert_eq!(cleared["requested"], json!(false), "{cleared}");
    assert!(!flow.runs().join("drain.json").exists());
    let feed = flow.feed();
    assert_eq!(feed["state"], json!("running"), "{feed}");
    assert_eq!(feed["drain"], Value::Null, "{feed}");
}

#[test]
fn a_drain_request_names_the_orchestrator_by_default() {
    let flow = Flow::new();
    let asked = flow.ok(&["plan", "drain", "--slug", SLUG, "--request"]);
    assert_eq!(asked["by"], json!("orchestrator"), "{asked}");
}

#[test]
fn by_without_request_is_refused() {
    let flow = Flow::new();
    cli(&flow.root)
        .args(["plan", "drain", "--slug", SLUG, "--by", "user"])
        .assert()
        .failure();
}

#[test]
fn closing_the_run_with_every_row_done_reads_done_and_otherwise_stopped() {
    let flow = Flow::new();
    flow.set_status("1", "done");
    flow.ok(&[
        "plan",
        "run",
        "finish",
        "--slug",
        SLUG,
        "--step",
        "implement:A",
        "--outcome",
        "stopped",
    ]);
    let feed = flow.feed();
    assert_eq!(feed["state"], json!("stopped"), "{feed}");
    assert_eq!(feed["run_id"], Value::Null, "{feed}");
    assert_eq!(feed["started_at"], json!(STARTED), "{feed}");

    flow.set_status("2", "done");
    assert_eq!(flow.feed()["state"], json!("done"));
}

#[test]
fn the_gate_is_the_newest_headed_list_of_the_milestone() {
    let flow = Flow::new();
    flow.gate_dir("gate-A-0-1", Some((MILESTONE, 0, "full")));
    flow.gate_dir("gate-A-1-1", Some((MILESTONE, 1, "narrow")));
    flow.gate_dir("gate-A-1-base-1", Some((MILESTONE, 1, "narrow")));
    flow.gate_dir("gate-A-2-1", None);
    flow.gate_dir("gate-B-9-1", Some(("B", 9, "full")));
    fs::create_dir_all(flow.runs().join("checks").join("gate-A-9-9")).unwrap();

    let gate = &flow.progress()["gate"];
    assert_eq!(gate["round"], json!(1), "{gate}");
    assert_eq!(gate["scope"], json!("narrow"), "{gate}");
    assert!(
        gate["run_dir"]
            .as_str()
            .is_some_and(|dir| dir.ends_with("/gate-A-1-1")),
        "{gate}"
    );
}
