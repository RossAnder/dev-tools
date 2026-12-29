//! `review schedule` against a sandbox seeded by hand: a flow (a task
//! store beside a `plan.toml`) and a flow-less review store. Selected
//! findings become fix task rows linked through `[[finding_links]]`, and the
//! findings move to `scheduled`.

use crate::common;

use std::fs;
use std::path::PathBuf;

use common::{TASKS_SLUG, cli, sandbox, stage_tasks_flow, stdout_json, write_tasks_store};
use serde_json::Value as JsonValue;
use toml::Value;

const SCOPE: &str = "t";
const REVIEW_STORE: &str = ".claude/review/t.toml";

const HEADER: &str = r#"schema_version = 3

[[runs]]
id = "U1"
command = "review"
family = "code"
depth = "standard"
started = "2026-10-01T10:00:00Z"

[[cells]]
id = "C1"
run = "U1"
wave = 1
slice = ["src/**"]
concerns = ["correctness", "dry"]
agent = "review-finder"
reason = "proposed"
status = "covered"
sealed = true
note = "done"
"#;

fn tasks_fixture(audit: bool) -> String {
    let audit = if audit { "audit = true\n" } else { "" };
    format!(
        r#"schema_version = {version}
last_updated = 2026-09-07
{audit}
[[milestones]]
id = "A"
rationale = "the fixes"

[[items]]
id = 1
ref = "seed-the-store"
title = "Seed the store"
effort = "S"
status = "done"
milestone = "A"
files = ["src/seed.rs"]
needs = []
coupling = []
action = ""
detail = ""
agent = ""
commit = ""
"#,
        version = common::TASKS_SCHEMA_VERSION,
    )
}

struct Defect<'a> {
    id: &'a str,
    file: &'a str,
    symbol: &'a str,
    effort: &'a str,
    /// TOML lines naming what blocks the fix; empty for a fixable defect.
    blocked: &'a str,
    depends_on: &'a [&'a str],
}

fn defect(d: Defect<'_>) -> String {
    let deps: Vec<String> = d.depends_on.iter().map(|id| format!("{id:?}")).collect();
    format!(
        r#"
[[findings]]
id = "{id}"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "{file}"
line = 1
symbol = "{symbol}"
summary = "{symbol} is off by one"
severity = "major"
failure_scenario = "a two-row input returns one row"
fix = "count from zero"
{blocked}effort = "{effort}"
depends_on = [{deps}]
status = "open"
"#,
        id = d.id,
        file = d.file,
        symbol = d.symbol,
        effort = d.effort,
        blocked = d.blocked,
        deps = deps.join(", "),
    )
}

fn bug(id: &str, file: &str, symbol: &str) -> String {
    defect(Defect {
        id,
        file,
        symbol,
        effort: "small",
        blocked: "",
        depends_on: &[],
    })
}

fn cleanup(id: &str, file: &str, direction: &str, old: &str) -> String {
    format!(
        r#"
[[findings]]
id = "{id}"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "cleanup"
lens = "dry"
route = "checker"
file = "{file}"
line = 2
summary = "tidy the fast flag"
edit = "drop the fast flag"
direction = "{direction}"
old = {old:?}
effort = "trivial"
status = "open"
"#
    )
}

const ADVISORY: &str = r#"
[[findings]]
id = "F9"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "advisory"
lens = "correctness"
route = "none"
file = "src/a.rs"
summary = "consider a newtype"
status = "open"
"#;

struct Repo {
    _dir: tempfile::TempDir,
    _catalogue: Option<tempfile::TempDir>,
    root: PathBuf,
    tasks: PathBuf,
}

/// The `[routing]` table of the catalogue a run records.
const ROUTING: &str = "[routing]\nexecutable = [\"src/**/*.rs\", \"lib/**/*.rs\"]\n\
    tests = [\"tests/**\"]\nlockfiles = [\"Cargo.lock\"]\n";

impl Repo {
    fn new(findings: &[String]) -> Self {
        Self::with(findings, false, true)
    }

    /// A repo whose run records a built-in catalogue carrying [`ROUTING`].
    fn with_catalogue(findings: &[String]) -> Self {
        let catalogue = tempfile::tempdir().unwrap();
        let builtin = catalogue.path().join(tomlctl::layout::LENS_SKILL_DIR);
        fs::create_dir_all(builtin.join("lenses")).unwrap();
        fs::write(builtin.join("vocabulary.toml"), ROUTING).unwrap();
        let builtin = builtin.to_string_lossy().replace('\\', "/");
        let mut repo = Self::with(findings, false, true);
        let store = repo.root.join(REVIEW_STORE);
        let text = fs::read_to_string(&store).unwrap().replacen(
            "started = \"2026-10-01T10:00:00Z\"\n",
            &format!(
                "started = \"2026-10-01T10:00:00Z\"\ncatalogue = {{ builtin = \"{builtin}\" }}\n"
            ),
            1,
        );
        fs::write(store, text).unwrap();
        repo._catalogue = Some(catalogue);
        repo
    }

    fn with(findings: &[String], audit: bool, plan_store: bool) -> Self {
        let (dir, root) = sandbox();
        let tasks = stage_tasks_flow(
            &root,
            TASKS_SLUG,
            &format!("docs/plans/{TASKS_SLUG}.md"),
            Some(&tasks_fixture(audit)),
        );
        if plan_store {
            fs::write(tasks.parent().unwrap().join("plan.toml"), "").unwrap();
        }
        let store = root.join(REVIEW_STORE);
        fs::create_dir_all(store.parent().unwrap()).unwrap();
        fs::write(store, format!("{HEADER}{}", findings.concat())).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        for (file, symbol) in [
            ("src/a.rs", "alpha"),
            ("src/b.rs", "beta"),
            ("src/c.rs", "gamma"),
        ] {
            fs::write(
                root.join(file),
                format!("pub fn {symbol}() {{}}\nlet fast = \"--fast\";\n"),
            )
            .unwrap();
        }
        Self {
            _dir: dir,
            _catalogue: None,
            root,
            tasks,
        }
    }

    fn command(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        cli(&self.root)
            .args(["--error-format", "json", "review", "schedule"])
            .args(args)
            .args(["--scope", SCOPE, "--flow", TASKS_SLUG, "--milestone", "A"])
            .assert()
    }

    fn schedule(&self, args: &[&str]) -> JsonValue {
        stdout_json(&self.command(args).success())
    }

    fn tasks_doc(&self) -> Value {
        toml::from_str(&fs::read_to_string(&self.tasks).unwrap()).unwrap()
    }

    fn review_doc(&self) -> Value {
        toml::from_str(&fs::read_to_string(self.root.join(REVIEW_STORE)).unwrap()).unwrap()
    }

    fn review_bytes(&self) -> Vec<u8> {
        fs::read(self.root.join(REVIEW_STORE)).unwrap()
    }

    /// Reopen a finding by hand, dropping its apply link, as a crash between
    /// the two writes or a later reopen would leave it.
    fn reopen(&self, id: &str) {
        let mut doc = self.review_doc();
        for f in doc["findings"].as_array_mut().unwrap() {
            if f["id"].as_str() == Some(id) {
                let table = f.as_table_mut().unwrap();
                table.insert("status".into(), Value::String("open".into()));
                table.remove("apply_flow");
                table.remove("apply_task");
            }
        }
        fs::write(self.root.join(REVIEW_STORE), toml::to_string(&doc).unwrap()).unwrap();
    }

    fn commit_task(&self, r#ref: &str) {
        let mut doc = self.tasks_doc();
        for row in doc["items"].as_array_mut().unwrap() {
            if row["ref"].as_str() == Some(r#ref) {
                let table = row.as_table_mut().unwrap();
                table.insert("status".into(), Value::String("done".into()));
                table.insert("commit".into(), Value::String("abc1234".into()));
            }
        }
        write_tasks_store(&self.tasks, &toml::to_string(&doc).unwrap());
    }
}

fn items(doc: &Value) -> Vec<Value> {
    doc["items"].as_array().cloned().unwrap_or_default()
}

fn row<'a>(doc: &'a Value, r#ref: &str) -> &'a Value {
    doc["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["ref"].as_str() == Some(r#ref))
        .unwrap_or_else(|| panic!("no row {ref}"))
}

fn spec<'a>(doc: &'a Value, r#ref: &str) -> &'a Value {
    doc["specs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["ref"].as_str() == Some(r#ref))
        .unwrap_or_else(|| panic!("no spec {ref}"))
}

fn link<'a>(doc: &'a Value, r#ref: &str) -> &'a Value {
    doc["finding_links"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["ref"].as_str() == Some(r#ref))
        .unwrap_or_else(|| panic!("no link {ref}"))
}

fn finding<'a>(doc: &'a Value, id: &str) -> &'a Value {
    doc["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["id"].as_str() == Some(id))
        .unwrap()
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

/// The one reproduce check every non-`remove` fix row of milestone `A` carries.
fn milestone_check() -> String {
    format!(
        "tomlctl review reproduce-status --flow {TASKS_SLUG} --milestone A --scope t --expect gone"
    )
}

fn scheduled_ref(out: &JsonValue, id: &str) -> String {
    out["scheduled"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["finding"] == id)
        .unwrap_or_else(|| panic!("{id} not scheduled: {out}"))["ref"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn a_cleanup_and_a_defect_become_designed_rows() {
    let repo = Repo::new(&[
        cleanup("F1", "src/a.rs", "remove", "let fast = \"--fast\";"),
        bug("F2", "src/b.rs", "beta"),
    ]);
    let out = repo.schedule(&["F1,F2"]);
    let cleanup_ref = scheduled_ref(&out, "F1");
    let defect_ref = scheduled_ref(&out, "F2");
    assert_ne!(cleanup_ref, defect_ref);

    let doc = repo.tasks_doc();
    assert_eq!(items(&doc).len(), 3);
    let c = row(&doc, &cleanup_ref);
    assert_eq!(strings(&c["files"]), ["src/a.rs"]);
    assert_eq!(c["milestone"].as_str(), Some("A"));
    assert_eq!(c["effort"].as_str(), Some("S"));
    assert_eq!(c["status"].as_str(), Some("pending"));
    let cs = spec(&doc, &cleanup_ref);
    assert_eq!(cs["executor"].as_str(), Some("lite"));
    assert_eq!(
        cs["premises"][0]["check"].as_str(),
        Some("tomlctl review anchor F1 --scope t")
    );
    assert_eq!(cs["premises"][0]["at"].as_str(), Some("base"));
    assert_eq!(
        cs["accept"][0]["check"].as_str(),
        Some("tomlctl review anchor F1 --scope t --gone")
    );
    assert_eq!(cs["accept"][0]["kind"].as_str(), Some("forward"));
    assert_eq!(cs["accept"][0]["writes_build"].as_bool(), Some(false));
    assert_eq!(
        strings(&cs["constraints"]),
        [
            "Touch no file outside this task's files.",
            "Change no behaviour the finding does not name."
        ]
    );

    let ds = spec(&doc, &defect_ref);
    assert_eq!(ds["executor"].as_str(), Some("lite"));
    assert_eq!(
        ds["accept"][0]["check"].as_str(),
        Some(milestone_check().as_str())
    );
    assert_eq!(ds["accept"][0]["run_by"].as_str(), Some("gate"));
    assert_eq!(ds["accept"][0]["writes_build"].as_bool(), Some(false));
    assert!(
        ds["outcome"]
            .as_str()
            .unwrap()
            .contains("a two-row input returns one row")
    );
    assert!(
        row(&doc, &defect_ref)["detail"]
            .as_str()
            .unwrap()
            .contains("Fix: count from zero")
    );

    let l = link(&doc, &defect_ref);
    assert_eq!(l["store"].as_str(), Some(REVIEW_STORE));
    assert_eq!(strings(&l["fixes"]), ["F2"]);

    let review = repo.review_doc();
    for (id, r#ref) in [("F1", &cleanup_ref), ("F2", &defect_ref)] {
        let f = finding(&review, id);
        assert_eq!(f["status"].as_str(), Some("scheduled"));
        assert_eq!(f["apply_flow"].as_str(), Some(TASKS_SLUG));
        assert_eq!(f["apply_task"].as_str(), Some(r#ref.as_str()));
    }
}

#[test]
fn findings_sharing_a_file_fold_into_one_task() {
    let repo = Repo::new(&[
        bug("F1", "src/a.rs", "alpha"),
        cleanup("F2", "src/a.rs", "change", "let fast = \"--fast\";"),
        bug("F3", "src/c.rs", "gamma"),
    ]);
    let out = repo.schedule(&["F1", "F2", "F3"]);
    let folded = scheduled_ref(&out, "F1");
    assert_eq!(scheduled_ref(&out, "F2"), folded);
    assert_ne!(scheduled_ref(&out, "F3"), folded);

    let doc = repo.tasks_doc();
    assert_eq!(items(&doc).len(), 3);
    assert_eq!(strings(&link(&doc, &folded)["fixes"]), ["F1", "F2"]);
    let s = spec(&doc, &folded);
    assert_eq!(s["premises"].as_array().unwrap().len(), 2);
    assert_eq!(s["accept"].as_array().unwrap().len(), 1);
    assert!(
        row(&doc, &folded)["title"]
            .as_str()
            .unwrap()
            .ends_with("(and 1 more)")
    );
}

#[test]
fn a_finding_bridging_two_groups_merges_them_in_chosen_order() {
    let bridge = format!(
        "{}instances = [\"src/b.rs\"]\n",
        cleanup("F3", "src/a.rs", "change", "let fast = \"--fast\";")
    );
    let repo = Repo::new(&[
        bug("F1", "src/a.rs", "alpha"),
        bug("F2", "src/b.rs", "beta"),
        bridge,
    ]);
    let out = repo.schedule(&["F1", "F2", "F3"]);
    let merged = scheduled_ref(&out, "F1");
    assert_eq!(scheduled_ref(&out, "F2"), merged);
    assert_eq!(scheduled_ref(&out, "F3"), merged);

    let doc = repo.tasks_doc();
    assert_eq!(items(&doc).len(), 2);
    assert_eq!(strings(&link(&doc, &merged)["fixes"]), ["F1", "F2", "F3"]);
    assert_eq!(
        strings(&row(&doc, &merged)["files"]),
        ["src/a.rs", "src/b.rs"]
    );
}

#[test]
fn an_instance_position_is_dropped_from_the_rows_files() {
    let sited = format!(
        "{}instances = [\"src/b.rs:2\", \"src/b.rs\", \"src/a.rs:2-3\"]\n",
        cleanup("F1", "src/a.rs", "change", "let fast = \"--fast\";")
    );
    let repo = Repo::new(&[sited, bug("F2", "src/b.rs", "beta")]);
    let out = repo.schedule(&["F1", "F2"]);
    let r#ref = scheduled_ref(&out, "F1");
    assert_eq!(scheduled_ref(&out, "F2"), r#ref);
    assert_eq!(
        strings(&row(&repo.tasks_doc(), &r#ref)["files"]),
        ["src/a.rs", "src/b.rs"]
    );
}

/// Five findings on one file under a cap of two: three tasks in a chain,
/// since all hold that file.
#[test]
fn an_overlap_group_past_the_cap_splits_into_ordered_tasks() {
    let ids = ["F1", "F2", "F3", "F4", "F5"];
    let findings: Vec<String> = ids.iter().map(|id| bug(id, "src/a.rs", "alpha")).collect();
    let repo = Repo::new(&findings);

    let preview = repo.schedule(&["F1,F2,F3,F4,F5", "--max-findings", "2", "--dry-run"]);
    let tasks = preview["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 3, "{preview}");
    assert_eq!(tasks[0]["findings"], serde_json::json!(["F1", "F2"]));
    assert_eq!(tasks[2]["findings"], serde_json::json!(["F5"]));
    assert_eq!(tasks[1]["needs"], serde_json::json!([2]), "{preview}");
    assert_eq!(tasks[2]["needs"], serde_json::json!([3]), "{preview}");

    let out = repo.schedule(&["F1,F2,F3,F4,F5", "--max-findings", "2"]);
    let refs: Vec<String> = ids.iter().map(|id| scheduled_ref(&out, id)).collect();
    assert_eq!(refs[0], refs[1]);
    assert_eq!(refs[2], refs[3]);
    assert_ne!(refs[1], refs[2]);
    assert_ne!(refs[3], refs[4]);
    let doc = repo.tasks_doc();
    let needs = |r#ref: &str| -> Vec<i64> {
        row(&doc, r#ref)["needs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n.as_integer().unwrap())
            .collect()
    };
    assert!(needs(&refs[0]).is_empty());
    assert_eq!(needs(&refs[2]), [2]);
    assert_eq!(needs(&refs[4]), [3]);

    let whole = Repo::new(&findings);
    let out = whole.schedule(&["F1,F2,F3,F4,F5", "--max-findings", "0"]);
    let one = scheduled_ref(&out, "F1");
    assert!(ids.iter().all(|id| scheduled_ref(&out, id) == one));
}

/// A split takes findings by edit target, so the two on `src/b.rs` share a
/// task though the ids interleave.
#[test]
fn a_split_keeps_a_files_findings_in_one_task() {
    let bridge = format!(
        "{}instances = [\"src/b.rs\"]\n",
        cleanup("F1", "src/a.rs", "change", "let fast = \"--fast\";")
    );
    let repo = Repo::new(&[
        bridge,
        bug("F2", "src/b.rs", "beta"),
        bug("F3", "src/a.rs", "alpha"),
        bug("F4", "src/b.rs", "beta"),
    ]);
    let out = repo.schedule(&["F1,F2,F3,F4", "--max-findings", "2", "--dry-run"]);
    let tasks = out["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 2, "{out}");
    assert_eq!(tasks[0]["findings"], serde_json::json!(["F1", "F3"]));
    assert_eq!(tasks[1]["findings"], serde_json::json!(["F2", "F4"]));
    assert_eq!(tasks[1]["files"], serde_json::json!(["src/b.rs"]), "{out}");
    assert_eq!(tasks[1]["needs"], serde_json::json!([2]), "{out}");
}

fn file_notes_of<'a>(doc: &'a Value, r#ref: &str) -> Vec<(&'a str, &'a str)> {
    doc.get("file_notes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|n| n["ref"].as_str() == Some(r#ref))
        .map(|n| (n["file"].as_str().unwrap(), n["note"].as_str().unwrap()))
        .collect()
}

#[test]
fn fix_files_widen_the_minted_row() {
    let widened = format!(
        "{}fix_files = [\"src/b.rs\"]\n",
        bug("F1", "src/a.rs", "alpha")
    );
    let repo = Repo::new(&[widened, bug("F2", "src/b.rs", "beta")]);
    let out = repo.schedule(&["F1", "F2"]);
    let r#ref = scheduled_ref(&out, "F1");
    assert_eq!(scheduled_ref(&out, "F2"), r#ref);

    let doc = repo.tasks_doc();
    assert_eq!(items(&doc).len(), 2);
    assert_eq!(
        strings(&row(&doc, &r#ref)["files"]),
        ["src/a.rs", "src/b.rs"]
    );
    assert!(file_notes_of(&doc, &r#ref).is_empty());
}

#[test]
fn fix_files_new_path_is_noted_new() {
    let widened = format!(
        "{}fix_files = [\"src/b.rs\", \"tests/alpha.rs\"]\n",
        bug("F1", "src/a.rs", "alpha")
    );
    let repo = Repo::new(&[widened]);
    let out = repo.schedule(&["F1"]);
    let r#ref = scheduled_ref(&out, "F1");

    let doc = repo.tasks_doc();
    assert_eq!(
        strings(&row(&doc, &r#ref)["files"]),
        ["src/a.rs", "src/b.rs", "tests/alpha.rs"]
    );
    assert_eq!(file_notes_of(&doc, &r#ref), [("tests/alpha.rs", "(new)")]);
    assert_eq!(spec(&doc, &r#ref)["executor"].as_str(), Some("deep"));
}

#[test]
fn a_test_removal_is_held_wherever_its_paths_name_the_test() {
    let removal = |id: &str, file: &str, extra: &str| {
        format!(
            "{}{extra}\n",
            cleanup(id, file, "remove", "let fast = \"--fast\";")
        )
    };
    let repo = Repo::with_catalogue(&[
        removal("F1", "src/a.rs", "fix_files = [\" tests/alpha.rs \"]"),
        removal("F2", "src/b.rs", "instances = [\"tests/beta.rs:3\"]"),
        removal("F3", "src/c.rs", "fix_files = [\"src/d.rs\"]"),
        format!(
            "{}fix_files = [\"tests/epsilon.rs\"]\n",
            cleanup("F4", "src/e.rs", "change", "let fast = \"--fast\";")
        ),
    ]);
    let out = repo.schedule(&["--all"]);
    assert_eq!(
        out["held"],
        serde_json::json!([
            {"finding": "F1", "reason": "test removal"},
            {"finding": "F2", "reason": "test removal"},
        ]),
        "{out}"
    );
    scheduled_ref(&out, "F3");
    scheduled_ref(&out, "F4");

    let out = repo.schedule(&["F1"]);
    let r#ref = scheduled_ref(&out, "F1");
    assert_eq!(
        strings(&row(&repo.tasks_doc(), &r#ref)["files"]),
        ["src/a.rs", "tests/alpha.rs"]
    );
}

#[test]
fn a_cleanup_verified_only_plausible_is_held() {
    let verdict = |finding: &str, by: &str, verdict: &str| {
        format!(
            "\n[[verdicts]]\nfinding = \"{finding}\"\nrun = \"U1\"\nby = \"{by}\"\nverdict = \"{verdict}\"\ncitation = \"src/a.rs:2\"\nrationale = \"read the anchor\"\n"
        )
    };
    let repo = Repo::new(&[
        cleanup("F1", "src/a.rs", "change", "let fast = \"--fast\";"),
        cleanup("F2", "src/b.rs", "change", "let fast = \"--fast\";"),
        verdict("F1", "verifier", "plausible"),
        verdict("F1", "checker", "unsettled"),
        verdict("F2", "verifier", "plausible"),
        verdict("F2", "audit", "confirmed"),
    ]);
    let out = repo.schedule(&["--all"]);
    assert_eq!(
        out["held"],
        serde_json::json!([
            {"finding": "F1", "reason": "cleanup verified only plausible"},
        ]),
        "{out}"
    );
    scheduled_ref(&out, "F2");
}

#[test]
fn a_medium_defect_or_a_third_file_runs_deep() {
    let repo = Repo::new(&[defect(Defect {
        id: "F1",
        file: "src/a.rs",
        symbol: "alpha",
        effort: "medium",
        blocked: "",
        depends_on: &[],
    })]);
    let out = repo.schedule(&["F1"]);
    let doc = repo.tasks_doc();
    let r#ref = scheduled_ref(&out, "F1");
    assert_eq!(spec(&doc, &r#ref)["executor"].as_str(), Some("deep"));
    assert_eq!(row(&doc, &r#ref)["effort"].as_str(), Some("M"));
}

#[test]
fn what_selection_refuses_is_refused_and_nothing_is_written() {
    let large = defect(Defect {
        id: "F2",
        file: "src/b.rs",
        symbol: "beta",
        effort: "large",
        blocked: "",
        depends_on: &[],
    });
    let blocked = defect(Defect {
        id: "F3",
        file: "src/c.rs",
        symbol: "gamma",
        effort: "small",
        blocked: "fix_shape = \"needs-plan\"\n",
        depends_on: &[],
    });
    let repo = Repo::new(&[ADVISORY.to_string(), large, blocked]);
    let tasks_before = fs::read(&repo.tasks).unwrap();
    let review_before = repo.review_bytes();
    let out = repo.command(&["F9,F2,F3,F404"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    for needle in [
        "advisory",
        "effort is large",
        "needs-plan",
        "no such finding",
    ] {
        assert!(stderr.contains(needle), "{needle}: {stderr}");
    }
    assert_eq!(fs::read(&repo.tasks).unwrap(), tasks_before);
    assert_eq!(repo.review_bytes(), review_before);

    let out = repo.schedule(&["--all"]);
    assert_eq!(out["scheduled"].as_array().unwrap().len(), 0);
    let refused: Vec<&str> = out["refused"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["finding"].as_str().unwrap())
        .collect();
    assert!(refused.contains(&"F2"), "{out}");
    assert!(refused.contains(&"F3"), "{out}");
    assert_eq!(items(&repo.tasks_doc()).len(), 1);
}

#[test]
fn emitted_checks_parse() {
    let repo = Repo::new(&[
        cleanup("F1", "src/a.rs", "remove", "let fast = \"--fast\";"),
        cleanup("F2", "src/b.rs", "change", "let fast = \"--fast\";"),
        bug("F3", "src/c.rs", "gamma"),
    ]);
    repo.schedule(&["F1,F2,F3"]);
    let doc = repo.tasks_doc();
    let mut checks = Vec::new();
    for s in doc["specs"].as_array().unwrap() {
        for key in ["premises", "accept"] {
            for entry in s[key].as_array().unwrap() {
                checks.push(entry["check"].as_str().unwrap().to_string());
            }
        }
    }
    assert_eq!(checks.len(), 6);
    for check in checks {
        let words: Vec<&str> = check.split_whitespace().collect();
        assert_eq!(words[0], "tomlctl", "{check}");
        let out = cli(&repo.root).args(&words[1..]).output().unwrap();
        let code = out.status.code();
        assert!(matches!(code, Some(0 | 1)), "{check} exited {code:?}");
        let stdout = String::from_utf8_lossy(&out.stdout);
        let json: JsonValue = serde_json::from_str(stdout.trim())
            .unwrap_or_else(|e| panic!("{check} printed no JSON ({e}): {stdout}"));
        assert!(json["ok"].is_boolean(), "{check}: {json}");
    }
}

#[test]
fn a_flow_with_no_plan_store_is_refused() {
    let repo = Repo::with(&[bug("F1", "src/a.rs", "alpha")], false, false);
    let tasks_before = fs::read(&repo.tasks).unwrap();
    let out = repo.command(&["F1"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("plan store"), "{stderr}");
    assert_eq!(fs::read(&repo.tasks).unwrap(), tasks_before);
    assert_eq!(
        finding(&repo.review_doc(), "F1")["status"].as_str(),
        Some("open")
    );
}

#[test]
fn an_approved_reason_is_stamped_on_every_row() {
    let repo = Repo::with(
        &[
            bug("F1", "src/a.rs", "alpha"),
            bug("F2", "src/b.rs", "beta"),
        ],
        true,
        true,
    );
    let out = repo.schedule(&["F1,F2"]);
    let doc = repo.tasks_doc();
    let changes = doc["changes"].as_array().unwrap();
    for id in ["F1", "F2"] {
        let r#ref = scheduled_ref(&out, id);
        let change = changes
            .iter()
            .find(|c| c["ref"].as_str() == Some(r#ref.as_str()))
            .unwrap_or_else(|| panic!("no change for {ref}"));
        assert_eq!(
            change["reason"].as_str(),
            Some(format!("apply {REVIEW_STORE}: {id}").as_str())
        );
    }
}

#[test]
fn depends_on_becomes_needs() {
    let repo = Repo::new(&[
        bug("F1", "src/a.rs", "alpha"),
        defect(Defect {
            id: "F2",
            file: "src/b.rs",
            symbol: "beta",
            effort: "small",
            blocked: "",
            depends_on: &["F1"],
        }),
    ]);
    let out = repo.schedule(&["F2,F1"]);
    let doc = repo.tasks_doc();
    let first = row(&doc, &scheduled_ref(&out, "F1"))["id"]
        .as_integer()
        .unwrap();
    let needs = row(&doc, &scheduled_ref(&out, "F2"))["needs"].clone();
    assert_eq!(needs.as_array().unwrap(), &[Value::Integer(first)]);
}

#[test]
fn depends_on_reaches_an_earlier_call_and_reports_an_unscheduled_dep() {
    let dependent = |id: &'static str, file, symbol, dep: &'static [&'static str]| {
        defect(Defect {
            id,
            file,
            symbol,
            effort: "small",
            blocked: "",
            depends_on: dep,
        })
    };
    let repo = Repo::new(&[
        bug("F1", "src/a.rs", "alpha"),
        dependent("F2", "src/b.rs", "beta", &["F1"]),
        dependent("F3", "src/c.rs", "gamma", &["F9"]),
    ]);
    let first = repo.schedule(&["F1"]);
    let out = repo.schedule(&["F2,F3"]);

    let doc = repo.tasks_doc();
    let earlier = row(&doc, &scheduled_ref(&first, "F1"))["id"]
        .as_integer()
        .unwrap();
    let needs = row(&doc, &scheduled_ref(&out, "F2"))["needs"].clone();
    assert_eq!(needs.as_array().unwrap(), &[Value::Integer(earlier)]);
    assert_eq!(
        out["dropped_deps"],
        serde_json::json!([{"finding": "F3", "depends_on": "F9"}])
    );
}

#[test]
fn a_rerun_after_the_task_landed_marks_without_minting() {
    let repo = Repo::new(&[bug("F1", "src/a.rs", "alpha")]);
    let first = repo.schedule(&["F1"]);
    let r#ref = scheduled_ref(&first, "F1");
    repo.reopen("F1");

    let again = repo.schedule(&["F1"]);
    assert_eq!(scheduled_ref(&again, "F1"), r#ref);
    assert_eq!(again["scheduled"][0]["action"], "linked");
    assert_eq!(items(&repo.tasks_doc()).len(), 2);
    let f = finding(&repo.review_doc(), "F1").clone();
    assert_eq!(f["status"].as_str(), Some("scheduled"));
    assert_eq!(f["apply_task"].as_str(), Some(r#ref.as_str()));
}

const EVIDENCE: &str =
    "blocked_on = \"evidence\"\nblocked_missing = \"whether any caller passes two rows\"\n";

fn evidence_bug(id: &str, blocked: &str) -> String {
    defect(Defect {
        id,
        file: "src/a.rs",
        symbol: "alpha",
        effort: "small",
        blocked,
        depends_on: &[],
    })
}

fn settle_ref(out: &JsonValue, id: &str) -> String {
    out["settle"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["finding"] == id)
        .unwrap_or_else(|| panic!("{id} not settled: {out}"))["ref"]
        .as_str()
        .unwrap()
        .to_string()
}

fn settle_note(id: &str) -> String {
    format!("docs/flows/{TASKS_SLUG}/notes/settle/{id}.md")
}

#[test]
fn an_evidence_blocked_finding_becomes_one_settle_task() {
    let repo = Repo::new(&[evidence_bug("F1", EVIDENCE), bug("F2", "src/b.rs", "beta")]);
    let out = repo.schedule(&["F1,F2", "--settle-milestone", "A"]);
    let r#ref = settle_ref(&out, "F1");
    assert_eq!(out["settle"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(out["scheduled"].as_array().unwrap().len(), 1, "{out}");
    assert_ne!(scheduled_ref(&out, "F2"), r#ref);

    let doc = repo.tasks_doc();
    assert_eq!(items(&doc).len(), 3);
    let note = settle_note("F1");
    let r = row(&doc, &r#ref);
    assert_eq!(strings(&r["files"]), [note.as_str()]);
    assert_eq!(r["milestone"].as_str(), Some("A"));
    let file_note = doc["file_notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["ref"].as_str() == Some(r#ref.as_str()))
        .unwrap_or_else(|| panic!("no file note for {ref}"));
    assert_eq!(file_note["file"].as_str(), Some(note.as_str()));
    assert_eq!(file_note["note"].as_str(), Some("(new)"));

    let s = spec(&doc, &r#ref);
    assert_eq!(s["executor"].as_str(), Some("deep"));
    let outcome = s["outcome"].as_str().unwrap();
    assert!(outcome.contains("Proposal:"), "{outcome}");
    assert!(outcome.contains("Refuted:"), "{outcome}");
    assert!(
        outcome.contains("whether any caller passes two rows"),
        "{outcome}"
    );
    assert_eq!(
        s["accept"][0]["check"].as_str(),
        Some(format!("head -n 1 {note} | grep -Eq '^(Proposal|Refuted):'").as_str())
    );
    assert_eq!(s["accept"][0]["kind"].as_str(), Some("forward"));
    assert_eq!(s["accept"][0]["writes_build"].as_bool(), Some(false));

    let l = link(&doc, &r#ref);
    assert_eq!(l["store"].as_str(), Some(REVIEW_STORE));
    assert_eq!(strings(&l["settles"]), ["F1"]);

    let f = finding(&repo.review_doc(), "F1").clone();
    assert_eq!(f["status"].as_str(), Some("scheduled"));
    assert_eq!(f["apply_task"].as_str(), Some(r#ref.as_str()));
}

#[test]
fn a_settle_row_names_its_precedent_and_draws_no_warning() {
    let repo = Repo::with(
        &[evidence_bug("F1", EVIDENCE), bug("F2", "src/b.rs", "beta")],
        true,
        true,
    );
    fs::write(
        repo.tasks.parent().unwrap().join("plan.toml"),
        "schema_version = 1\n\n[[approval]]\ncommit = \"abc1234\"\n\
         at = 2026-10-01T12:00:00Z\nbrief_sha256 = \"0\"\nby = \"user\"\nreview = \"ran\"\n",
    )
    .unwrap();
    let out = repo.schedule(&["F1,F2", "--settle-milestone", "A"]);
    let r#ref = settle_ref(&out, "F1");

    let doc = repo.tasks_doc();
    assert_eq!(
        strings(&spec(&doc, &r#ref)["precedent"]),
        ["none found: this task writes a proposal and changes no code"]
    );
    let id = |r#ref: &str| row(&doc, r#ref)["id"].as_integer().unwrap() as u64;
    let checked = cli(&repo.root)
        .args(["plan", "check", "--slug", TASKS_SLUG])
        .output()
        .unwrap();
    let report: JsonValue = serde_json::from_slice(&checked.stdout)
        .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&checked.stderr)));
    let warned: Vec<u64> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["class"] == "plan/spec-no-precedent")
        .flat_map(|f| f["ids"].as_array().unwrap())
        .filter_map(JsonValue::as_u64)
        .collect();
    // The ownerless fix row shows that minted rows are checked here.
    assert_eq!(warned, [id(&scheduled_ref(&out, "F2"))], "{report}");
}

#[test]
fn an_evidence_blocked_finding_is_refused_without_a_settle_milestone() {
    let repo = Repo::new(&[evidence_bug("F1", EVIDENCE)]);
    let tasks_before = fs::read(&repo.tasks).unwrap();
    let out = repo.command(&["F1"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("--settle-milestone"), "{stderr}");
    assert_eq!(fs::read(&repo.tasks).unwrap(), tasks_before);

    let out = repo.schedule(&["--all"]);
    assert_eq!(out["settle"].as_array().unwrap().len(), 0, "{out}");
    assert_eq!(out["refused"][0]["finding"], "F1", "{out}");
    assert_eq!(items(&repo.tasks_doc()).len(), 1);
}

#[test]
fn a_finding_with_a_proposal_gets_no_second_settle_task() {
    let blocked = format!(
        "{EVIDENCE}proposal = \"docs/flows/{TASKS_SLUG}/notes/settle/F1.md\"\n\
         proposal_at = 2026-10-02T10:00:00Z\n"
    );
    let repo = Repo::new(&[evidence_bug("F1", &blocked)]);
    let tasks_before = fs::read(&repo.tasks).unwrap();
    let out = repo.command(&["F1", "--settle-milestone", "A"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("one settle round"), "{stderr}");
    assert_eq!(fs::read(&repo.tasks).unwrap(), tasks_before);
}

#[test]
fn a_settle_rerun_links_the_live_settle_task() {
    let repo = Repo::new(&[evidence_bug("F1", EVIDENCE)]);
    let first = repo.schedule(&["F1", "--settle-milestone", "A"]);
    let r#ref = settle_ref(&first, "F1");
    repo.reopen("F1");

    let again = repo.schedule(&["--all", "--settle-milestone", "A"]);
    assert_eq!(settle_ref(&again, "F1"), r#ref);
    assert_eq!(again["settle"][0]["action"], "linked");
    assert_eq!(items(&repo.tasks_doc()).len(), 2);
    assert_eq!(
        finding(&repo.review_doc(), "F1")["status"].as_str(),
        Some("scheduled")
    );
}

#[test]
fn a_settle_flag_leaves_a_measurement_block_waiting_for_trials() {
    let blocked = "blocked_on = \"measurement\"\nblocked_missing = \"the hot path's cost\"\n\
                   blocked_metric = \"ns per row\"\nblocked_command = \"cargo bench\"\n";
    let repo = Repo::new(&[evidence_bug("F1", blocked)]);
    let out = repo.command(&["F1", "--settle-milestone", "A"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("waits for trials"), "{stderr}");
    assert_eq!(items(&repo.tasks_doc()).len(), 1);
}

#[test]
fn a_settled_decision_answer_binds_the_fix_task() {
    let answered = "decision_answer = \"keep the cache per process\"\n\
                    fix_sketch = \"key the cache by pid\"\n";
    let repo = Repo::new(&[evidence_bug("F1", answered)]);
    let out = repo.schedule(&["F1"]);
    let r#ref = scheduled_ref(&out, "F1");
    let doc = repo.tasks_doc();
    let constraints = strings(&spec(&doc, &r#ref)["constraints"])
        .into_iter()
        .map(str::to_string)
        .collect::<Vec<_>>();
    assert!(
        constraints.contains(&"Decision: keep the cache per process".to_string()),
        "{constraints:?}"
    );
    assert!(
        row(&doc, &r#ref)["detail"]
            .as_str()
            .unwrap()
            .contains("Fix sketch: key the cache by pid")
    );
}

#[test]
fn a_rerun_over_a_committed_task_mints_a_new_one() {
    let repo = Repo::new(&[bug("F1", "src/a.rs", "alpha")]);
    let first = repo.schedule(&["F1"]);
    let old = scheduled_ref(&first, "F1");
    repo.commit_task(&old);
    repo.reopen("F1");

    let again = repo.schedule(&["F1"]);
    let new = scheduled_ref(&again, "F1");
    assert_ne!(new, old);
    assert_eq!(again["scheduled"][0]["action"], "minted");
    assert_eq!(items(&repo.tasks_doc()).len(), 3);
    let f = finding(&repo.review_doc(), "F1").clone();
    assert_eq!(f["apply_task"].as_str(), Some(new.as_str()));
    assert_eq!(f["apply_task_id"].as_integer(), Some(3));
}

#[test]
fn a_dry_run_reports_the_rows_and_writes_nothing() {
    let large = defect(Defect {
        id: "F3",
        file: "src/c.rs",
        symbol: "gamma",
        effort: "large",
        blocked: "",
        depends_on: &[],
    });
    let repo = Repo::new(&[
        evidence_bug("F1", EVIDENCE),
        bug("F2", "src/b.rs", "beta"),
        large,
    ]);
    let tasks_before = fs::read(&repo.tasks).unwrap();
    let review_before = repo.review_bytes();

    let out = repo.schedule(&["F1,F2,F3", "--dry-run"]);
    assert_eq!(out["dry_run"].as_bool(), Some(true), "{out}");
    let row = &out["scheduled"][0];
    assert_eq!(row["finding"], "F2", "{out}");
    assert_eq!(row["action"], "would-mint", "{out}");
    assert_eq!(row["task"], 2, "{out}");
    assert!(row.get("files").is_none(), "{out}");
    assert_eq!(out["settle"][0]["finding"], "F1", "{out}");
    assert_eq!(out["settle"][0]["task"], 3, "{out}");
    let tasks = out["tasks"].as_array().unwrap();
    assert_eq!(tasks.len(), 2, "{out}");
    assert_eq!(tasks[0]["task"], 2, "{out}");
    assert_eq!(tasks[0]["kind"], "fix", "{out}");
    assert_eq!(tasks[0]["executor"], "lite", "{out}");
    assert_eq!(tasks[0]["files"], serde_json::json!(["src/b.rs"]), "{out}");
    assert_eq!(tasks[0]["findings"], serde_json::json!(["F2"]), "{out}");
    assert_eq!(tasks[1]["kind"], "settle", "{out}");
    assert_eq!(tasks[1]["findings"], serde_json::json!(["F1"]), "{out}");
    assert_eq!(out["refused"][0]["finding"], "F3", "{out}");
    assert_eq!(fs::read(&repo.tasks).unwrap(), tasks_before);
    assert_eq!(repo.review_bytes(), review_before);

    let out = repo.schedule(&["F3", "--dry-run"]);
    assert_eq!(out["scheduled"].as_array().unwrap().len(), 0, "{out}");
    assert_eq!(out["refused"][0]["finding"], "F3", "{out}");
}

#[test]
fn a_dry_run_needs_no_flow() {
    let repo = Repo::new(&[bug("F1", "src/a.rs", "alpha")]);
    let review_before = repo.review_bytes();
    let out = cli(&repo.root)
        .args(["review", "schedule", "--all", "--scope", SCOPE, "--dry-run"])
        .assert()
        .success();
    let out = stdout_json(&out);
    assert_eq!(out["scheduled"][0]["finding"], "F1", "{out}");
    assert_eq!(out["scheduled"][0]["task"], 1, "{out}");
    assert_eq!(repo.review_bytes(), review_before);

    cli(&repo.root)
        .args(["review", "schedule", "--all", "--scope", SCOPE])
        .assert()
        .failure();
}

#[test]
fn scheduled_fix_row_carries_one_gate_owned_check() {
    let repo = Repo::new(&[
        cleanup("F1", "src/a.rs", "remove", "let fast = \"--fast\";"),
        bug("F2", "src/a.rs", "alpha"),
        bug("F3", "src/a.rs", "alpha_two"),
        bug("F4", "src/c.rs", "gamma"),
    ]);
    let out = repo.schedule(&["F1,F2,F3,F4"]);
    let folded = scheduled_ref(&out, "F1");
    assert_eq!(scheduled_ref(&out, "F3"), folded);
    let single = scheduled_ref(&out, "F4");
    assert_ne!(single, folded);

    let doc = repo.tasks_doc();
    let checks = |r#ref: &str| -> Vec<String> {
        spec(&doc, r#ref)["accept"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| a["check"].as_str().unwrap().to_string())
            .collect()
    };
    let gate = milestone_check();
    assert_eq!(
        checks(&folded),
        [
            "tomlctl review anchor F1 --scope t --gone".to_string(),
            gate.clone()
        ]
    );
    assert_eq!(checks(&single), [gate]);

    let folded_accept = &spec(&doc, &folded)["accept"];
    assert!(folded_accept[0].get("run_by").is_none(), "{folded_accept}");
    assert_eq!(folded_accept[1], spec(&doc, &single)["accept"][0]);
    let entry = &folded_accept[1];
    assert_eq!(entry["run_by"].as_str(), Some("gate"));
    assert_eq!(entry["writes_build"].as_bool(), Some(false));
    assert_eq!(entry["kind"].as_str(), Some("forward"));
    assert_eq!(
        entry["behaviour"].as_str(),
        Some("every defect this milestone fixes no longer reproduces")
    );
}

/// The spec of the row minted for one bug in `src/a.rs` carrying `owner_lines`.
fn owned_bug_spec(owner_lines: &str) -> Value {
    let finding = format!("{}{owner_lines}", bug("F1", "src/a.rs", "alpha"));
    let repo = Repo::new(&[finding]);
    let out = repo.schedule(&["F1"]);
    let r#ref = scheduled_ref(&out, "F1");
    let doc = repo.tasks_doc();
    assert_eq!(strings(&row(&doc, &r#ref)["files"]), ["src/a.rs"]);
    spec(&doc, &r#ref).clone()
}

#[test]
fn an_owner_the_row_holds_is_extended() {
    let s = owned_bug_spec("owner = \"src/a.rs\"\nowner_concern = \"counting rows\"\n");
    assert_eq!(strings(&s["precedent"]), ["extend src/a.rs: counting rows"]);
    assert_eq!(
        strings(&s["constraints"]),
        [
            "Touch no file outside this task's files.",
            "Change no behaviour the finding does not name, except that src/a.rs may be \
             improved for all its users; name in your note what they will see changed."
        ]
    );
}

#[test]
fn an_owner_outside_the_row_is_called() {
    let s = owned_bug_spec("owner = \"src/b.rs\"\n");
    assert_eq!(strings(&s["precedent"]), ["call src/b.rs"]);
    assert_eq!(
        strings(&s["constraints"]),
        [
            "Touch no file outside this task's files.",
            "Change no behaviour the finding does not name."
        ]
    );
}

#[test]
fn a_finding_with_no_owner_gives_no_precedent() {
    let s = owned_bug_spec("");
    assert!(s.get("precedent").is_none(), "{s:?}");
    assert_eq!(
        strings(&s["constraints"]),
        [
            "Touch no file outside this task's files.",
            "Change no behaviour the finding does not name."
        ]
    );
}

#[test]
fn owners_of_folded_findings_are_listed_once_each() {
    let owned = |id: &str, symbol: &str, owner_lines: &str| {
        format!("{}{owner_lines}", bug(id, "src/a.rs", symbol))
    };
    let counting = "owner = \"src/a.rs\"\nowner_concern = \"counting rows\"\n";
    let repo = Repo::new(&[
        owned("F1", "alpha", counting),
        owned("F2", "alpha_two", counting),
        owned("F3", "alpha_three", "owner = \"src/b.rs\"\n"),
    ]);
    let out = repo.schedule(&["F1,F2,F3"]);
    let folded = scheduled_ref(&out, "F1");
    assert_eq!(scheduled_ref(&out, "F2"), folded);
    assert_eq!(scheduled_ref(&out, "F3"), folded);

    let doc = repo.tasks_doc();
    let s = spec(&doc, &folded);
    assert_eq!(
        strings(&s["precedent"]),
        ["extend src/a.rs: counting rows", "call src/b.rs"]
    );
    let constraints = strings(&s["constraints"]);
    assert!(
        constraints[1].starts_with(
            "Change no behaviour the finding does not name, except that src/a.rs may be improved"
        ),
        "{constraints:?}"
    );
}

/// A cleanup of a prose file whose `edit` is `edit`.
fn doc_cleanup(id: &str, file: &str, edit: &str) -> String {
    format!(
        r#"
[[findings]]
id = "{id}"
run = "U1"
cell = "C1"
seen_in = ["U1"]
family = "code"
kind = "cleanup"
lens = "doc-drift"
route = "checker"
file = "{file}"
line = 1
summary = "the generated docs drift from the code"
edit = {edit:?}
direction = "change"
old = "Adds a row."
effort = "trivial"
status = "open"
"#
    )
}

fn seed(repo: &Repo, files: &[&str]) {
    for file in files {
        let path = repo.root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = if file.ends_with(".md") {
            "Adds a row.\n".to_string()
        } else {
            "pub fn add() {}\n".to_string()
        };
        fs::write(path, text).unwrap();
    }
}

#[test]
fn a_doc_fix_naming_a_code_fix_path_needs_its_task() {
    let repo = Repo::with_catalogue(&[
        bug("F48", "src/request.rs", "add"),
        doc_cleanup(
            "F62",
            "docs/generated.md",
            "describe what src/request.rs does now that add counts from zero",
        ),
    ]);
    seed(&repo, &["src/request.rs", "docs/generated.md"]);
    let out = repo.schedule(&["F62,F48"]);
    let doc = repo.tasks_doc();
    let code_id = row(&doc, &scheduled_ref(&out, "F48"))["id"]
        .as_integer()
        .unwrap();
    let doc_ref = scheduled_ref(&out, "F62");
    let doc_id = row(&doc, &doc_ref)["id"].as_integer().unwrap();
    assert_eq!(
        row(&doc, &doc_ref)["needs"].as_array().unwrap(),
        &[Value::Integer(code_id)]
    );
    assert_eq!(
        out["ordered"],
        serde_json::json!([{
            "task": doc_id, "needs": code_id, "finding": "F62", "names": "src/request.rs"
        }])
    );
    assert_eq!(out["ordering_skipped"], serde_json::json!([]));
    let constraint = format!(
        "Task {code_id} changes src/request.rs::add; once it is done, check this edit \
         against that code and return failed if the finding no longer holds."
    );
    assert!(
        strings(&spec(&doc, &doc_ref)["constraints"]).contains(&constraint.as_str()),
        "{:?}",
        spec(&doc, &doc_ref)["constraints"]
    );
}

#[test]
fn a_doc_fix_naming_an_unrelated_path_is_not_ordered() {
    let repo = Repo::with_catalogue(&[
        bug("F48", "src/request.rs", "add"),
        doc_cleanup(
            "F62",
            "docs/generated.md",
            "describe what src/response.rs returns",
        ),
    ]);
    seed(&repo, &["src/request.rs", "docs/generated.md"]);
    let out = repo.schedule(&["F48,F62"]);
    let doc = repo.tasks_doc();
    assert!(
        row(&doc, &scheduled_ref(&out, "F62"))["needs"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(out["ordered"], serde_json::json!([]));
}

#[test]
fn a_basename_two_code_fixes_share_orders_nothing() {
    let repo = Repo::with_catalogue(&[
        bug("F48", "src/request.rs", "add"),
        bug("F49", "lib/request.rs", "add"),
        doc_cleanup(
            "F62",
            "docs/generated.md",
            "describe what request.rs does now",
        ),
    ]);
    seed(
        &repo,
        &["src/request.rs", "lib/request.rs", "docs/generated.md"],
    );
    let out = repo.schedule(&["F48,F49,F62"]);
    let doc = repo.tasks_doc();
    assert!(
        row(&doc, &scheduled_ref(&out, "F62"))["needs"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(out["ordered"], serde_json::json!([]));
}

#[test]
fn a_unique_basename_orders_the_doc_fix() {
    let repo = Repo::with_catalogue(&[
        bug("F48", "src/request.rs", "add"),
        doc_cleanup(
            "F62",
            "docs/generated.md",
            "describe what request.rs does now",
        ),
    ]);
    seed(&repo, &["src/request.rs", "docs/generated.md"]);
    let out = repo.schedule(&["F48,F62"]);
    assert_eq!(out["ordered"][0]["names"], "request.rs");
}

#[test]
fn a_run_without_a_catalogue_schedules_unordered_and_says_so() {
    let repo = Repo::new(&[
        bug("F48", "src/request.rs", "add"),
        doc_cleanup(
            "F62",
            "docs/generated.md",
            "describe what src/request.rs does now",
        ),
    ]);
    seed(&repo, &["src/request.rs", "docs/generated.md"]);
    let out = repo.schedule(&["F48,F62"]);
    let doc = repo.tasks_doc();
    assert!(
        row(&doc, &scheduled_ref(&out, "F62"))["needs"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(out["ordered"], serde_json::json!([]));
    let skipped = out["ordering_skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 1, "{skipped:?}");
    assert_eq!(skipped[0]["run"], "U1");
    assert!(skipped[0]["reason"].as_str().unwrap().contains("catalogue"));
}

#[test]
fn an_ordering_edge_that_closes_a_cycle_is_dropped() {
    let code = defect(Defect {
        id: "F48",
        file: "src/request.rs",
        symbol: "add",
        effort: "small",
        blocked: "",
        depends_on: &["F62"],
    });
    let repo = Repo::with_catalogue(&[
        code,
        doc_cleanup(
            "F62",
            "docs/generated.md",
            "describe what src/request.rs does now",
        ),
    ]);
    seed(&repo, &["src/request.rs", "docs/generated.md"]);
    let out = repo.schedule(&["F62,F48"]);
    assert_eq!(out["ordered"], serde_json::json!([]));
    assert_eq!(
        out["dropped_deps"],
        serde_json::json!([{"finding": "F62", "interacts_with": "F48", "skipped": "cycle"}])
    );
}

const BASE_CONSTRAINTS: [&str; 2] = [
    "Touch no file outside this task's files.",
    "Change no behaviour the finding does not name.",
];

const SRC_RULE: &str = "Keep every public signature (CLAUDE.md, API rule)";

#[test]
fn a_scoped_constraint_reaches_only_the_matching_minted_row() {
    let repo = Repo::new(&[bug("F1", "src/a.rs", "alpha"), bug("F2", "lib/d.rs", "add")]);
    seed(&repo, &["lib/d.rs"]);
    let flag = format!("src/**={SRC_RULE}");
    let unmatched = "docs/**=Never matched";

    let preview = repo.schedule(&[
        "F1,F2",
        "--dry-run",
        "--constraint",
        &flag,
        "--constraint",
        unmatched,
    ]);
    let tasks = preview["tasks"].as_array().unwrap();
    let constraints_of = |files: &str| {
        tasks
            .iter()
            .find(|t| t["files"] == serde_json::json!([files]))
            .unwrap_or_else(|| panic!("no task for {files}: {preview}"))["constraints"]
            .clone()
    };
    let mut expected: Vec<&str> = BASE_CONSTRAINTS.to_vec();
    expected.push(SRC_RULE);
    assert_eq!(constraints_of("src/a.rs"), serde_json::json!(expected));
    assert_eq!(
        constraints_of("lib/d.rs"),
        serde_json::json!(BASE_CONSTRAINTS)
    );

    let out = repo.schedule(&["F1,F2", "--constraint", &flag, "--constraint", unmatched]);
    let doc = repo.tasks_doc();
    assert_eq!(
        strings(&spec(&doc, &scheduled_ref(&out, "F1"))["constraints"]),
        expected
    );
    assert_eq!(
        strings(&spec(&doc, &scheduled_ref(&out, "F2"))["constraints"]),
        BASE_CONSTRAINTS
    );
}

#[test]
fn a_constraint_leaves_a_linked_row_spec_untouched() {
    let repo = Repo::new(&[
        bug("F1", "src/a.rs", "alpha"),
        bug("F3", "src/c.rs", "gamma"),
    ]);
    let first = repo.schedule(&["F1"]);
    let linked = scheduled_ref(&first, "F1");
    let before = spec(&repo.tasks_doc(), &linked).clone();
    repo.reopen("F1");

    let flag = format!("src/**={SRC_RULE}");
    let out = repo.schedule(&["F1,F3", "--constraint", &flag]);
    assert_eq!(scheduled_ref(&out, "F1"), linked);
    let doc = repo.tasks_doc();
    assert_eq!(spec(&doc, &linked), &before);
    let minted = strings(&spec(&doc, &scheduled_ref(&out, "F3"))["constraints"]);
    assert_eq!(minted.last(), Some(&SRC_RULE));
}

#[test]
fn a_malformed_constraint_is_refused_and_nothing_is_written() {
    let repo = Repo::new(&[bug("F1", "src/a.rs", "alpha")]);
    let tasks_before = fs::read(&repo.tasks).unwrap();
    let review_before = repo.review_bytes();
    for value in ["src/**", "=a rule", "src/**=", "src/**=  ", "src/[=a rule"] {
        let out = repo.command(&["F1", "--constraint", value]).failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(stderr.contains("--constraint"), "{value}: {stderr}");
    }
    assert_eq!(fs::read(&repo.tasks).unwrap(), tasks_before);
    assert_eq!(repo.review_bytes(), review_before);
}
