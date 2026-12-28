//! `tomlctl review add` against a sandbox whose store is seeded by hand with
//! the runs, cells and prior findings each test needs, and a temp-dir
//! catalogue holding only the vocabulary's `[routing]` globs.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{cli, sandbox, scope_review_store_path};
use serde_json::{Value as JsonValue, json};

const SCOPE: &str = "t";

const VOCABULARY: &str = r#"
[routing]
executable = ["**/*.rs"]
tests = ["tests/**"]
"#;

/// The one lens the catalogue marks sweeper-executed.
const RIPPLE_LENS: &str = "+++\nid = \"ripple\"\nstatus = \"stable\"\n\
    families = [\"code\", \"plan\"]\nmode = \"mechanical\"\nproduces = [\"cleanup\"]\n\
    owns = [\"stale-references\"]\nactivation = \"floor\"\nslice = \"whole-scope\"\n+++\n\n\
    ## Question\n\nWhat still names what the diff removed?\n";

/// 40 numbered lines; `const LIMIT` sits on line 30.
fn lib_rs() -> String {
    let mut text = String::new();
    for n in 1..=40 {
        if n == 30 {
            text.push_str("const LIMIT: usize = 8;\n");
        } else {
            text.push_str(&format!("// line {n}\n"));
        }
    }
    text
}

const PLAN: &str = "# Plan\n\n## Tasks\n\n### 4. Add the export verb [M]\n\
    - **Acceptance**: `cargo test --test export_cli`\n\
    - **Files**: `src/export.rs`\n\
    Run `cargo test --test export_cli` again.\n\n\
    ### 5. Wire the export verb [S]\n\
    - **Files**: `src/cli.rs`\n";

struct Repo {
    _dir: tempfile::TempDir,
    _catalogue: tempfile::TempDir,
    root: PathBuf,
}

impl Repo {
    fn new() -> Self {
        let (dir, root) = sandbox();
        let catalogue = tempfile::tempdir().unwrap();
        let builtin = catalogue.path().join("review-lenses");
        fs::create_dir_all(&builtin).unwrap();
        fs::write(builtin.join("vocabulary.toml"), VOCABULARY).unwrap();
        fs::create_dir_all(builtin.join("lenses")).unwrap();
        fs::write(builtin.join("lenses").join("ripple.md"), RIPPLE_LENS).unwrap();
        let builtin = builtin.to_string_lossy().replace('\\', "/");

        write(&root, "src/lib.rs", &lib_rs());
        write(&root, "docs/guide.md", "# Guide\n\nRun with `--fast`.\n");
        write(
            &root,
            "docs/crlf.md",
            "# Title\r\n\r\nfirst line\r\nsecond line\r\n",
        );
        write(&root, "docs/plans/p.md", PLAN);

        let run = |id: &str, family: &str, depth: &str| {
            format!(
                "[[runs]]\nid = \"{id}\"\ncommand = \"review\"\nfamily = \"{family}\"\n\
                 depth = \"{depth}\"\nstarted = \"2026-10-12T10:00:00Z\"\n\
                 catalogue = {{ builtin = \"{builtin}\" }}\n\n"
            )
        };
        let cell = |id: &str, run: &str, concerns: &str, sealed: bool| {
            let seal = if sealed {
                "status = \"covered\"\nsealed = true\nnote = \"done\"\n"
            } else {
                "status = \"assigned\"\n"
            };
            format!(
                "[[cells]]\nid = \"{id}\"\nrun = \"{run}\"\nwave = 1\nslice = [\"src/**\"]\n\
                 concerns = [{concerns}]\nagent = \"review-finder\"\nreason = \"proposed\"\n{seal}\n"
            )
        };
        let mut store = String::from("schema_version = 3\n\n");
        store.push_str(&run("U1", "code", "standard"));
        store.push_str(&run("U2", "code", "deep"));
        store.push_str(&run("U3", "plan", "standard"));
        store.push_str(&cell("C1", "U1", "\"correctness\", \"doc-drift\"", false));
        store.push_str(&cell("C2", "U1", "\"correctness\"", true));
        store.push_str(&cell("C3", "U2", "\"correctness\"", false));
        store.push_str(&cell("C4", "U3", "\"plan-structure\"", false));
        store.push_str(&cell("C5", "U1", "\"contrarian\"", false));
        store.push_str(
            "[[findings]]\nid = \"F1\"\nrun = \"U1\"\ncell = \"C2\"\nfamily = \"code\"\n\
             kind = \"advisory\"\nlens = \"correctness\"\nroute = \"none\"\nfile = \"src/lib.rs\"\n\
             symbol = \"lib::run\"\nsummary = \"dismissed idea\"\nstatus = \"dismissed\"\n\
             dismiss_reason = \"not wanted\"\n\n\
             [[findings]]\nid = \"F2\"\nrun = \"U1\"\ncell = \"C2\"\nfamily = \"code\"\n\
             kind = \"defect\"\nlens = \"correctness\"\nroute = \"verifier\"\nfile = \"src/lib.rs\"\n\
             line = 30\nsymbol = \"lib::limit\"\nsummary = \"open defect\"\nseverity = \"major\"\n\
             status = \"open\"\n\n",
        );
        let path = scope_review_store_path(&root, SCOPE);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, &store).unwrap();
        Self {
            _dir: dir,
            _catalogue: catalogue,
            root,
        }
    }

    fn add(&self, run: &str, cell: &str, rows: &[JsonValue]) -> assert_cmd::assert::Assert {
        self.add_with(run, cell, rows, &[])
    }

    fn add_with(
        &self,
        run: &str,
        cell: &str,
        rows: &[JsonValue],
        extra: &[&str],
    ) -> assert_cmd::assert::Assert {
        let payload = self.root.join(".claude/payload.ndjson");
        let text: String = rows.iter().map(|r| format!("{r}\n")).collect();
        fs::write(&payload, text).unwrap();
        cli(&self.root)
            .args([
                "review", "add", "--scope", SCOPE, "--run", run, "--cell", cell,
            ])
            .arg("--ndjson")
            .arg(payload)
            .args(extra)
            .assert()
    }

    fn added(&self, run: &str, cell: &str, rows: &[JsonValue]) -> JsonValue {
        let out = self.add(run, cell, rows).success();
        serde_json::from_slice(&out.get_output().stdout).expect("add prints JSON")
    }

    fn store(&self) -> toml::Value {
        toml::from_str(&fs::read_to_string(scope_review_store_path(&self.root, SCOPE)).unwrap())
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

    fn finding_count(&self) -> usize {
        self.store()
            .get("findings")
            .and_then(toml::Value::as_array)
            .map_or(0, Vec::len)
    }
}

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn defect(lens: &str, symbol: &str, severity: &str) -> JsonValue {
    json!({
        "kind": "defect",
        "lens": lens,
        "file": "src/lib.rs",
        "line": 30,
        "symbol": symbol,
        "summary": "the limit is off by one",
        "severity": severity,
        "failure_scenario": "a ninth row is dropped",
        "fix": "raise LIMIT to 9",
        "effort": "trivial",
        "counter": "callers never pass nine rows",
        "grade": "high",
        "evidence": ["src/lib.rs:30 LIMIT is 8"],
    })
}

fn cleanup(file: &str, line: u32, direction: &str, old: Option<&str>) -> JsonValue {
    let mut row = json!({
        "kind": "cleanup",
        "lens": "doc-drift",
        "file": file,
        "line": line,
        "summary": "stale text",
        "edit": "reword it",
        "direction": direction,
        "effort": "trivial",
    });
    if let Some(old) = old {
        row["old"] = json!(old);
    }
    row
}

fn advisory(same_as: Option<&str>) -> JsonValue {
    let mut row = json!({
        "kind": "advisory",
        "lens": "contrarian",
        "file": "src/lib.rs",
        "symbol": "lib::run",
        "summary": "run could stream",
        "angle": "alternative",
        "rationale": "memory grows with input",
        "adoption_cost": "an API change",
    });
    if let Some(target) = same_as {
        row["same_as"] = json!(target);
    }
    row
}

fn ids(out: &JsonValue) -> Vec<String> {
    out["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["id"].as_str().unwrap().to_string())
        .collect()
}

fn reasons(out: &JsonValue, index: usize) -> String {
    out["refused"][index]["reasons"].to_string()
}

#[test]
fn defect_without_failure_scenario_is_refused_rest_lands() {
    let repo = Repo::new();
    let mut bare = defect("correctness", "lib::limit", "major");
    bare.as_object_mut().unwrap().remove("failure_scenario");
    let ok = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    let out = repo.added("U1", "C1", &[bare, ok]);

    assert_eq!(ids(&out), ["F3"]);
    assert_eq!(out["refused"].as_array().unwrap().len(), 1, "{out}");
    assert_eq!(out["refused"][0]["line"], 1);
    assert!(reasons(&out, 0).contains("failure_scenario"), "{out}");
    let minted = repo.finding("F3");
    assert_eq!(minted["kind"].as_str(), Some("cleanup"));
    assert_eq!(minted["status"].as_str(), Some("unverified"));
    assert_eq!(minted["cell"].as_str(), Some("C1"));
    assert_eq!(minted["seen_in"][0].as_str(), Some("U1"));
    assert!(minted["first_seen"].as_datetime().is_some(), "{minted:?}");
}

/// The detail fields each `blocked_on` value requires, filled in.
fn block_detail(block: &str) -> Vec<(&'static str, JsonValue)> {
    let missing = ("blocked_missing", json!("whether callers rely on eight"));
    let options = (
        "blocked_options",
        json!([
            "raise it to nine, and the export grows a row",
            "keep eight, and the importer pads"
        ]),
    );
    match block {
        "decision" | "alternatives" => vec![missing, options],
        "evidence" => vec![missing],
        "measurement" => vec![
            missing,
            ("blocked_metric", json!("rows per second")),
            ("blocked_command", json!("cargo bench --bench rows")),
        ],
        "design" => vec![
            missing,
            (
                "blocked_contract",
                json!("the row limit moves into the config"),
            ),
        ],
        other => panic!("no such block {other}"),
    }
}

const BLOCKS: [&str; 5] = [
    "decision",
    "evidence",
    "measurement",
    "alternatives",
    "design",
];

#[test]
fn a_blocked_finding_without_its_detail_is_refused() {
    let repo = Repo::new();
    let rows: Vec<JsonValue> = BLOCKS
        .iter()
        .map(|block| {
            let mut row = defect("correctness", &format!("lib::{block}"), "major");
            row["blocked_on"] = json!(block);
            row
        })
        .collect();
    let out = repo.add("U1", "C1", &rows).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    for (block, field) in [
        ("decision", "blocked_options"),
        ("measurement", "blocked_metric"),
        ("measurement", "blocked_command"),
        ("alternatives", "blocked_options"),
        ("design", "blocked_contract"),
    ] {
        assert!(
            stderr.contains(&format!("`{field}` is required when blocked_on is {block}")),
            "{block} {field}: {stderr}"
        );
    }
    assert!(stderr.contains("`blocked_missing` is required when blocked_on is evidence"));
    assert_eq!(repo.finding_count(), 2, "nothing lands");
}

#[test]
fn a_blocked_finding_with_its_detail_lands() {
    let repo = Repo::new();
    let mut rows = Vec::new();
    for block in BLOCKS {
        let mut row = defect("correctness", &format!("lib::{block}"), "major");
        row["blocked_on"] = json!(block);
        for (field, value) in block_detail(block) {
            row[field] = value;
        }
        rows.push(row);
    }
    let mut blocked_cleanup = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    blocked_cleanup["blocked_on"] = json!("evidence");
    blocked_cleanup["blocked_missing"] = json!("whether `--fast` still parses");
    rows.push(blocked_cleanup);
    let out = repo.added("U1", "C1", &rows);
    assert_eq!(out["refused"].as_array().map_or(0, Vec::len), 0, "{out}");
    assert_eq!(ids(&out).len(), BLOCKS.len() + 1, "{out}");
    let decision = repo.finding(&ids(&out)[0]);
    assert_eq!(decision["blocked_on"].as_str(), Some("decision"));
    assert_eq!(
        decision["blocked_options"].as_array().map(Vec::len),
        Some(2)
    );
}

#[test]
fn a_blocked_decision_with_one_option_or_a_fix_shape_is_refused() {
    let repo = Repo::new();
    let mut one_option = defect("correctness", "lib::one", "major");
    one_option["blocked_on"] = json!("decision");
    one_option["blocked_missing"] = json!("whether callers rely on eight");
    one_option["blocked_options"] = json!(["raise it to nine, and the export grows a row"]);
    let mut shaped = defect("correctness", "lib::shaped", "major");
    shaped["fix_shape"] = json!("edits");
    let out = repo.add("U1", "C1", &[one_option, shaped]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("`blocked_options` has 1 entries; at least 2 are required"),
        "{stderr}"
    );
    assert!(stderr.contains("`fix_shape` is retired"), "{stderr}");
    assert!(stderr.contains("blocked_on"), "{stderr}");
    assert_eq!(repo.finding_count(), 2, "nothing lands");
}

#[test]
fn cleanup_old_text_must_exist_near_line() {
    let repo = Repo::new();
    let old = "const LIMIT: usize = 8;";
    let far = cleanup("src/lib.rs", 5, "change", Some(old));
    let near = cleanup("src/lib.rs", 12, "change", Some(old));
    let absent = cleanup("src/lib.rs", 30, "change", Some("const LIMIT: usize = 9;"));
    let out = repo.added("U1", "C1", &[far, near, absent]);

    assert_eq!(ids(&out), ["F3"], "only the row within 20 lines lands");
    assert_eq!(repo.finding("F3")["line"].as_integer(), Some(12));
    let refused: Vec<i64> = out["refused"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_i64().unwrap())
        .collect();
    assert_eq!(refused, [1, 3]);
    assert!(
        reasons(&out, 0).contains("within 20 lines of line 5"),
        "{out}"
    );
}

#[test]
fn add_direction_with_new_target_file_lands() {
    let repo = Repo::new();
    let mut row = cleanup("docs/guide.md", 1, "add", None);
    row["target_file"] = json!("docs/new.md");
    let out = repo.added("U1", "C1", &[row.clone()]);
    assert_eq!(ids(&out), ["F3"], "{out}");
    assert_eq!(out["findings"][0]["route"], "checker");

    row["target_file"] = json!("docs/crlf.md");
    let refused = repo.add("U1", "C1", &[row]).failure();
    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
    assert!(
        stderr.contains("`old` is required"),
        "an existing target needs its anchor text: {stderr}"
    );
}

#[test]
fn distinct_defects_on_one_symbol_both_mint() {
    let repo = Repo::new();
    let mut second = defect("correctness", "lib::limit", "minor");
    second["summary"] = json!("the limit is not configurable");
    let out = repo.added(
        "U1",
        "C1",
        &[defect("correctness", "lib::limit", "major"), second],
    );
    assert_eq!(ids(&out), ["F3", "F4"]);
    for id in ["F3", "F4"] {
        let row = repo.finding(id);
        assert_eq!(row["status"].as_str(), Some("unverified"));
        assert_eq!(row["anchor"].as_str(), Some("code|src/lib.rs|lib::limit"));
        assert_eq!(
            row["related"].as_array().map(|r| r[0].as_str()),
            Some(Some("F2")),
            "the stored finding on the symbol is a candidate: {row:?}"
        );
        assert!(row.get("same_as").is_none());
    }
}

#[test]
fn resubmitted_cell_supersedes_unverified_rows() {
    let repo = Repo::new();
    let first = repo.added(
        "U1",
        "C5",
        &[defect("contrarian", "lib::limit", "major"), advisory(None)],
    );
    assert_eq!(ids(&first), ["F3", "F4"]);
    assert_eq!(repo.finding("F4")["status"].as_str(), Some("open"));

    let second = repo.added("U1", "C5", &[defect("contrarian", "lib::limit", "major")]);
    assert_eq!(ids(&second), ["F5"]);
    assert_eq!(second["superseded"], json!(["F3", "F4"]));
    assert_eq!(repo.finding("F3")["status"].as_str(), Some("superseded"));
    assert_eq!(repo.finding("F5")["status"].as_str(), Some("unverified"));
    assert_eq!(
        repo.finding("F4")["status"].as_str(),
        Some("superseded"),
        "the cell's open advisory row is withdrawn too"
    );
    assert_eq!(
        repo.finding("F5").get("related"),
        Some(&toml::Value::Array(vec![toml::Value::String("F2".into())])),
        "a superseded row is no longer a candidate"
    );
    assert_eq!(repo.finding("F2")["status"].as_str(), Some("open"));
    assert_eq!(repo.finding_count(), 5);
}

#[test]
fn replayed_add_supersedes_open_advisory() {
    let repo = Repo::new();
    let first = repo.added("U1", "C5", &[advisory(None)]);
    let old = ids(&first)[0].clone();
    let second = repo.added("U1", "C5", &[advisory(None)]);
    assert_eq!(second["superseded"], json!([old.clone()]));
    assert_eq!(repo.finding(&old)["status"].as_str(), Some("superseded"));
    let new = ids(&second)[0].clone();
    assert_ne!(new, old);
    assert_eq!(repo.finding(&new)["status"].as_str(), Some("open"));
}

#[test]
fn add_dry_run_writes_nothing() {
    let repo = Repo::new();
    repo.added("U1", "C1", &[defect("correctness", "lib::limit", "major")]);
    let path = scope_review_store_path(&repo.root, SCOPE);
    let before = fs::read(&path).unwrap();
    let mut bare = defect("correctness", "lib::limit", "major");
    bare.as_object_mut().unwrap().remove("failure_scenario");
    let ok = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    let assert = repo
        .add_with("U1", "C1", &[bare, ok], &["--dry-run"])
        .success();
    let out: JsonValue = serde_json::from_slice(&assert.get_output().stdout).unwrap();

    assert_eq!(out["dry_run"], true, "{out}");
    let findings = out["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 1, "{out}");
    assert!(findings[0].get("id").is_none(), "{out}");
    assert_eq!(findings[0]["kind"], "cleanup");
    assert_eq!(out["superseded"], json!(["F3"]), "{out}");
    assert_eq!(out["refused"][0]["line"], 1, "{out}");
    assert!(reasons(&out, 0).contains("failure_scenario"), "{out}");
    assert_eq!(fs::read(&path).unwrap(), before, "a dry run writes nothing");
    assert_eq!(repo.finding("F3")["status"].as_str(), Some("unverified"));
}

#[test]
fn cell_return_marks_same_as() {
    let repo = Repo::new();
    let out = repo.added("U1", "C5", &[advisory(Some("F1")), advisory(None)]);
    assert_eq!(out["findings"][0]["same_as"], true, "{out}");
    assert!(out["findings"][1].get("same_as").is_none(), "{out}");

    let dry = repo
        .add_with("U1", "C5", &[advisory(Some("F1"))], &["--dry-run"])
        .success();
    let dry: JsonValue = serde_json::from_slice(&dry.get_output().stdout).unwrap();
    assert_eq!(dry["findings"][0]["same_as"], true, "{dry}");
}

#[test]
fn sealed_cell_refuses_and_prints_ids() {
    let repo = Repo::new();
    let before = repo.store();
    let assert = repo
        .add("U1", "C2", &[defect("correctness", "lib::x", "major")])
        .failure();
    let out = assert.get_output();
    let printed: JsonValue = serde_json::from_slice(&out.stdout).expect("stdout is JSON");
    assert_eq!(printed["sealed"], true);
    assert_eq!(printed["status"], "covered");
    assert_eq!(ids(&printed), ["F1", "F2"]);
    assert_eq!(printed["findings"][1]["severity"], "major");
    assert_eq!(printed["findings"][1]["route"], "verifier");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("cell C2 is sealed"), "{stderr}");
    assert_eq!(repo.store(), before, "a sealed cell's store is untouched");
}

#[test]
fn a_sealed_cells_reply_marks_same_as_only_on_the_row_that_names_one() {
    let repo = Repo::new();
    let path = scope_review_store_path(&repo.root, SCOPE);
    let store = fs::read_to_string(&path).unwrap();
    let store = store.replace(
        "summary = \"dismissed idea\"\n",
        "summary = \"dismissed idea\"\nsame_as = \"F2\"\n",
    );
    fs::write(&path, store).unwrap();

    let assert = repo
        .add("U1", "C2", &[defect("correctness", "lib::x", "major")])
        .failure();
    let printed: JsonValue =
        serde_json::from_slice(&assert.get_output().stdout).expect("stdout is JSON");
    assert_eq!(printed["findings"][0]["same_as"], true, "{printed}");
    assert!(printed["findings"][1].get("same_as").is_none(), "{printed}");
    assert_eq!(
        printed["findings"][1]["summary"], "open defect",
        "{printed}"
    );
}

#[test]
fn finished_run_refuses_and_writes_nothing() {
    let repo = Repo::new();
    let path = scope_review_store_path(&repo.root, SCOPE);
    let mut doc = repo.store();
    doc["runs"][0]
        .as_table_mut()
        .unwrap()
        .insert("finished".into(), "2026-10-12T11:00:00Z".into());
    fs::write(&path, toml::to_string(&doc).unwrap()).unwrap();
    let before = fs::read(&path).unwrap();

    let out = repo
        .add("U1", "C1", &[defect("correctness", "lib::limit", "major")])
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains("run U1 is finished"), "{stderr}");
    assert_eq!(
        fs::read(&path).unwrap(),
        before,
        "a refused add writes nothing"
    );
}

#[test]
fn concurrent_adds_on_distinct_cells_mint_distinct_ids() {
    use std::thread;

    let repo = Repo::new();
    let path = scope_review_store_path(&repo.root, SCOPE);
    let cells = ["C6", "C7", "C8", "C9"];
    let mut text = fs::read_to_string(&path).unwrap();
    for id in cells {
        text.push_str(&format!(
            "\n[[cells]]\nid = \"{id}\"\nrun = \"U1\"\nwave = 1\nslice = [\"src/**\"]\n\
             concerns = [\"correctness\"]\nagent = \"review-finder\"\nreason = \"proposed\"\n\
             status = \"assigned\"\n"
        ));
    }
    fs::write(&path, text).unwrap();
    let before = repo.finding_count();

    const PER_CELL: usize = 2;
    let handles: Vec<_> = cells
        .iter()
        .map(|cell| {
            let root = repo.root.clone();
            let cell = cell.to_string();
            let payload = root.join(format!(".claude/payload-{cell}.ndjson"));
            let rows: String = (0..PER_CELL)
                .map(|n| {
                    format!(
                        "{}\n",
                        defect("correctness", &format!("lib::{cell}_{n}"), "major")
                    )
                })
                .collect();
            fs::write(&payload, rows).unwrap();
            thread::spawn(move || {
                cli(&root)
                    .current_dir(&root)
                    .env("TOMLCTL_LOCK_TIMEOUT", "30")
                    .args([
                        "review", "add", "--scope", SCOPE, "--run", "U1", "--cell", &cell,
                    ])
                    .arg("--ndjson")
                    .arg(payload)
                    .assert()
                    .success();
            })
        })
        .collect();
    for handle in handles {
        handle.join().expect("every writer must succeed");
    }

    let store = repo.store();
    let findings = store["findings"].as_array().unwrap();
    assert_eq!(findings.len(), before + cells.len() * PER_CELL);
    let mut ids: Vec<&str> = findings.iter().map(|f| f["id"].as_str().unwrap()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), findings.len(), "every minted id is distinct");
    for cell in cells {
        let landed = findings
            .iter()
            .filter(|f| f["cell"].as_str() == Some(cell))
            .count();
        assert_eq!(landed, PER_CELL, "no row from {cell} was lost");
    }
}

#[test]
fn executable_cleanup_routes_to_verifier() {
    let repo = Repo::new();
    let code = cleanup("src/lib.rs", 30, "change", Some("LIMIT: usize = 8"));
    let doc = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    let mut spread = doc.clone();
    spread["instances"] = json!(["docs/crlf.md", "src/lib.rs"]);
    let mut test_add = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    test_add["instances"] = json!(["tests/a.rs"]);
    let out = repo.added("U1", "C1", &[code, doc, spread, test_add]);

    let routes: Vec<&str> = out["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["route"].as_str().unwrap())
        .collect();
    assert_eq!(routes, ["verifier", "checker", "verifier", "checker"]);
    assert_eq!(repo.finding("F3")["route"].as_str(), Some("verifier"));
    assert!(out["findings"][0]["severity"].is_null());
}

#[test]
fn cleanup_fix_files_with_executable_code_route_to_verifier() {
    let repo = Repo::new();
    let mut multi = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    multi["fix_files"] = json!(["src/lib.rs", "src/other.rs"]);
    let plain = cleanup("docs/guide.md", 3, "change", Some("`--fast`"));
    let out = repo.added("U1", "C1", &[multi, plain]);

    let routes: Vec<&str> = out["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["route"].as_str().unwrap())
        .collect();
    assert_eq!(routes, ["verifier", "checker"]);
}

#[test]
fn a_position_on_a_fix_file_or_owner_is_refused() {
    let repo = Repo::new();
    let mut placed = defect("correctness", "lib::limit", "minor");
    placed["fix_files"] = json!(["src/other.rs:12"]);
    placed["owner"] = json!("src/lib.rs:2");
    let mut bare = defect("correctness", "lib::limit", "minor");
    bare["fix_files"] = json!(["src/other.rs"]);
    bare["owner"] = json!("src/lib.rs");
    let out = repo.added("U1", "C1", &[placed, bare]);

    assert_eq!(ids(&out).len(), 1, "{out}");
    let reasons = reasons(&out, 0);
    for site in ["src/other.rs:12", "src/lib.rs:2"] {
        assert!(reasons.contains(site), "{reasons}");
    }
    assert!(
        reasons.contains("names a position; give the path alone"),
        "{reasons}"
    );
}

#[test]
fn critical_defect_at_deep_routes_to_panel() {
    let repo = Repo::new();
    let deep = repo.added(
        "U2",
        "C3",
        &[
            defect("correctness", "lib::a", "critical"),
            defect("correctness", "lib::b", "major"),
        ],
    );
    let routes: Vec<&str> = deep["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["route"].as_str().unwrap())
        .collect();
    assert_eq!(routes, ["panel", "verifier"]);
    assert_eq!(deep["findings"][0]["severity"], "critical");
    assert_eq!(repo.finding("F3")["route"].as_str(), Some("panel"));

    let standard = repo.added("U1", "C1", &[defect("correctness", "lib::a", "critical")]);
    assert_eq!(standard["findings"][0]["route"], "verifier");
}

#[test]
fn advisory_same_as_dismissed_is_merged() {
    let repo = Repo::new();
    let out = repo.added("U1", "C5", &[advisory(Some("F1")), advisory(None)]);
    assert_eq!(ids(&out), ["F3", "F4"]);
    assert_eq!(out["findings"][0]["route"], "none");
    let merged = repo.finding("F3");
    assert_eq!(merged["status"].as_str(), Some("merged"));
    assert_eq!(merged["merged_into"].as_str(), Some("F1"));
    assert_eq!(merged["outcome"].as_str(), Some("suppressed"));
    assert_eq!(merged["same_as"].as_str(), Some("F1"));
    let fresh = repo.finding("F4");
    assert_eq!(fresh["status"].as_str(), Some("open"));
    assert_eq!(fresh["related"][0].as_str(), Some("F1"));

    let mut stray = advisory(Some("F2"));
    stray["symbol"] = json!("lib::run");
    let refused = repo.add("U1", "C5", &[stray]).failure();
    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
    assert!(
        stderr.contains("not an anchor candidate") && stderr.contains("candidates: F1"),
        "{stderr}"
    );
}

#[test]
fn lens_outside_cell_concerns_is_refused() {
    let repo = Repo::new();
    let before = repo.finding_count();
    let refused = repo
        .add("U1", "C1", &[defect("security", "lib::limit", "major")])
        .failure();
    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
    assert!(stderr.contains("`lens` is"), "{stderr}");
    assert!(stderr.contains("correctness, doc-drift"), "{stderr}");
    assert_eq!(repo.finding_count(), before, "nothing was written");

    let mixed = repo.added(
        "U1",
        "C1",
        &[
            defect("security", "lib::limit", "major"),
            defect("correctness", "lib::limit", "major"),
        ],
    );
    assert_eq!(ids(&mixed), ["F3"]);
    assert!(reasons(&mixed, 0).contains("lens"), "{mixed}");
}

fn ripple(file: &str, line: u32, old: &str) -> JsonValue {
    let mut row = cleanup(file, line, "change", Some(old));
    row["lens"] = json!("ripple");
    row
}

#[test]
fn add_accepts_mechanical_cleanup_outside_cell_lenses() {
    let repo = Repo::new();
    let out = repo.added(
        "U1",
        "C1",
        &[
            ripple("src/lib.rs", 30, "LIMIT: usize = 8"),
            ripple("docs/guide.md", 3, "`--fast`"),
        ],
    );
    assert_eq!(ids(&out), ["F3", "F4"], "{out}");
    assert!(out["refused"].as_array().unwrap().is_empty(), "{out}");
    let routes: Vec<&str> = out["findings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| f["route"].as_str().unwrap())
        .collect();
    assert_eq!(routes, ["verifier", "checker"], "cleanup routing is kept");
    assert_eq!(repo.finding("F3")["lens"].as_str(), Some("ripple"));
    assert_eq!(repo.finding("F3")["cell"].as_str(), Some("C1"));
}

#[test]
fn add_refuses_defect_outside_cell_lenses() {
    let repo = Repo::new();
    let mut unswept = ripple("src/lib.rs", 30, "LIMIT: usize = 8");
    unswept["lens"] = json!("security");
    let out = repo.added(
        "U1",
        "C1",
        &[
            defect("ripple", "lib::limit", "major"),
            unswept,
            defect("correctness", "lib::limit", "major"),
        ],
    );
    assert_eq!(ids(&out), ["F3"], "{out}");
    let refused: Vec<i64> = out["refused"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_i64().unwrap())
        .collect();
    assert_eq!(refused, [1, 2], "{out}");
    assert!(
        reasons(&out, 0).contains("`lens` is \\\"ripple\\\""),
        "{out}"
    );
    assert!(
        reasons(&out, 1).contains("`lens` is \\\"security\\\""),
        "{out}"
    );
}

#[test]
fn add_accepts_ripple_finding_outside_run_scope() {
    let repo = Repo::new();
    let path = scope_review_store_path(&repo.root, SCOPE);
    let mut doc = repo.store();
    let mut run = doc["runs"][0].as_table().unwrap().clone();
    run.insert("id".into(), "U4".into());
    run.insert(
        "scope".into(),
        toml::Value::Array(vec!["src/lib.rs".into()]),
    );
    doc["runs"].as_array_mut().unwrap().push(run.into());
    let mut cell = doc["cells"][0].as_table().unwrap().clone();
    cell.insert("id".into(), "C10".into());
    cell.insert("run".into(), "U4".into());
    cell.insert("concerns".into(), toml::Value::Array(vec!["ripple".into()]));
    doc["cells"].as_array_mut().unwrap().push(cell.into());
    fs::write(&path, toml::to_string(&doc).unwrap()).unwrap();

    let out = repo.added("U4", "C10", &[ripple("docs/guide.md", 3, "`--fast`")]);
    assert_eq!(ids(&out), ["F3"], "{out}");
    assert!(out["refused"].as_array().unwrap().is_empty(), "{out}");
    assert_eq!(repo.finding("F3")["file"].as_str(), Some("docs/guide.md"));
}

#[test]
fn cleanup_old_text_matches_in_crlf_file() {
    let repo = Repo::new();
    let lf = cleanup("docs/crlf.md", 3, "change", Some("first line\nsecond line"));
    let crlf = cleanup(
        "docs/crlf.md",
        3,
        "remove",
        Some("first line\r\nsecond line"),
    );
    let out = repo.added("U1", "C1", &[lf, crlf]);
    assert_eq!(ids(&out), ["F3", "F4"], "{out}");
    assert!(out["refused"].as_array().unwrap().is_empty());
}

#[test]
fn plan_cleanup_row_needs_no_old() {
    let repo = Repo::new();
    let row = json!({
        "kind": "cleanup",
        "lens": "plan-structure",
        "file": "docs/plans/p.md",
        "line": 5,
        "symbol": "add-the-export-verb",
        "summary": "a Files line is stale",
        "edit": "name the right file",
        "direction": "change",
        "effort": "trivial",
    });
    let out = repo.added("U3", "C4", &[row]);
    assert_eq!(ids(&out), ["F3"], "{out}");
    assert!(out["refused"].as_array().unwrap().is_empty(), "{out}");
}
