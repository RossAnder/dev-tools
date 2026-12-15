//! Black-box coverage for `tomlctl backlog check --ndjson`: many probes
//! graded against one read of the store, one result row per probe line.
//!
//! The store is seeded through `add`, because a `duplicate` verdict is a claim
//! about the fingerprint `add` lands on.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    age_terminal_date, backlog, backlog_stdout, cli, parse_json_error_envelope, refresh_sidecar,
    sandbox, store_path,
};

const FLAKE_SUMMARY: &str = "pty_readiness_probe flakes on slow CI";
const FLAKE_AREA: &str = "lumina/server/tests/pty_readiness_probe.rs";
const FLAKE_CONTEXT: &str = "Only reproduces when the readiness gate races the first prompt write.";
const NOVEL_SUMMARY: &str = "sqlite migration checksum drifts after a renormalise";

fn seed_flake(root: &Path) -> Value {
    backlog(
        root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
            "--set",
            &format!("problem={FLAKE_CONTEXT}"),
        ],
    )
}

/// Write `lines` to a staged NDJSON file beside the store, one per line.
fn stage(root: &Path, lines: &[String]) -> PathBuf {
    let path = root.join("probes.ndjson");
    fs::write(&path, lines.join("\n") + "\n").unwrap();
    path
}

fn flake_line() -> String {
    json!({"summary": FLAKE_SUMMARY, "kind": "flaky-test", "area": FLAKE_AREA}).to_string()
}

fn novel_line() -> String {
    json!({"summary": NOVEL_SUMMARY, "kind": "bug", "area": "tomlctl/src/io.rs"}).to_string()
}

#[test]
fn a_duplicate_and_a_novel_probe_are_graded_in_one_batch() {
    let (_tmp, root) = sandbox();
    let added = seed_flake(&root);
    let src = stage(&root, &[flake_line(), novel_line()]);

    let v = backlog(&root, &["check", "--ndjson", src.to_str().unwrap()]);
    let results = v["results"].as_array().expect("results is an array");
    assert_eq!(results.len(), 2, "{v}");

    assert_eq!(results[0]["line"], json!(1));
    assert_eq!(results[0]["summary"], json!(FLAKE_SUMMARY));
    assert_eq!(results[0]["verdict"], json!("duplicate"));
    assert_eq!(results[0]["fingerprint"], added["fingerprint"]);
    assert_eq!(results[0]["candidates"][0]["id"], added["id"]);
    assert_eq!(results[0]["candidates"][0]["problem"], json!(FLAKE_CONTEXT));

    assert_eq!(results[1]["line"], json!(2));
    assert_eq!(results[1]["verdict"], json!("novel"));
    assert_eq!(results[1]["candidates"], json!([]));

    assert_eq!(v["thresholds"]["read_first"].as_f64(), Some(0.15));
}

/// The answer to one probe, given as a batch line; the single form is run on
/// the same probe and must answer alike.
fn check(root: &Path, probe: &Value) -> Value {
    let mut args = vec!["check".to_owned()];
    for (key, value) in probe.as_object().unwrap() {
        let values: Vec<&str> = match value {
            Value::Array(entries) => entries.iter().filter_map(Value::as_str).collect(),
            other => vec![other.as_str().unwrap()],
        };
        let flag = if key == "tags" { "tag" } else { key };
        for value in values {
            args.extend([format!("--{flag}"), value.to_owned()]);
        }
    }
    let single = backlog(root, &args.iter().map(String::as_str).collect::<Vec<_>>());
    let src = stage(root, &[probe.to_string()]);
    let batch = backlog(root, &["check", "--ndjson", src.to_str().unwrap()]);
    let row = &batch["results"][0];
    for key in [
        "verdict",
        "fingerprint",
        "candidates",
        "limited",
        "directions",
    ] {
        assert_eq!(row.get(key), single.get(key), "{key}");
    }
    row.clone()
}

fn add(root: &Path, summary: &str, kind: &str, area: &str) -> String {
    let added = backlog(
        root,
        &["add", "--summary", summary, "--kind", kind, "--area", area],
    );
    added["id"].as_str().unwrap().to_owned()
}

fn ids(rows: &Value) -> Vec<&str> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect()
}

#[test]
fn identical_wording_matches_across_area_and_kind() {
    let (_tmp, root) = sandbox();
    let id = add(&root, FLAKE_SUMMARY, "defect", FLAKE_AREA);

    for (kind, area, reason) in [
        ("debt", FLAKE_AREA, "fingerprint"),
        ("defect", "glimpse/src", "summary"),
        ("question", "", "summary"),
    ] {
        let v = check(
            &root,
            &json!({"summary": FLAKE_SUMMARY, "kind": kind, "area": area}),
        );
        assert_eq!(v["verdict"], json!("duplicate"), "{kind} {area}: {v}");
        assert_eq!(ids(&v["candidates"]), [id.as_str()]);
        assert_eq!(v["candidates"][0]["reason"], json!(reason));
    }
}

#[test]
fn a_rejected_direction_returns_its_reason() {
    let (_tmp, root) = sandbox();
    let summary = "move the settings screen into its own window";
    let id = add(&root, summary, "direction", "glimpse/src/view");
    let reason = "a second window loses the keyboard focus";
    backlog(&root, &["triage", &id, "--dismiss", "--reason", reason]);

    let rejected_with = |field: &str| {
        for area in ["glimpse/src/view", "tomlctl/src"] {
            let v = check(
                &root,
                &json!({"summary": summary, "kind": "direction", "area": area}),
            );
            assert_eq!(v["verdict"], json!("rejected"), "{area}: {v}");
            assert_eq!(ids(&v["candidates"]), [id.as_str()]);
            assert_eq!(v["candidates"][0][field], json!(reason), "{v}");
        }
    };
    rejected_with("dismiss_reason");

    age_terminal_date(&store_path(&root), "dismissed");
    let folded = backlog(&root, &["compact", "--older-than", "90d"]);
    assert_eq!(folded["compacted"], json!(1));
    rejected_with("terminal_reason");
}

#[test]
fn area_alone_is_novel_and_text_orders_candidates() {
    let (_tmp, root) = sandbox();
    let area = "tomlctl/src/backlog/check.rs";
    add(&root, NOVEL_SUMMARY, "defect", area);
    let far = add(&root, "sidecar rename fails at times", "defect", area);
    let near = add(
        &root,
        "sidecar rename fails with access denied on windows",
        "defect",
        "glimpse/src",
    );

    let unrelated = check(
        &root,
        &json!({"summary": "colour theme ignores light terminals", "area": area}),
    );
    assert_eq!(unrelated["verdict"], json!("novel"), "{unrelated}");
    assert_eq!(unrelated["candidates"], json!([]));

    let v = check(
        &root,
        &json!({"summary": "sidecar rename fails with access denied", "area": area}),
    );
    assert_eq!(v["verdict"], json!("read-first"));
    assert_eq!(ids(&v["candidates"]), [near.as_str(), far.as_str()]);
    assert_eq!(v["candidates"][0]["shares"], json!([]));
    assert_eq!(v["candidates"][1]["shares"], json!(["area"]));
}

#[test]
fn a_direction_probe_lists_directions_on_its_ground() {
    let (_tmp, root) = sandbox();
    let open = add(&root, "colour rows by age", "direction", "glimpse/src/view");
    let rejected = add(&root, "drop mouse support", "direction", "glimpse");
    add(&root, "rewrite the parser", "direction", "tomlctl/src");
    add(
        &root,
        "legend overlaps footer",
        "defect",
        "glimpse/src/view",
    );
    backlog(
        &root,
        &[
            "triage",
            &rejected,
            "--dismiss",
            "--reason",
            "people use it",
        ],
    );
    // Written by hand, so that only the read of a parked row is under test.
    let store = store_path(&root);
    let parked = r#"
[[backlog]]
id = "B-0000aaaa"
fingerprints = ["0000aaaa0000aaaa"]
kind = "direction"
summary = "ship a plugin system"
problem = "Every view is compiled in."
area = "docs"
evidence = ["glimpse/src/view/items.rs:40"]
status = "parked"
parked = 2026-09-01
park_reason = "wait for a second user"
"#;
    fs::write(&store, fs::read_to_string(&store).unwrap() + parked).unwrap();
    refresh_sidecar(&store);

    let probe = json!({
        "summary": "zoom with ctrl plus",
        "kind": "direction",
        "area": "glimpse/src",
    });
    let v = check(&root, &probe);
    let mut listed = ids(&v["directions"]);
    listed.sort_unstable();
    let mut expected = [open.as_str(), rejected.as_str(), "B-0000aaaa"];
    expected.sort_unstable();
    assert_eq!(listed, expected, "{v}");

    let directions = v["directions"].as_array().unwrap();
    let row = |id: &str| directions.iter().find(|row| row["id"] == id).unwrap();
    assert_eq!(
        row("B-0000aaaa"),
        &json!({
            "id": "B-0000aaaa",
            "summary": "ship a plugin system",
            "status": "parked",
            "problem": "Every view is compiled in.",
            "park_reason": "wait for a second user",
        })
    );
    assert_eq!(row(&rejected)["dismiss_reason"], json!("people use it"));
    assert_eq!(row(&open)["status"], json!("open"));

    let mut other_kind = probe;
    other_kind["kind"] = json!("defect");
    assert!(check(&root, &other_kind).get("directions").is_none());
}

#[test]
fn evidence_is_compared_by_file_and_shown_as_shared() {
    let (_tmp, root) = sandbox();
    backlog(
        &root,
        &[
            "add",
            "--summary",
            "sidecar rename fails at times",
            "--evidence",
            "tomlctl/src/io.rs:88",
            "--tag",
            "windows",
        ],
    );
    let v = check(
        &root,
        &json!({
            "summary": "sidecar rename fails with access denied",
            "evidence": ["README.md", "tomlctl/src/io.rs:12-20"],
            "tags": ["windows"],
        }),
    );
    assert_eq!(v["candidates"][0]["shares"], json!(["evidence", "tags"]));
}

/// A verdict is read from the report alone; check writes nothing to stderr
/// about it, in either error format.
#[test]
fn stderr_says_nothing_about_a_verdict() {
    let (_tmp, root) = sandbox();
    seed_flake(&root);
    let rejected = add(&root, "drop mouse support", "direction", "glimpse");
    backlog(
        &root,
        &[
            "triage",
            &rejected,
            "--dismiss",
            "--reason",
            "people use it",
        ],
    );
    let near = json!({"summary": "pty_readiness_probe flakes"}).to_string();
    let known = json!({"summary": "drop mouse support"}).to_string();
    let src = stage(&root, &[near.clone(), near, known, novel_line()]);
    let stderr = |format: &str| {
        let out = cli(&root)
            .args(["--error-format", format, "backlog", "check", "--ndjson"])
            .arg(src.to_str().unwrap())
            .write_stdin("")
            .assert()
            .success();
        String::from_utf8_lossy(&out.get_output().stderr).to_string()
    };

    assert_eq!(stderr("text"), "");
    assert_eq!(stderr("json"), "");
}

/// A batch row answers exactly as the single-probe form does for the same
/// probe, so a caller can switch forms without re-learning the verdicts.
#[test]
fn a_batch_row_matches_the_single_probe_verdict() {
    let (_tmp, root) = sandbox();
    seed_flake(&root);
    let src = stage(&root, &[flake_line()]);

    let batch = backlog(&root, &["check", "--ndjson", src.to_str().unwrap()]);
    let single = backlog(
        &root,
        &[
            "check",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
        ],
    );
    let row = &batch["results"][0];
    for key in ["verdict", "fingerprint", "candidates"] {
        assert_eq!(row[key], single[key], "{key}");
    }
}

#[test]
fn get_verdict_prints_one_verdict_per_probe() {
    let (_tmp, root) = sandbox();
    seed_flake(&root);
    let src = stage(&root, &[flake_line(), novel_line()]);

    let out = backlog_stdout(
        &root,
        &[
            "check",
            "--ndjson",
            src.to_str().unwrap(),
            "--get",
            "verdict",
        ],
    );
    assert_eq!(out.lines().collect::<Vec<_>>(), ["duplicate", "novel"]);
}

#[test]
fn the_batch_reads_its_probes_from_stdin() {
    let (_tmp, root) = sandbox();
    seed_flake(&root);

    let out = cli(&root)
        .args(["backlog", "check", "--ndjson", "-", "--get", "verdict"])
        .write_stdin(format!("{}\n{}\n", novel_line(), flake_line()))
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert_eq!(stdout.lines().collect::<Vec<_>>(), ["novel", "duplicate"]);
}

#[test]
fn a_malformed_line_is_refused_by_its_source_line() {
    let (_tmp, root) = sandbox();
    // The blank line still counts, so the broken payload is line 3.
    let src = stage(
        &root,
        &[flake_line(), String::new(), "{\"summary\":".to_string()],
    );

    let out = cli(&root)
        .args([
            "--error-format",
            "json",
            "backlog",
            "check",
            "--ndjson",
            src.to_str().unwrap(),
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    assert!(out.get_output().stdout.is_empty(), "no partial answer");
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 3: "), "{message}");
}

#[test]
fn a_blank_summary_is_refused_in_either_form() {
    let (_tmp, root) = sandbox();
    let src = stage(&root, &[flake_line(), json!({"summary": ""}).to_string()]);
    let src = src.to_str().unwrap();
    for (args, expected) in [
        (["--summary", ""], "`--summary` is blank"),
        (["--summary", "  "], "`--summary` is blank"),
        (["--ndjson", src], "line 2: `summary` is blank"),
    ] {
        let out = cli(&root)
            .args(["--error-format", "json", "backlog", "check"])
            .args(args)
            .write_stdin("")
            .assert()
            .failure()
            .code(1);
        assert!(out.get_output().stdout.is_empty(), "no verdict: {args:?}");
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        let err = parse_json_error_envelope(&stderr);
        assert_eq!(err["kind"], json!("validation"));
        assert_eq!(err["message"], json!(expected));
    }
}

/// `@<file>` is not a file read on `--summary`; probing the literal string
/// would answer `novel` for a summary nobody wrote, so it is refused instead.
#[test]
fn an_at_file_summary_is_refused_with_the_stdin_form() {
    let (_tmp, root) = sandbox();
    fs::write(root.join("notes.txt"), format!("{FLAKE_SUMMARY}\n")).unwrap();

    let out = cli(&root)
        .current_dir(&root)
        .args([
            "--error-format",
            "json",
            "backlog",
            "check",
            "--summary",
            "@notes.txt",
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    assert!(out.get_output().stdout.is_empty(), "no verdict");
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("--summary - < notes.txt"), "{message}");
}

#[test]
fn ndjson_conflicts_with_summary() {
    let (_tmp, root) = sandbox();
    let src = stage(&root, &[flake_line()]);

    cli(&root)
        .args([
            "backlog",
            "check",
            "--summary",
            FLAKE_SUMMARY,
            "--ndjson",
            src.to_str().unwrap(),
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(2);
}
