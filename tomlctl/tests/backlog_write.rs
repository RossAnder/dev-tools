//! Black-box coverage for the `tomlctl backlog` write verbs — `add`,
//! `seen`, `relate`, `triage`, `compact` and `evidence dir`.
//!
//! Each case runs the built binary against a throwaway `TOMLCTL_ROOT` that is
//! a real git repository carrying the evidence ignore rules, because
//! `evidence audit`'s `tracked` class shells out to `git check-ignore` and a
//! store outside a repo answers differently.
//!
//! Ids are never hardcoded: every one is read back out of the `add` envelope
//! that minted it, so a change to the id derivation surfaces as a failed
//! shape assertion rather than as a silently-passing lookup.

use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{
    TASKS_SLUG, age_terminal_date, assert_sidecar_matches, backlog, backlog_stdout, cli,
    empty_commit, git_available, git_command, parse_json_error_envelope, sandbox, seed_tasks,
    store_path,
};

const FLAKE_SUMMARY: &str = "pty_readiness_probe flakes on slow CI";
const FLAKE_AREA: &str = "lumina/server/tests/pty_readiness_probe.rs";
const FLAKE_CONTEXT: &str = "Only reproduces when the readiness gate races the first prompt write.";
const DRIFT_SUMMARY: &str = "sqlite migration checksum drifts after a renormalise";
const DRIFT_AREA: &str = "lumina/server/db/migrate.rs";

fn sidecar_path(root: &Path) -> PathBuf {
    root.join(".claude").join("backlog.toml.sha256")
}

fn evidence_dir(root: &Path, id: &str) -> PathBuf {
    root.join(".claude").join("backlog-evidence").join(id)
}

/// Store and sidecar bytes together — the pair a dry run must leave alone.
fn snapshot(root: &Path) -> (Vec<u8>, Vec<u8>) {
    (
        fs::read(store_path(root)).unwrap(),
        fs::read(sidecar_path(root)).unwrap(),
    )
}

fn read_store(root: &Path) -> toml::Value {
    toml::from_str(&fs::read_to_string(store_path(root)).unwrap()).unwrap()
}

fn rows<'a>(doc: &'a toml::Value, array: &str) -> &'a [toml::Value] {
    doc.get(array)
        .and_then(toml::Value::as_array)
        .map_or(&[][..], Vec::as_slice)
}

fn row<'a>(doc: &'a toml::Value, array: &str, id: &str) -> &'a toml::Value {
    rows(doc, array)
        .iter()
        .find(|r| field(r, "id") == Some(id))
        .unwrap_or_else(|| panic!("no `{array}` row with id {id} in:\n{doc}"))
}

fn field<'a>(row: &'a toml::Value, key: &str) -> Option<&'a str> {
    row.get(key).and_then(toml::Value::as_str)
}

fn related(row: &toml::Value) -> Vec<String> {
    row.get("related")
        .and_then(toml::Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// A fresh mint is `B-` plus eight lowercase hex.
fn assert_minted_id(id: &str) {
    let hex = id
        .strip_prefix("B-")
        .unwrap_or_else(|| panic!("id must carry the `B-` prefix; got {id:?}"));
    assert_eq!(hex.len(), 8, "a fresh mint is eight hex wide; got {id:?}");
    assert!(
        hex.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "id must be lowercase hex; got {id:?}"
    );
}

/// The core write walk: mint → bump → second capture → relate → triage →
/// compact. Written as one ordered case because each step's assertion is
/// about the state the previous step left behind.
#[test]
fn mint_bump_relate_triage_and_compact_walk() {
    let (_tmp, root) = sandbox();
    let store = store_path(&root);

    let added = backlog(
        &root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
            "--tag",
            "ci",
            "--tag",
            "windows",
            "--set",
            &format!("problem={FLAKE_CONTEXT}"),
        ],
    );
    assert_eq!(added["ok"], json!(true));
    assert_eq!(added["action"], json!("added"));
    assert_eq!(added["created"], json!(true));
    let id_a = added["id"].as_str().unwrap().to_string();
    assert_minted_id(&id_a);
    let fingerprint = added["fingerprint"].as_str().unwrap().to_string();
    assert_eq!(
        fingerprint.len(),
        16,
        "a fingerprint is 16 hex; got {fingerprint:?}"
    );
    assert_sidecar_matches(&store);

    // The same discovery folds onto the row it already minted.
    let bumped = backlog(
        &root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
        ],
    );
    assert_eq!(bumped["action"], json!("bumped"));
    assert_eq!(bumped["id"].as_str(), Some(id_a.as_str()));
    assert_eq!(bumped["seen_count"], json!(2));

    let second = backlog(
        &root,
        &[
            "add",
            "--summary",
            DRIFT_SUMMARY,
            "--kind",
            "bug",
            "--area",
            DRIFT_AREA,
        ],
    );
    assert_eq!(second["action"], json!("added"));
    assert_eq!(second["created"], json!(false));
    let id_b = second["id"].as_str().unwrap().to_string();
    assert_minted_id(&id_b);
    assert_ne!(id_b, id_a);

    let edge = backlog(
        &root,
        &["relate", &id_a, "--to", &id_b, "--as", "relates-to"],
    );
    assert_eq!(edge["relation"], json!("relates-to"));
    assert_eq!(edge["changed"], json!(true));
    let doc = read_store(&root);
    assert_eq!(related(row(&doc, "backlog", &id_a)), vec![id_b.clone()]);
    assert_eq!(related(row(&doc, "backlog", &id_b)), vec![id_a.clone()]);

    let resolution = "fixed by resolving the binary absolutely";
    let triaged = backlog(
        &root,
        &["triage", &id_a, "--resolve", "--resolution", resolution],
    );
    assert_eq!(triaged["transition"], json!("resolve"));
    assert_eq!(triaged["ids"], json!([id_a]));
    let doc = read_store(&root);
    let a = row(&doc, "backlog", &id_a);
    assert_eq!(field(a, "status"), Some("resolved"));
    assert_eq!(field(a, "resolution"), Some(resolution));
    assert!(
        a.get("resolved").is_some(),
        "a resolved row carries its terminal date; got {a}"
    );
    assert_eq!(
        field(row(&doc, "backlog", &id_b), "status"),
        Some("open"),
        "triage touches only the ids it was handed"
    );
    assert_sidecar_matches(&store);

    // Every write above refreshed the sidecar, so a verifying read passes.
    cli(&root)
        .args(["backlog", "list", "--verify-integrity"])
        .write_stdin("")
        .assert()
        .success();

    age_terminal_date(&store, "resolved");
    let before = snapshot(&root);
    let preview = backlog(&root, &["compact", "--older-than", "90d", "--dry-run"]);
    assert_eq!(preview["dry_run"], json!(true));
    assert_eq!(preview["would_change"]["compacted"], json!(1));
    assert_eq!(preview["would_change"]["remaining"], json!(1));
    assert_eq!(preview["would_change"]["ids"], json!([id_a]));
    assert_eq!(preview["path"], json!(".claude/backlog.toml"));
    assert_eq!(
        snapshot(&root),
        before,
        "`compact --dry-run` must leave the store and its sidecar byte-identical"
    );

    let folded = backlog(&root, &["compact", "--older-than", "90d"]);
    assert_eq!(folded["ok"], json!(true));
    assert_eq!(folded["compacted"], json!(1));
    assert_eq!(folded["remaining"], json!(1));
    let doc = read_store(&root);
    assert!(
        rows(&doc, "backlog")
            .iter()
            .all(|r| field(r, "id") != Some(id_a.as_str())),
        "the folded row leaves the live array; got:\n{doc}"
    );
    let folded_row = row(&doc, "compacted", &id_a);
    assert_eq!(
        folded_row["fingerprints"],
        toml::Value::from(vec![fingerprint])
    );
    assert_eq!(field(folded_row, "problem"), Some(FLAKE_CONTEXT));
    assert_eq!(field(folded_row, "status"), Some("resolved"));
    assert_sidecar_matches(&store);
}

#[test]
fn add_dry_run_leaves_the_store_and_sidecar_byte_identical() {
    let (_tmp, root) = sandbox();
    let flake = [
        "add",
        "--summary",
        FLAKE_SUMMARY,
        "--kind",
        "flaky-test",
        "--area",
        FLAKE_AREA,
    ];
    let minted = backlog(&root, &flake);
    let before = snapshot(&root);

    let preview = backlog(
        &root,
        &[
            "add",
            "--summary",
            "statusline row layout drifts under a narrow terminal",
            "--kind",
            "annoyance",
            "--dry-run",
        ],
    );
    assert_eq!(preview["ok"], json!(true));
    assert_eq!(preview["dry_run"], json!(true));
    assert_eq!(preview["would_change"]["added"], json!(1));
    assert_eq!(preview["would_change"]["updated"], json!(0));
    let previewed = preview["would_change"]["ids"][0].as_str().unwrap();
    assert_minted_id(previewed);
    // The preview names the decision with the live envelope's own keys.
    assert_eq!(preview["action"], json!("added"), "{preview}");
    assert_eq!(preview["id"], json!(previewed), "{preview}");

    let bump = backlog(&root, &[&flake[..], &["--dry-run"][..]].concat());
    assert_eq!(bump["action"], json!("bumped"), "{bump}");
    assert_eq!(bump["id"], minted["id"], "{bump}");
    assert_eq!(bump["seen_count"], json!(2), "{bump}");

    assert_eq!(
        snapshot(&root),
        before,
        "`add --dry-run` must leave the store and its sidecar byte-identical"
    );
}

/// The documented preview idiom: a template over the dry-run envelope reads
/// the would-be mint without a JSON parser, and nothing lands on disk.
#[test]
fn add_dry_run_template_previews_the_action_and_id() {
    let (_tmp, root) = sandbox();
    let line = backlog_stdout(
        &root,
        &[
            "add",
            "--summary",
            DRIFT_SUMMARY,
            "--kind",
            "bug",
            "--area",
            DRIFT_AREA,
            "--dry-run",
            "--template",
            "{action} {id}",
        ],
    );
    let (action, id) = line
        .trim()
        .split_once(' ')
        .unwrap_or_else(|| panic!("expected `<action> <id>`; got {line:?}"));
    assert_eq!(action, "added", "{line:?}");
    assert_minted_id(id);
    assert!(
        !store_path(&root).exists() && !sidecar_path(&root).exists(),
        "`add --dry-run` must not create the store or its sidecar"
    );
}

#[test]
fn add_takes_any_content_field_through_set_and_set_file() {
    let (_tmp, root) = sandbox();
    let proposal = root.join("proposal.md");
    fs::write(&proposal, "use `a`, not \"b\"\n").unwrap();
    let from_file = format!("proposal={}", proposal.display());
    let out = backlog(
        &root,
        &[
            "add",
            "--set",
            "summary=a capture made of fields",
            "--kind",
            "direction",
            "--set",
            "need=waiting",
            "--set",
            "waits_on=the next release",
            "--set",
            "tags=one,two",
            "--set",
            "value=see /home/someone/notes",
            "--set-file",
            &from_file,
        ],
    );
    assert_eq!(out["action"], json!("added"));
    let advisories = out["advisories"].as_array().unwrap();
    assert_eq!(advisories.len(), 1, "{out}");
    assert!(advisories[0].as_str().unwrap().contains("`value`"), "{out}");

    let doc = read_store(&root);
    let stored = row(&doc, "backlog", out["id"].as_str().unwrap());
    for (name, want) in [
        ("summary", "a capture made of fields"),
        ("kind", "direction"),
        ("need", "waiting"),
        ("waits_on", "the next release"),
        ("proposal", "use `a`, not \"b\""),
    ] {
        assert_eq!(field(stored, name), Some(want), "{name}");
    }
    assert_eq!(stored["tags"].as_array().unwrap().len(), 2);

    let before = snapshot(&root);
    for (args, named) in [
        (
            ["--summary", "x", "--set", "summary=y"],
            "`summary` is given more than once",
        ),
        (
            ["--summary", "x", "--set", "status=resolved"],
            "backlog triage",
        ),
        (["--set", "value=x", "--origin", "y"], "`summary`"),
        (
            ["--json", "{\"summary\":\"x\"}", "--set", "value=y"],
            "--set",
        ),
    ] {
        let refused = cli(&root)
            .args(["backlog", "add"])
            .args(args)
            .write_stdin("")
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
        assert!(stderr.contains(named), "{stderr}");
        assert_eq!(snapshot(&root), before);
    }
}

/// The one row a capture stores in a fresh store, less its capture instants.
fn sole_row_of(args: &[&str], stdin: &str) -> toml::Table {
    let (_tmp, root) = sandbox();
    cli(&root)
        .arg("backlog")
        .args(args)
        .write_stdin(stdin.to_string())
        .assert()
        .success();
    let doc = read_store(&root);
    let [stored] = rows(&doc, "backlog") else {
        panic!("one row expected:\n{doc}");
    };
    let mut stored = stored.as_table().unwrap().clone();
    for instant in ["created", "last_seen"] {
        assert!(stored.remove(instant).is_some(), "{instant}");
    }
    stored
}

#[test]
fn a_payload_and_the_flags_store_the_same_blank_values() {
    let from_flags = sole_row_of(
        &[
            "add",
            "--summary",
            DRIFT_SUMMARY,
            "--area",
            " ",
            "--tag",
            " ",
            "--tag",
            " t1 ",
            "--evidence",
            "",
            "--origin",
            "",
            "--base-sha",
            " ",
            "--set",
            "problem=  ",
            "--set",
            "value=  ",
        ],
        "",
    );
    assert_eq!(from_flags["tags"], toml::Value::from(vec!["t1"]));
    assert_eq!(from_flags["area"].as_str(), Some(""));
    for name in ["evidence", "origin", "base_sha", "problem", "value"] {
        assert!(!from_flags.contains_key(name), "{name}: {from_flags}");
    }

    let payload = json!({
        "summary": DRIFT_SUMMARY, "area": " ", "tags": [" ", " t1 "], "evidence": [""],
        "origin": "", "base_sha": " ", "problem": "  ", "value": "  ",
    })
    .to_string();
    for args in [["add", "--json", "-"], ["add-many", "--ndjson", "-"]] {
        assert_eq!(sole_row_of(&args, &payload), from_flags, "{args:?}");
    }
}

/// The coercion is fail-soft — the capture succeeds and the row stores
/// `unsorted` — so the advisory is the only signal that the kind the caller
/// typed was not understood. Nothing else would notice it going away, and a
/// captured stderr never carries it, so the envelope is where it has to be.
#[test]
fn an_unknown_kind_is_coerced_and_the_envelope_says_so() {
    let (_tmp, root) = sandbox();

    let out = cli(&root)
        .args([
            "backlog",
            "add",
            "--summary",
            DRIFT_SUMMARY,
            "--kind",
            "regression",
            "--area",
            DRIFT_AREA,
        ])
        .write_stdin("")
        .assert()
        .success();
    let out = out.get_output();
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");

    let envelope: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
    let advisory = envelope["advisories"][0]
        .as_str()
        .unwrap_or_else(|| panic!("the coercion must reach the envelope: {envelope}"));
    for fragment in ["unknown backlog kind", "`regression`", "`unsorted`"] {
        assert!(
            advisory.contains(fragment),
            "the unknown-kind advisory must carry {fragment}; got: {advisory:?}"
        );
    }
    assert_eq!(
        field(
            row(
                &read_store(&root),
                "backlog",
                envelope["id"].as_str().unwrap()
            ),
            "kind"
        ),
        Some("unsorted")
    );
}

/// A `context` key, flag or `--set` name is refused, naming the field that
/// replaced it, and nothing is written.
#[test]
fn a_context_key_is_refused_naming_problem() {
    let (_tmp, root) = sandbox();
    let batch = root.join("old.ndjson");
    fs::write(
        &batch,
        ndjson(&[json!({"summary": DRIFT_SUMMARY, "context": "drifts"})]),
    )
    .unwrap();
    let payload = json!({"summary": DRIFT_SUMMARY, "context": "drifts"}).to_string();

    for args in [
        vec!["add", "--summary", DRIFT_SUMMARY, "--set", "context=drifts"],
        vec!["add", "--json", payload.as_str()],
        vec!["add-many", "--ndjson", batch.to_str().unwrap()],
    ] {
        let out = cli(&root)
            .arg("backlog")
            .args(&args)
            .write_stdin("")
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(stderr.contains("`problem`"), "{args:?}: {stderr}");
    }
    assert!(!store_path(&root).exists());
}

/// The old kind names are ordinary unknown kinds now: stored as `unsorted`
/// with the name as a tag, and selecting nothing in a list.
#[test]
fn old_names_are_no_longer_mapped() {
    let (_tmp, root) = sandbox();
    let batch = root.join("old.ndjson");
    fs::write(
        &batch,
        ndjson(&[
            json!({"summary": DRIFT_SUMMARY, "kind": "bug"}),
            json!({"summary": CACHE_SUMMARY, "kind": "annoyance"}),
        ]),
    )
    .unwrap();
    let many = backlog(&root, &["add-many", "--ndjson", batch.to_str().unwrap()]);
    let doc = read_store(&root);
    for (index, old) in [(0, "bug"), (1, "annoyance")] {
        let id = many["added"][index].as_str().unwrap();
        let stored = row(&doc, "backlog", id);
        assert_eq!(field(stored, "kind"), Some("unsorted"));
        let tags: Vec<&str> = stored["tags"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t.as_str().unwrap())
            .collect();
        assert_eq!(tags, [old]);
        assert!(
            many["rows"][index]["advisories"][0]
                .as_str()
                .unwrap()
                .contains("unknown backlog kind")
        );
    }

    for old in ["bug", "flaky-test"] {
        let listed = backlog(&root, &["list", "--kind", old]);
        assert_eq!(listed.as_array().map_or(0, Vec::len), 0, "{old}: {listed}");
    }
    let converted = backlog(&root, &["list", "--kind", "defect"]);
    assert_eq!(converted.as_array().map_or(0, Vec::len), 0, "{converted}");

    let by_context = backlog(
        &root,
        &["list", "--grep", "drifts", "--grep-field", "context"],
    );
    assert_eq!(by_context.as_array().map_or(0, Vec::len), 0, "{by_context}");

    let out = cli(&root)
        .args(["backlog", "check", "--summary", DRIFT_SUMMARY])
        .write_stdin("")
        .assert()
        .success();
    assert_eq!(String::from_utf8_lossy(&out.get_output().stderr), "");
}

/// Each backlog read verb threads `--verify-integrity` through its own call
/// site, so a passing verified read cannot tell a plumbed verb from one that
/// silently drops the flag. Only a sidecar that no longer covers the store
/// separates them.
#[test]
fn list_verify_integrity_rejects_a_tampered_sidecar() {
    let (_tmp, root) = sandbox();
    backlog(
        &root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
        ],
    );

    let sidecar = sidecar_path(&root);
    let mut digest = fs::read(&sidecar).unwrap();
    digest[0] = if digest[0] == b'0' { b'1' } else { b'0' };
    fs::write(&sidecar, digest).unwrap();

    let out = cli(&root)
        .args([
            "--error-format",
            "json",
            "backlog",
            "list",
            "--verify-integrity",
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("integrity"));
}

#[test]
fn evidence_dir_writes_only_the_marker_and_is_idempotent() {
    let (_tmp, root) = sandbox();
    let added = backlog(
        &root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
        ],
    );
    let id = added["id"].as_str().unwrap().to_string();
    let before = snapshot(&root);

    let first = backlog(&root, &["evidence", "dir", &id]);
    assert_eq!(first["ok"], json!(true));
    assert_eq!(first["id"].as_str(), Some(id.as_str()));
    assert_eq!(first["created"], json!(true));
    assert_eq!(first["files"], json!(0));
    assert_eq!(
        first["dir"],
        json!(format!(".claude/backlog-evidence/{id}"))
    );

    let dir = evidence_dir(&root, &id);
    assert!(dir.is_dir(), "the drop-box must exist at {}", dir.display());
    let marker = fs::read_to_string(dir.join(".evidence")).unwrap();
    assert!(
        marker.lines().next().unwrap().starts_with(&id),
        "the marker's caption line opens with the item id; got {marker:?}"
    );
    assert_eq!(
        snapshot(&root),
        before,
        "`evidence dir` writes the marker and nothing else"
    );

    let second = backlog(&root, &["evidence", "dir", &id]);
    assert_eq!(second["created"], json!(false));
    assert_eq!(second["files"], json!(0));
}

#[test]
fn on_duplicate_fail_reports_a_validation_envelope_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    backlog(
        &root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
        ],
    );
    let before = snapshot(&root);

    let out = cli(&root)
        .args([
            "--error-format",
            "json",
            "backlog",
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
            "--on-duplicate",
            "fail",
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"));

    assert_eq!(
        snapshot(&root),
        before,
        "a refused duplicate must leave the store and its sidecar untouched"
    );
}

/// One store id maps to one row, so there is no mode that appends a second
/// row under an id the store already holds. The parser is where that is
/// refused — `add` never sees the value.
#[test]
fn on_duplicate_add_is_not_a_parser_value() {
    let (_tmp, root) = sandbox();
    cli(&root)
        .args([
            "backlog",
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
            "--on-duplicate",
            "add",
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(2);
    assert!(
        !store_path(&root).exists(),
        "a rejected parse must not create the store"
    );
}

#[test]
fn add_json_refuses_an_unknown_key_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let typo = json!({"summary": FLAKE_SUMMARY, "kind": "flaky-test", "contxt": "x"});
    let out = cli(&root)
        .args(["--error-format", "json", "backlog", "add", "--json", "-"])
        .write_stdin(typo.to_string())
        .assert()
        .failure()
        .code(1);
    let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("`contxt`"), "{message}");
    assert!(
        !store_path(&root).exists(),
        "a refused payload must not create the store"
    );
}

#[test]
fn dismiss_stores_its_terminal_date_and_reason() {
    let (_tmp, root) = sandbox();
    let added = backlog(
        &root,
        &[
            "add",
            "--summary",
            DRIFT_SUMMARY,
            "--kind",
            "bug",
            "--area",
            DRIFT_AREA,
        ],
    );
    let id = added["id"].as_str().unwrap().to_string();

    let reason = "the renormalise guard removed the drift";
    let triaged = backlog(&root, &["triage", &id, "--dismiss", "--reason", reason]);
    assert_eq!(triaged["transition"], json!("dismiss"));
    assert_eq!(triaged["ids"], json!([id]));

    let doc = read_store(&root);
    let dismissed = row(&doc, "backlog", &id);
    assert_eq!(field(dismissed, "status"), Some("dismissed"));
    assert_eq!(field(dismissed, "dismiss_reason"), Some(reason));
    assert!(
        dismissed.get("dismissed").is_some(),
        "a dismissed row carries its terminal date; got {dismissed}"
    );
    assert_sidecar_matches(&store_path(&root));
}

#[test]
fn triage_with_two_mode_flags_is_a_parser_error() {
    let (_tmp, root) = sandbox();
    let out = cli(&root)
        .args([
            "backlog",
            "triage",
            "B-a1b2c3d4",
            "--promote",
            "--to",
            "alpha",
            "--dismiss",
            "--reason",
            "not worth it",
        ])
        .write_stdin("")
        .assert()
        .failure()
        .code(2);
    // Exit 2 is clap's blanket usage code — a misspelt flag earns it too, and
    // would leave the mutual exclusion itself untested. The conflict wording
    // is what distinguishes it from an unrecognised argument.
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("cannot be used with"),
        "the refusal must be a conflict, not an unrecognised flag; got: {stderr:?}"
    );
}

/// Each `-file` companion lands verbatim — shell metacharacters included —
/// less a leading BOM and one trailing newline, and `--rationale-file` alone
/// satisfies `--reopen`'s parser requirement.
#[test]
fn triage_companions_read_from_files() {
    let (_tmp, root) = sandbox();
    let id = add_drift(&root);
    let stage = |name: &str, text: &str| {
        let path = root.join(name);
        fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    };

    let reason = "it's `gone` after $(renormalise)";
    let reason_file = stage("reason.txt", &format!("\u{feff}{reason}\r\n"));
    backlog(
        &root,
        &["triage", &id, "--dismiss", "--reason-file", &reason_file],
    );
    let doc = read_store(&root);
    assert_eq!(
        field(row(&doc, "backlog", &id), "dismiss_reason"),
        Some(reason)
    );

    let rationale = "flow x closed without it";
    let rationale_file = stage("rationale.txt", &format!("{rationale}\n"));
    backlog(
        &root,
        &[
            "triage",
            &id,
            "--reopen",
            "--rationale-file",
            &rationale_file,
        ],
    );
    let doc = read_store(&root);
    let reopened = row(&doc, "backlog", &id);
    assert_eq!(field(reopened, "status"), Some("open"));
    assert_eq!(field(reopened, "reopen_rationale"), Some(rationale));

    let resolution = "fixed in \"the\" rewrite\nsecond line";
    let resolution_file = stage("resolution.txt", &format!("{resolution}\n"));
    backlog(
        &root,
        &[
            "triage",
            &id,
            "--resolve",
            "--resolution-file",
            &resolution_file,
        ],
    );
    let doc = read_store(&root);
    assert_eq!(
        field(row(&doc, "backlog", &id), "resolution"),
        Some(resolution)
    );
    assert_sidecar_matches(&store_path(&root));
}

/// A companion given both inline and by file is a parser conflict, and the
/// store is left as it was.
#[test]
fn triage_refuses_a_companion_given_inline_and_by_file() {
    let (_tmp, root) = sandbox();
    let id = add_drift(&root);
    let path = root.join("companion.txt");
    fs::write(&path, "from the file\n").unwrap();
    let path = path.to_string_lossy().into_owned();
    let before = snapshot(&root);

    for (mode, flag) in [
        ("--dismiss", "--reason"),
        ("--resolve", "--resolution"),
        ("--reopen", "--rationale"),
    ] {
        let file_flag = format!("{flag}-file");
        let out = cli(&root)
            .args([
                "backlog", "triage", &id, mode, flag, "inline", &file_flag, &path,
            ])
            .write_stdin("")
            .assert()
            .failure()
            .code(2);
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(
            stderr.contains("cannot be used with"),
            "{flag} with {file_flag} must be a conflict; got: {stderr:?}"
        );
    }
    assert_eq!(snapshot(&root), before, "a refused triage writes nothing");
}

#[test]
fn backlog_triage_expect_status_skips_a_changed_row() {
    let (_tmp, root) = sandbox();
    let drift = add_drift(&root);
    let flake = backlog(
        &root,
        &[
            "add",
            "--summary",
            FLAKE_SUMMARY,
            "--kind",
            "flaky-test",
            "--area",
            FLAKE_AREA,
        ],
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    let reason = "already gone";
    backlog(&root, &["triage", &flake, "--dismiss", "--reason", reason]);

    let resolution = "fixed upstream";
    let out = backlog(
        &root,
        &[
            "triage",
            &drift,
            &flake,
            "--resolve",
            "--resolution",
            resolution,
            "--expect-status",
            "open",
        ],
    );
    assert_eq!(out["applied"], json!([drift]));
    assert_eq!(
        out["skipped_stale"],
        json!([{"id": flake, "field": "status", "expected": "open", "found": "dismissed"}])
    );

    let doc = read_store(&root);
    let resolved = row(&doc, "backlog", &drift);
    assert_eq!(field(resolved, "status"), Some("resolved"));
    assert_eq!(field(resolved, "resolution"), Some(resolution));
    let skipped = row(&doc, "backlog", &flake);
    assert_eq!(field(skipped, "status"), Some("dismissed"));
    assert_eq!(field(skipped, "dismiss_reason"), Some(reason));
    assert_sidecar_matches(&store_path(&root));
}

fn add_drift(root: &Path) -> String {
    let added = backlog(
        root,
        &[
            "add",
            "--summary",
            DRIFT_SUMMARY,
            "--kind",
            "bug",
            "--area",
            DRIFT_AREA,
        ],
    );
    added["id"].as_str().unwrap().to_string()
}

/// Run a refused `backlog triage <args…>` and hand back its JSON error.
fn refused_triage(root: &Path, args: &[&str]) -> serde_json::Value {
    let out = cli(root)
        .args(["--error-format", "json", "backlog", "triage"])
        .args(args)
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    parse_json_error_envelope(&stderr)
}

fn promoted_to(root: &Path, id: &str) -> Option<String> {
    field(row(&read_store(root), "backlog", id), "promoted_to").map(str::to_owned)
}

/// The fixture flow, with its `context.toml` at `status` rather than
/// `in-progress`.
fn seed_flow_at(root: &Path, status: &str) {
    seed_tasks(root, "schema_version = 1\n");
    let ctx = root
        .join(".claude")
        .join("flows")
        .join(TASKS_SLUG)
        .join("context.toml");
    let text = fs::read_to_string(&ctx).unwrap();
    let rewritten = text.replace(
        "status = \"in-progress\"",
        &format!("status = \"{status}\""),
    );
    assert_ne!(rewritten, text, "the seeded context must carry a status");
    fs::write(&ctx, rewritten).unwrap();
}

#[test]
fn promote_to_an_unknown_target_is_not_found_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let id = add_drift(&root);
    let before = snapshot(&root);

    let err = refused_triage(&root, &[&id, "--promote", "--to", "no-such-flow"]);
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    assert_eq!(err["arg"], json!("to"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("`no-such-flow`"), "{message}");
    assert!(message.contains("--external"), "{message}");
    assert_eq!(
        snapshot(&root),
        before,
        "a refused promotion must leave the store and its sidecar untouched"
    );
}

/// An unknown id and an unknown `--to` are both `not_found`; `arg` is what
/// tells a caller which of the two it has.
#[test]
fn promote_of_an_unknown_id_names_the_ids_argument() {
    let (_tmp, root) = sandbox();
    add_drift(&root);
    let before = snapshot(&root);

    let err = refused_triage(
        &root,
        &["B-00000000", "--promote", "--to", "external:GH-12"],
    );
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    assert_eq!(err["arg"], json!("ids"), "{err}");
    assert_eq!(snapshot(&root), before);
}

#[test]
fn promote_external_stores_the_prefix_exactly_once() {
    let (_tmp, root) = sandbox();
    let id = add_drift(&root);

    let out = backlog(
        &root,
        &[
            "triage",
            &id,
            "--promote",
            "--to",
            "task-store-polish",
            "--external",
        ],
    );
    assert_eq!(out["transition"], json!("promote"));
    assert_eq!(out["to"], json!("external:task-store-polish"));
    assert_eq!(
        promoted_to(&root, &id).as_deref(),
        Some("external:task-store-polish")
    );

    let out = backlog(
        &root,
        &[
            "triage",
            &id,
            "--promote",
            "--to",
            "external:GH-12",
            "--external",
        ],
    );
    assert_eq!(out["to"], json!("external:GH-12"));
    assert_eq!(promoted_to(&root, &id).as_deref(), Some("external:GH-12"));
    assert_sidecar_matches(&store_path(&root));
}

#[test]
fn promote_into_a_closed_flow_needs_allow_closed() {
    let (_tmp, root) = sandbox();
    seed_flow_at(&root, "complete");
    let id = add_drift(&root);
    let before = snapshot(&root);

    let err = refused_triage(&root, &[&id, "--promote", "--to", TASKS_SLUG]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert_eq!(err["arg"], json!("to"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("`complete`"), "{message}");
    assert!(message.contains("--allow-closed"), "{message}");
    assert_eq!(snapshot(&root), before);

    let out = backlog(
        &root,
        &[
            "triage",
            &id,
            "--promote",
            "--to",
            TASKS_SLUG,
            "--allow-closed",
        ],
    );
    assert_eq!(out["to"], json!(TASKS_SLUG));
    assert_eq!(promoted_to(&root, &id).as_deref(), Some(TASKS_SLUG));
}

#[test]
fn promote_to_a_plan_path_is_not_found_even_when_a_flow_binds_it() {
    let (_tmp, root) = sandbox();
    seed_tasks(&root, "schema_version = 1\n");
    let id = add_drift(&root);
    let plan = format!("docs/plans/{TASKS_SLUG}.md");
    let plan_file = root.join(&plan);
    fs::create_dir_all(plan_file.parent().unwrap()).unwrap();
    fs::write(&plan_file, "# Plan\n").unwrap();
    let before = snapshot(&root);

    let err = refused_triage(&root, &[&id, "--promote", "--to", &plan]);
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    assert_eq!(err["arg"], json!("to"), "{err}");
    assert_eq!(snapshot(&root), before);

    let out = backlog(&root, &["triage", &id, "--promote", "--to", TASKS_SLUG]);
    assert_eq!(out["to"], json!(TASKS_SLUG));
    assert_eq!(promoted_to(&root, &id).as_deref(), Some(TASKS_SLUG));
}

/// stderr is a machine channel: under `--error-format json` it carries the
/// error envelope and nothing else, and every other capture of it — an NDJSON
/// stream, a test harness, a logged agent run — has a parser on the far end.
/// Advisories are therefore terminal-only, and the credential scan reaches a
/// piped caller through the success envelope instead of through stderr.
#[test]
fn advisories_stay_off_a_captured_stderr_and_ride_the_envelope() {
    let (_dir, root) = sandbox();
    let leaky = "auth fails once the ghp_deadbeefcafe token expires";
    let capture = [
        "backlog",
        "add",
        "--summary",
        leaky,
        "--kind",
        "defect",
        "--area",
        "tomlctl/src/io.rs",
    ];

    let minted = cli(&root).args(capture).write_stdin("").assert().success();
    let minted = minted.get_output();
    assert_eq!(
        String::from_utf8_lossy(&minted.stderr),
        "",
        "neither the credential note nor the created-file note may reach a captured stderr"
    );

    let envelope: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&minted.stdout).trim()).unwrap();
    assert_eq!(envelope["created"], json!(true), "{envelope}");
    let advisories = envelope["advisories"]
        .as_array()
        .unwrap_or_else(|| panic!("the envelope must carry `advisories`: {envelope}"));
    assert_eq!(advisories.len(), 1, "{envelope}");
    let advisory = advisories[0].as_str().unwrap();
    assert!(advisory.contains("a credential"), "{advisory}");
    assert!(
        !advisory.contains("ghp_"),
        "the advisory names the field, never the value: {advisory}"
    );

    // The same advisory ahead of a failing run: stderr is the envelope alone.
    let refused = cli(&root)
        .args(["--error-format", "json"])
        .args(capture)
        .args(["--on-duplicate", "fail"])
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&refused.get_output().stderr).to_string();
    assert_eq!(
        stderr.lines().count(),
        1,
        "stderr must be exactly the JSON error envelope: {stderr}"
    );
    assert_eq!(
        parse_json_error_envelope(&stderr)["kind"],
        json!("validation"),
        "{stderr}"
    );
}

/// A caller that reviews a capture with `--dry-run` before committing it must
/// not see less than one that skips the review. The stderr line is
/// terminal-gated, so on a pipe the preview envelope is the only place the
/// credential scan can land.
#[test]
fn a_dry_run_surfaces_the_credential_advisory_on_the_preview_envelope() {
    let (_dir, root) = sandbox();
    let leaky = "auth fails once the ghp_deadbeefcafe token expires";

    let preview = cli(&root)
        .args([
            "backlog",
            "add",
            "--summary",
            leaky,
            "--kind",
            "defect",
            "--area",
            "tomlctl/src/io.rs",
            "--dry-run",
        ])
        .write_stdin("")
        .assert()
        .success();
    let preview = preview.get_output();
    assert_eq!(
        String::from_utf8_lossy(&preview.stderr),
        "",
        "a captured stderr carries no advisory, which is why the envelope must"
    );

    let envelope: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&preview.stdout).trim()).unwrap();
    assert_eq!(envelope["dry_run"], json!(true), "{envelope}");
    assert_eq!(envelope["would_change"]["added"], json!(1), "{envelope}");
    let advisories = envelope["advisories"]
        .as_array()
        .unwrap_or_else(|| panic!("the preview envelope must carry `advisories`: {envelope}"));
    assert_eq!(advisories.len(), 1, "{envelope}");
    let advisory = advisories[0].as_str().unwrap();
    assert!(advisory.contains("a credential"), "{advisory}");
    assert!(
        !advisory.contains("ghp_"),
        "the advisory names the field, never the value: {advisory}"
    );
}

fn flake_line() -> String {
    json!({"summary": FLAKE_SUMMARY, "kind": "defect", "area": FLAKE_AREA}).to_string()
}

fn drift_line() -> String {
    json!({"summary": DRIFT_SUMMARY, "kind": "bug", "area": DRIFT_AREA}).to_string()
}

/// Run a refused `backlog add-many --ndjson -` over `ndjson` and hand back
/// its JSON error.
fn refused_batch(root: &Path, ndjson: String) -> serde_json::Value {
    let out = cli(root)
        .args([
            "--error-format",
            "json",
            "backlog",
            "add-many",
            "--ndjson",
            "-",
        ])
        .write_stdin(ndjson)
        .assert()
        .failure()
        .code(1);
    parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr))
}

#[test]
fn add_many_mints_a_batch_and_folds_a_repeat_onto_its_earlier_line() {
    let (_tmp, root) = sandbox();
    let batch = root.join("batch.ndjson");
    let repeat =
        json!({"summary": FLAKE_SUMMARY, "kind": "defect", "area": FLAKE_AREA, "tags": ["ci"]});
    fs::write(
        &batch,
        format!("{}\n{}\n{repeat}\n", flake_line(), drift_line()),
    )
    .unwrap();

    let out = backlog(
        &root,
        &["add-many", "--ndjson", &format!("@{}", batch.display())],
    );
    assert_eq!(out["ok"], json!(true), "{out}");
    assert_eq!(out["created"], json!(true), "{out}");
    assert_eq!(out["path"], json!(".claude/backlog.toml"), "{out}");
    let rows_out = out["rows"].as_array().unwrap();
    assert_eq!(rows_out.len(), 3, "{out}");
    let id_a = rows_out[0]["id"].as_str().unwrap().to_string();
    let id_b = rows_out[1]["id"].as_str().unwrap().to_string();
    assert_minted_id(&id_a);
    assert_minted_id(&id_b);
    assert_eq!(out["added"], json!([id_a, id_b]), "{out}");
    assert_eq!(out["bumped"], json!([id_a]), "{out}");
    assert_eq!(rows_out[0]["line"], json!(1));
    assert_eq!(rows_out[0]["action"], json!("added"));
    assert_eq!(rows_out[2]["line"], json!(3));
    assert_eq!(rows_out[2]["action"], json!("bumped"));
    assert_eq!(rows_out[2]["id"].as_str(), Some(id_a.as_str()));
    assert_eq!(rows_out[2]["seen_count"], json!(2));

    let doc = read_store(&root);
    assert_eq!(rows(&doc, "backlog").len(), 2, "{doc}");
    let a = row(&doc, "backlog", &id_a);
    assert_eq!(a["seen_count"].as_integer(), Some(2));
    assert_eq!(a["tags"][0].as_str(), Some("ci"));
    assert_sidecar_matches(&store_path(&root));
}

/// Each `rows` entry of the batch preview carries the same `action`/`id` the
/// live batch would, so a per-row template previews every mint and fold.
#[test]
fn add_many_dry_run_template_previews_each_rows_action_and_id() {
    let (_tmp, root) = sandbox();
    let batch = root.join("batch.ndjson");
    fs::write(
        &batch,
        format!("{}\n{}\n{}\n", flake_line(), drift_line(), flake_line()),
    )
    .unwrap();

    let out = backlog_stdout(
        &root,
        &[
            "add-many",
            "--ndjson",
            &format!("@{}", batch.display()),
            "--dry-run",
            "--template",
            "{action} {id}",
        ],
    );
    let lines: Vec<(&str, &str)> = out
        .lines()
        .map(|l| {
            l.split_once(' ')
                .unwrap_or_else(|| panic!("expected `<action> <id>`; got {out:?}"))
        })
        .collect();
    let actions: Vec<&str> = lines.iter().map(|(action, _)| *action).collect();
    assert_eq!(actions, ["added", "added", "bumped"], "{out:?}");
    assert_minted_id(lines[0].1);
    assert_minted_id(lines[1].1);
    assert_eq!(
        lines[2].1, lines[0].1,
        "the repeat folds onto line 1: {out:?}"
    );
    assert!(
        !store_path(&root).exists() && !sidecar_path(&root).exists(),
        "`add-many --dry-run` must not create the store or its sidecar"
    );
}

#[test]
fn add_many_with_a_malformed_line_writes_nothing() {
    let (_tmp, root) = sandbox();
    add_drift(&root);
    let before = snapshot(&root);

    let err = refused_batch(&root, format!("{}\n{{\"summary\": \n", flake_line()));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 2: "), "{message}");
    assert_eq!(
        snapshot(&root),
        before,
        "a batch with one bad line must leave the store and its sidecar byte-identical"
    );
}

#[test]
fn add_many_names_the_line_carrying_an_unknown_key() {
    let (_tmp, root) = sandbox();
    let typo = json!({"summary": "a row with a typo'd field", "contxt": "x"});

    let err = refused_batch(
        &root,
        format!("{}\n{}\n{typo}\n", flake_line(), drift_line()),
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 3: "), "{message}");
    assert!(message.contains("`contxt`"), "{message}");
    assert!(
        !store_path(&root).exists(),
        "a refused batch must not create the store"
    );
}

const CACHE_SUMMARY: &str = "evidence audit re-walks the tree on every call";

/// Three open items — drift, flake, cache — with their minted ids.
fn three_items(root: &Path) -> [String; 3] {
    let drift = add_drift(root);
    let mint = |summary: &str, kind: &str| {
        backlog(root, &["add", "--summary", summary, "--kind", kind])["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let flake = mint(FLAKE_SUMMARY, "flaky-test");
    let cache = mint(CACHE_SUMMARY, "debt");
    [drift, flake, cache]
}

/// Stage `text` as `name` under the sandbox and hand back its path.
fn stage_batch(root: &Path, name: &str, text: &str) -> String {
    let path = root.join(name);
    fs::write(&path, text).unwrap();
    path.to_string_lossy().into_owned()
}

fn ndjson(rows: &[serde_json::Value]) -> String {
    rows.iter().map(|r| format!("{r}\n")).collect()
}

/// Neither an id nor a mode flag is given: the file names both, row by row,
/// and each row's own text lands on its own item.
#[test]
fn triage_ndjson_resolves_three_ids_with_three_texts() {
    let (_tmp, root) = sandbox();
    let [a, b, c] = three_items(&root);
    let texts = [
        "fixed in 1a2b3c4 by the renormalise guard",
        "it's `gone` after $(retry) on \"slow\" runners",
        "cached the walk\nsecond line",
    ];
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[
            json!({"id": a, "resolve": texts[0]}),
            json!({"id": b, "resolve": texts[1]}),
            json!({"id": c, "resolve": texts[2]}),
        ]),
    );

    let out = backlog(&root, &["triage", "--ndjson", &src]);
    assert_eq!(out["ok"], json!(true));
    assert_eq!(out["transition"], json!("resolve"));
    assert_eq!(out["ids"], json!([a, b, c]));
    assert!(
        out.get("applied").is_none(),
        "no expectation, no applied: {out}"
    );

    let doc = read_store(&root);
    for (id, text) in [&a, &b, &c].into_iter().zip(texts) {
        let item = row(&doc, "backlog", id);
        assert_eq!(field(item, "status"), Some("resolved"), "{id}");
        assert_eq!(field(item, "resolution"), Some(text), "{id}");
    }
    assert_sidecar_matches(&store_path(&root));
}

#[test]
fn triage_ndjson_mixes_resolve_and_dismiss_in_one_call() {
    let (_tmp, root) = sandbox();
    let [a, b, _] = three_items(&root);
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[
            json!({"id": a, "resolve": "fixed"}),
            json!({"id": b, "dismiss": "not ours"}),
        ]),
    );

    let out = backlog(&root, &["triage", "--ndjson", &src]);
    assert_eq!(out["transition"], json!("mixed"));
    assert_eq!(
        out["rows"],
        json!([
            {"id": a, "transition": "resolve"},
            {"id": b, "transition": "dismiss"},
        ])
    );
    let doc = read_store(&root);
    assert_eq!(field(row(&doc, "backlog", &a), "resolution"), Some("fixed"));
    let dismissed = row(&doc, "backlog", &b);
    assert_eq!(field(dismissed, "status"), Some("dismissed"));
    assert_eq!(field(dismissed, "dismiss_reason"), Some("not ours"));
}

/// A refused `backlog triage --ndjson <src>`, its JSON error, and proof the
/// store and sidecar were left alone.
fn refused_triage_batch(root: &Path, text: &str) -> serde_json::Value {
    let src = stage_batch(root, "batch.ndjson", text);
    let before = snapshot(root);
    let err = refused_triage(root, &["--ndjson", &src]);
    assert_eq!(snapshot(root), before, "a refused batch writes nothing");
    err
}

#[test]
fn triage_ndjson_refuses_a_row_with_two_modes() {
    let (_tmp, root) = sandbox();
    let [a, b, _] = three_items(&root);
    let err = refused_triage_batch(
        &root,
        &ndjson(&[
            json!({"id": a, "resolve": "fixed"}),
            json!({"id": b, "resolve": "fixed", "dismiss": "dropped"}),
        ]),
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 2: "), "{message}");
    assert!(message.contains("exactly one of"), "{message}");
}

#[test]
fn triage_ndjson_refuses_a_repeated_id() {
    let (_tmp, root) = sandbox();
    let [a, _, _] = three_items(&root);
    let err = refused_triage_batch(
        &root,
        &ndjson(&[
            json!({"id": a, "resolve": "fixed"}),
            json!({"id": a, "dismiss": "dropped"}),
        ]),
    );
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 2: "), "{message}");
    assert!(message.contains("already named on line 1"), "{message}");
}

#[test]
fn triage_ndjson_names_an_unknown_row_key() {
    let (_tmp, root) = sandbox();
    let [a, _, _] = three_items(&root);
    let err = refused_triage_batch(
        &root,
        &ndjson(&[json!({"id": a, "resolve": "fixed", "resolutoin": "typo"})]),
    );
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("`resolutoin`"), "{message}");
    assert!(message.contains("expected one of"), "{message}");
}

/// The line's `--expect-status` is each row's default and a row's own
/// `expect_status` overrides it; a row that no longer matches is reported
/// stale and left alone while the rest move.
#[test]
fn triage_ndjson_skips_a_stale_row() {
    let (_tmp, root) = sandbox();
    let [a, b, c] = three_items(&root);
    for id in [&b, &c] {
        backlog(
            &root,
            &["triage", id, "--dismiss", "--reason", "first pass"],
        );
    }
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[
            json!({"id": a, "resolve": "fixed"}),
            json!({"id": b, "reopen": "came back", "expect_status": "dismissed"}),
            json!({"id": c, "resolve": "fixed too"}),
        ]),
    );

    let out = backlog(
        &root,
        &["triage", "--ndjson", &src, "--expect-status", "open"],
    );
    assert_eq!(out["applied"], json!([a, b]));
    assert_eq!(
        out["skipped_stale"],
        json!([{"id": c, "field": "status", "expected": "open", "found": "dismissed"}])
    );
    let doc = read_store(&root);
    assert_eq!(field(row(&doc, "backlog", &a), "status"), Some("resolved"));
    let reopened = row(&doc, "backlog", &b);
    assert_eq!(field(reopened, "status"), Some("open"));
    assert_eq!(field(reopened, "reopen_rationale"), Some("came back"));
    let skipped = row(&doc, "backlog", &c);
    assert_eq!(field(skipped, "status"), Some("dismissed"));
    assert_eq!(field(skipped, "dismiss_reason"), Some("first pass"));
}

/// A `.toml` record file carries prose verbatim: `'''` keeps backticks,
/// quotes and `$` literal and loses only the newline before its closer.
#[test]
fn triage_ndjson_reads_a_toml_record_file() {
    let (_tmp, root) = sandbox();
    let [a, b, _] = three_items(&root);
    let resolution =
        "Guarded by `renormalise --check`; the \"drift\" was $HOME-relative.\nSecond line.";
    let src = stage_batch(
        &root,
        "batch.toml",
        &format!(
            "[[record]]\nid = \"{a}\"\nresolve = '''\n{resolution}\n'''\n\n\
             [[record]]\nid = \"{b}\"\ndismiss = '''Not ours: C:\\tmp\\x'''\n"
        ),
    );

    backlog(&root, &["triage", "--ndjson", &src]);
    let doc = read_store(&root);
    assert_eq!(
        field(row(&doc, "backlog", &a), "resolution"),
        Some(resolution)
    );
    assert_eq!(
        field(row(&doc, "backlog", &b), "dismiss_reason"),
        Some("Not ours: C:\\tmp\\x")
    );
}

#[test]
fn triage_ndjson_dry_run_writes_nothing() {
    let (_tmp, root) = sandbox();
    let [a, _, _] = three_items(&root);
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[json!({"id": a, "resolve": "fixed"})]),
    );
    let before = snapshot(&root);

    let out = backlog(&root, &["triage", "--ndjson", &src, "--dry-run"]);
    assert_eq!(out["dry_run"], json!(true));
    assert_eq!(out["ids"], json!([a]));
    assert_eq!(snapshot(&root), before, "a dry run writes nothing");
}

/// Run a `backlog triage <args…>` the parser refuses as a conflict, and prove
/// the store and sidecar were left alone.
fn assert_triage_conflict(root: &Path, args: &[&str]) {
    let before = snapshot(root);
    let out = cli(root)
        .args(["backlog", "triage"])
        .args(args)
        .write_stdin("")
        .assert()
        .failure()
        .code(2);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("cannot be used with"),
        "{args:?} must conflict; got: {stderr:?}"
    );
    assert_eq!(snapshot(root), before, "{args:?} writes nothing");
}

#[test]
fn triage_flag_form_refuses_dry_run() {
    let (_tmp, root) = sandbox();
    let [a, _, _] = three_items(&root);
    assert_triage_conflict(&root, &[&a, "--take", "--dry-run"]);
    assert_triage_conflict(&root, &["--id", &a, "--take", "--dry-run"]);
}

#[test]
fn triage_refuses_the_promote_flags_without_promote() {
    let (_tmp, root) = sandbox();
    let [a, _, _] = three_items(&root);
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[json!({"id": a, "promote": "external:GH-12"})]),
    );
    for flag in ["--external", "--allow-closed"] {
        assert_triage_conflict(&root, &["--ndjson", &src, flag]);
        for mode in [
            &["--dismiss", "--reason", "x"][..],
            &["--resolve", "--resolution", "x"],
            &["--reopen", "--rationale", "x"],
            &["--take"],
            &["--park", "--reason", "x"],
        ] {
            let mut args = vec![a.as_str(), flag];
            args.extend(mode);
            assert_triage_conflict(&root, &args);
        }
    }
}

/// Each refusal names a remedy that works from a batch, and the test takes it.
#[test]
fn triage_ndjson_promote_refusals_name_a_remedy_a_batch_can_take() {
    let (_tmp, root) = sandbox();
    seed_flow_at(&root, "complete");
    let [a, b, _] = three_items(&root);

    let err = refused_triage_batch(&root, &ndjson(&[json!({"id": a, "promote": "nosuch"})]));
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("`external:nosuch`"), "{message}");
    assert!(!message.contains("--external"), "{message}");
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[json!({"id": a, "promote": "external:nosuch"})]),
    );
    backlog(&root, &["triage", "--ndjson", &src]);
    assert_eq!(promoted_to(&root, &a).as_deref(), Some("external:nosuch"));

    let err = refused_triage_batch(&root, &ndjson(&[json!({"id": b, "promote": TASKS_SLUG})]));
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    let remedy = format!("--promote --to {TASKS_SLUG} --allow-closed");
    assert!(message.contains("in a call of its own"), "{message}");
    assert!(message.contains(&remedy), "{message}");
    let mut args = vec!["triage", b.as_str()];
    args.extend(remedy.split(' '));
    backlog(&root, &args);
    assert_eq!(promoted_to(&root, &b).as_deref(), Some(TASKS_SLUG));
}

/// Relaxing the mode group for `--ndjson` must not let the flag form through
/// without a mode.
#[test]
fn triage_flag_form_without_a_mode_is_refused() {
    let (_tmp, root) = sandbox();
    let [a, _, _] = three_items(&root);
    let before = snapshot(&root);
    let err = refused_triage(&root, &[&a, "--resolution", "fixed"]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    let message = err["message"].as_str().unwrap();
    assert!(message.contains("exactly one of --promote"), "{message}");
    assert_eq!(snapshot(&root), before);
}

const FLAKE_REPHRASED: &str = "readiness probe test fails at random on loaded runners";

/// The verdict `backlog check` gives a wording, and its best candidate's id.
fn checked(root: &Path, summary: &str, area: &str) -> (String, Option<String>) {
    let out = backlog(root, &["check", "--summary", summary, "--area", area]);
    (
        out["verdict"].as_str().unwrap().to_string(),
        out["candidates"][0]["id"].as_str().map(str::to_string),
    )
}

/// Run a refused `backlog seen <args…>`, require that it wrote nothing, and
/// hand back its JSON error.
fn refused_seen(root: &Path, args: &[&str]) -> serde_json::Value {
    let before = snapshot(root);
    let out = cli(root)
        .args(["--error-format", "json", "backlog", "seen"])
        .args(args)
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    assert_eq!(snapshot(root), before, "a refused repeat writes nothing");
    parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr))
}

/// The repeat is met in the item's own area, then in another: each wording
/// finds the item exactly afterwards, and a capture of it folds onto the item.
#[test]
fn seen_records_a_repeat_under_other_words() {
    let (_tmp, root) = sandbox();
    let id = add_drift(&root);
    let rephrased = "renormalising line endings breaks the migration hash";
    assert_ne!(checked(&root, rephrased, DRIFT_AREA).0, "duplicate");

    let out = backlog(
        &root,
        &[
            "seen",
            &id,
            "--summary",
            rephrased,
            "--evidence",
            "src/a.rs:4",
            "--tag",
            "windows",
        ],
    );
    assert_eq!(out["rows"], json!([{"id": id, "seen_count": 2}]), "{out}");
    let known = ("duplicate".to_string(), Some(id.clone()));
    assert_eq!(checked(&root, rephrased, DRIFT_AREA), known);

    let elsewhere = root.join("wording.txt");
    fs::write(&elsewhere, "checksum `mismatch` at boot\n").unwrap();
    let out = backlog(
        &root,
        &[
            "seen",
            &id,
            "--summary-file",
            elsewhere.to_str().unwrap(),
            "--area",
            "src/boot.rs",
        ],
    );
    assert_eq!(out["rows"][0]["seen_count"], json!(3), "{out}");
    assert_eq!(
        checked(&root, "checksum `mismatch` at boot", "src/boot.rs"),
        known
    );
    assert_eq!(checked(&root, DRIFT_SUMMARY, DRIFT_AREA), known);

    // A wording it already has, and no wording at all, only raise the count.
    backlog(&root, &["seen", &id, "--summary", rephrased]);
    let out = backlog(&root, &["seen", &id]);
    assert_eq!(out["rows"][0]["seen_count"], json!(5), "{out}");

    let doc = read_store(&root);
    let item = row(&doc, "backlog", &id);
    assert_eq!(field(item, "summary"), Some(DRIFT_SUMMARY));
    assert_eq!(field(item, "area"), Some(DRIFT_AREA));
    assert_eq!(item["fingerprints"].as_array().unwrap().len(), 3, "{item}");
    assert_eq!(item["evidence"][0].as_str(), Some("src/a.rs:4"));
    assert_eq!(
        item["tags"].as_array().unwrap().last().unwrap().as_str(),
        Some("windows")
    );
    assert_sidecar_matches(&store_path(&root));

    let folded = backlog(
        &root,
        &["add", "--summary", rephrased, "--area", DRIFT_AREA],
    );
    assert_eq!(folded["action"], json!("bumped"), "{folded}");
    assert_eq!(folded["id"].as_str(), Some(id.as_str()), "{folded}");
}

#[test]
fn seen_changes_no_status() {
    let (_tmp, root) = sandbox();
    let [dismissed, resolved, _] = three_items(&root);
    backlog(
        &root,
        &[
            "triage",
            &dismissed,
            "--dismiss",
            "--reason",
            "not worth it",
        ],
    );
    backlog(
        &root,
        &["triage", &resolved, "--resolve", "--resolution", "fixed"],
    );
    let before = read_store(&root);

    for (id, verdict) in [(&dismissed, "rejected"), (&resolved, "duplicate")] {
        let wording = format!("{verdict} thing under other words");
        backlog(&root, &["seen", id, "--summary", &wording, "--area", ""]);
        assert_eq!(
            checked(&root, &wording, ""),
            (verdict.to_string(), Some(id.clone()))
        );
    }

    let after = read_store(&root);
    for id in [&dismissed, &resolved] {
        let mut was = row(&before, "backlog", id).clone();
        let mut is = row(&after, "backlog", id).clone();
        assert_eq!(is["seen_count"].as_integer(), Some(2));
        for moved in ["seen_count", "last_seen", "fingerprints"] {
            was.as_table_mut().unwrap().remove(moved);
            is.as_table_mut().unwrap().remove(moved);
        }
        assert_eq!(was, is, "only the repeat's own fields move");
    }
}

#[test]
fn seen_refuses_a_wording_another_item_holds() {
    let (_tmp, root) = sandbox();
    let [drift, flake, _] = three_items(&root);
    let err = refused_seen(&root, &[&drift, "--summary", FLAKE_SUMMARY, "--area", ""]);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    assert!(err["message"].as_str().unwrap().contains(&flake), "{err}");
}

#[test]
fn seen_refuses_an_unknown_item_and_an_area_without_a_wording() {
    let (_tmp, root) = sandbox();
    let drift = add_drift(&root);
    let err = refused_seen(&root, &["B-deadbeef"]);
    assert_eq!(err["kind"], json!("not_found"), "{err}");
    let err = refused_seen(&root, &[&drift, "--area", "src/boot.rs"]);
    assert!(
        err["message"].as_str().unwrap().contains("`summary`"),
        "{err}"
    );
}

#[test]
fn seen_ndjson_counts_each_row_and_lands_whole_or_not_at_all() {
    let (_tmp, root) = sandbox();
    let [drift, flake, cache] = three_items(&root);
    let repeats = [
        json!({"id": flake, "summary": FLAKE_REPHRASED, "tags": ["ci"]}),
        json!({"id": cache}),
        json!({"id": flake, "summary": "the pty probe is racy", "area": "ci"}),
    ];
    let taken = json!({"id": drift, "summary": FLAKE_REPHRASED, "area": ""});

    let whole = [repeats.as_slice(), &[taken]].concat();
    let src = stage_batch(&root, "refused.ndjson", &ndjson(&whole));
    let err = refused_seen(&root, &["--ndjson", &src]);
    let message = err["message"].as_str().unwrap();
    assert!(
        message.starts_with("line 4: ") && message.contains(&flake),
        "{message}"
    );

    let src = stage_batch(
        &root,
        "typo.ndjson",
        &ndjson(&[json!({"id": drift, "sumary": "x"})]),
    );
    let err = refused_seen(&root, &["--ndjson", &src]);
    let message = err["message"].as_str().unwrap();
    assert!(message.starts_with("line 1: "), "{message}");
    assert!(message.contains("`sumary`"), "{message}");

    let src = stage_batch(&root, "batch.ndjson", &ndjson(&repeats));
    let out = backlog(&root, &["seen", "--ndjson", &src]);
    assert_eq!(
        out["rows"],
        json!([
            {"id": flake, "seen_count": 2},
            {"id": cache, "seen_count": 2},
            {"id": flake, "seen_count": 3},
        ]),
        "{out}"
    );
    assert_eq!(
        checked(&root, "the pty probe is racy", "ci"),
        ("duplicate".to_string(), Some(flake))
    );
}

fn park(root: &Path, id: &str) {
    backlog(
        root,
        &["triage", id, "--park", "--reason", "not this quarter"],
    );
}

#[test]
fn take_opens_and_readies_an_item() {
    let (_tmp, root) = sandbox();
    let added = backlog(
        &root,
        &[
            "add",
            "--summary",
            "offer a pass between milestones",
            "--kind",
            "direction",
            "--set",
            "need=waiting",
            "--set",
            "waits_on=the next release",
        ],
    );
    let id = added["id"].as_str().unwrap();
    park(&root, id);

    let out = backlog(&root, &["triage", id, "--take"]);
    assert_eq!(out["transition"], json!("take"));
    let store = read_store(&root);
    let taken = row(&store, "backlog", id);
    assert_eq!(field(taken, "status"), Some("open"));
    assert_eq!(field(taken, "need"), Some("ready"));
    assert!(
        taken.get("taken").is_some_and(toml::Value::is_datetime),
        "{taken}"
    );
    for gone in ["parked", "park_reason", "waits_on"] {
        assert!(taken.get(gone).is_none(), "`{gone}` must go: {taken}");
    }
    assert_sidecar_matches(&store_path(&root));
}

#[test]
fn take_and_park_refuse_a_claimed_or_closed_item() {
    let (_tmp, root) = sandbox();
    let [promoted, dismissed, resolved] = three_items(&root);
    let added = backlog(&root, &["add", "--summary", "offer a pass, set aside"]);
    let parked = added["id"].as_str().unwrap().to_string();
    backlog(
        &root,
        &["triage", &promoted, "--promote", "--to", "external:GH-12"],
    );
    backlog(
        &root,
        &["triage", &dismissed, "--dismiss", "--reason", "not ours"],
    );
    backlog(
        &root,
        &["triage", &resolved, "--resolve", "--resolution", "fixed"],
    );
    park(&root, &parked);

    let before = snapshot(&root);
    let take = &["--take"][..];
    let again = &["--park", "--reason", "later"][..];
    let mut refusals = vec![(&parked, again)];
    for id in [&promoted, &dismissed, &resolved] {
        refusals.extend([(id, take), (id, again)]);
    }
    for (id, mode) in refusals {
        let mut args = vec![id.as_str()];
        args.extend(mode);
        let err = refused_triage(&root, &args);
        assert_eq!(err["kind"], json!("validation"), "{err}");
        let message = err["message"].as_str().unwrap();
        assert!(
            message.contains(id.as_str()) && message.contains("--reopen"),
            "{message}"
        );
    }
    assert_eq!(snapshot(&root), before, "a refused move writes nothing");

    let err = refused_triage_batch(
        &root,
        &ndjson(&[
            json!({"id": parked, "take": true}),
            json!({"id": promoted, "take": true}),
        ]),
    );
    assert!(
        err["message"].as_str().unwrap().contains("--reopen"),
        "{err}"
    );
}

#[test]
fn triage_ndjson_takes_parks_and_dismisses_in_one_call() {
    let (_tmp, root) = sandbox();
    let [a, b, c] = three_items(&root);
    let src = stage_batch(
        &root,
        "batch.ndjson",
        &ndjson(&[
            json!({"id": a, "take": true}),
            json!({"id": b, "park": "after the release"}),
            json!({"id": c, "dismiss": "against the goal"}),
        ]),
    );
    let out = backlog(&root, &["triage", "--ndjson", &src]);
    assert_eq!(out["transition"], json!("mixed"));
    let store = read_store(&root);
    assert_eq!(field(row(&store, "backlog", &a), "need"), Some("ready"));
    assert_eq!(
        field(row(&store, "backlog", &b), "park_reason"),
        Some("after the release")
    );
    assert_eq!(
        field(row(&store, "backlog", &c), "dismiss_reason"),
        Some("against the goal")
    );

    for bad in [
        json!({"id": a, "take": false}),
        json!({"id": a, "take": "yes please"}),
        json!({"id": a, "take": true, "rationale": "why"}),
        json!({"id": a, "park": true}),
        json!({"id": a, "park": " "}),
    ] {
        let err = refused_triage_batch(&root, &ndjson(std::slice::from_ref(&bad)));
        assert_eq!(err["kind"], json!("validation"), "{bad}: {err}");
    }
}

#[test]
fn triage_ndjson_conflicts_with_ids_and_mode_flags() {
    let (_tmp, root) = sandbox();
    add_drift(&root);
    let src = stage_batch(&root, "batch.ndjson", "");
    for extra in [&["B-a1b2c3d4"][..], &["--resolve", "--resolution", "x"][..]] {
        assert_triage_conflict(&root, &[&["--ndjson", src.as_str()], extra].concat());
    }
}

/// The `base_sha` that `add --auto-base-sha` stores under `root` when it runs
/// in `dir`.
fn auto_base_sha_from(root: &Path, dir: &Path) -> Option<String> {
    let out = cli(root)
        .current_dir(dir)
        .args(["backlog", "add", "--summary", FLAKE_SUMMARY])
        .arg("--auto-base-sha")
        .assert()
        .success();
    let added: serde_json::Value = serde_json::from_slice(&out.get_output().stdout).unwrap();
    let store = read_store(root);
    let stored = row(&store, "backlog", added["id"].as_str().unwrap());
    field(stored, "base_sha").map(str::to_string)
}

#[test]
fn auto_base_sha_is_a_commit_of_the_stores_repository() {
    if !git_available() {
        eprintln!("skipping: git is not on PATH");
        return;
    }
    let (_tmp, root) = sandbox();
    let (_elsewhere_tmp, elsewhere) = sandbox();
    let own = empty_commit(&root, "the store's repository");
    let foreign = empty_commit(&elsewhere, "another repository");
    assert_ne!(own, foreign);
    assert_eq!(auto_base_sha_from(&root, &elsewhere), Some(own));
}

#[test]
fn auto_base_sha_in_a_linked_worktree_is_that_worktrees_commit() {
    if !git_available() {
        eprintln!("skipping: git is not on PATH");
        return;
    }
    let (_tmp, root) = sandbox();
    let main = empty_commit(&root, "on the main worktree");
    let holder = tempfile::tempdir().unwrap();
    let linked = holder.path().join("linked");
    let added = git_command(&root)
        .args(["worktree", "add", "-q", "-b", "linked"])
        .arg(&linked)
        .output()
        .unwrap();
    assert!(added.status.success(), "{added:?}");
    let seen_in = empty_commit(&linked, "on the linked worktree");
    assert_ne!(main, seen_in);
    assert_eq!(auto_base_sha_from(&root, &linked), Some(seen_in));
}

#[test]
fn relate_says_an_unknown_id_never_existed() {
    let (_tmp, root) = sandbox();
    let id = add_drift(&root);
    let before = snapshot(&root);
    for (a, b) in [("B-00000000", id.as_str()), (id.as_str(), "B-00000000")] {
        let out = cli(&root)
            .args(["--error-format", "json", "backlog", "relate"])
            .args([a, "--to", b, "--as", "relates-to"])
            .assert()
            .failure()
            .code(1);
        let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
        assert_eq!(err["kind"], json!("not_found"), "{err}");
        assert_eq!(
            err["message"],
            json!("no backlog item with id \"B-00000000\"")
        );
    }
    assert_eq!(snapshot(&root), before);
}
