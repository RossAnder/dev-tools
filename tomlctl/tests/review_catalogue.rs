//! Black-box coverage for `tomlctl review catalogue` over temp-dir catalogues.

use std::fs;
use std::path::Path;

use crate::common::Command;
use crate::review_harness::{Repo, RunSpec, STORE, lens};
use serde_json::Value;

const VOCABULARY: &str = r#"
[signals."lang:rust"]
kind = "stack"
meaning = "Rust sources"
[signals."lang:rust".detect]
files = ["**/Cargo.toml"]

[concerns.logic]
meaning = "wrong output for a nameable input"
families = ["code"]

[routing]
executable = ["**/*.rs"]
tests = ["**/tests/**"]
"#;

const CORRECTNESS: &str = r#"+++
id = "correctness"
status = "stable"
families = ["code"]
mode = "judgement"
produces = ["defect"]
owns = ["logic"]
activation = "floor"
slice = "per-subsystem"
+++
## Question
Does it compute the right thing?

## Owns
`logic` — wrong output.

## Probes — code
- off-by-one in ranges

## Does not flag
- confirmations
"#;

const RUST: &str = r#"+++
id = "rust"
status = "stable"
families = ["code"]
apply_when = { signals = ["lang:rust"] }
attaches_to = ["*"]
+++
## General
Ownership pitfalls.
"#;

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn catalogue() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let builtin = tmp.path().join("builtin");
    write(&builtin, "vocabulary.toml", VOCABULARY);
    write(&builtin, "lenses/correctness.md", CORRECTNESS);
    write(&builtin, "facets/rust.md", RUST);
    tmp
}

fn tomlctl(tmp: &tempfile::TempDir) -> Command {
    let mut cmd = Command::cargo_bin("tomlctl").unwrap();
    cmd.env("TOMLCTL_ROOT", tmp.path())
        .args(["review", "catalogue", "--builtin"])
        .arg(tmp.path().join("builtin"));
    cmd
}

fn run_json(tmp: &tempfile::TempDir, extra: &[&str]) -> Value {
    let out = tomlctl(tmp).args(extra).assert().success();
    serde_json::from_slice(&out.get_output().stdout).expect("stdout is JSON")
}

#[test]
fn catalogue_prints_merged_index_with_hashes() {
    let tmp = catalogue();
    let json = run_json(&tmp, &[]);
    let entries = json["entries"].as_array().unwrap();
    let ids: Vec<&str> = entries.iter().filter_map(|e| e["id"].as_str()).collect();
    assert_eq!(ids, ["correctness", "rust"]);
    let lens = &entries[0];
    assert_eq!(lens["hash"].as_str().unwrap().len(), 64);
    assert_eq!(lens["layer"], "builtin");
    assert_eq!(json["tree_sha"].as_str().unwrap().len(), 64);
}

#[test]
fn catalogue_prints_project_check_executor_and_command() {
    let tmp = catalogue();
    let project = tmp.path().join("project");
    write(
        &project,
        "config.toml",
        "[[checks]]\nid = \"lint\"\nfamilies = [\"code\"]\ncommand = \"cargo clippy\"\n",
    );
    let json = run_json(&tmp, &["--project", project.to_str().unwrap()]);
    let entries = json["entries"].as_array().unwrap();
    let check = entries.iter().find(|e| e["id"] == "lint").unwrap();
    assert_eq!(check["type"], "check");
    assert_eq!(check["executor"], "verification");
    assert_eq!(check["command"], "cargo clippy");
    let lens = entries.iter().find(|e| e["id"] == "correctness").unwrap();
    assert!(lens["executor"].is_null(), "{lens}");
    assert!(lens["command"].is_null(), "{lens}");
}

#[test]
fn catalogue_signals_marks_matched() {
    let tmp = catalogue();
    let json = run_json(&tmp, &["--signals", "lang:rust"]);
    let entries = json["entries"].as_array().unwrap();
    let rust = entries.iter().find(|e| e["id"] == "rust").unwrap();
    assert_eq!(rust["matched"], serde_json::json!(["lang:rust"]));
    let lens = entries.iter().find(|e| e["id"] == "correctness").unwrap();
    assert_eq!(lens["matched"], serde_json::json!([]));

    let json = run_json(&tmp, &[]);
    let rust = json["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"] == "rust")
        .unwrap();
    assert_eq!(rust["matched"], serde_json::json!([]));
}

#[test]
fn catalogue_owners_prints_generated_map() {
    let tmp = catalogue();
    let json = run_json(&tmp, &["--owners"]);
    assert_eq!(
        json["owners"],
        serde_json::json!([{"family": "code", "tag": "logic", "owners": ["correctness"]}])
    );
}

#[test]
fn catalogue_vocabulary_prints_each_signal() {
    let tmp = catalogue();
    let json = run_json(&tmp, &["--vocabulary"]);
    let signals = json["signals"].as_array().unwrap();
    assert_eq!(signals.len(), 1, "{json}");
    for signal in signals {
        for key in ["name", "kind", "meaning", "detect", "hint", "layer"] {
            assert!(signal.get(key).is_some(), "`{key}` missing: {signal}");
        }
    }
    let rust = &signals[0];
    assert_eq!(rust["name"], "lang:rust");
    assert_eq!(rust["kind"], "stack");
    assert_eq!(rust["layer"], "builtin");
}

#[test]
fn catalogue_refuses_a_missing_explicit_project() {
    let tmp = catalogue();
    let out = tomlctl(&tmp)
        .arg("--project")
        .arg(tmp.path().join("no-such-layer"))
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(stderr.contains("no-such-layer"), "stderr: {stderr}");

    run_json(&tmp, &[]);
}

#[test]
fn catalogue_modes_fail_on_an_unreadable_vocabulary() {
    let tmp = catalogue();
    write(
        &tmp.path().join("builtin"),
        "vocabulary.toml",
        "[signals.\n",
    );
    for mode in [&[][..], &["--vocabulary"], &["--owners"]] {
        let out = tomlctl(&tmp).args(mode).assert().failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
        assert!(stderr.contains("vocabulary.toml"), "{mode:?}: {stderr}");
    }
}

#[test]
fn catalogue_refuses_an_undeclared_signal() {
    let tmp = catalogue();
    let out = tomlctl(&tmp)
        .args(["--signals", "lang:cobol"])
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(stderr.contains("lang:cobol"), "stderr: {stderr}");
}

#[test]
fn catalogue_check_exits_nonzero_on_invalid() {
    let tmp = catalogue();
    tomlctl(&tmp).arg("--check").assert().success();

    fs::remove_file(tmp.path().join("builtin/lenses/correctness.md")).unwrap();
    let out = tomlctl(&tmp).arg("--check").assert().failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(stderr.contains("logic"), "stderr: {stderr}");
}

#[test]
fn a_detect_table_the_survey_refuses_fails_the_catalogue_check() {
    let tmp = catalogue();
    let vocabulary = |threshold: &str| {
        format!(
            "{VOCABULARY}\n[signals.test-growth]\nkind = \"health\"\nmeaning = \"m\"\n\
             [signals.test-growth.detect]\nfiles = [\"**/*.rs\"]\nwindow = 90\n\
             threshold = {threshold}\n"
        )
    };
    let builtin = tmp.path().join("builtin");
    write(&builtin, "vocabulary.toml", &vocabulary("\"three\""));
    let out = tomlctl(&tmp).arg("--check").assert().failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).into_owned();
    assert!(
        stderr.contains("`signals.test-growth.detect.threshold` must be an integer"),
        "stderr: {stderr}"
    );

    write(&builtin, "vocabulary.toml", &vocabulary("3"));
    tomlctl(&tmp).arg("--check").assert().success();
}

/// The stderr of a `standard` run refusing `--lens +idioms`, where `edit`
/// makes the refused lens out of a usable one.
fn refused_idioms_edit(edit: impl FnOnce(String) -> String) -> Option<String> {
    let repo = Repo::new(&["src/a.rs"])?;
    let idioms = lens(
        "idioms",
        "code",
        "judgement",
        "candidate",
        "whole-scope",
        "pattern",
        "",
    );
    write(&repo.builtin, "lenses/idioms.md", &edit(idioms));
    repo.seed(&[RunSpec {
        id: "U1",
        family: "code",
        depth: "standard",
        changed_lines: Some(10),
        scope: &["src/**"],
        signals: "[]",
    }]);
    let out = repo
        .tomlctl()
        .args(["review", "plan", "--run", "U1", "--propose"])
        .args(["--lens", "+idioms"])
        .args(STORE)
        .assert()
        .failure();
    Some(String::from_utf8_lossy(&out.get_output().stderr).into_owned())
}

#[test]
fn a_deprecated_lens_edit_is_named_as_deprecated() {
    let Some(stderr) =
        refused_idioms_edit(|l| l.replace("status = \"stable\"", "status = \"deprecated\""))
    else {
        return;
    };
    assert!(
        stderr.contains("--lens `+idioms`: `idioms` is deprecated"),
        "stderr: {stderr}"
    );
}

#[test]
fn a_lens_edit_above_the_run_depth_is_refused() {
    let Some(stderr) = refused_idioms_edit(|l| {
        l.replace(
            "status = \"stable\"",
            "status = \"stable\"\napply_when = { min_depth = \"deep\" }",
        )
    }) else {
        return;
    };
    assert!(
        stderr.contains("--lens `+idioms`: `idioms` needs at least depth `deep`"),
        "stderr: {stderr}"
    );
}
