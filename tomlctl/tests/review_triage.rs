//! `tomlctl review triage` against a sandbox whose store is seeded by hand
//! with one open run, advisory and defect findings, and a temp-dir catalogue
//! holding only the vocabulary's `[routing]` globs.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{cli, parse_json_error_envelope, sandbox};
use serde_json::{Value as JsonValue, json};

const SCOPE: &str = "t";

const VOCABULARY: &str = r#"
[routing]
executable = ["**/*.rs"]
tests = ["tests/**"]
"#;

const FINDINGS: &str = r#"
[[findings]]
id = "F1"
run = "U1"
cell = "C1"
family = "code"
kind = "advisory"
lens = "contrarian"
route = "none"
file = "docs/guide.md"
line = 3
summary = "the guide could teach the slow path"
angle = "alternative"
rationale = "new users reach for --fast first"
adoption_cost = "one paragraph"
status = "open"

[[findings]]
id = "F2"
run = "U1"
cell = "C1"
family = "code"
kind = "advisory"
lens = "contrarian"
route = "none"
file = "src/lib.rs"
line = 2
symbol = "lib::run"
summary = "run could stream"
angle = "alternative"
rationale = "rows arrive one at a time"
adoption_cost = "an iterator API"
status = "open"

[[findings]]
id = "F3"
run = "U1"
cell = "C1"
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/lib.rs"
line = 2
symbol = "lib::limit"
summary = "the limit is off by one"
severity = "major"
status = "open"

[[findings]]
id = "F4"
run = "U1"
cell = "C1"
family = "code"
kind = "advisory"
lens = "contrarian"
route = "none"
file = "src/lib.rs"
symbol = "lib::open"
summary = "open could take a handle"
angle = "direction"
rationale = "callers already hold one"
adoption_cost = "a signature change"
status = "open"
"#;

struct Repo {
    _dir: tempfile::TempDir,
    _catalogue: tempfile::TempDir,
    root: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let (dir, root) = sandbox();
        let catalogue = tempfile::tempdir().unwrap();
        let builtin = catalogue.path().join(tomlctl::layout::LENS_SKILL_DIR);
        fs::create_dir_all(&builtin).unwrap();
        fs::write(builtin.join("vocabulary.toml"), VOCABULARY).unwrap();
        let builtin = builtin.to_string_lossy().replace('\\', "/");

        write(&root, "src/lib.rs", "// line 1\nconst LIMIT: usize = 8;\n");
        write(&root, "docs/guide.md", "# Guide\n\nRun with `--fast`.\n");
        let store = format!(
            "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review\"\n\
             family = \"code\"\ndepth = \"standard\"\nstarted = \"2026-10-12T10:00:00Z\"\n\
             catalogue = {{ builtin = \"{builtin}\" }}\n\n\
             [[cells]]\nid = \"C1\"\nrun = \"U1\"\nwave = 1\nslice = [\"src/**\", \"docs/**\"]\n\
             concerns = [\"correctness\", \"contrarian\"]\nagent = \"review-finder\"\n\
             reason = \"proposed\"\nstatus = \"covered\"\nsealed = true\nnote = \"done\"\n\
             {FINDINGS}"
        );
        let path = common::scope_review_store_path(&root, SCOPE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, store).unwrap();
        Self {
            _dir: dir,
            _catalogue: catalogue,
            root,
        }
    }

    fn triage(&self, ids: &str, args: &[&str]) -> assert_cmd::assert::Assert {
        cli(&self.root)
            .args(["review", "triage", ids, "--scope", SCOPE])
            .args(args)
            .assert()
    }

    fn triaged(&self, ids: &str, args: &[&str]) -> JsonValue {
        let out = self.triage(ids, args).success();
        serde_json::from_slice(&out.get_output().stdout).expect("triage prints JSON")
    }

    /// Writes `text` under `.claude/` and returns its path as an argument.
    fn staged(&self, name: &str, text: &str) -> String {
        let path = self.root.join(".claude").join(name);
        fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn store(&self) -> toml::Value {
        toml::from_str(
            &fs::read_to_string(common::scope_review_store_path(&self.root, SCOPE)).unwrap(),
        )
        .unwrap()
    }

    fn finding(&self, id: &str) -> toml::Value {
        self.store()["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["id"].as_str() == Some(id))
            .unwrap_or_else(|| panic!("no finding {id}"))
            .clone()
    }

    fn status(&self, id: &str) -> String {
        self.finding(id)["status"].as_str().unwrap().to_string()
    }

    /// Rewrites the store through `edit` and returns its new bytes.
    fn rewrite(&self, edit: impl FnOnce(&mut toml::Value)) -> String {
        let path = common::scope_review_store_path(&self.root, SCOPE);
        let mut doc = self.store();
        edit(&mut doc);
        fs::write(&path, toml::to_string(&doc).unwrap()).unwrap();
        fs::read_to_string(path).unwrap()
    }
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn text<'a>(row: &'a toml::Value, key: &str) -> Option<&'a str> {
    row.get(key).and_then(toml::Value::as_str)
}

#[test]
fn triage_dismiss_requires_reason() {
    let repo = Repo::new();
    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();

    repo.triage("F3", &["--dismiss", "  "]).failure();
    let blank = repo.staged("blank.md", "\r\n  \r\n");
    repo.triage("F3", &["--dismiss-file", &blank]).failure();
    repo.triage("F3", &["--dismiss"]).failure();

    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(before, after, "a refused dismissal writes nothing");
    assert_eq!(repo.status("F3"), "open");
}

#[test]
fn triage_honours_expect_status() {
    let repo = Repo::new();
    let out = repo.triaged("F3", &["--dismiss", "not a bug", "--expect-status", "open"]);
    assert_eq!(
        out["applied"],
        json!([{"id": "F3", "from": "open", "status": "dismissed"}])
    );
    assert_eq!(repo.status("F3"), "dismissed");

    let out = repo.triaged(
        "F3,F1",
        &[
            "--defer",
            "later",
            "--trigger",
            "after v2",
            "--expect-status",
            "open",
        ],
    );
    assert_eq!(
        out["skipped_stale"],
        json!([{"id": "F3", "field": "status", "expected": "open", "found": "dismissed"}])
    );
    assert_eq!(out["applied"][0]["id"], "F1");
    assert_eq!(repo.status("F3"), "dismissed", "a stale row is not moved");
    assert_eq!(
        text(&repo.finding("F3"), "dismiss_reason"),
        Some("not a bug")
    );
    let f1 = repo.finding("F1");
    assert_eq!(text(&f1, "status"), Some("deferred"));
    assert_eq!(text(&f1, "defer_reason"), Some("later"));
    assert_eq!(text(&f1, "defer_trigger"), Some("after v2"));

    // A replay of the move already made is unchanged, not stale.
    let out = repo.triaged("F3", &["--dismiss", "not a bug", "--expect-status", "open"]);
    assert_eq!(out["unchanged"], json!(["F3"]));
    assert_eq!(out["skipped_stale"], json!([]));

    // Reopening clears the companions of the status it leaves.
    let out = repo.triaged(
        "F3",
        &["--reopen", "it is a bug", "--expect-status", "dismissed"],
    );
    assert_eq!(out["applied"][0]["status"], "open");
    let f3 = repo.finding("F3");
    assert_eq!(text(&f3, "status"), Some("open"));
    assert_eq!(text(&f3, "dismiss_reason"), None);
    assert_eq!(text(&f3, "reopen_reason"), Some("it is a bug"));
}

#[test]
fn triage_reads_reason_from_file() {
    let repo = Repo::new();
    let reason = repo.staged("reason.md", "\u{feff}two lines\r\nof reason\r\n");
    let trigger = repo.staged("trigger.md", "when the API settles\n");
    repo.triaged(
        "F1,F4",
        &["--defer-file", &reason, "--trigger-file", &trigger],
    );
    for id in ["F1", "F4"] {
        let row = repo.finding(id);
        assert_eq!(text(&row, "status"), Some("deferred"));
        assert_eq!(text(&row, "defer_reason"), Some("two lines\nof reason"));
        assert_eq!(text(&row, "defer_trigger"), Some("when the API settles"));
    }

    let resolution = repo.staged("resolution.md", "fixed in the limit rewrite\n");
    repo.triaged("F3", &["--resolve-file", &resolution]);
    let f3 = repo.finding("F3");
    assert_eq!(text(&f3, "resolution"), Some("fixed in the limit rewrite"));
    assert!(
        f3.get("resolved")
            .and_then(toml::Value::as_datetime)
            .is_some(),
        "resolved is stamped as a TOML date: {f3:?}"
    );
}

#[test]
fn park_marks_advisory_parked() {
    let repo = Repo::new();
    let out = repo.triaged("F4", &["--park", "untriaged at the close of U1"]);
    assert_eq!(out["applied"][0]["status"], "parked");
    let f4 = repo.finding("F4");
    assert_eq!(text(&f4, "status"), Some("parked"));
    assert_eq!(
        text(&f4, "park_reason"),
        Some("untriaged at the close of U1")
    );

    repo.triage("F3", &["--park", "a defect is not parked"])
        .failure();
    assert_eq!(repo.status("F3"), "open");

    // One refused id among several lands the rest and reports the refusal.
    let out = repo.triaged("F1,F3", &["--park", "later", "--expect-status", "open"]);
    assert_eq!(out["applied"][0]["id"], "F1");
    assert_eq!(out["refused"][0]["id"], "F3");
    assert_eq!(repo.status("F1"), "parked");
    assert_eq!(repo.status("F3"), "open");
}

#[test]
fn convert_advisory_mints_routed_cleanup() {
    let repo = Repo::new();
    let payload = repo.staged(
        "convert-F1.ndjson",
        &format!(
            "{}\n",
            json!({
                "edit": "mention the default path before --fast",
                "direction": "change",
                "old": "Run with `--fast`.",
                "effort": "trivial",
            })
        ),
    );
    let args = [
        "--convert",
        "cleanup",
        "--ndjson",
        &payload,
        "--expect-status",
        "open",
    ];
    let out = repo.triaged("F1", &args);
    assert_eq!(
        out["applied"],
        json!([{"id": "F1", "from": "open", "status": "converted", "converted_to": "F5"}])
    );
    assert_eq!(
        out["minted"],
        json!([{"id": "F5", "kind": "cleanup", "severity": null, "route": "verifier", "status": "unverified"}])
    );

    let f1 = repo.finding("F1");
    assert_eq!(text(&f1, "status"), Some("converted"));
    assert_eq!(text(&f1, "converted_to"), Some("F5"));
    let f5 = repo.finding("F5");
    assert_eq!(text(&f5, "kind"), Some("cleanup"));
    assert_eq!(text(&f5, "route"), Some("verifier"));
    assert_eq!(text(&f5, "status"), Some("unverified"));
    assert_eq!(text(&f5, "lens"), Some("contrarian"));
    assert_eq!(text(&f5, "file"), Some("docs/guide.md"));
    assert_eq!(text(&f5, "run"), Some("U1"));
    assert_eq!(text(&f5, "cell"), Some("C1"));
    assert_eq!(f5["related"][0].as_str(), Some("F1"));
    let verdicts = repo.store()["verdicts"].as_array().unwrap().clone();
    assert_eq!(verdicts.len(), 1);
    assert_eq!(text(&verdicts[0], "finding"), Some("F5"));
    assert_eq!(text(&verdicts[0], "by"), Some("orchestrator"));
    assert_eq!(text(&verdicts[0], "citation"), Some("docs/guide.md:3"));

    // A replay reports the replacement already minted and mints nothing.
    let out = repo.triaged("F1", &args);
    assert_eq!(out["unchanged"], json!(["F1"]));
    assert_eq!(out["minted"][0]["id"], "F5");
    assert_eq!(repo.store()["findings"].as_array().unwrap().len(), 5);

    // An edit to executable code routes to the verifier.
    let payload = repo.staged(
        "convert-F2.ndjson",
        &format!(
            "{}\n",
            json!({
                "edit": "return an iterator",
                "direction": "change",
                "old": "const LIMIT",
                "effort": "small",
            })
        ),
    );
    let out = repo.triaged("F2", &["--convert", "cleanup", "--ndjson", &payload]);
    assert_eq!(out["minted"][0]["route"], "verifier");

    // A replacement the field catalogue refuses writes nothing.
    let payload = repo.staged("convert-F4.ndjson", "{\"direction\": \"change\"}\n");
    repo.triage("F4", &["--convert", "cleanup", "--ndjson", &payload])
        .failure();
    assert_eq!(repo.status("F4"), "open");
    assert_eq!(repo.store()["findings"].as_array().unwrap().len(), 6);
}

#[test]
fn convert_refuses_old_absent_at_anchor() {
    let repo = Repo::new();
    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    let payload = repo.staged(
        "convert-F1.ndjson",
        &format!(
            "{}\n",
            json!({
                "edit": "mention the default path before --fast",
                "direction": "change",
                "old": "Run with `--slow`.",
                "effort": "trivial",
            })
        ),
    );
    let out = repo
        .triage("F1", &["--convert", "cleanup", "--ndjson", &payload])
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(
        stderr.contains("`old` does not occur in docs/guide.md"),
        "refusal names the missing `old`: {stderr}"
    );
    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(before, after, "a refused conversion writes nothing");
}

/// Finishes U1 and adds run `U2` of `family`, `finished` when given.
fn second_run(doc: &mut toml::Value, family: &str, finished: Option<&str>) {
    let runs = doc["runs"].as_array_mut().unwrap();
    runs[0]
        .as_table_mut()
        .unwrap()
        .insert("finished".into(), "2026-10-12T11:00:00Z".into());
    let mut u2 = runs[0].as_table().unwrap().clone();
    u2.remove("finished");
    u2.insert("id".into(), "U2".into());
    u2.insert("family".into(), family.into());
    u2.insert("started".into(), "2026-10-13T09:00:00Z".into());
    if let Some(at) = finished {
        u2.insert("finished".into(), at.into());
    }
    runs.push(toml::Value::Table(u2));
}

fn convert_payload(repo: &Repo) -> String {
    repo.staged(
        "convert-F1.ndjson",
        &format!(
            "{}\n",
            json!({
                "edit": "mention the default path before --fast",
                "direction": "change",
                "old": "Run with `--fast`.",
                "effort": "trivial",
            })
        ),
    )
}

fn refused_with(repo: &Repo, args: &[&str], needle: &str) {
    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    let out = repo.triage("F1", args).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains(needle), "{args:?}: {stderr}");
    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(
        before, after,
        "{args:?}: a refused conversion writes nothing"
    );
}

#[test]
fn convert_refuses_a_finished_run() {
    let repo = Repo::new();
    repo.rewrite(|doc| second_run(doc, "code", Some("2026-10-13T10:00:00Z")));
    let payload = convert_payload(&repo);
    let convert = ["--convert", "cleanup", "--ndjson", payload.as_str()];

    refused_with(&repo, &convert, "U1, which is finished");
    let named = |run: &'static str| [&convert[..], &["--run", run]].concat();
    refused_with(&repo, &named("U2"), "--run U2 is finished");
    refused_with(&repo, &named("U9"), "no run U9 in this store");

    let out = cli(&repo.root)
        .args(["--error-format", "json", "review", "triage", "F1"])
        .args(["--scope", SCOPE])
        .args(named("U9"))
        .assert()
        .failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    assert_eq!(err["kind"], "not_found");
}

#[test]
fn convert_into_open_run() {
    let repo = Repo::new();
    repo.rewrite(|doc| second_run(doc, "code", None));
    let payload = convert_payload(&repo);
    let out = repo.triaged(
        "F1",
        &["--convert", "cleanup", "--ndjson", &payload, "--run", "U2"],
    );
    assert_eq!(out["minted"][0]["id"], "F5");
    assert_eq!(out["minted"][0]["status"], "unverified");

    let f5 = repo.finding("F5");
    assert_eq!(text(&f5, "run"), Some("U2"));
    assert_eq!(f5["seen_in"], toml::Value::Array(vec!["U2".into()]));
    assert_eq!(text(&f5, "cell"), Some("C1"), "the advisory's cell is kept");
    assert_eq!(text(&f5, "status"), Some("unverified"));
    assert_eq!(text(&repo.finding("F1"), "status"), Some("converted"));
    let verdicts = repo.store()["verdicts"].as_array().unwrap().clone();
    assert_eq!(verdicts.len(), 1);
    assert_eq!(text(&verdicts[0], "finding"), Some("F5"));
    assert_eq!(text(&verdicts[0], "run"), Some("U2"));

    let finish = |root: &Path| {
        cli(root)
            .args(["review", "run", "finish", "U2", "--scope", SCOPE])
            .assert()
    };
    let out = finish(&repo.root).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains("unverified findings: F5"), "{stderr}");

    cli(&repo.root)
        .args(["review", "verdict", "F5", "--scope", SCOPE])
        .args(["--verdict", "confirmed", "--by", "checker"])
        .args([
            "--citation",
            "docs/guide.md:3",
            "--rationale",
            "the edit applies",
        ])
        .assert()
        .success();
    assert_ne!(repo.status("F5"), "unverified");
    finish(&repo.root).success();
}

#[test]
fn convert_refuses_a_foreign_family_run() {
    let repo = Repo::new();
    repo.rewrite(|doc| second_run(doc, "perf", None));
    let payload = convert_payload(&repo);
    refused_with(
        &repo,
        &["--convert", "cleanup", "--ndjson", &payload, "--run", "U2"],
        "--run U2 is a perf run; F1 is a code finding",
    );

    // An advisory whose run is open converts there and nowhere else.
    let repo = Repo::new();
    repo.rewrite(|doc| {
        second_run(doc, "code", None);
        doc["runs"][0].as_table_mut().unwrap().remove("finished");
    });
    let payload = convert_payload(&repo);
    refused_with(
        &repo,
        &["--convert", "cleanup", "--ndjson", &payload, "--run", "U2"],
        "U1, which is open",
    );
    let out = repo.triaged(
        "F1",
        &["--convert", "cleanup", "--ndjson", &payload, "--run", "U1"],
    );
    assert_eq!(text(&repo.finding("F5"), "run"), Some("U1"));
    assert_eq!(out["minted"][0]["id"], "F5");
}

#[test]
fn triage_refuses_a_settled_finding() {
    let repo = Repo::new();
    let before = repo.rewrite(|doc| {
        let f3 = doc["findings"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["id"].as_str() == Some("F3"))
            .unwrap();
        f3.as_table_mut()
            .unwrap()
            .insert("status".into(), "scheduled".into());
    });

    for args in [["--dismiss", "not a bug"], ["--reopen", "it is a bug"]] {
        let out = repo.triage("F3", &args).failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr);
        assert!(
            stderr.contains("F3 is scheduled; triage does not move a scheduled finding"),
            "{args:?}: {stderr}"
        );
        let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
        assert_eq!(before, after, "{args:?}: a settled row is not moved");
    }
}

#[test]
fn reopen_clears_the_resolution() {
    let repo = Repo::new();
    repo.rewrite(|doc| {
        let f3 = doc["findings"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["id"].as_str() == Some("F3"))
            .unwrap()
            .as_table_mut()
            .unwrap();
        f3.insert("status".into(), "resolved".into());
        f3.insert("resolution".into(), "fixed upstream".into());
    });

    let out = repo.triaged("F3", &["--reopen", "the fix regressed"]);
    assert_eq!(
        out["applied"],
        json!([{"id": "F3", "from": "resolved", "status": "open"}])
    );
    let f3 = repo.finding("F3");
    assert_eq!(text(&f3, "status"), Some("open"));
    assert_eq!(text(&f3, "reopen_reason"), Some("the fix regressed"));
    assert_eq!(text(&f3, "resolution"), None);
}

#[test]
fn backlog_ref_marks_backlogged() {
    let repo = Repo::new();
    let out = repo.triaged(
        "F2",
        &["--backlog-ref", "B-1a2b3c4d", "--expect-status", "open"],
    );
    assert_eq!(out["applied"][0]["status"], "backlogged");
    let f2 = repo.finding("F2");
    assert_eq!(text(&f2, "status"), Some("backlogged"));
    assert_eq!(text(&f2, "backlog_ref"), Some("B-1a2b3c4d"));

    repo.triage("F4", &["--backlog-ref", "1a2b3c4d"]).failure();
    assert_eq!(repo.status("F4"), "open");
}

/// Blocks F3 on `block`, with the detail each block needs.
fn block_f3(repo: &Repo, block: &str) {
    repo.rewrite(|doc| {
        let f3 = doc["findings"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|f| f["id"].as_str() == Some("F3"))
            .unwrap()
            .as_table_mut()
            .unwrap();
        f3.insert("blocked_on".into(), block.into());
        f3.insert(
            "blocked_missing".into(),
            "which limit callers expect".into(),
        );
        if block == "decision" {
            f3.insert(
                "blocked_options".into(),
                toml::Value::Array(vec![
                    "inclusive — matches the docs".into(),
                    "exclusive — matches the tests".into(),
                ]),
            );
        }
    });
}

#[test]
fn answer_unblocks_a_decision_finding_keeping_its_options() {
    let repo = Repo::new();
    block_f3(&repo, "decision");
    let answer = repo.staged("answer.md", "inclusive; the docs are the contract\r\n");
    let out = repo.triaged("F3", &["--answer-file", &answer]);
    assert_eq!(out["mode"], "answer", "{out}");
    assert_eq!(out["applied"][0]["status"], "open", "{out}");

    let f3 = repo.finding("F3");
    assert_eq!(text(&f3, "status"), Some("open"));
    assert_eq!(f3.get("blocked_on"), None);
    assert_eq!(f3.get("blocked_missing"), None);
    assert_eq!(
        f3["blocked_options"].as_array().map(Vec::len),
        Some(2),
        "the options stay beside the answer"
    );
    assert_eq!(
        text(&f3, "decision_answer"),
        Some("inclusive; the docs are the contract")
    );
    assert_eq!(text(&f3, "unblocked_by"), Some("user"));

    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    let replay = repo.triaged("F3", &["--answer-file", &answer]);
    assert_eq!(replay["unchanged"], json!(["F3"]), "{replay}");
    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(before, after, "a replayed answer writes nothing");
}

#[test]
fn answer_is_refused_on_a_finding_not_blocked_on_a_decision() {
    let repo = Repo::new();
    let answer = repo.staged("answer.md", "inclusive");
    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();

    let refused = repo.triage("F3", &["--answer-file", &answer]).failure();
    let err = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
    assert!(err.contains("F3 is not blocked"), "{err}");

    block_f3(&repo, "evidence");
    let blocked = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    let refused = repo.triage("F3", &["--answer-file", &answer]).failure();
    let err = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
    assert!(err.contains("blocked on evidence"), "{err}");
    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(blocked, after, "a refused answer writes nothing");
    assert_ne!(before, blocked);

    repo.triage(
        "F3",
        &["--answer-file", &answer, "--trigger", "next release"],
    )
    .failure();
    let empty = repo.staged("empty.md", " \r\n");
    repo.triage("F3", &["--answer-file", &empty]).failure();
}

#[test]
fn answer_is_refused_on_a_decision_blocked_finding_that_is_not_open() {
    for status in ["refuted", "unverified"] {
        let repo = Repo::new();
        block_f3(&repo, "decision");
        let staged = repo.rewrite(|doc| {
            let f3 = doc["findings"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|f| f["id"].as_str() == Some("F3"))
                .unwrap()
                .as_table_mut()
                .unwrap();
            f3.insert("status".into(), status.into());
        });
        let answer = repo.staged("answer.md", "inclusive");

        let refused = repo.triage("F3", &["--answer-file", &answer]).failure();
        let err = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        assert!(
            err.contains("--answer-file answers an open finding"),
            "{status}: {err}"
        );

        let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
        assert_eq!(staged, after, "{status}: a refused answer writes nothing");
        let f3 = repo.finding("F3");
        assert_eq!(text(&f3, "blocked_on"), Some("decision"));
        assert_eq!(text(&f3, "status"), Some(status));
    }
}

const OWN_TARGET: &str = "task:fix-limit.spec.outcome";

/// Adds plan run `P1` with open plan defects `F5` (targeted), `F6` (no
/// target) and `F7` (targeted), and `F8`, resolved by a `review apply`.
fn plan_findings(repo: &Repo) {
    repo.rewrite(|doc| {
        let mut p1 = doc["runs"][0].as_table().unwrap().clone();
        p1.insert("id".into(), "P1".into());
        p1.insert("command".into(), "review-plan".into());
        p1.insert("family".into(), "plan".into());
        doc["runs"]
            .as_array_mut()
            .unwrap()
            .push(toml::Value::Table(p1));
        let plan = |id: &str, target: Option<&str>| {
            let mut row = toml::map::Map::new();
            for (key, value) in [
                ("id", id),
                ("run", "P1"),
                ("cell", "C1"),
                ("family", "plan"),
                ("kind", "defect"),
                ("lens", "feasibility"),
                ("route", "verifier"),
                ("file", ".claude/flows/f/tasks.toml"),
                ("summary", "the outcome is unreachable"),
                ("severity", "major"),
                ("status", "open"),
            ] {
                row.insert(key.into(), value.into());
            }
            if let Some(target) = target {
                row.insert("target".into(), target.into());
            }
            row
        };
        let mut f8 = plan("F8", Some("decision:D1.why"));
        f8.insert("status".into(), "resolved".into());
        let mut applied = toml::map::Map::new();
        applied.insert("target".into(), "decision:D1.why".into());
        applied.insert("by".into(), "tool".into());
        f8.insert("applied".into(), toml::Value::Table(applied));
        let findings = doc["findings"].as_array_mut().unwrap();
        for row in [
            plan("F5", Some(OWN_TARGET)),
            plan("F6", None),
            plan("F7", Some("decision:D2.decision")),
            f8,
        ] {
            findings.push(toml::Value::Table(row));
        }
    });
}

fn list<'a>(row: &'a toml::Value, key: &str) -> Option<Vec<&'a str>> {
    row.get(key)?
        .as_array()
        .map(|items| items.iter().filter_map(toml::Value::as_str).collect())
}

fn store_text(repo: &Repo) -> String {
    fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap()
}

#[test]
fn triage_addressed_records_targets() {
    let repo = Repo::new();
    plan_findings(&repo);

    let out = repo.triaged("F5", &["--addressed", "rewrote the outcome by hand"]);
    assert_eq!(out["mode"], "addressed", "{out}");
    assert_eq!(
        out["applied"],
        json!([{"id": "F5", "from": "open", "status": "resolved"}])
    );
    let f5 = repo.finding("F5");
    assert_eq!(text(&f5, "status"), Some("resolved"));
    assert_eq!(text(&f5, "resolution"), Some("rewrote the outcome by hand"));
    assert!(f5.get("resolved").is_some(), "the resolve date is stamped");
    assert_eq!(list(&f5, "addressed"), Some(vec![OWN_TARGET]));

    let before = store_text(&repo);
    let replay = repo.triaged("F5", &["--addressed", "rewrote the outcome by hand"]);
    assert_eq!(replay["unchanged"], json!(["F5"]), "{replay}");
    assert_eq!(before, store_text(&repo), "a replay writes nothing");

    let reason = repo.staged("addressed.md", "split the decision by hand\r\n");
    repo.triaged(
        "F6",
        &[
            "--addressed-file",
            &reason,
            "--targets",
            "decision:D2.why,task:fix-limit.spec.constraints",
        ],
    );
    let f6 = repo.finding("F6");
    assert_eq!(text(&f6, "resolution"), Some("split the decision by hand"));
    assert_eq!(
        list(&f6, "addressed"),
        Some(vec!["decision:D2.why", "task:fix-limit.spec.constraints"])
    );
}

#[test]
fn triage_addressed_refuses_the_whole_set() {
    let repo = Repo::new();
    plan_findings(&repo);
    let before = store_text(&repo);
    let refused = |ids: &str, args: &[&str], needle: &str| {
        let out = repo.triage(ids, args).failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr);
        assert!(stderr.contains(needle), "{ids} {args:?}: {stderr}");
        assert_eq!(before, store_text(&repo), "{ids} {args:?}: nothing written");
    };

    refused("F7,F6", &["--addressed", "by hand"], "F6 has no target");
    refused(
        "F7,F3",
        &["--addressed", "by hand", "--targets", OWN_TARGET],
        "--addressed applies to plan findings; F3 is a code finding",
    );
    refused(
        "F7",
        &[
            "--addressed",
            "by hand",
            "--targets",
            "task:fix-limit.title",
        ],
        "--targets",
    );
    repo.triage("F7", &["--dismiss", "noise", "--targets", OWN_TARGET])
        .failure();
    assert_eq!(repo.status("F7"), "open");
}

#[test]
fn reopen_clears_addressed() {
    let repo = Repo::new();
    plan_findings(&repo);
    repo.triaged("F5", &["--addressed", "fixed by hand"]);
    assert!(repo.finding("F5").get("addressed").is_some());

    repo.triaged("F5", &["--reopen", "the hand edit missed a case"]);
    let f5 = repo.finding("F5");
    assert_eq!(text(&f5, "status"), Some("open"));
    assert_eq!(f5.get("addressed"), None, "{f5:?}");
    assert_eq!(text(&f5, "resolution"), None);
}

#[test]
fn recheck_targets_union_applied_and_addressed() {
    let repo = Repo::new();
    plan_findings(&repo);
    repo.triaged("F5", &["--addressed", "fixed by hand"]);
    repo.triaged(
        "F7",
        &[
            "--addressed",
            "fixed by hand",
            "--targets",
            &format!("decision:D1.why,{OWN_TARGET}"),
        ],
    );
    let recheck = |run: &str| {
        cli(&repo.root)
            .args(["review", "recheck-targets", "--run", run, "--scope", SCOPE])
            .assert()
    };
    let out = recheck("P1").success();
    let out: JsonValue = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(
        out,
        json!({
            "run": "P1",
            "targets": ["decision:D1.why", OWN_TARGET],
        })
    );

    let out = recheck("U1").success();
    let out: JsonValue = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(out, json!({"run": "U1", "targets": []}));
    recheck("P9").failure();
}

fn convert_f1(repo: &Repo) {
    let payload = repo.staged(
        "convert-from.ndjson",
        &format!(
            "{}
",
            json!({
                "edit": "mention the default path before --fast",
                "direction": "change",
                "old": "Run with `--fast`.",
                "effort": "trivial",
            })
        ),
    );
    repo.triaged(
        "F1",
        &[
            "--convert",
            "cleanup",
            "--ndjson",
            &payload,
            "--expect-status",
            "open",
        ],
    );
}

#[test]
fn converted_from_names_the_advisory_on_the_minted_row() {
    let repo = Repo::new();
    convert_f1(&repo);
    assert_eq!(text(&repo.finding("F5"), "converted_from"), Some("F1"));
    assert_eq!(text(&repo.finding("F1"), "converted_to"), Some("F5"));
    assert_eq!(text(&repo.finding("F1"), "converted_from"), None);
}

#[test]
fn converted_from_shows_in_the_verifier_projection() {
    let repo = Repo::new();
    convert_f1(&repo);
    let out = cli(&repo.root)
        .args([
            "review", "show", "F5", "--scope", SCOPE, "--for", "verifier",
        ])
        .assert()
        .success();
    let shown: JsonValue = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(shown["items"][0]["converted_from"], "F1", "{shown}");
    assert_eq!(
        shown["items"][0]["edit"], "mention the default path before --fast",
        "{shown}"
    );
    assert_eq!(shown["items"][0]["old"], "Run with `--fast`.", "{shown}");
}

/// Adds open code run U2 with defect F9, which belongs to U2 alone.
fn run_with_f9(repo: &Repo) {
    repo.rewrite(|doc| {
        second_run(doc, "code", None);
        let table = doc.as_table_mut().unwrap();
        let finding: toml::Value = toml::from_str(
            "id = \"F9\"\nrun = \"U2\"\ncell = \"C1\"\nfamily = \"code\"\nkind = \"defect\"\n\
             lens = \"correctness\"\nroute = \"verifier\"\nfile = \"src/lib.rs\"\nline = 2\n\
             summary = \"the limit overflows\"\nseverity = \"major\"\nstatus = \"open\"\n",
        )
        .unwrap();
        table["findings"].as_array_mut().unwrap().push(finding);
    });
}

fn run_row(repo: &Repo, id: &str) -> toml::Value {
    repo.store()["runs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"].as_str() == Some(id))
        .unwrap_or_else(|| panic!("no run {id}"))
        .clone()
}

fn picks_of(repo: &Repo, run: &str) -> Option<Vec<String>> {
    run_row(repo, run).get("apply_picks").map(|list| {
        list.as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    })
}

#[test]
fn picks_recorded_on_the_run_and_no_status_changed() {
    let repo = Repo::new();
    let out = repo.triaged("F3,F2", &["--picks"]);
    assert_eq!(
        out,
        json!({"ok": true, "mode": "picks", "run": "U1", "apply_picks": ["F3", "F2"], "unchanged": false})
    );
    assert_eq!(picks_of(&repo, "U1"), Some(vec!["F3".into(), "F2".into()]));
    assert_eq!(repo.status("F3"), "open");
    assert_eq!(repo.status("F2"), "open");

    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    let replay = repo.triaged("F3,F2", &["--picks"]);
    assert_eq!(replay["unchanged"], true, "{replay}");
    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(before, after, "a replay writes nothing");
}

#[test]
fn picks_a_second_call_replaces_the_first() {
    let repo = Repo::new();
    repo.triaged("F3,F2", &["--picks"]);
    let out = repo.triaged("F4", &["--picks"]);
    assert_eq!(out["apply_picks"], json!(["F4"]));
    assert_eq!(picks_of(&repo, "U1"), Some(vec!["F4".into()]));
}

#[test]
fn picks_run_selects_the_run() {
    let repo = Repo::new();
    run_with_f9(&repo);
    repo.rewrite(|doc| {
        let findings = doc["findings"].as_array_mut().unwrap();
        let f3 = findings
            .iter_mut()
            .find(|f| f["id"].as_str() == Some("F3"))
            .unwrap();
        f3.as_table_mut().unwrap().insert(
            "seen_in".into(),
            toml::Value::Array(vec!["U1".into(), "U2".into()]),
        );
    });
    let out = repo.triaged("F3", &["--picks", "--run", "U1"]);
    assert_eq!(out["run"], "U1");
    assert_eq!(picks_of(&repo, "U1"), Some(vec!["F3".into()]));
    assert_eq!(picks_of(&repo, "U2"), None);

    let shared = repo.triaged("F3,F9", &["--picks"]);
    assert_eq!(shared["run"], "U2", "the run every pick belongs to");
    assert_eq!(picks_of(&repo, "U2"), Some(vec!["F3".into(), "F9".into()]));

    let out = repo.triage("F2", &["--picks", "--run", "U2"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains("F2 (run U1)"), "{stderr}");
    repo.triage("F3", &["--picks", "--run", "U7"]).failure();
}

#[test]
fn picks_spanning_runs_without_run_refused() {
    let repo = Repo::new();
    run_with_f9(&repo);
    let before = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    let out = repo.triage("F3,F9", &["--picks"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains("U1, U2"), "names the runs: {stderr}");
    assert!(stderr.contains("--run"), "{stderr}");
    let after = fs::read_to_string(common::scope_review_store_path(&repo.root, SCOPE)).unwrap();
    assert_eq!(before, after, "a refused call writes nothing");
}

#[test]
fn picks_an_unknown_id_refused() {
    let repo = Repo::new();
    let out = repo.triage("F3,F77", &["--picks"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains("F77"), "{stderr}");
    assert_eq!(picks_of(&repo, "U1"), None);
    repo.triage("F3", &["--picks", "--expect-status", "open"])
        .failure();
    repo.triage("F3", &["--picks", "--dismiss", "no"]).failure();
}

#[test]
fn picks_run_show_and_list_print_apply_picks() {
    let repo = Repo::new();
    let read = |args: &[&str]| -> JsonValue {
        let out = cli(&repo.root)
            .args(["review", "run"])
            .args(args)
            .args(["--scope", SCOPE])
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).unwrap()
    };
    assert!(read(&["show", "U1"])["apply_picks"].is_null());
    assert!(read(&["list"])["runs"][0]["apply_picks"].is_null());
    repo.triaged("F3,F4", &["--picks"]);
    assert_eq!(read(&["show", "U1"])["apply_picks"], json!(["F3", "F4"]));
    assert_eq!(
        read(&["list"])["runs"][0]["apply_picks"],
        json!(["F3", "F4"])
    );
}
