//! Black-box coverage for the `tomlctl owners` verbs over a sandboxed
//! `TOMLCTL_ROOT`.

use serde_json::{Value, json};
use std::fs;
use std::path::Path;

use crate::common;
use common::{
    OWNERS_STORE, TASKS_SLUG, assert_sidecar_matches, cli, empty_commit, flow_dir, owner_rows,
    parse_json_error_envelope, sandbox, seed_tasks, stdout_json, tasks_store,
};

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
fn a_symbol_is_kept_until_the_owner_path_changes() {
    let (_dir, root) = sandbox();
    let add = |row: &str| {
        owners(&root, &["add", "--json", row]);
        owners(&root, &["list"])["owners"][0].clone()
    };
    let row = add(r#"{"concern":"dates","owner":"src/dates.rs","symbol":"dates::parse_iso"}"#);
    assert_eq!(row["owner"], "src/dates.rs");
    assert_eq!(row["symbol"], "dates::parse_iso");
    let row = add(r#"{"concern":"Dates","owner":"./src/dates.rs","source":"again"}"#);
    assert_eq!(row["source"], "again");
    assert_eq!(row["symbol"], "dates::parse_iso");
    let row = add(r#"{"concern":"dates","owner":"src/dates.rs","symbol":"parse_day"}"#);
    assert_eq!(row["symbol"], "parse_day");
    let row = add(r#"{"concern":"dates","owner":"src/time.rs"}"#);
    assert_eq!(row["symbol"], "");
}

/// The symbol recorded on the owner of `ISO date parsing` when task 1, whose
/// note says `src/dates.rs` owns it, is stamped beside a plan store holding
/// `plan`; no store for `None`.
fn stamped_symbol(plan: Option<&str>) -> Option<String> {
    let (_dir, root) = sandbox();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(
        root.join("src/dates.rs"),
        "// How dates are read\nfn parse_iso() {}\nfn format_iso() {}\n",
    )
    .unwrap();
    let store = format!(
        "{}\n[[file_notes]]\nref = \"task-1\"\nfile = \"src/dates.rs\"\n\
         note = \"(new) (owns: ISO date parsing)\"\n",
        tasks_store(&["A"], &[(1, "A")])
    );
    seed_tasks(&root, &store);
    if let Some(plan) = plan {
        fs::write(flow_dir(&root, TASKS_SLUG).join("plan.toml"), plan).unwrap();
    }
    let sha = empty_commit(&root, "c");
    let out = stdout_json(
        &cli(&root)
            .args(["tasks", "update", "1", "--slug", TASKS_SLUG])
            .args(["--status", "done", "--commit", &sha])
            .assert()
            .success(),
    );
    assert_eq!(out["owner_errors"], json!([]), "{out}");
    let rows = owner_rows(&root);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["owner"].as_str(), Some("src/dates.rs"));
    rows[0].get("symbol").map(|s| s.as_str().unwrap().into())
}

/// A plan store with one attempt at task 1 per list of `(symbol, path, owns)`.
fn attempts_providing(attempts: &[&[(&str, &str, &str)]]) -> String {
    let attempts: Vec<Value> = attempts
        .iter()
        .enumerate()
        .map(|(i, provides)| {
            let provides: Vec<Value> = provides
                .iter()
                .map(|(symbol, path, owns)| {
                    json!({"symbol": symbol, "path": path, "use": "u", "changed": "", "owns": owns})
                })
                .collect();
            json!({
                "task": 1, "run_id": format!("wf_{i}"), "milestone": "A", "status": "done",
                "summary": "x", "block": "present", "provides": provides,
            })
        })
        .collect();
    toml::to_string(&json!({"schema_version": 14, "attempt": attempts})).unwrap()
}

#[test]
fn a_stamp_records_the_function_the_note_says_owns_the_concern() {
    let named = ("dates::parse_iso", "./src/dates.rs", "iso  Date parsing");
    let other = ("dates::format_iso", "src/dates.rs", "ISO date printing");
    let elsewhere = ("parse", "src/other.rs", "ISO date parsing");
    let symbol = |attempts: &[&[_]]| stamped_symbol(Some(&attempts_providing(attempts)));
    let parse_iso = Some("dates::parse_iso".to_string());
    assert_eq!(symbol(&[&[elsewhere, other, named]]), parse_iso);
    assert_eq!(symbol(&[&[other], &[other, named]]), parse_iso);
    assert_eq!(
        symbol(&[&[("How dates\nare read", "src/dates.rs", "ISO date parsing")]]),
        Some("How dates are read".to_string())
    );
    for absent in ["dates::parse_iso, format_iso", "dates::parse_time"] {
        let provided = (absent, "src/dates.rs", "ISO date parsing");
        assert_eq!(symbol(&[&[provided]]), None, "{absent}");
    }
}

#[test]
fn a_stamp_without_owns_takes_the_files_only_entry_or_none() {
    let parse = ("dates::parse_iso", "src/dates.rs", "");
    let format = ("dates::format_iso", "src/dates.rs", "");
    let elsewhere = ("net::connect", "src/net.rs", "");
    let one = attempts_providing(&[&[elsewhere, parse]]);
    assert_eq!(
        stamped_symbol(Some(&one)),
        Some("dates::parse_iso".to_string())
    );
    let two = attempts_providing(&[&[parse, format]]);
    let later_has_none = attempts_providing(&[&[parse], &[]]);
    for plan in [
        Some(two.as_str()),
        Some(&later_has_none),
        Some("attempt = ["),
        Some("schema_version = 999\n"),
        None,
    ] {
        assert_eq!(stamped_symbol(plan), None, "{plan:?}");
    }
}

#[test]
fn list_marks_stale_an_entry_whose_file_or_symbol_is_gone() {
    let (_dir, root) = sandbox();
    fs::create_dir_all(root.join("src/net")).unwrap();
    fs::write(root.join("src/dates.rs"), "fn parse_iso_date() {}\n").unwrap();
    fs::write(root.join("src/rules.md"), "## How dates are read\n").unwrap();
    for (owner, symbol, stale) in [
        ("src/dates.rs", None, false),
        ("src/gone.rs", None, true),
        ("src/gone.rs", Some("parse_iso_date"), true),
        ("src/dates.rs", Some("parse_iso_date"), false),
        ("src/dates.rs", Some("dates::parse_iso_date"), false),
        ("src/dates.rs", Some("dates::parse_iso"), true),
        ("src/rules.md", Some("How dates are read"), false),
        ("src/rules.md", Some("How times are read"), true),
        ("src/net", None, false),
        ("src/net", Some("connect"), false),
    ] {
        let mut row = json!({"concern": "dates", "owner": owner});
        if let Some(symbol) = symbol {
            row["symbol"] = json!(symbol);
        }
        owners(&root, &["add", "--json", &row.to_string()]);
        let listed = owners(&root, &["list"])["owners"][0].clone();
        assert_eq!(listed["stale"], stale, "{row}: {listed}");
        assert_eq!(listed["symbol"], symbol.unwrap_or_default(), "{row}");
        owners(&root, &["remove", listed["id"].as_str().unwrap()]);
    }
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
        (r#"{"concern":"x","owner":"a.rs","symbol":" "}"#, "`symbol`"),
        (
            r#"{"concern":"x","owner":"a.rs","symbol":"a\nb"}"#,
            "`symbol`",
        ),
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
