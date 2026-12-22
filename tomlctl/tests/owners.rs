//! Black-box coverage for the `tomlctl owners` verbs over a sandboxed
//! `TOMLCTL_ROOT`.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{OWNERS_STORE, assert_sidecar_matches, cli, parse_json_error_envelope, sandbox};

fn owners(root: &Path, args: &[&str]) -> Value {
    let out = cli(root)
        .arg("owners")
        .args(args)
        .write_stdin("")
        .assert()
        .success();
    serde_json::from_slice(&out.get_output().stdout).expect("stdout is JSON")
}

/// The error of a refused call, which must leave the store as it was.
fn refused(root: &Path, args: &[&str]) -> Value {
    let store = root.join(OWNERS_STORE);
    let before = fs::read(&store).ok();
    let out = cli(root)
        .args(["--error-format", "json", "owners"])
        .args(args)
        .write_stdin("")
        .assert()
        .code(1);
    assert_eq!(fs::read(&store).ok(), before, "`{args:?}` wrote the store");
    parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr))
}

fn listed_ids(root: &Path, args: &[&str]) -> Vec<String> {
    let mut argv = vec!["list"];
    argv.extend_from_slice(args);
    owners(root, &argv)["owners"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

fn seed_two(root: &Path) {
    let rows = root.join("rows.ndjson");
    fs::write(
        &rows,
        concat!(
            r#"{"concern":"ISO date parsing","owner":"src/dates.rs","paths":["src/forms/**/*.rs"]}"#,
            "\n",
            r#"{"concern":"retries","owner":"src/net","source":"a review"}"#,
            "\n"
        ),
    )
    .unwrap();
    let out = owners(root, &["add", "--ndjson", rows.to_str().unwrap()]);
    assert_eq!(
        out,
        json!({"ok": true, "path": OWNERS_STORE, "added": ["O1", "O2"], "replaced": []})
    );
}

#[test]
fn add_writes_a_row_that_list_prints() {
    let (_dir, root) = sandbox();
    assert_eq!(
        owners(&root, &["list"]),
        json!({"path": OWNERS_STORE, "owners": []})
    );
    seed_two(&root);
    let rows = owners(&root, &["list"])["owners"].clone();
    assert_eq!(rows[0]["concern"], "ISO date parsing");
    assert_eq!(rows[0]["owner"], "src/dates.rs");
    assert_eq!(rows[0]["paths"], json!(["src/forms/**/*.rs"]));
    assert_eq!(rows[0]["source"], "manual");
    assert_eq!(rows[1]["paths"], json!([]));
    assert_eq!(rows[1]["source"], "a review");
    assert_sidecar_matches(&root.join(OWNERS_STORE));
}

#[test]
fn adding_a_known_concern_replaces_it_under_its_id() {
    let (_dir, root) = sandbox();
    seed_two(&root);
    let payload = root.join("row.json");
    fs::write(
        &payload,
        r#"{"concern":"iso  date parsing","owner":"src/time.rs"}"#,
    )
    .unwrap();
    let at_path = format!("@{}", payload.display());
    let out = owners(&root, &["add", "--json", &at_path]);
    assert_eq!(out["added"], json!([]));
    assert_eq!(out["replaced"], json!(["O1"]));
    let rows = owners(&root, &["list"])["owners"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    assert_eq!(rows[0]["owner"], "src/time.rs");
    assert_eq!(rows[0]["paths"], json!([]));
}

#[test]
fn list_touching_keeps_the_entries_bearing_on_a_path() {
    let (_dir, root) = sandbox();
    seed_two(&root);
    let touching = |paths: &[&str]| {
        let args: Vec<&str> = paths.iter().flat_map(|p| ["--touching", *p]).collect();
        listed_ids(&root, &args)
    };
    assert_eq!(touching(&["src/net/http/client.rs"]), ["O2"]);
    assert_eq!(touching(&["src/forms/a.rs"]), ["O1"]);
    assert_eq!(touching(&["src/dates.rs", "src/net/x.rs"]), ["O1", "O2"]);
    assert!(touching(&["docs/readme.md"]).is_empty());
    assert_eq!(
        refused(&root, &["list", "--touching", "../x.rs"])["kind"],
        "validation"
    );
}

#[test]
fn remove_takes_rows_out_and_never_reuses_an_id() {
    let (_dir, root) = sandbox();
    seed_two(&root);
    let err = refused(&root, &["remove", "O1,O9"]);
    assert_eq!(err["kind"], "validation");
    assert!(err["message"].as_str().unwrap().contains("O9"), "{err}");

    let out = owners(&root, &["remove", "O2,O2"]);
    assert_eq!(out["removed"], json!(["O2"]));
    assert_eq!(listed_ids(&root, &[]), ["O1"]);
    let out = owners(
        &root,
        &[
            "add",
            "--json",
            r#"{"concern":"logging","owner":"src/log.rs"}"#,
        ],
    );
    assert_eq!(out["added"], json!(["O3"]));
    owners(&root, &["remove", "O1", "O3"]);
    assert!(listed_ids(&root, &[]).is_empty());
}

/// A store without `last_id` still never gives a removed row's id out again.
#[test]
fn remove_records_the_highest_id_when_the_store_lacks_it() {
    let (_dir, root) = sandbox();
    seed_two(&root);
    let store = root.join(OWNERS_STORE);
    let text = fs::read_to_string(&store).unwrap();
    let bare = text.replace("last_id = 2\n", "");
    assert_ne!(bare, text);
    fs::write(&store, bare).unwrap();
    owners(&root, &["remove", "O2"]);
    let out = owners(
        &root,
        &[
            "add",
            "--json",
            r#"{"concern":"logging","owner":"src/log.rs"}"#,
        ],
    );
    assert_eq!(out["added"], json!(["O3"]));
}

#[test]
fn a_bad_row_is_refused_with_nothing_written() {
    let (_dir, root) = sandbox();
    for (row, key) in [
        (r#"{"concern":"x","owner":"../a.rs"}"#, "`owner`"),
        (r#"{"concern":"x","owner":"src/../../a.rs"}"#, "`owner`"),
        (r#"{"concern":"x","owner":"/a.rs"}"#, "`owner`"),
        (r#"{"concern":"x"}"#, "`owner`"),
        (r#"{"concern":"  ","owner":"a.rs"}"#, "`concern`"),
        (r#"{"concern":"x","owner":"a.rs","paths":["["]}"#, "`paths`"),
        (r#"{"concern":"x","owner":"a.rs","id":"O7"}"#, "`id`"),
        (r#"{"concern":"x","owner":"a.rs","path":"b"}"#, "`path`"),
    ] {
        let err = refused(&root, &["add", "--json", row]);
        assert_eq!(err["kind"], "validation", "{row}: {err}");
        let message = err["message"].as_str().unwrap();
        assert!(
            message.contains("owner row") && message.contains(key),
            "{row}: {message}"
        );
    }
    assert!(!root.join(OWNERS_STORE).exists());

    seed_two(&root);
    let rows = root.join("bad.ndjson");
    let good = r#"{"concern":"logging","owner":"src/log.rs"}"#;
    for (second, names) in [
        (r#"{"concern":"caching","owner":"../c.rs"}"#, "line 2"),
        (r#"{"concern":"Logging","owner":"src/l.rs"}"#, "Logging"),
    ] {
        fs::write(&rows, format!("{good}\n{second}\n")).unwrap();
        let err = refused(&root, &["add", "--ndjson", rows.to_str().unwrap()]);
        assert_eq!(err["kind"], "validation", "{err}");
        assert!(err["message"].as_str().unwrap().contains(names), "{err}");
    }
}

#[test]
fn a_malformed_row_can_be_removed_by_its_id() {
    let (_dir, root) = sandbox();
    seed_two(&root);
    let store = root.join(OWNERS_STORE);
    let text = fs::read_to_string(&store).unwrap();
    let broken = text.replace("src/net", "../net");
    assert_ne!(broken, text);
    fs::write(&store, broken).unwrap();
    let err = refused(&root, &["list"]);
    assert!(
        err["message"].as_str().unwrap().contains("owner O2"),
        "{err}"
    );
    owners(&root, &["remove", "O2"]);
    assert_eq!(listed_ids(&root, &[]), ["O1"]);
}

#[test]
fn list_tells_a_store_that_is_not_toml_from_a_malformed_row() {
    let (_dir, root) = sandbox();
    seed_two(&root);
    let store = root.join(OWNERS_STORE);
    fs::write(&store, "x = [").unwrap();
    let err = refused(&root, &["list"]);
    assert_eq!(err["kind"], "parse", "{err}");
    assert!(err["file"].as_str().unwrap().ends_with("owners.toml"));
    fs::write(&store, "owners = 3\n").unwrap();
    assert_eq!(refused(&root, &["list"])["kind"], "validation");
}

#[test]
fn list_honours_the_read_flags() {
    let (_dir, root) = sandbox();
    let err = refused(&root, &["list", "--strict-read"]);
    assert_eq!(err["kind"], "not_found");
    assert!(listed_ids(&root, &["--verify-integrity"]).is_empty());
    seed_two(&root);
    let store = root.join(OWNERS_STORE);
    let text = fs::read_to_string(&store).unwrap();
    fs::write(&store, format!("{text}\n")).unwrap();
    let err = refused(&root, &["list", "--verify-integrity"]);
    assert_eq!(err["kind"], "integrity");
}
