//! Black-box integration harness for tomlctl. Exercises the built binary
//! end-to-end via `assert_cmd`, covering behaviours that unit tests can't
//! easily reach (concurrent lock contention, CLI argument parsing, the
//! write envelope, etc.).
//!
//! Topic-scoped siblings own their own binaries, so a test about one of
//! them belongs there and not here: `--dry-run` in
//! `tomlctl/tests/items_dry_run.rs`, `blocks verify` in
//! `tomlctl/tests/blocks.rs`, and the capabilities surface
//! (`--count-distinct`, `--raw`, `--error-format`, `--strict-read`,
//! `--lines`, the `--help` snapshot suite) in
//! `tomlctl/tests/capabilities.rs`.
//!
//! What lives here is the cross-cutting residue — the borrowed and owned
//! read paths, lock contention, the `items list` query suite, sidecar
//! coverage on the document writers, the `created` write envelope and its
//! auto-create bounds, and the `.claude/settings.json` permissions-shape test.

use crate::common::Command;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::common;
use common::{
    assert_sidecar_matches, ids_from, parse_json_error_envelope, refresh_sidecar, run_list_query,
    seed_ledger,
};

/// Parse a write-success envelope (`{"ok":true,"created":<bool>,"path":<file>,…}`)
/// from `stdout` and return it as a typed `serde_json::Value`. Prefer this to a
/// `stdout.contains(r#""created":true"#)` substring assert, which passes even
/// when `path` is empty or the envelope shape has drifted.
fn parse_write_envelope(stdout: &str) -> serde_json::Value {
    serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!("write-success stdout must be a JSON envelope: {e}; got: {stdout}")
    })
}

/// Assert a write-success envelope reports the expected `created` bool and
/// carries a non-empty `path` string ending in `expected_filename`. The
/// filename-suffix check is what a `contains(r#""path":"#)` substring assert
/// misses — that form accepts an empty or malformed path.
fn assert_write_envelope(stdout: &str, expected_created: bool, expected_filename: &str) {
    let v = parse_write_envelope(stdout);
    assert_eq!(
        v["ok"].as_bool(),
        Some(true),
        "envelope must report ok:true; got: {stdout}"
    );
    assert_eq!(
        v["created"].as_bool(),
        Some(expected_created),
        "envelope must report created:{expected_created}; got: {stdout}"
    );
    let path = v["path"]
        .as_str()
        .unwrap_or_else(|| panic!("envelope `path` must be a string; got: {stdout}"));
    assert!(
        !path.is_empty(),
        "envelope `path` must be non-empty; got: {stdout}"
    );
    assert!(
        path.ends_with(expected_filename),
        "envelope `path` must end with `{expected_filename}`; got path {path:?} in: {stdout}"
    );
}

#[test]
fn get_raw_on_an_array_does_not_advise_lines() {
    let (dir, ledger) = seed_ledger("scope = [\"a\", \"b\"]\n");
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("get")
        .arg(&ledger)
        .arg("scope")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("got array") && stderr.contains("omit --raw"),
        "error must name the array target and the omit-`--raw` remedy; got stderr:\n{stderr}"
    );
    assert!(
        !stderr.contains("--lines"),
        "`get` has no --lines, so the error must not advise it; got stderr:\n{stderr}"
    );
}

/// Covers every scalar kind `get` renders specially, nested tables, an array
/// of tables and arrays nested in arrays.
const GET_PARITY_FIXTURE: &str = r#"schema_version = 1
day = 2026-03-04
when = 1979-05-27T07:32:00-08:00
local = 1979-05-27T07:32:00
clock = 07:32:00.5
ratio = 1.5e3
not_a_number = nan
esc = "a\tbé"
"0" = "zero"

[outer.inner]
k = [1, 2, [3, 4]]
m = { x = 1, y = "two" }

[[items]]
id = "R1"
first = 2026-03-04
tags = ["a", "b"]

[[items]]
id = "R2"
nested = { d = 2026-01-02T03:04:05Z }
"#;

/// Run `tomlctl get <ledger> <args…>` and capture exit status and both streams.
fn get_capture(root: &Path, ledger: &Path, args: &[&str]) -> (bool, String, String) {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("get")
        .arg(ledger)
        .args(args)
        .write_stdin("")
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// A plain `get` reads through the borrowed parse and `get --verify-integrity`
/// through the owned one; both must print the same bytes, errors included.
#[test]
fn get_borrowed_and_owned_reads_print_identical_bytes() {
    let (dir, ledger) = seed_ledger(GET_PARITY_FIXTURE);
    let (range_dir, range_ledger) = seed_ledger("a = 1\n[t]\nbig = 99999999999999999999\n");
    refresh_sidecar(&ledger);
    refresh_sidecar(&range_ledger);

    let paths = [
        "",
        "day",
        "when",
        "local",
        "clock",
        "ratio",
        "not_a_number",
        "esc",
        "0",
        "outer",
        "outer.inner.k",
        "outer.inner.k.2.1",
        "outer.inner.k.9",
        "items",
        "items.1.nested.d",
        "items.01",
        "items.x",
        "missing",
        "day.x",
    ];
    let mut cases: Vec<(&Path, &Path, Vec<&str>)> = vec![(dir.path(), ledger.as_path(), vec![])];
    for p in paths {
        cases.push((dir.path(), ledger.as_path(), vec![p]));
        cases.push((dir.path(), ledger.as_path(), vec![p, "--raw"]));
    }
    cases.push((range_dir.path(), range_ledger.as_path(), vec!["a"]));

    for (root, file, args) in &cases {
        let borrowed = get_capture(root, file, args);
        let mut owned_args = args.clone();
        owned_args.push("--verify-integrity");
        let owned = get_capture(root, file, &owned_args);
        assert_eq!(borrowed, owned, "`get {args:?}` diverged between readers");
    }

    let (ok, stdout, _) = get_capture(dir.path(), &ledger, &["items.1.nested.d", "--raw"]);
    assert!(ok);
    assert_eq!(stdout.trim_end(), "2026-01-02T03:04:05Z");
    let (ok, _, stderr) = get_capture(dir.path(), &ledger, &["missing"]);
    assert!(!ok);
    assert!(
        stderr.contains("key path `missing` not found"),
        "got stderr:\n{stderr}"
    );
    let (ok, _, stderr) = get_capture(range_dir.path(), &range_ledger, &["a"]);
    assert!(!ok);
    assert!(
        stderr.contains("TOML parse error at line 3"),
        "a bad file must report the owned parser's error; got stderr:\n{stderr}"
    );
}

/// An absent dotted path is `not_found` with the file named, from both readers
/// of `get` and from `json get`, each offering its own verbs.
#[test]
fn a_path_that_holds_nothing_is_not_found_from_both_gets() {
    let (dir, ledger) = seed_ledger("a = 1\n");
    refresh_sidecar(&ledger);
    let json_file = dir.path().join(".claude").join("x.json");
    fs::write(&json_file, "{\"a\": 1}\n").unwrap();
    let cases: [(&[&str], &Path, &[&str], &str); 3] = [
        (&["get"], &ledger, &[], "`tomlctl get <file>`"),
        (
            &["get"],
            &ledger,
            &["--verify-integrity"],
            "`tomlctl get <file>`",
        ),
        (
            &["json", "get"],
            &json_file,
            &[],
            "`tomlctl json get <file> ''`",
        ),
    ];
    for (verb, file, flags, hint) in cases {
        let out = Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", dir.path())
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .arg("--error-format=json")
            .args(verb)
            .arg(file)
            .arg("zz")
            .args(flags)
            .write_stdin("")
            .assert()
            .failure();
        let err = parse_json_error_envelope(&String::from_utf8_lossy(&out.get_output().stderr));
        assert_eq!(err["kind"], "not_found", "{verb:?} {flags:?}");
        assert_eq!(err["file"].as_str(), file.to_str(), "{verb:?} {flags:?}");
        let message = err["message"].as_str().unwrap();
        assert!(message.contains("key path `zz` not found"), "{message}");
        assert!(message.contains(hint), "{message}");
    }
}

/// `parse` on an out-of-range integer reports the owned parser's error with and
/// without `--verify-integrity`.
#[test]
fn parse_borrowed_and_owned_reads_print_identical_errors() {
    let (dir, ledger) = seed_ledger("a = 1\n[t]\nbig = 99999999999999999999\n");
    refresh_sidecar(&ledger);
    let run = |extra: &[&str]| {
        let out = Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", dir.path())
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .arg("parse")
            .arg(&ledger)
            .args(extra)
            .write_stdin("")
            .output()
            .unwrap();
        (
            out.status.success(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let borrowed = run(&[]);
    let owned = run(&["--verify-integrity"]);
    assert!(!borrowed.0);
    assert!(
        borrowed.2.contains("TOML parse error at line 3"),
        "got stderr:\n{}",
        borrowed.2
    );
    assert_eq!(borrowed, owned, "`parse` diverged between readers");
}

/// `--pluck <f> --raw` over an array-valued field advises dropping `--raw`, not
/// adding `--lines`, which fails the same way on every line.
#[test]
fn pluck_raw_on_an_array_value_does_not_advise_lines() {
    let (dir, ledger) = seed_ledger("[[items]]\nid = \"R1\"\ntags = [\"a\", \"b\"]\n");
    for extra in [&[][..], &["--lines"][..]] {
        let out = Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", dir.path())
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .args(["items", "list"])
            .arg(&ledger)
            .args(["--pluck", "tags", "--raw"])
            .args(extra)
            .write_stdin("")
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(
            stderr.contains("got array") && stderr.contains("omit --raw"),
            "{extra:?}: error must name the array target and the omit-`--raw` remedy; got stderr:\n{stderr}"
        );
        assert!(
            !stderr.contains("--lines"),
            "{extra:?}: `--lines` cannot fix a plucked array, so the error must not advise it; got stderr:\n{stderr}"
        );
    }
}

/// Lock contention smoke test: spawn two `set` processes on the same file
/// with a short timeout. At least one must succeed; the other either
/// succeeds (lock acquired after the first finishes) or errors cleanly with
/// the documented "could not acquire" / "lock held" message — never a silent
/// corruption or a panic.
#[test]
fn set_lock_contention_smoke() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let ledger = claude.join("ledger.toml");
    fs::write(&ledger, "schema_version = 1\n").unwrap();

    let bin = assert_cmd::cargo::cargo_bin("tomlctl");

    fn spawn(
        bin: &std::path::Path,
        root: &std::path::Path,
        ledger: &std::path::Path,
        key: &str,
    ) -> std::process::Child {
        std::process::Command::new(bin)
            .env("TOMLCTL_ROOT", root)
            .env("TOMLCTL_LOCK_TIMEOUT", "2")
            .arg("set")
            .arg(ledger)
            .arg(key)
            .arg("concurrent")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn tomlctl")
    }

    let c1 = spawn(&bin, dir.path(), &ledger, "key_a");
    let c2 = spawn(&bin, dir.path(), &ledger, "key_b");
    let o1 = c1.wait_with_output().unwrap();
    let o2 = c2.wait_with_output().unwrap();

    let succeeded = [&o1, &o2].iter().filter(|o| o.status.success()).count();
    assert!(
        succeeded >= 1,
        "at least one concurrent set must succeed; got statuses {:?} / {:?}",
        o1.status,
        o2.status
    );

    for out in [&o1, &o2] {
        if out.status.success() {
            continue;
        }
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("lock held") || err.contains("acquire") || err.contains("could not"),
            "failing child must report a lock error, got stderr:\n{err}"
        );
    }

    // The surviving state must still parse as valid TOML and carry the seed
    // plus at least one of the two racers.
    let contents = fs::read_to_string(&ledger).unwrap();
    let parsed: toml::Value =
        toml::from_str(&contents).expect("post-race ledger must be valid TOML");
    assert_eq!(
        parsed.get("schema_version").and_then(|v| v.as_integer()),
        Some(1)
    );
    let winners = ["key_a", "key_b"]
        .iter()
        .filter(|key| parsed.get(**key).is_some())
        .count();
    assert_eq!(
        winners, succeeded,
        "each successful set must have landed its key; got:\n{contents}"
    );
}

// ---------------- query suite ----------------

#[test]
fn items_list_group_by_file_with_select_shape() {
    let stdout = run_list_query(&["--group-by", "file", "--select", "id,severity"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let obj = v.as_object().expect("group-by output is an object");
    // Two files in the fixture.
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![&"src/a.rs".to_string(), &"src/b.rs".to_string()],
        "expected exactly the two fixture files as group keys"
    );

    // Every element of every group must project down to exactly {id,
    // severity} — nothing else (projection-after-grouping contract).
    for (k, arr) in obj.iter() {
        let arr = arr
            .as_array()
            .unwrap_or_else(|| panic!("group {k} is not an array"));
        assert!(!arr.is_empty(), "group {k} unexpectedly empty");
        for el in arr {
            let m = el
                .as_object()
                .unwrap_or_else(|| panic!("element in {k} is not an object: {el}"));
            let mut el_keys: Vec<&String> = m.keys().collect();
            el_keys.sort();
            assert_eq!(
                el_keys,
                vec![&"id".to_string(), &"severity".to_string()],
                "element in group {k} must project to exactly [id, severity]; got {:?}",
                m.keys().collect::<Vec<_>>()
            );
        }
    }
}

#[test]
fn items_list_count_by_status_shape() {
    let stdout = run_list_query(&["--count-by", "status"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let obj = v.as_object().expect("count-by is an object");
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        vec![&"fixed".to_string(), &"open".to_string()],
        "expected buckets for open+fixed"
    );
    let mut total = 0i64;
    for (_k, v) in obj.iter() {
        let n = v
            .as_i64()
            .unwrap_or_else(|| panic!("count-by values must be integers, got {v}"));
        total += n;
    }
    assert_eq!(total, 6, "count-by sums must equal fixture size");
}

#[test]
fn items_list_where_composition() {
    // Fixture items with status=open AND first_flagged >= 2026-04-01:
    //   R2 (open, 2026-04-02), R4 (open, 2026-04-10), R6 (open, 2026-04-15).
    let stdout = run_list_query(&[
        "--where",
        "status=open",
        "--where-gte",
        "first_flagged=@date:2026-04-01",
    ]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let arr = v.as_array().expect("list output is an array");
    let mut ids: Vec<&str> = arr
        .iter()
        .map(|el| el.get("id").and_then(|v| v.as_str()).unwrap_or(""))
        .collect();
    ids.sort();
    assert_eq!(ids, vec!["R2", "R4", "R6"], "composed filter mismatch");
}

#[test]
fn items_list_pluck_emits_scalar_array() {
    // Only R2 has `symbol` in the fixture.
    let stdout = run_list_query(&["--where-has", "symbol", "--pluck", "id"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let arr = v.as_array().expect("pluck output must be an array");
    assert_eq!(arr.len(), 1);
    for el in arr {
        assert!(
            el.is_string(),
            "each plucked element must be a string scalar, got {el}"
        );
    }
    assert_eq!(arr[0].as_str(), Some("R2"));
}

#[test]
fn items_list_distinct_on_projected_shape() {
    let stdout = run_list_query(&["--select", "category", "--distinct"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let arr = v.as_array().expect("distinct output is an array");
    // Fixture categories: style, bug, bug, perf, style, security → distinct
    // {style, bug, perf, security}.
    let mut cats: Vec<&str> = arr
        .iter()
        .map(|el| el.get("category").and_then(|v| v.as_str()).unwrap_or(""))
        .collect();
    cats.sort();
    assert_eq!(cats, vec!["bug", "perf", "security", "style"]);
    for el in arr {
        let m = el.as_object().expect("each element is an object");
        let keys: Vec<&String> = m.keys().collect();
        assert_eq!(
            keys,
            vec![&"category".to_string()],
            "each element must project to {{category}} only, got {:?}",
            m.keys().collect::<Vec<_>>()
        );
    }
}

#[test]
fn items_list_sort_by_asc_then_limit() {
    let stdout = run_list_query(&["--sort-by", "first_flagged", "--limit", "2"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    // A cut list is wrapped with its `limited` header.
    let arr = v["rows"]
        .as_array()
        .expect("a cut list carries its rows in `rows`");
    assert_eq!(arr.len(), 2);
    assert_eq!(v["limited"], serde_json::json!({ "shown": 2, "total": 6 }));
    // Fixture earliest → latest:
    //   R1 (2026-03-10), R3 (2026-03-25), R2 (2026-04-02), R5 (2026-04-05),
    //   R4 (2026-04-10), R6 (2026-04-15).
    let ids: Vec<&str> = arr
        .iter()
        .map(|el| el.get("id").and_then(|v| v.as_str()).unwrap_or(""))
        .collect();
    assert_eq!(ids, vec!["R1", "R3"], "ascending sort + limit 2 mismatch");
}

#[test]
fn items_list_ndjson_shape() {
    // --status open matches R1, R2, R4, R6.
    let stdout = run_list_query(&["--status", "open", "--ndjson"]);
    let lines: Vec<&str> = stdout
        .split('\n')
        .filter(|l| !l.trim().is_empty())
        .collect();
    assert_eq!(
        lines.len(),
        4,
        "expected 4 open items as 4 NDJSON lines; got:\n{stdout}"
    );
    for line in &lines {
        let v: serde_json::Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("each NDJSON line must parse: {e}; line:\n{line}"));
        assert_eq!(
            v.get("status").and_then(|s| s.as_str()),
            Some("open"),
            "every row must have status=open; line:\n{line}"
        );
    }
}

#[test]
fn items_list_preserves_legacy_filter_flags() {
    // Back-compat: the legacy `--status` + `--count` pair must still emit
    // the `{"count": N}` shape unchanged by the Task-5 query additions.
    let stdout = run_list_query(&["--status", "open", "--count"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let obj = v.as_object().expect("count output must be an object");
    let count = obj
        .get("count")
        .and_then(|n| n.as_i64())
        .unwrap_or_else(|| panic!("missing integer `count` key in {obj:?}"));
    assert_eq!(count, 4, "expected 4 open items in the fixture");
}

// ---------------- extended query-surface coverage ----------------
//
// Each test below exercises one flag of the `items list` query surface. They
// all share the 6-row `QUERY_FIXTURE` plus the `run_list_query` helper defined
// in `tests/common/mod.rs`, and stay under 25 lines so a CLI-surface break
// points at a single culprit.

#[test]
fn items_list_where_not_excludes_matches() {
    // status != open leaves only the two fixed rows (R3, R5).
    let stdout = run_list_query(&["--where-not", "status=open"]);
    assert_eq!(ids_from(&stdout), vec!["R3", "R5"]);
}

#[test]
fn items_list_where_in_matches_either() {
    // severity ∈ {major, critical} → R2 (major), R3 (critical), R4 (major),
    // R6 (critical). R1/R5 are `minor` and filtered out.
    let stdout = run_list_query(&["--where-in", "severity=major,critical"]);
    assert_eq!(ids_from(&stdout), vec!["R2", "R3", "R4", "R6"]);
}

#[test]
fn items_list_where_missing_excludes_present() {
    // Only R2 carries `symbol`; every other row is missing it.
    let stdout = run_list_query(&["--where-missing", "symbol"]);
    assert_eq!(ids_from(&stdout), vec!["R1", "R3", "R4", "R5", "R6"]);
}

#[test]
fn items_list_where_lt_strict() {
    // first_flagged < 2026-03-25 → only R1 (2026-03-10). Boundary is
    // strict-less, so R3 (exactly 2026-03-25) is excluded.
    let stdout = run_list_query(&["--where-lt", "first_flagged=@date:2026-03-25"]);
    assert_eq!(ids_from(&stdout), vec!["R1"]);
}

#[test]
fn items_list_where_lte_inclusive() {
    // first_flagged <= 2026-03-25 → R1 (2026-03-10) and R3 (2026-03-25).
    let stdout = run_list_query(&["--where-lte", "first_flagged=@date:2026-03-25"]);
    assert_eq!(ids_from(&stdout), vec!["R1", "R3"]);
}

#[test]
fn items_list_where_contains_substring() {
    // R4's summary is "n^2 loop" — the only row with "loop" in its summary.
    let stdout = run_list_query(&["--where-contains", "summary=loop"]);
    assert_eq!(ids_from(&stdout), vec!["R4"]);
}

#[test]
fn items_list_where_prefix_starts_with() {
    // R5's summary ("unused import") is the only one starting with "unused".
    let stdout = run_list_query(&["--where-prefix", "summary=unused"]);
    assert_eq!(ids_from(&stdout), vec!["R5"]);
}

#[test]
fn items_list_where_suffix_ends_with() {
    // All six rows have `file` ending in ".rs".
    let stdout = run_list_query(&["--where-suffix", "file=.rs"]);
    assert_eq!(ids_from(&stdout), vec!["R1", "R2", "R3", "R4", "R5", "R6"]);
}

#[test]
fn items_list_where_regex_matches() {
    // Only R2 carries `symbol = "old::fn"`. Match any `old::\w+`.
    let stdout = run_list_query(&["--where-regex", r"symbol=^old::\w+$"]);
    assert_eq!(ids_from(&stdout), vec!["R2"]);
}

#[test]
fn items_list_exclude_drops_fields() {
    // --exclude summary,symbol must strip those keys from every element while
    // keeping the rest of the projection intact.
    let stdout = run_list_query(&["--exclude", "summary,symbol", "--where", "id=R2"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let arr = v.as_array().expect("list output is a JSON array");
    assert_eq!(arr.len(), 1);
    let obj = arr[0].as_object().expect("element is an object");
    assert!(
        !obj.contains_key("summary"),
        "summary must be excluded, got {obj:?}"
    );
    assert!(
        !obj.contains_key("symbol"),
        "symbol must be excluded, got {obj:?}"
    );
    assert_eq!(obj.get("id").and_then(|v| v.as_str()), Some("R2"));
    assert_eq!(obj.get("severity").and_then(|v| v.as_str()), Some("major"));
}

#[test]
fn items_list_offset_skips_window() {
    // Sort ascending by first_flagged and skip the first two. Expected order:
    //   R1, R3, R2, R5, R4, R6  →  after offset=2: R2, R5, R4, R6.
    let stdout = run_list_query(&["--sort-by", "first_flagged", "--offset", "2"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let arr = v.as_array().expect("list output is a JSON array");
    let ids: Vec<&str> = arr
        .iter()
        .map(|el| el.get("id").and_then(|v| v.as_str()).unwrap_or(""))
        .collect();
    assert_eq!(ids, vec!["R2", "R5", "R4", "R6"]);
}

#[test]
fn items_list_sort_by_desc_reverses() {
    // --sort-by first_flagged:desc — newest first, limit 2 → R6 (2026-04-15),
    // R4 (2026-04-10). This pins that the `:desc` suffix is honoured end-to-end.
    let stdout = run_list_query(&["--sort-by", "first_flagged:desc", "--limit", "2"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    let arr = v["rows"]
        .as_array()
        .expect("a cut list carries its rows in `rows`");
    let ids: Vec<&str> = arr
        .iter()
        .map(|el| el.get("id").and_then(|v| v.as_str()).unwrap_or(""))
        .collect();
    assert_eq!(ids, vec!["R6", "R4"]);
}

/// Typed-RHS coverage for `@int`, `@float`, `@bool`, `@string`. Uses a
/// dedicated fixture with non-string scalar fields (the main `QUERY_FIXTURE`
/// is string-and-date only) so each prefix exercises the apples-to-apples
/// compare path in `eq_typed` / `json_matches_toml`.
#[test]
fn items_list_where_typed_rhs_prefixes_match() {
    let fixture = r#"schema_version = 1

[[items]]
id = "A"
rounds = 3
weight = 1.5
active = true
[[items]]
id = "B"
rounds = 42
weight = 3.14
active = false
[[items]]
id = "C"
rounds = 7
weight = 2.0
active = true
"#;
    let (dir, ledger) = seed_ledger(fixture);
    let run = |flag: &str, val: &str| -> Vec<String> {
        let out = Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", dir.path())
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .arg("items")
            .arg("list")
            .arg(&ledger)
            .arg(flag)
            .arg(val)
            .write_stdin("")
            .assert()
            .success();
        let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
        ids_from(&stdout)
    };
    assert_eq!(run("--where", "rounds=@int:42"), vec!["B"]);
    assert_eq!(run("--where", "weight=@float:3.14"), vec!["B"]);
    assert_eq!(run("--where", "active=@bool:true"), vec!["A", "C"]);
    // `@string:"A"` against a string `id` field — the quotes are part of the
    // RHS value (no JSON-shellquote stripping happens inside tomlctl).
    assert_eq!(run("--where", r#"id=@string:A"#), vec!["A"]);
}

/// A malformed typed-RHS must surface as a non-zero exit + a clear error that
/// names both the bad RHS and the key under predicate. Silently dropping every
/// row instead would hand the caller an empty list and no signal that the
/// filter is broken.
#[test]
fn items_list_typed_rhs_parse_error_bails_with_clear_message() {
    let fixture = r#"schema_version = 1

[[items]]
id = "R1"
first_flagged = 2026-04-18
"#;
    let (dir, ledger) = seed_ledger(fixture);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--where-gt")
        .arg("first_flagged=@date:not-a-date")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("first_flagged"),
        "error must name the predicate key; stderr:\n{stderr}"
    );
    assert!(
        stderr.contains("not-a-date"),
        "error must echo the bad RHS; stderr:\n{stderr}"
    );
}

// ------- sidecar coverage: the document writers -------

const ROLLBACK_EVENTS: &str = r#"[{"timestamp":"2026-04-18T10:00:00Z","command":"apply","cause":"first","items":["R1"],"stash_ref":"stash@{0}"}]"#;

fn set_rollback_events(dir: &tempfile::TempDir, ledger: &Path) {
    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set-json")
        .arg(ledger)
        .arg("rollback_events")
        .arg("--json")
        .arg(ROLLBACK_EVENTS)
        .write_stdin("")
        .assert()
        .success();
}

#[test]
fn set_json_writes_sidecar() {
    let (dir, ledger) = seed_ledger("schema_version = 1\n");
    set_rollback_events(&dir, &ledger);
    assert_sidecar_matches(&ledger);
}

#[test]
fn set_json_verify_integrity_success() {
    // After a write, `--verify-integrity items list` on the same file must
    // succeed — the sidecar's digest matches the just-written bytes.
    let (dir, ledger) = seed_ledger("schema_version = 1\n");
    set_rollback_events(&dir, &ledger);

    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--verify-integrity")
        .write_stdin("")
        .assert()
        .success();
}

#[test]
fn set_json_verify_integrity_detects_tampering() {
    let (dir, ledger) = seed_ledger("schema_version = 1\n");
    set_rollback_events(&dir, &ledger);

    // Flip one hex nibble in the sidecar. The first char is `0-9a-f`; rotate
    // it by one so the file stays a valid 64-hex-char digest (otherwise the
    // "does not contain a 64-hex-char digest" branch fires instead of the
    // mismatch branch we want to exercise).
    let sidecar: PathBuf = {
        let mut s = ledger.as_os_str().to_os_string();
        s.push(".sha256");
        PathBuf::from(s)
    };
    let mut raw = fs::read_to_string(&sidecar).unwrap();
    let first = raw.as_bytes()[0] as char;
    let swapped = match first {
        '0'..='8' => ((first as u8) + 1) as char,
        '9' => 'a',
        'a'..='e' => ((first as u8) + 1) as char,
        'f' => '0',
        _ => panic!("sidecar does not start with a hex digit: {raw:?}"),
    };
    raw.replace_range(0..1, &swapped.to_string());
    fs::write(&sidecar, &raw).unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--verify-integrity")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("expected") && stderr.contains("actual"),
        "mismatch error must name both digests; got stderr:\n{stderr}"
    );
}

// ---------------- settings-shape suite ----------------

#[test]
fn settings_json_contains_tomlctl_allow_with_outside_deny() {
    // The manifest dir is `tomlctl/`; the repo root is its parent and owns
    // `.claude/settings.json`. Using env!() keeps the test `cd`-free.
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let settings_path = manifest.join("..").join(".claude").join("settings.json");
    let raw = fs::read_to_string(&settings_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", settings_path.display()));
    let v: serde_json::Value =
        serde_json::from_str(&raw).expect(".claude/settings.json must be valid JSON");
    let allow = v
        .pointer("/permissions/allow")
        .and_then(|x| x.as_array())
        .expect("permissions.allow must exist and be an array");
    let deny = v
        .pointer("/permissions/deny")
        .and_then(|x| x.as_array())
        .expect("permissions.deny must exist and be an array");

    assert!(
        allow.iter().any(|s| s.as_str() == Some("Bash(tomlctl *)")),
        "permissions.allow must contain `Bash(tomlctl *)`; got {:?}",
        allow
    );
    assert!(
        deny.iter()
            .any(|s| s.as_str() == Some("Bash(tomlctl --allow-outside *)")),
        "permissions.deny must contain `Bash(tomlctl --allow-outside *)`; got {:?}",
        deny
    );
}

/// `guard_write_path` auto-creates missing intermediate directories when
/// the target lands under `.claude/`, matching the Write tool's `mkdir -p`
/// semantics — so a write against a not-yet-bootstrapped flow directory
/// (e.g. `.claude/flows/<new-slug>/agents.toml`) never raises the
/// "parent directory ... not found (os error 2/3)" error class.
///
/// The whole call SUCCEEDS: the auto-`mkdir -p` runs, auto-create seeds the
/// missing target with the schema-aware skeleton (`agents.toml` is
/// a recognised flow file, so it gets `schema_version = 1`), then the `set`
/// lands on the seeded doc. Pinned here: the success exit, a `"created":true`
/// envelope, the flow dir on disk, the seeded file carrying
/// `schema_version = 1`, and no "parent directory" text on stderr.
#[test]
fn write_under_claude_auto_creates_missing_parent_dirs() {
    let dir = tempfile::tempdir().unwrap();
    let claude_dir = dir.path().join(".claude");
    fs::create_dir_all(&claude_dir).unwrap();
    let flow_dir = claude_dir.join("flows").join("hashed-kindling-engelbart");
    let target = flow_dir.join("agents.toml");
    assert!(
        !flow_dir.exists(),
        "precondition: flow dir must not exist yet"
    );

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set")
        .arg(&target)
        .arg("schema_version")
        .arg("1")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert_write_envelope(&stdout, true, "agents.toml");
    assert!(
        !stderr.contains("parent directory") && !stderr.contains("canonicalising write target"),
        "pre-fix error must not re-appear; got stderr: {stderr}"
    );
    assert!(
        flow_dir.exists(),
        "auto-mkdir must have created the flow directory"
    );
    // The seeded-then-set file carries the recognised-flow-file skeleton
    // (`schema_version = 1`), which the `set schema_version 1` left intact.
    let on_disk = fs::read_to_string(&target).expect("seeded file must exist on disk");
    assert!(
        on_disk.contains("schema_version = 1"),
        "seeded agents.toml must carry schema_version = 1; got: {on_disk}"
    );
}

/// The auto-mkdir helper must NOT create directories outside `.claude/`.
/// When a write target sits outside the containment root and the parent
/// doesn't exist, the usual "parent directory ... not found" bail still
/// fires — we don't silently mkdir arbitrary paths, even with
/// `--allow-outside`. This pins the containment property of the helper:
/// creation is bounded by the same anchor the guard enforces.
#[test]
fn write_outside_claude_does_not_auto_create_parent_dirs() {
    let dir = tempfile::tempdir().unwrap();
    // `.claude/` must exist so `repo_or_cwd_root()` has an anchor, but
    // the target deliberately sits outside it.
    fs::create_dir_all(dir.path().join(".claude")).unwrap();
    let outside_parent = dir.path().join("outside-dir");
    let outside_target = outside_parent.join("stray.toml");
    assert!(
        !outside_parent.exists(),
        "precondition: parent must not exist"
    );

    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set")
        .arg(&outside_target)
        .arg("schema_version")
        .arg("1")
        // `--allow-outside` is a per-subcommand `WriteIntegrityArgs`
        // flag, so it MUST follow the `set` positionals. Placed before the
        // subcommand it is rejected by clap (exit 2, "unexpected argument")
        // and the `.failure()` below would pass for the wrong reason —
        // never exercising the write-path containment it documents.
        .arg("--allow-outside")
        .write_stdin("")
        .assert()
        .failure();
    assert!(
        !outside_parent.exists(),
        "auto-mkdir must not fire outside .claude/, even under --allow-outside"
    );
}

// ===== `created` reporting =========================================

/// Run `tomlctl set <file> <key> <value>` and require success.
fn set(dir: &tempfile::TempDir, file: &Path, key: &str, value: &str) -> std::process::Output {
    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set")
        .arg(file)
        .arg(key)
        .arg(value)
        .write_stdin("")
        .assert()
        .success()
        .get_output()
        .clone()
}

/// A `set` to a missing recognised flow file reports `"created":true` and
/// seeds it with `schema_version = 1` beneath the written key.
#[test]
fn set_to_missing_ledger_reports_created_true() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let ledger = claude.join("agents.toml");
    assert!(!ledger.exists(), "precondition: ledger must not exist yet");

    let out = set(&dir, &ledger, "summary", "first");
    assert_write_envelope(&String::from_utf8_lossy(&out.stdout), true, "agents.toml");

    let on_disk = fs::read_to_string(&ledger).expect("seeded ledger must exist on disk");
    assert!(
        on_disk.contains("schema_version = 1"),
        "seeded agents.toml must carry schema_version = 1; got: {on_disk}"
    );
    assert!(
        on_disk.contains(r#"summary = "first""#),
        "the written key must be persisted; got: {on_disk}"
    );
    assert_sidecar_matches(&ledger);
}

/// A SECOND write to the now-existing ledger reports `"created":false`.
#[test]
fn set_to_existing_ledger_reports_created_false() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let ledger = claude.join("agents.toml");

    let first = set(&dir, &ledger, "summary", "first");
    assert_write_envelope(&String::from_utf8_lossy(&first.stdout), true, "agents.toml");
    let second = set(&dir, &ledger, "summary", "second");
    assert_write_envelope(
        &String::from_utf8_lossy(&second.stdout),
        false,
        "agents.toml",
    );
}

/// A no-op write to a PRE-EXISTING ledger reports `"created":false` and
/// leaves the file and its `.sha256` sidecar byte-identical.
#[test]
fn write_to_existing_ledger_created_false_and_byte_identical_on_noop() {
    let (dir, ledger) = seed_ledger("schema_version = 1\nsource = \"a\"\n");
    refresh_sidecar(&ledger);
    let sidecar: PathBuf = {
        let mut s = ledger.as_os_str().to_os_string();
        s.push(".sha256");
        PathBuf::from(s)
    };
    let ledger_before = fs::read(&ledger).unwrap();
    let sidecar_before = fs::read(&sidecar).unwrap();

    let out = set(&dir, &ledger, "source", "a");
    let env = parse_write_envelope(&String::from_utf8_lossy(&out.stdout));
    assert_eq!(env["ok"].as_bool(), Some(true), "{env}");
    assert_eq!(env["created"].as_bool(), Some(false), "{env}");

    assert_eq!(
        fs::read(&ledger).unwrap(),
        ledger_before,
        "no-op write must leave the ledger bytes byte-identical"
    );
    assert_eq!(
        fs::read(&sidecar).unwrap(),
        sidecar_before,
        "no-op write must leave the sidecar bytes byte-identical"
    );
}

/// `created` is true WHEN AND ONLY WHEN the write brought the file into
/// existence, and it reaches the caller through the envelope: the guidance
/// line is a terminal-only advisory, so a captured stderr carries none of it.
#[test]
fn created_rides_the_envelope_and_fires_only_on_creation() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();

    // (i) Recognised flow file.
    let ledger = claude.join("agents.toml");
    assert_eq!(created_of(&set(&dir, &ledger, "a", "1")), Some(true));

    // (ii) Second write to the existing ledger.
    assert_eq!(created_of(&set(&dir, &ledger, "b", "2")), Some(false));

    // (iii) Arbitrary `.toml` (not a recognised flow file).
    let arbitrary = claude.join("scratch.toml");
    assert_eq!(created_of(&set(&dir, &arbitrary, "key", "val")), Some(true));
}

/// The `created` flag out of a write envelope, plus the assertion that the
/// run left a captured stderr empty — every write advisory in the crate is
/// terminal-only, so a piped caller sees the fact here or nowhere.
fn created_of(out: &std::process::Output) -> Option<bool> {
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    let envelope: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
    envelope.get("created").and_then(serde_json::Value::as_bool)
}

/// `set <missing-ledger> … --no-create` must FAIL with the NotFound error and
/// leave NO stray file on disk: `--no-create` maps to `OnMissing::Error`,
/// which short-circuits before any persist.
#[test]
fn set_no_create_against_missing_ledger_errors_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let ledger = claude.join("agents.toml");
    assert!(!ledger.exists(), "precondition: ledger must not exist yet");

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("--error-format")
        .arg("json")
        .arg("set")
        .arg(&ledger)
        .arg("summary")
        .arg("first")
        .arg("--no-create")
        .write_stdin("")
        .assert()
        .failure();

    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(
        err["kind"].as_str(),
        Some("not_found"),
        "--no-create against a missing ledger must surface kind=not_found; got: {stderr}"
    );
    let file = err["file"]
        .as_str()
        .expect("not_found envelope must carry the missing path in `file`");
    assert!(
        file.ends_with("agents.toml"),
        "error `file` must name the missing ledger; got {file:?} in: {stderr}"
    );
    assert!(
        !ledger.exists(),
        "--no-create must NOT leave a stray seeded file on disk"
    );
}

// ===== `--allow-outside` + auto-create stray file ==================
//
// INVARIANT: the `.claude/` containment guard is the safety boundary;
// `--allow-outside` is a deliberate, documented-as-permissive
// double-opt-out. `guard_write_path` SKIPS the auto-mkdir helper under
// `--allow-outside`, so a target whose parent does NOT exist still bails (that
// is `write_outside_claude_does_not_auto_create_parent_dirs`). This test
// pins the COMPLEMENT: when the outside parent ALREADY EXISTS, the
// containment check only WARNS (it does not block) and the auto-create write
// lands a stray file. The "outside" path stays INSIDE the tempdir root so the
// test never writes to a real filesystem location.

/// Under `--allow-outside`, an auto-create whose target's parent dir
/// already exists but is OUTSIDE `.claude/` DOES create the stray file — the
/// guard warns rather than blocks. Complements
/// `write_outside_claude_does_not_auto_create_parent_dirs` (mkdir refusal).
#[test]
fn allow_outside_auto_create_with_existing_parent_writes_stray_file() {
    let dir = tempfile::tempdir().unwrap();
    // `.claude/` must exist so `repo_or_cwd_root()` has an anchor.
    fs::create_dir_all(dir.path().join(".claude")).unwrap();
    // The "outside" parent is a SIBLING of `.claude/` under the tempdir root,
    // PRE-CREATED so the auto-mkdir refusal (skipped under --allow-outside
    // anyway) is irrelevant — `canonicalize_for_write` resolves the existing
    // parent and the containment check then only warns.
    let outside_parent = dir.path().join("outside-dir");
    fs::create_dir_all(&outside_parent).unwrap();
    let outside_target = outside_parent.join("stray.toml");
    assert!(
        !outside_target.exists(),
        "precondition: stray target must not exist yet"
    );

    // `--allow-outside` lives in the per-subcommand `WriteIntegrityArgs`
    // bundle (not a global flag), so it follows the `set` positionals.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("set")
        .arg(&outside_target)
        .arg("key")
        .arg("val")
        .arg("--allow-outside")
        .write_stdin("")
        .assert()
        .success();

    // The documented behaviour: the stray file IS created (guard warns,
    // doesn't block) and carries the written content. The warning itself is a
    // terminal-only advisory — the caller passed `--allow-outside`, so the
    // envelope's `created` + `path` is the whole machine-side signal.
    assert_eq!(created_of(out.get_output()), Some(true));
    assert!(
        outside_target.exists(),
        "--allow-outside must let the auto-create land a stray file when the parent exists"
    );
    let on_disk = fs::read_to_string(&outside_target).expect("stray file must exist on disk");
    assert!(
        on_disk.contains(r#"key = "val""#),
        "stray file must carry the written content; got: {on_disk}"
    );
}

/// `SUBCOMMANDS` is kept by hand, apart from the clap tree the `commands` key
/// reflects, so `plan` has to be asserted in both.
#[test]
fn capabilities_lists_the_plan_subcommand_beside_its_clap_tree() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout)
        .expect("capabilities stdout must parse as JSON");
    let subcommands: Vec<&str> = v["subcommands"]
        .as_array()
        .expect("`subcommands` must be a JSON array")
        .iter()
        .filter_map(|name| name.as_str())
        .collect();
    assert!(
        subcommands.contains(&"plan"),
        "subcommands must list `plan`; got {subcommands:?}"
    );
    assert!(
        v["commands"]["plan"]["subcommands"].is_object(),
        "commands must reflect the `plan` verbs; got {}",
        v["commands"]["plan"]
    );
}
