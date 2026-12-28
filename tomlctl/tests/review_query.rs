//! `tomlctl review list` and `review show` against a sandbox whose store is
//! seeded by hand, with a temp-dir catalogue and claude dir for the paths a
//! finder's assignment carries.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{cli, parse_json_error_envelope, sandbox, scope_review_store_path};
use serde_json::Value as JsonValue;

const SCOPE: &str = "t";

const FINDINGS: &str = r#"
[[findings]]
id = "F1"
run = "U1"
cell = "C1"
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/review/lib.rs"
line = 30
symbol = "lib::limit"
summary = "the limit is off by one"
severity = "major"
failure_scenario = "a nine-row input returns eight rows"
fix = "compare with <= instead of <"
fix_shape = "edits"
effort = "small"
counter = "a caller that pads the input"
grade = "high"
evidence = ["src/review/lib.rs:30 compares with <"]
status = "open"

[[findings]]
id = "F2"
run = "U1"
cell = "C1"
family = "code"
kind = "cleanup"
lens = "correctness"
route = "checker"
file = "src/review/guide.md"
line = 3
summary = "stale flag in the guide"
edit = "drop the --fast line"
direction = "remove"
old = "--fast"
effort = "trivial"
status = "unverified"

[[findings]]
id = "F3"
run = "U1"
cell = "C1"
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/other.rs"
line = 4
summary = "outside the slice"
severity = "minor"
status = "open"

[[findings]]
id = "F4"
run = "U1"
cell = "C1"
family = "code"
kind = "cleanup"
lens = "correctness"
route = "checker"
file = "src/review/lib.rs"
line = 8
summary = "a withdrawn row"
status = "superseded"

[[findings]]
id = "F5"
run = "U1"
cell = "C1"
family = "code"
kind = "advisory"
lens = "correctness"
route = "none"
file = "src/review/store.rs"
summary = "the lock could be per-cell"
angle = "risk"
rationale = "contention grows with agents"
adoption_cost = "a store format change"
status = "open"

[[findings]]
id = "F6"
run = "U1"
cell = "C1"
family = "code"
kind = "advisory"
lens = "correctness"
route = "none"
file = "README.md"
summary = "swap the TOML store for SQLite"
angle = "alternative"
rationale = "concurrent writers"
alternative = "lumina's store"
adoption_cost = "a migration"
status = "open"

[[verdicts]]
finding = "F1"
run = "U1"
by = "verifier"
seat = 1
verdict = "confirmed"
citation = "src/review/lib.rs:30"
rationale = "reproduced with nine rows"

[[verdicts]]
finding = "F1"
run = "U1"
by = "audit"
verdict = "refuted"
citation = "src/review/lib.rs:12-13"
rationale = "callers cap the input"
"#;

struct Repo {
    _dir: tempfile::TempDir,
    _home: tempfile::TempDir,
    root: PathBuf,
    claude_dir: PathBuf,
    builtin: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let (dir, root) = sandbox();
        let home = tempfile::tempdir().unwrap();
        // Not canonicalised: a `\\?\` path takes no `/` separators, and the
        // store records the catalogue root `/`-separated.
        let claude_dir = home.path().join(".claude");
        let builtin = claude_dir.join("skills/review-lenses");
        write_catalogue(&builtin);
        let store = format!("{}{}{FINDINGS}", run_row(&builtin), cell_row(&builtin));
        let path = scope_review_store_path(&root, SCOPE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, store).unwrap();
        Self {
            _dir: dir,
            _home: home,
            root,
            claude_dir,
            builtin,
        }
    }

    fn review(&self, args: &[&str]) -> assert_cmd::assert::Assert {
        cli(&self.root)
            .env("CLAUDE_CONFIG_DIR", &self.claude_dir)
            .args(["--error-format", "json", "review"])
            .args(args)
            .args(["--scope", SCOPE])
            .assert()
    }

    fn json(&self, args: &[&str]) -> JsonValue {
        let out = self.review(args).success();
        serde_json::from_slice(&out.get_output().stdout).expect("review prints JSON")
    }

    fn show(&self, ids: &str, role: &str) -> Vec<JsonValue> {
        let out = self.json(&["show", ids, "--for", role]);
        out["items"].as_array().cloned().expect("show lists items")
    }
}

fn slash(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn write_catalogue(builtin: &Path) {
    let entries = [
        (
            "lenses/correctness.md",
            "+++\nid = \"correctness\"\nstatus = \"stable\"\n+++\n## Question\nWrong output?\n",
        ),
        (
            "facets/rust.md",
            "+++\nid = \"rust\"\nstatus = \"stable\"\n+++\n## General\nRust notes.\n",
        ),
        (
            "methods/trace.md",
            "+++\nid = \"trace\"\nstatus = \"stable\"\n+++\n## Steps\nTrace it.\n",
        ),
    ];
    for (rel, text) in entries {
        let path = builtin.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    fs::write(builtin.join("vocabulary.toml"), "").unwrap();
}

fn run_row(builtin: &Path) -> String {
    format!(
        "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review\"\nfamily = \"code\"\n\
         depth = \"standard\"\nstarted = \"2026-10-12T10:00:00Z\"\n\
         catalogue = {{ builtin = \"{}\" }}\n\
         baselines = {{ lint-baseline = \"logs/lint.txt\", profile-baseline = \"none — no profiler\" }}\n\n",
        slash(builtin)
    )
}

fn cell_row(builtin: &Path) -> String {
    format!(
        "[[cells]]\nid = \"C1\"\nrun = \"U1\"\nwave = 1\nslice = [\"src/review/**\"]\n\
         concerns = [\"correctness\"]\nquestion = \"does the limit hold?\"\nagent = \"review-finder\"\n\
         reason = \"proposed\"\n\
         bound = [{{ concern = \"correctness\", hash = \"9c1e\", path = \"{}/lenses/correctness.md\", \
         methods = [\"trace\"] }}]\n\
         facets = [\"rust\"]\nstatus = \"assigned\"\n\n",
        slash(builtin)
    )
}

fn ids(rows: &JsonValue) -> Vec<String> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn list_in_glob_filters_prior() {
    let repo = Repo::new();
    let out = repo.json(&["list", "--in", "src/review/**", "--for", "finder"]);
    assert_eq!(
        ids(&out["findings"]),
        ["F1", "F2", "F5"],
        "only the slice's rows, superseded ones left out: {out}"
    );
    let first = &out["findings"][0];
    for withheld in ["lens", "severity", "failure_scenario", "grade", "route"] {
        assert!(
            first.get(withheld).is_none(),
            "PRIOR shows {withheld}: {first}"
        );
    }
    assert_eq!(first["status"], "open");

    let dir = repo.json(&["list", "--in", "src/review", "--kind", "defect"]);
    assert_eq!(ids(&dir["findings"]), ["F1"], "{dir}");
    let checker = repo.json(&[
        "list",
        "--status",
        "unverified",
        "--route",
        "checker",
        "--for",
        "orchestrator",
    ]);
    assert_eq!(ids(&checker["findings"]), ["F2"], "{checker}");
    assert_eq!(checker["findings"][0]["cell"], "C1");
    assert_eq!(checker["findings"][0]["route"], "checker");

    let refused = repo.review(&["list", "--status", "opne"]).failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&refused.get_output().stderr));
    assert_eq!(err["kind"], "validation");
}

#[test]
fn a_field_the_role_never_prints_is_refused_with_the_roles_that_do() {
    let repo = Repo::new();
    let refused = |args: &[&str]| -> String {
        let out = repo.review(args).failure();
        let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
        assert_eq!(err["kind"], "validation", "{args:?}: {err}");
        err["message"].as_str().unwrap().to_string()
    };

    let edit_roles = "--for verifier, checker, implementer, audit";
    for args in [
        &["list", "--select", "id,instances"][..],
        &["list", "--count-by", "instances"],
        &["list", "--lens", "no-such-lens", "--select", "id,instances"],
        &["list", "--where-missing", "instances", "--count"],
        &[
            "show",
            "F2",
            "--for",
            "orchestrator",
            "--select",
            "instances.0",
        ],
    ] {
        let message = refused(args);
        assert!(message.contains("`instances`"), "{args:?}: {message}");
        assert!(message.contains(edit_roles), "{args:?}: {message}");
    }

    for args in [
        &["list", "--for", "implementer", "--where-in", "status=open"][..],
        &[
            "show",
            "F1",
            "--for",
            "implementer",
            "--where",
            "status=open",
        ],
    ] {
        let message = refused(args);
        assert!(message.contains("`status`"), "{message}");
        assert!(
            message.contains("--for finder, orchestrator, report"),
            "{message}"
        );
    }
}

#[test]
fn a_field_the_role_prints_on_some_rows_is_accepted() {
    let repo = Repo::new();
    let absent = repo.json(&["list", "--select", "id,owner"]);
    assert_eq!(
        ids(&absent["findings"]),
        ["F1", "F2", "F3", "F5", "F6"],
        "{absent}"
    );
    assert!(absent["findings"][0].get("owner").is_none(), "{absent}");

    repo.json(&["list", "--select", "id,failure_scenario"]);
    repo.json(&["list", "--for", "verifier", "--select", "id,instances"]);

    // `evidence` here is a key of the counts, not a field of the rows.
    with_blocked_rows(&repo);
    let counts = repo.json(&["list", "--count-by", "blocked_on", "--select", "evidence"]);
    assert_eq!(counts["evidence"], 1, "{counts}");

    // A name outside the finding fields keeps the shared unknown-path rules.
    repo.json(&["list", "--select", "id,no_such_field"]);
    repo.review(&["list", "--select", "no_such_field"])
        .failure();
}

#[test]
fn a_cell_field_is_accepted_when_the_ids_name_a_cell() {
    let repo = Repo::new();
    let cell = repo.json(&["show", "C1", "--for", "finder", "--select", "id,slice"]);
    assert_eq!(ids(&cell["items"]), ["C1"], "{cell}");
    let both = repo.json(&["show", "F1,C1", "--for", "report", "--select", "id,agent"]);
    assert_eq!(ids(&both["items"]), ["F1", "C1"], "{both}");
}

/// Three blocked defects beside the fixture: F7 a legacy `needs-plan` row in
/// another run, F8 blocked on evidence, F9 blocked on design.
fn with_blocked_rows(repo: &Repo) {
    let path = scope_review_store_path(&repo.root, SCOPE);
    let mut store = fs::read_to_string(&path).unwrap();
    store.push_str(
        "\n[[findings]]\nid = \"F7\"\nrun = \"U2\"\ncell = \"C9\"\nfamily = \"code\"\nkind = \"defect\"\n\
         lens = \"correctness\"\nroute = \"verifier\"\nfile = \"src/a.rs\"\nline = 1\n\
         summary = \"needs a redesign\"\nseverity = \"major\"\nfix_shape = \"needs-plan\"\nstatus = \"open\"\n\
         \n[[findings]]\nid = \"F8\"\nrun = \"U1\"\ncell = \"C1\"\nfamily = \"code\"\nkind = \"defect\"\n\
         lens = \"correctness\"\nroute = \"verifier\"\nfile = \"src/b.rs\"\nline = 2\n\
         summary = \"which caller pads is unknown\"\nseverity = \"major\"\nblocked_on = \"evidence\"\n\
         blocked_missing = \"whether any caller pads the input\"\nstatus = \"open\"\n\
         \n[[findings]]\nid = \"F9\"\nrun = \"U1\"\ncell = \"C1\"\nfamily = \"code\"\nkind = \"defect\"\n\
         lens = \"correctness\"\nroute = \"verifier\"\nfile = \"src/c.rs\"\nline = 3\n\
         summary = \"the limit belongs to the parser\"\nseverity = \"major\"\nblocked_on = \"design\"\n\
         blocked_missing = \"an owner for the limit\"\nblocked_contract = \"the parser exports the limit\"\n\
         status = \"open\"\n",
    );
    fs::write(&path, store).unwrap();
}

#[test]
fn list_filters_by_blocked_on_with_any_and_none() {
    let repo = Repo::new();
    with_blocked_rows(&repo);

    let evidence = repo.json(&["list", "--blocked-on", "evidence"]);
    assert_eq!(ids(&evidence["findings"]), ["F8"], "{evidence}");
    let any = repo.json(&["list", "--blocked-on", "any"]);
    assert_eq!(ids(&any["findings"]), ["F7", "F8", "F9"], "{any}");
    let none = repo.json(&["list", "--blocked-on", "none"]);
    let fixable = ids(&none["findings"]);
    assert!(fixable.contains(&"F1".to_string()), "{none}");
    for blocked in ["F7", "F8", "F9"] {
        assert!(!fixable.contains(&blocked.to_string()), "{none}");
    }

    let refused = repo.review(&["list", "--blocked-on", "plan"]).failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&refused.get_output().stderr));
    assert_eq!(err["kind"], "validation");
    repo.review(&["list", "--fix-shape", "needs-plan"])
        .failure();
}

#[test]
fn list_reads_a_legacy_needs_plan_row_as_blocked_on_design() {
    let repo = Repo::new();
    with_blocked_rows(&repo);
    let design = repo.json(&["list", "--blocked-on", "design"]);
    assert_eq!(ids(&design["findings"]), ["F7", "F9"], "{design}");
}

#[test]
fn show_for_verifier_omits_grade_and_fix() {
    let repo = Repo::new();
    let out = repo.json(&["show", "F1", "--for", "verifier"]);
    let row = &out["items"][0];
    for withheld in ["grade", "fix", "fix_shape", "effort", "status"] {
        assert!(
            row.get(withheld).is_none(),
            "verifier sees {withheld}: {row}"
        );
    }
    for shown in [
        "failure_scenario",
        "counter",
        "evidence",
        "severity",
        "lens",
    ] {
        assert!(row.get(shown).is_some(), "verifier misses {shown}: {row}");
    }
    let verifying = out["references"]["verifying"].as_str().unwrap();
    assert_eq!(
        verifying,
        format!(
            "{}/skills/review-method/references/verifying.md",
            slash(&repo.claude_dir)
        )
    );

    let implementer = &repo.show("F1", "implementer")[0];
    assert_eq!(implementer["fix"], "compare with <= instead of <");
    assert!(implementer.get("grade").is_none(), "{implementer}");
}

#[test]
fn show_for_audit_inlines_cited_lines() {
    let repo = Repo::new();
    let body: String = (1..=40).map(|n| format!("line {n}\r\n")).collect();
    let file = repo.root.join("src/review/lib.rs");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, body).unwrap();

    let row = &repo.show("F1", "audit")[0];
    assert_eq!(row["verdicts"].as_array().unwrap().len(), 2, "{row}");
    let excerpts = row["excerpts"].as_array().unwrap();
    let cited = excerpts
        .iter()
        .find(|e| e["citation"] == "src/review/lib.rs:30")
        .unwrap_or_else(|| panic!("no excerpt for the citation: {row}"));
    let lines: Vec<&str> = cited["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l.as_str().unwrap())
        .collect();
    let expected: Vec<String> = (25..=35).map(|n| format!("{n}: line {n}")).collect();
    assert_eq!(lines, expected);
    let range = excerpts
        .iter()
        .find(|e| e["citation"] == "src/review/lib.rs:12-13")
        .unwrap_or_else(|| panic!("no excerpt for the range: {row}"));
    assert_eq!(range["lines"][0], "7: line 7");
    assert_eq!(range["lines"].as_array().unwrap().len(), 12);
}

#[test]
fn the_backlog_projection_fills_the_new_fields() {
    let repo = Repo::new();
    let rows = repo.show("F5,F6", "backlog");
    assert_eq!(rows[0]["id"], "F5");
    assert_eq!(rows[0]["kind"], "question");
    assert_eq!(rows[0]["area"], "src/review");
    assert_eq!(rows[0]["origin"], "review");
    assert_eq!(rows[0]["summary"], "the lock could be per-cell");
    let problem = rows[0]["problem"].as_str().unwrap();
    assert!(
        problem.starts_with("contention grows with agents"),
        "{problem}"
    );
    assert_eq!(rows[0]["value"], "Adoption cost: a store format change");
    for not_backlog in ["angle", "rationale", "file", "lens", "status", "context"] {
        assert!(
            rows[0].get(not_backlog).is_none(),
            "{not_backlog}: {}",
            rows[0]
        );
    }
    assert_eq!(rows[1]["kind"], "direction");
    assert!(
        rows[1].get("area").is_none(),
        "a root file has no area: {}",
        rows[1]
    );
}

#[test]
fn show_cell_carries_bound_catalogue_paths() {
    let repo = Repo::new();
    let out = repo.json(&["show", "C1", "--for", "finder"]);
    let cell = &out["items"][0];
    let builtin = slash(&repo.builtin);
    assert_eq!(cell["slice"][0], "src/review/**");
    assert_eq!(cell["question"], "does the limit hold?");
    assert_eq!(
        cell["bound"][0]["path"],
        format!("{builtin}/lenses/correctness.md")
    );
    assert_eq!(cell["facet_paths"][0]["id"], "rust");
    assert_eq!(
        cell["facet_paths"][0]["path"],
        format!("{builtin}/facets/rust.md")
    );
    assert_eq!(cell["method_paths"][0]["id"], "trace");
    assert_eq!(
        cell["method_paths"][0]["path"],
        format!("{builtin}/methods/trace.md")
    );
    assert_eq!(cell["pack"], ".review-runs/scope-t/U1/pack.md");
    assert_eq!(cell["baselines"]["lint-baseline"], "logs/lint.txt");
    assert_eq!(cell["baselines"]["profile-baseline"], "none — no profiler");
    assert!(cell.get("agent").is_none(), "{cell}");
    assert_eq!(
        out["references"]["finding-kinds"],
        format!(
            "{}/skills/review-method/references/finding-kinds.md",
            slash(&repo.claude_dir)
        )
    );
    assert_eq!(
        out["references"]["plan-records"],
        format!(
            "{}/skills/review-method/references/plan-records.md",
            slash(&repo.claude_dir)
        )
    );

    let refused = repo.review(&["show", "C1", "--for", "verifier"]).failure();
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&refused.get_output().stderr));
    assert_eq!(err["kind"], "validation");
}

#[test]
fn show_cell_names_the_reviewed_documents_on_a_plan_run_only() {
    let repo = Repo::new();
    let cell = repo.json(&["show", "C1", "--for", "finder"]);
    assert!(cell["items"][0].get("plan_documents").is_none(), "{cell}");

    let store = scope_review_store_path(&repo.root, SCOPE);
    let text = fs::read_to_string(&store).expect("store");
    let plan_run = text.replacen(
        "family = \"code\"\ndepth",
        "family = \"plan\"\nscope = [\"docs/other/outline.md\", \"docs/other/detail.md\"]\ndepth",
        1,
    );
    assert_ne!(plan_run, text, "the fixture's run row moved");
    fs::write(&store, plan_run).expect("store");

    let cell = repo.json(&["show", "C1", "--for", "finder"]);
    assert_eq!(
        cell["items"][0]["plan_documents"],
        serde_json::json!(["docs/other/outline.md", "docs/other/detail.md"]),
        "{cell}"
    );
}

#[test]
fn show_cell_names_the_flow_only_in_flow_mode() {
    let repo = Repo::new();
    let scope_store = scope_review_store_path(&repo.root, SCOPE);
    let text = fs::read_to_string(&scope_store).expect("store");
    let plan_run = text.replacen("family = \"code\"\ndepth", "family = \"plan\"\ndepth", 1);
    assert_ne!(plan_run, text, "the fixture's run row moved");

    let flow = common::flow_dir(&repo.root, "demo");
    fs::create_dir_all(&flow).unwrap();
    fs::write(
        common::flow_review_store_path(&repo.root, "demo"),
        &plan_run,
    )
    .unwrap();
    let show = |repo: &Repo| -> JsonValue {
        let out = cli(&repo.root)
            .env("CLAUDE_CONFIG_DIR", &repo.claude_dir)
            .args(["--error-format", "json", "review", "show", "C1"])
            .args(["--for", "finder", "--slug", "demo"])
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).expect("review prints JSON")
    };

    let cell = show(&repo);
    assert!(cell["items"][0].get("flow").is_none(), "{cell}");

    fs::write(flow.join("plan.toml"), "").unwrap();
    let cell = show(&repo);
    assert_eq!(cell["items"][0]["flow"], "demo", "{cell}");

    // A flow-less scope store never carries the key.
    fs::write(&scope_store, plan_run).unwrap();
    let cell = repo.json(&["show", "C1", "--for", "finder"]);
    assert!(cell["items"][0].get("flow").is_none(), "{cell}");
}

#[test]
fn show_for_finder_cf_omits_the_pack() {
    let repo = Repo::new();
    let path = scope_review_store_path(&repo.root, SCOPE);
    let text = fs::read_to_string(&path).unwrap();
    let text = text
        .replacen(
            "agent = \"review-finder\"\n",
            "agent = \"review-finder-cf\"\n",
            1,
        )
        .replacen(
            "depth = \"standard\"\n",
            "depth = \"standard\"\nbase = \"e23b918\"\n",
            1,
        );
    fs::write(&path, text).unwrap();

    let cell = &repo.show("C1", "finder")[0];
    assert!(cell.get("pack").is_none(), "the cf cell has a pack: {cell}");
    assert_eq!(cell["base"], "e23b918", "{cell}");
    assert_eq!(cell["baselines"]["lint-baseline"], "logs/lint.txt");
    assert_eq!(cell["method_paths"][0]["id"], "trace");
}

#[test]
fn finder_assignment_carries_head_when_the_run_has_one() {
    let repo = Repo::new();
    let path = scope_review_store_path(&repo.root, SCOPE);
    let text = fs::read_to_string(&path).unwrap();
    let text = text
        .replacen(
            "agent = \"review-finder\"\n",
            "agent = \"review-finder-cf\"\n",
            1,
        )
        .replacen(
            "depth = \"standard\"\n",
            "depth = \"standard\"\nbase = \"e23b918\"\n",
            1,
        );
    fs::write(&path, &text).unwrap();
    let cell = &repo.show("C1", "finder")[0];
    assert!(cell.get("head").is_none(), "no head on the run: {cell}");

    let with_head = text.replacen(
        "base = \"e23b918\"\n",
        "base = \"e23b918\"\nhead = \"f00d123\"\n",
        1,
    );
    fs::write(&path, with_head).unwrap();
    let cell = &repo.show("C1", "finder")[0];
    assert_eq!(cell["base"], "e23b918", "{cell}");
    assert_eq!(cell["head"], "f00d123", "{cell}");
}

/// Seeds rule-outs: C2 rules out F1's symbol and an unrelated file, and C1
/// rules out F3's line, which as its own finding it never counts against.
fn seed_rule_outs(repo: &Repo) {
    let path = scope_review_store_path(&repo.root, SCOPE);
    let text = fs::read_to_string(&path).unwrap().replacen(
        "facets = [\"rust\"]\nstatus = \"assigned\"\n",
        "facets = [\"rust\"]\nstatus = \"assigned\"\n\
         ruled_out = [{ file = \"src/other.rs\", line = 6, reason = \"C1 judged it fine\" }]\n",
        1,
    );
    let second = "\n[[cells]]\nid = \"C2\"\nrun = \"U1\"\nwave = 1\nslice = [\"src/**\"]\n\
         concerns = [\"correctness\"]\nquestion = \"q\"\nagent = \"review-finder\"\n\
         reason = \"proposed\"\nstatus = \"assigned\"\n\
         ruled_out = [\
         { file = \"src/review/lib.rs\", symbol = \"lib::limit\", reason = \"the pad is deliberate\" }, \
         { file = \"src/unrelated.rs\", line = 30, reason = \"elsewhere\" }]\n";
    fs::write(&path, format!("{text}{second}")).unwrap();
}

#[test]
fn verifier_projection_carries_matching_rule_outs() {
    let repo = Repo::new();
    seed_rule_outs(&repo);
    let want = serde_json::json!([{"cell": "C2", "reason": "the pad is deliberate"}]);
    for role in ["verifier", "audit"] {
        let row = &repo.show("F1", role)[0];
        assert_eq!(row["ruled_out"], want, "{role}: {row}");
        let own = &repo.show("F3", role)[0];
        assert!(
            own.get("ruled_out").is_none(),
            "{role}: a cell's own rule-out reached its finding: {own}"
        );
    }
    let listed = repo.json(&["list", "--for", "verifier"]);
    let rows = listed["findings"].as_array().unwrap();
    let f1 = rows.iter().find(|r| r["id"] == "F1").unwrap();
    assert_eq!(f1["ruled_out"], want, "{listed}");
    let unmatched: Vec<&JsonValue> = rows
        .iter()
        .filter(|r| r["id"] != "F1" && r.get("ruled_out").is_some())
        .collect();
    assert!(unmatched.is_empty(), "{unmatched:?}");
}

#[test]
fn finder_projection_never_carries_rule_outs() {
    let repo = Repo::new();
    seed_rule_outs(&repo);
    let listed = repo.json(&["list", "--for", "finder"]);
    for row in listed["findings"].as_array().unwrap() {
        assert!(row.get("ruled_out").is_none(), "{row}");
    }
    let shown = &repo.show("F1", "finder")[0];
    assert!(shown.get("ruled_out").is_none(), "{shown}");
}

/// A code lens with the frontmatter `review plan` binds against.
fn bindable_lens(id: &str) -> String {
    format!(
        "+++\nid = \"{id}\"\nstatus = \"stable\"\nfamilies = [\"code\"]\nmode = \"judgement\"\n\
         produces = [\"defect\"]\nowns = [\"{id}-tag\"]\nactivation = \"floor\"\n\
         slice = \"per-subsystem\"\n+++\n## Question\nWhat does {id} ask?\n\n\
         ## Owns\n`{id}-tag` — owned here.\n\n## Probes — code\n- one probe\n\n\
         ## Does not flag\n- confirmations\n"
    )
}

#[test]
fn cf_agent_refused_outside_the_variant() {
    if !common::git_available() {
        eprintln!("skipping: git is not available");
        return;
    }
    let repo = Repo::new();
    for id in ["correctness", "naming"] {
        fs::write(
            repo.builtin.join(format!("lenses/{id}.md")),
            bindable_lens(id),
        )
        .unwrap();
    }
    let source = repo.root.join("src/a.rs");
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, "fn f() {}\n").unwrap();
    let added = common::git_command(&repo.root)
        .args(["add", "-A"])
        .output()
        .unwrap();
    assert!(added.status.success(), "git add failed");
    fs::write(
        scope_review_store_path(&repo.root, SCOPE),
        format!(
            "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review\"\nfamily = \"code\"\n\
             depth = \"standard\"\nstarted = \"2026-10-12T10:00:00Z\"\nbase = \"abc\"\n\
             scope = [\"src/**\"]\nsignals = []\ncatalogue = {{ builtin = \"{}\" }}\n",
            slash(&repo.builtin)
        ),
    )
    .unwrap();
    let row = |concerns: &[&str]| {
        serde_json::json!({
            "slice": ["src/a.rs"],
            "concerns": concerns,
            "agent": "review-finder-cf",
            "reason": "proposed",
        })
        .to_string()
    };
    let payload = repo.root.join(".claude/payload.ndjson");
    fs::write(
        &payload,
        format!(
            "{}\n{}\n{}\n",
            row(&["naming"]),
            row(&["correctness", "naming"]),
            row(&["correctness"]),
        ),
    )
    .unwrap();

    let out = repo.json(&["plan", "--run", "U1", "--ndjson", &slash(&payload)]);
    let refused: Vec<u64> = out["refused"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_u64().unwrap())
        .collect();
    assert_eq!(refused, [1, 2], "{out}");
    for entry in out["refused"].as_array().unwrap() {
        let reasons = entry["reasons"].to_string();
        assert!(reasons.contains("review-finder-cf"), "{reasons}");
    }
    let cells = out["cells"].as_array().unwrap();
    assert_eq!(cells.len(), 1, "{out}");
    assert_eq!(cells[0]["agent"], "review-finder-cf");
    assert_eq!(cells[0]["concerns"], serde_json::json!(["correctness"]));
}

const FLOW: &str = "based";

/// Commits `file` and returns the commit's sha.
fn commit_file(root: &Path, file: &str) -> String {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("// {file}\n")).unwrap();
    let added = common::git_command(root)
        .args(["add", file])
        .output()
        .unwrap();
    assert!(added.status.success(), "git add failed");
    common::empty_commit(root, file)
}

/// A flow whose task rows carry `stamps`, one row each.
fn stamp_flow(root: &Path, stamps: &[&str]) {
    let mut tasks = common::tasks_store_head(&["A"]);
    for (id, stamp) in (1..).zip(stamps) {
        tasks.push_str(&common::tasks_store_row(id, "A"));
        tasks.push_str(&format!("commit = \"{stamp}\"\n"));
    }
    common::stage_tasks_flow(root, FLOW, "docs/plans/based.md", Some(&tasks));
}

/// The flow store's run U1, finished over `reviewed`.
fn seed_reviewed_flow(repo: &Repo, reviewed: &str) {
    let store = run_row(&repo.builtin).replacen(
        "depth = \"standard\"\n",
        &format!(
            "depth = \"standard\"\nfinished = \"2026-10-12T11:00:00Z\"\nstamps = [\"{reviewed}\"]\n"
        ),
        1,
    );
    fs::write(common::flow_review_store_path(&repo.root, FLOW), store).unwrap();
}

/// Gives run `run` of the flow store one cell for `agent`, then prints its
/// finder assignment.
fn flow_assignment(repo: &Repo, run: &str, agent: &str) -> JsonValue {
    let path = common::flow_review_store_path(&repo.root, FLOW);
    let mut store: toml::Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let cell = serde_json::json!([{
        "id": "C1", "run": run, "wave": 1, "slice": ["src/**"],
        "concerns": ["correctness"], "agent": agent, "status": "assigned",
    }]);
    store.insert("cells".into(), toml::Value::try_from(cell).unwrap());
    fs::write(&path, toml::to_string(&store).unwrap()).unwrap();
    common::refresh_sidecar(&path);
    let out = cli(&repo.root)
        .env("CLAUDE_CONFIG_DIR", &repo.claude_dir)
        .args(["review", "show", "C1", "--for", "finder", "--slug", FLOW])
        .assert()
        .success();
    common::stdout_json(&out)["items"][0].clone()
}

#[test]
fn flow_base_is_where_the_flow_began_on_an_unreviewed_run() {
    if !common::git_available() {
        eprintln!("skipping: git is not available");
        return;
    }
    let repo = Repo::new();
    let before = commit_file(&repo.root, "src/before.rs");
    let first = commit_file(&repo.root, "src/a.rs");
    let second = commit_file(&repo.root, "src/b.rs");
    stamp_flow(&repo.root, &[&second, &first]);
    seed_reviewed_flow(&repo, &first);

    let catalogue = tempfile::tempdir().unwrap();
    fs::create_dir_all(catalogue.path().join("lenses")).unwrap();
    fs::write(
        catalogue.path().join("vocabulary.toml"),
        "[concerns.correctness-tag]\nmeaning = \"wrong output\"\nfamilies = [\"code\"]\n",
    )
    .unwrap();
    fs::write(
        catalogue.path().join("lenses/correctness.md"),
        bindable_lens("correctness"),
    )
    .unwrap();
    let started = cli(&repo.root)
        .env("CLAUDE_CONFIG_DIR", &repo.claude_dir)
        .args(["review", "run", "start", "--slug", FLOW])
        .args(["--command", "review", "--family", "code"])
        .args(["--depth", "quick", "--flow-bounds", "--unreviewed"])
        .arg("--builtin")
        .arg(catalogue.path())
        .assert()
        .success();
    let run = common::stdout_json(&started);
    assert_eq!(run["base"], first.as_str(), "{run}");
    let id = run["run"].as_str().unwrap();

    let cell = flow_assignment(&repo, id, "review-finder");
    assert_eq!(cell["flow_base"], before.as_str(), "{cell}");

    let cf = flow_assignment(&repo, id, "review-finder-cf");
    assert_eq!(cf["base"], first.as_str(), "{cf}");
    assert!(cf.get("flow_base").is_none(), "{cf}");
}

#[test]
fn flow_base_is_absent_without_one_start() {
    if !common::git_available() {
        eprintln!("skipping: git is not available");
        return;
    }
    let repo = Repo::new();
    let root_commit = commit_file(&repo.root, "src/before.rs");
    let work = commit_file(&repo.root, "src/a.rs");
    let orphan = {
        let out = common::git_command(&repo.root)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["commit-tree", "-m", "aside", "HEAD^{tree}"])
            .output()
            .unwrap();
        assert!(out.status.success(), "git commit-tree failed");
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    let unknown = "0123456789012345678901234567890123456789";

    stamp_flow(&repo.root, &[&work]);
    seed_reviewed_flow(&repo, &work);
    let cell = flow_assignment(&repo, "U1", "review-finder");
    assert_eq!(cell["flow_base"], root_commit.as_str(), "{cell}");

    for (why, stamps) in [
        ("no stamped row", &[""][..]),
        ("no parent", &[&root_commit, &work]),
        ("two ancestry lines", &[&work, &orphan]),
        ("an unknown stamp", &[&work, unknown]),
    ] {
        stamp_flow(&repo.root, stamps);
        let cell = flow_assignment(&repo, "U1", "review-finder");
        assert!(cell.get("flow_base").is_none(), "{why}: {cell}");
        assert!(cell.get("pack").is_some(), "{why}: {cell}");
    }

    fs::remove_file(common::flow_tasks_path(&repo.root, FLOW)).unwrap();
    let cell = flow_assignment(&repo, "U1", "review-finder");
    assert!(cell.get("flow_base").is_none(), "no task store: {cell}");

    let scoped = &repo.show("C1", "finder")[0];
    assert!(scoped.get("flow_base").is_none(), "flow-less: {scoped}");
}

#[test]
fn missing_store_reports_one_error_for_reads_and_writes() {
    let repo = Repo::new();
    fs::remove_file(scope_review_store_path(&repo.root, SCOPE)).unwrap();
    for args in [
        &["list"][..],
        &["list", "--strict-read"],
        &["show", "F1", "--for", "verifier"],
        &["digest", "--run", "U1"],
        &["resolve", "--run", "U1"],
    ] {
        let refused = repo.review(args).failure();
        let err = parse_json_error_envelope(&String::from_utf8_lossy(&refused.get_output().stderr));
        assert_eq!(err["kind"], "not_found", "{args:?}: {err}");
        let message = err["message"].as_str().unwrap();
        assert!(
            message.starts_with("review store not found at ") && message.ends_with("t.toml"),
            "{args:?}: {message}"
        );
    }
    assert!(
        !scope_review_store_path(&repo.root, SCOPE).exists(),
        "a refused write creates no store"
    );
}
