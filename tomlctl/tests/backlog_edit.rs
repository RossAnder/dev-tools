//! Black-box coverage for `tomlctl backlog edit`.

use serde_json::json;
use std::fs;
use std::path::Path;

use crate::common;
use common::{assert_sidecar_matches, backlog, cli, sandbox, store_path};

fn mint(root: &Path, summary: &str) -> String {
    let added = backlog(
        root,
        &[
            "add",
            "--summary",
            summary,
            "--kind",
            "debt",
            "--tag",
            "keep",
        ],
    );
    added["id"].as_str().unwrap().to_string()
}

fn read_store(root: &Path) -> toml::Value {
    toml::from_str(&fs::read_to_string(store_path(root)).unwrap()).unwrap()
}

fn row(root: &Path, id: &str) -> toml::Value {
    read_store(root)["backlog"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"].as_str() == Some(id))
        .unwrap()
        .clone()
}

fn strs(row: &toml::Value, key: &str) -> Vec<String> {
    row.get(key)
        .and_then(toml::Value::as_array)
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

fn failure_stderr(root: &Path, args: &[&str]) -> String {
    let out = cli(root)
        .arg("backlog")
        .args(args)
        .write_stdin("")
        .assert()
        .failure();
    String::from_utf8_lossy(&out.get_output().stderr).to_string()
}

#[test]
fn problem_is_replaced_from_a_file_with_backticks_and_quotes() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "first discovery");
    let text = "run `cargo test` and say \"done\" -- it's 'fine'";
    let file = root.join("ctx.md");
    fs::write(&file, format!("{text}\n")).unwrap();

    let out = backlog(
        &root,
        &[
            "edit",
            &id,
            "--set-file",
            &format!("problem={}", file.to_str().unwrap()),
        ],
    );
    assert_eq!(out["ok"], json!(true));
    assert_eq!(out["rows"], json!([{"id": id, "changed": true}]));
    assert_eq!(row(&root, &id)["problem"].as_str(), Some(text));
    assert_sidecar_matches(&store_path(&root));
}

#[test]
fn tags_are_added_and_removed() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "second discovery");

    let out = backlog(
        &root,
        &[
            "edit",
            &id,
            "--add-tag",
            "x",
            "--add-tag",
            "y",
            "--remove-tag",
            "keep",
        ],
    );
    assert_eq!(out["rows"][0]["changed"], json!(true));
    assert_eq!(strs(&row(&root, &id), "tags"), ["x", "y"]);

    let again = backlog(&root, &["edit", &id, "--add-tag", "x"]);
    assert_eq!(again["rows"][0]["changed"], json!(false));
}

#[test]
fn ndjson_edits_two_rows_without_a_positional_id() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha discovery");
    let b = mint(&root, "beta discovery");
    let ndjson = root.join("edits.ndjson");
    fs::write(
        &ndjson,
        format!(
            "{}\n{}\n",
            json!({"id": a, "origin": "review", "tags": ["t1"]}),
            json!({"id": b, "problem": "why", "evidence": ["x.log"]}),
        ),
    )
    .unwrap();

    let out = backlog(&root, &["edit", "--ndjson", ndjson.to_str().unwrap()]);
    assert_eq!(
        out["rows"],
        json!([{"id": a, "changed": true}, {"id": b, "changed": true}])
    );
    let ra = row(&root, &a);
    assert_eq!(ra["origin"].as_str(), Some("review"));
    assert_eq!(strs(&ra, "tags"), ["t1"]);
    let rb = row(&root, &b);
    assert_eq!(rb["problem"].as_str(), Some("why"));
    assert_eq!(strs(&rb, "evidence"), ["x.log"]);
}

#[test]
fn a_toml_record_file_is_read() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "record discovery");
    let record = root.join("edits.toml");
    fs::write(
        &record,
        format!("[[record]]\nid = \"{id}\"\nproblem = '''\nuse `a` and \"b\"\n'''\n"),
    )
    .unwrap();

    backlog(&root, &["edit", "--ndjson", record.to_str().unwrap()]);
    assert_eq!(
        row(&root, &id)["problem"].as_str(),
        Some("use `a` and \"b\"")
    );
}

/// Capture `summary` again and return the action and the id it landed on.
fn recapture(root: &Path, summary: &str, area: &str) -> (String, String) {
    let out = backlog(root, &["add", "--summary", summary, "--area", area]);
    let text = |key: &str| out[key].as_str().unwrap().to_string();
    (text("action"), text("id"))
}

#[test]
fn a_corrected_summary_keeps_the_id_and_both_wordings() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "gamma discovery");
    let other = mint(&root, "a neighbour");
    backlog(
        &root,
        &["relate", &id, "--to", &other, "--as", "relates-to"],
    );
    let dir = backlog(&root, &["evidence", "dir", &id]);
    fs::write(
        root.join(dir["dir"].as_str().unwrap()).join("trace.log"),
        "x",
    )
    .unwrap();

    let out = backlog(&root, &["edit", &id, "--set", "summary=gamma, corrected"]);
    assert_eq!(out["rows"], json!([{"id": id, "changed": true}]));
    let edited = row(&root, &id);
    assert_eq!(edited["summary"].as_str(), Some("gamma, corrected"));
    assert_eq!(strs(&edited, "related"), [other.as_str()]);
    assert_eq!(strs(&row(&root, &other), "related"), [id.as_str()]);
    let held = backlog(&root, &["list", "--has-evidence", "--count"]);
    assert_eq!(held["count"], json!(1));

    for wording in ["gamma discovery", "gamma, corrected"] {
        let found = recapture(&root, wording, "");
        assert_eq!(found, ("bumped".to_string(), id.clone()), "{wording}");
    }
    assert_sidecar_matches(&store_path(&root));
}

#[test]
fn a_wording_another_item_holds_is_refused() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "gamma discovery");
    let other = mint(&root, "taken wording");
    backlog(&root, &["edit", &other, "--set", "summary=moved on"]);
    let before = fs::read(store_path(&root)).unwrap();

    // The other item is known by its earlier wording as well as its present one.
    for wording in ["Taken wording!", "moved on"] {
        let stderr = failure_stderr(
            &root,
            &["edit", &id, "--set", &format!("summary={wording}")],
        );
        assert!(stderr.contains(&other), "{stderr}");
        assert_eq!(fs::read(store_path(&root)).unwrap(), before);
    }
}

#[test]
fn sorting_and_detail_fields_are_set_and_cleared() {
    let (_tmp, root) = sandbox();
    let a = mint(&root, "alpha discovery");
    let b = mint(&root, "beta discovery");
    let detail = root.join("detail.md");
    fs::write(&detail, "run `cargo test`, then \"stop\"\n").unwrap();

    backlog(
        &root,
        &[
            "edit",
            &a,
            "--set",
            "kind=defect",
            "--set",
            "area=src/io.rs",
            "--set",
            "need=waiting",
            "--set",
            "waits_on=the next release",
            "--set-file",
            &format!("problem={}", detail.display()),
            "--set",
            "proposal=do this, then that",
            "--set",
            "value=saves=time",
            "--set",
            "settled_by=a probe",
            "--set",
            "tags=one,two",
        ],
    );
    let set = row(&root, &a);
    for (field, want) in [
        ("kind", "defect"),
        ("area", "src/io.rs"),
        ("need", "waiting"),
        ("waits_on", "the next release"),
        ("problem", "run `cargo test`, then \"stop\""),
        ("proposal", "do this, then that"),
        ("value", "saves=time"),
        ("settled_by", "a probe"),
    ] {
        assert_eq!(set[field].as_str(), Some(want), "{field}");
    }
    assert_eq!(strs(&set, "tags"), ["one", "two"]);
    assert_eq!(strs(&set, "fingerprints").len(), 2);
    for area in ["", "src/io.rs"] {
        let found = recapture(&root, "alpha discovery", area);
        assert_eq!(found, ("bumped".to_string(), a.clone()), "{area}");
    }

    let prose = ["problem", "proposal", "value", "settled_by"];
    let mut args = vec!["edit", &a, "--set", "need=ready"];
    for field in prose {
        args.extend(["--clear", field]);
    }
    backlog(&root, &args);
    let cleared = row(&root, &a);
    assert_eq!(cleared["need"].as_str(), Some("ready"));
    for field in prose.iter().chain(&["waits_on"]) {
        assert!(cleared.get(field).is_none(), "{field}");
    }

    let batch = root.join("sort.ndjson");
    fs::write(
        &batch,
        format!(
            "{}\n{}\n",
            json!({"id": a, "need": null, "kind": "debt", "proposal": "again"}),
            json!({"id": b, "need": "waiting", "waits_on": "alpha", "value": "much",
                   "area": "docs", "settled_by": null}),
        ),
    )
    .unwrap();
    let out = backlog(&root, &["edit", "--ndjson", batch.to_str().unwrap()]);
    assert_eq!(
        out["rows"],
        json!([{"id": a, "changed": true}, {"id": b, "changed": true}])
    );
    let first = row(&root, &a);
    assert!(first.get("need").is_none());
    assert_eq!(first["kind"].as_str(), Some("debt"));
    assert_eq!(first["proposal"].as_str(), Some("again"));
    let second = row(&root, &b);
    assert_eq!(second["waits_on"].as_str(), Some("alpha"));
    assert_eq!(second["value"].as_str(), Some("much"));
    assert_eq!(second["area"].as_str(), Some("docs"));
}

#[test]
fn a_flag_edit_refuses_a_field_given_twice_or_owned_elsewhere() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "gamma discovery");
    let before = fs::read(store_path(&root)).unwrap();
    for (flags, named) in [
        (
            ["--tags", "a", "--set", "tags=b"],
            "`tags` is given more than once",
        ),
        (
            ["--set", "value=a", "--clear", "value"],
            "`value` is given more than once",
        ),
        (
            ["--set", "problem=a", "--set", "problem=b"],
            "`problem` is given more than once",
        ),
        (
            ["--origin", "a", "--set", "status=resolved"],
            "backlog triage",
        ),
        (["--origin", "a", "--clear", "focus"], "backlog focus"),
        (
            ["--origin", "a", "--set", "related=B-00000001"],
            "`backlog relate`, whose `--remove` takes an edge off",
        ),
        (["--origin", "a", "--set", "id=B-00000001"], "minted"),
    ] {
        let mut args = vec!["edit", &id];
        args.extend(flags);
        let stderr = failure_stderr(&root, &args);
        assert!(stderr.contains(named), "{stderr}");
        assert_eq!(fs::read(store_path(&root)).unwrap(), before);
    }
}

#[test]
fn relate_remove_takes_a_wrong_link_off() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "epsilon discovery");
    let other = mint(&root, "zeta discovery");
    let edge = ["relate", &id, "--to", &other, "--as", "duplicates"];
    backlog(&root, &edge);

    let mut remove = edge.to_vec();
    remove.push("--remove");
    assert_eq!(backlog(&root, &remove)["changed"], json!(true));
    let after = row(&root, &id);
    assert_eq!(after.get("duplicate_of"), None);
    assert_eq!(after["status"].as_str(), Some("dismissed"));

    let before = fs::read(store_path(&root)).unwrap();
    assert_eq!(backlog(&root, &remove)["changed"], json!(false));
    assert_eq!(fs::read(store_path(&root)).unwrap(), before);
}

#[test]
fn a_link_that_closes_a_circle_of_dismissed_items_is_refused() {
    const DUP: &str = "duplicates";
    const SUP: &str = "supersedes";
    type Link = (usize, &'static str, usize);
    // Each case: the links already stored, the one that closes the circle, and
    // the items its refusal walks through, as indexes into the minted ids.
    let circles: [(&[Link], Link, &[usize]); 5] = [
        (&[(0, DUP, 1), (1, DUP, 2)], (2, DUP, 0), &[0, 1, 2]),
        (&[(0, DUP, 1), (2, SUP, 1)], (2, DUP, 0), &[0, 1, 2]),
        (&[(0, DUP, 1), (1, DUP, 2)], (0, SUP, 2), &[0, 1, 2]),
        (&[(1, SUP, 0), (2, SUP, 1)], (0, SUP, 2), &[0, 1, 2]),
        (
            &[(0, DUP, 1), (2, SUP, 1), (2, DUP, 3)],
            (3, DUP, 0),
            &[0, 1, 2, 3],
        ),
    ];
    let setup = || {
        let (tmp, root) = sandbox();
        let ids = ["eta", "theta", "iota", "kappa"].map(|name| mint(&root, name));
        (tmp, root, ids)
    };
    for (stored, closing, walked) in circles {
        let (_tmp, root, ids) = setup();
        for (a, kind, b) in stored {
            backlog(&root, &["relate", &ids[*a], "--to", &ids[*b], "--as", kind]);
        }
        let before = fs::read(store_path(&root)).unwrap();
        let (a, kind, b) = closing;
        let out = cli(&root)
            .args(["--error-format", "json", "backlog", "relate"])
            .args([&ids[a], "--to", &ids[b], "--as", kind])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        let chain: Vec<&str> = walked.iter().map(|i| ids[*i].as_str()).collect();
        assert!(stderr.contains("validation"), "{stderr}");
        assert!(stderr.contains(&chain.join(" -> ")), "{stderr}");
        assert_eq!(fs::read(store_path(&root)).unwrap(), before);
    }

    let (_tmp, root, ids) = setup();
    for (a, b) in [(0, 1), (1, 2)] {
        backlog(&root, &["relate", &ids[a], "--to", &ids[b], "--as", DUP]);
    }
    backlog(
        &root,
        &[
            "triage",
            &ids[1],
            "--reopen",
            "--rationale",
            "still happens",
        ],
    );
    let linked = backlog(&root, &["relate", &ids[2], "--to", &ids[0], "--as", DUP]);
    assert_eq!(linked["changed"], json!(true));
    assert_eq!(row(&root, &ids[1])["status"].as_str(), Some("open"));
}

#[test]
fn status_is_refused_naming_backlog_triage() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "delta discovery");
    let ndjson = root.join("bad.ndjson");
    fs::write(
        &ndjson,
        format!("{}\n", json!({"id": id, "status": "resolved"})),
    )
    .unwrap();

    let stderr = failure_stderr(&root, &["edit", "--ndjson", ndjson.to_str().unwrap()]);
    assert!(stderr.contains("backlog triage"), "{stderr}");
}

#[test]
fn an_unknown_id_fails_the_whole_batch() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "epsilon discovery");
    let before = fs::read(store_path(&root)).unwrap();
    let ndjson = root.join("mixed.ndjson");
    fs::write(
        &ndjson,
        format!(
            "{}\n{}\n",
            json!({"id": id, "problem": "changed"}),
            json!({"id": "B-deadbeef", "problem": "changed"}),
        ),
    )
    .unwrap();

    let stderr = failure_stderr(&root, &["edit", "--ndjson", ndjson.to_str().unwrap()]);
    assert!(stderr.contains("B-deadbeef"), "{stderr}");
    assert_eq!(fs::read(store_path(&root)).unwrap(), before);
}

#[test]
fn dry_run_writes_nothing() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "zeta discovery");
    let store = store_path(&root);
    let sidecar = root.join(".claude").join("backlog.toml.sha256");
    let before = (fs::read(&store).unwrap(), fs::read(&sidecar).unwrap());

    let out = backlog(
        &root,
        &["edit", &id, "--set", "problem=preview", "--dry-run"],
    );
    assert_eq!(out["dry_run"], json!(true));
    assert_eq!(out["rows"][0]["changed"], json!(true));
    assert_eq!(
        (fs::read(&store).unwrap(), fs::read(&sidecar).unwrap()),
        before
    );
}

#[test]
fn an_edit_with_no_fields_is_refused() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "eta discovery");
    let stderr = failure_stderr(&root, &["edit", &id]);
    assert!(stderr.contains("nothing to edit"), "{stderr}");
}

#[test]
fn ndjson_rows_add_and_remove_tags_and_add_evidence() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "theta discovery");
    let ndjson = root.join("amend.ndjson");
    fs::write(
        &ndjson,
        format!(
            "{}\n",
            json!({"id": id, "add_tags": ["x"], "remove_tags": ["keep"], "add_evidence": ["y.log"]})
        ),
    )
    .unwrap();

    let out = backlog(&root, &["edit", "--ndjson", ndjson.to_str().unwrap()]);
    assert_eq!(out["rows"], json!([{"id": id, "changed": true}]));
    let r = row(&root, &id);
    assert_eq!(strs(&r, "tags"), ["x"]);
    assert_eq!(strs(&r, "evidence"), ["y.log"]);
}

#[test]
fn every_verb_stores_an_entry_without_its_outer_spaces_and_no_blank_one() {
    let (_tmp, root) = sandbox();
    let batch = |name: &str, row: serde_json::Value| {
        let file = root.join(name);
        fs::write(&file, format!("{row}\n")).unwrap();
        file.to_str().unwrap().to_string()
    };
    let flags = ["--tag", " ci ", "--tag", " ", "--evidence", " a.rs:1 "];

    let mut add = vec!["add", "--summary", "by flag"];
    add.extend(flags);
    let added = backlog(&root, &add)["id"].as_str().unwrap().to_string();

    let seen = mint(&root, "seen by flag");
    let mut args = vec!["seen", &seen];
    args.extend(flags);
    backlog(&root, &args);

    let seen_row = mint(&root, "seen by row");
    let src = batch(
        "seen.ndjson",
        json!({"id": seen_row, "tags": [" ci ", " "], "evidence": [" a.rs:1 ", ""]}),
    );
    backlog(&root, &["seen", "--ndjson", &src]);

    let edited = mint(&root, "edited by flag");
    backlog(
        &root,
        &[
            "edit",
            &edited,
            "--add-tag",
            " ci ",
            "--add-tag",
            " ",
            "--add-evidence",
            " a.rs:1 ",
        ],
    );

    let edited_row = mint(&root, "edited by row");
    let src = batch(
        "edit.ndjson",
        json!({"id": edited_row, "add_tags": [" ci ", " "], "add_evidence": [" a.rs:1 ", ""]}),
    );
    backlog(&root, &["edit", "--ndjson", &src]);

    assert_eq!(strs(&row(&root, &added), "tags"), ["ci"]);
    for id in [&seen, &seen_row, &edited, &edited_row] {
        assert_eq!(strs(&row(&root, id), "tags"), ["keep", "ci"], "{id}");
    }
    for id in [&added, &seen, &seen_row, &edited, &edited_row] {
        assert_eq!(strs(&row(&root, id), "evidence"), ["a.rs:1"], "{id}");
    }
}

#[test]
fn a_tag_stored_with_outer_spaces_keeps_them_until_it_is_removed() {
    let (_tmp, root) = sandbox();
    let store = "schema_version = 1\n\n[[backlog]]\nid = \"B-00000001\"\nsummary = \"spaced\"\n\
                 status = \"open\"\ntags = [\" ci \", \"keep\"]\n";
    for given in ["ci", " ci ", "ci "] {
        fs::write(store_path(&root), store).unwrap();
        backlog(&root, &["edit", "B-00000001", "--add-tag", "new"]);
        assert_eq!(
            strs(&row(&root, "B-00000001"), "tags"),
            [" ci ", "keep", "new"]
        );
        backlog(&root, &["edit", "B-00000001", "--remove-tag", given]);
        assert_eq!(
            strs(&row(&root, "B-00000001"), "tags"),
            ["keep", "new"],
            "{given:?}"
        );
    }
}

#[test]
fn adding_only_blank_entries_is_accepted_and_changes_nothing() {
    let (_tmp, root) = sandbox();
    let added = backlog(&root, &["add", "--summary", "no tags"]);
    let untagged = added["id"].as_str().unwrap().to_string();
    let tagged = mint(&root, "one tag");
    let before = fs::read(store_path(&root)).unwrap();
    for id in [&untagged, &tagged] {
        let out = backlog(&root, &["edit", id, "--add-tag", " ", "--add-evidence", ""]);
        assert_eq!(out["rows"], json!([{"id": id, "changed": false}]));
        assert_eq!(fs::read(store_path(&root)).unwrap(), before);
    }
}

#[test]
fn an_ndjson_row_carrying_only_an_id_is_refused_by_line() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "iota discovery");
    let before = fs::read(store_path(&root)).unwrap();
    let ndjson = root.join("bare.ndjson");
    fs::write(
        &ndjson,
        format!(
            "{}\n{}\n",
            json!({"id": id, "problem": "fine"}),
            json!({"id": id.clone() + "x"}),
        ),
    )
    .unwrap();

    let stderr = failure_stderr(&root, &["edit", "--ndjson", ndjson.to_str().unwrap()]);
    assert!(stderr.contains("line 2"), "{stderr}");
    assert!(stderr.contains("nothing to edit"), "{stderr}");
    assert_eq!(fs::read(store_path(&root)).unwrap(), before);
}

#[test]
fn an_ndjson_id_named_twice_is_refused_naming_both_lines() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "kappa discovery");
    let before = fs::read(store_path(&root)).unwrap();
    let ndjson = root.join("twice.ndjson");
    fs::write(
        &ndjson,
        format!(
            "{}\n{}\n",
            json!({"id": id, "problem": "one"}),
            json!({"id": id, "origin": "two"}),
        ),
    )
    .unwrap();

    let stderr = failure_stderr(&root, &["edit", "--ndjson", ndjson.to_str().unwrap()]);
    assert!(stderr.contains("line 2"), "{stderr}");
    assert!(stderr.contains("already named on line 1"), "{stderr}");
    assert_eq!(fs::read(store_path(&root)).unwrap(), before);
}

#[test]
fn a_machine_local_path_raises_an_advisory_but_still_writes() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "lambda discovery");
    let local = "see C:\\Users\\someone\\trace.log";

    let preview = backlog(&root, &["edit", &id, "--add-evidence", local, "--dry-run"]);
    let lines = preview["advisories"].as_array().unwrap();
    assert_eq!(lines.len(), 1, "{preview}");
    assert!(
        lines[0].as_str().unwrap().contains("`evidence`"),
        "{preview}"
    );

    // stderr is not a terminal under the test harness, so the advisory is
    // read from the envelope, which is the copy a piped caller sees.
    let envelope = backlog(&root, &["edit", &id, "--set", &format!("problem={local}")]);
    let lines = envelope["advisories"].as_array().unwrap();
    assert_eq!(lines.len(), 1, "{envelope}");
    let line = lines[0].as_str().unwrap();
    assert!(
        line.starts_with(&id) && line.contains("`problem`"),
        "{line}"
    );
    assert!(line.contains("machine-local path"), "{line}");
    assert!(
        !line.contains("someone"),
        "the value is never echoed: {line}"
    );
    assert_eq!(row(&root, &id)["problem"].as_str(), Some(local));

    let clean = backlog(&root, &["edit", &id, "--origin", "review"]);
    assert_eq!(clean["advisories"], json!([]));
}

fn today_iso() -> String {
    jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .strftime("%Y-%m-%d")
        .to_string()
}

#[test]
fn a_changing_edit_stamps_last_updated_today() {
    let (_tmp, root) = sandbox();
    let store = store_path(&root);
    fs::write(
        &store,
        "schema_version = 1\nlast_updated = 2026-01-01\n\n[[backlog]]\nid = \"B-00000001\"\nsummary = \"stale stamp\"\nstatus = \"open\"\n",
    )
    .unwrap();

    let before = today_iso();
    backlog(&root, &["edit", "B-00000001", "--set", "problem=fresh"]);
    let after = today_iso();
    let stamp = read_store(&root)["last_updated"].to_string();
    assert!(
        stamp == before || stamp == after,
        "last_updated {stamp} is neither {before} nor {after}"
    );
}

#[test]
fn an_unchanged_edit_leaves_the_store_and_sidecar_byte_identical() {
    let (_tmp, root) = sandbox();
    let id = mint(&root, "mu discovery");
    let store = store_path(&root);
    let sidecar = root.join(".claude").join("backlog.toml.sha256");
    let before = (fs::read(&store).unwrap(), fs::read(&sidecar).unwrap());

    let out = backlog(&root, &["edit", &id, "--add-tag", "keep"]);
    assert_eq!(out["rows"][0]["changed"], json!(false));
    assert_eq!(
        (fs::read(&store).unwrap(), fs::read(&sidecar).unwrap()),
        before
    );
}

#[test]
fn a_compacted_id_is_named_as_compacted() {
    let (_tmp, root) = sandbox();
    fs::write(
        store_path(&root),
        "schema_version = 1\n\n[[compacted]]\nid = \"B-0000dead\"\ndedup_id = \"0000dead00000000\"\nsummary = \"aged out\"\nstatus = \"resolved\"\n",
    )
    .unwrap();

    let stderr = failure_stderr(&root, &["edit", "B-0000dead", "--set", "problem=x"]);
    assert!(stderr.contains("compacted"), "{stderr}");
}

#[test]
fn an_edit_that_leaves_a_row_invalid_is_refused_and_writes_nothing() {
    let (_tmp, root) = sandbox();
    let store = store_path(&root);
    fs::write(
        &store,
        "schema_version = 1\n\n[[backlog]]\nid = \"B-00000001\"\nsummary = \"broken\"\nstatus = \"bogus\"\n",
    )
    .unwrap();
    let before = fs::read(&store).unwrap();

    let stderr = failure_stderr(&root, &["edit", "B-00000001", "--set", "problem=x"]);
    assert!(stderr.contains("bogus"), "{stderr}");
    assert_eq!(fs::read(&store).unwrap(), before);
}
