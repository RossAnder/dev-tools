//! Capability-surface integration tests — everything the `capabilities`
//! JSON advertises: `--count-distinct`, `--raw`, `--lines`,
//! `--error-format`, `--strict-read`, the `capabilities` subcommand itself,
//! the read-/write-subcommand `--help` snapshots that pin the global-flag
//! visibility surface, the `backfill-dedup-id` → count-distinct end-to-end
//! contract, and the README ↔ `capabilities` feature-vocabulary parity
//! gate. Shared helpers live in `tests/common/mod.rs`.

use crate::common::Command;
use std::fs;

use crate::common;
use common::{
    QUERY_FIXTURE, cli, parse_json_error_envelope, run_list_query, run_list_query_with, seed_ledger,
};

/// Read-only subcommands (the `read_subs` list below) must NOT expose the
/// write-side integrity flags (`--allow-outside`, `--no-write-integrity`,
/// `--strict-integrity`). They still accept
/// `--verify-integrity` because that's the only read-side integrity
/// concept, and each must list the whole read bundle — a read path that
/// resolves its own file instead of going through the shared read seam
/// would otherwise silently drop `--strict-read`. A test-per-flag
/// per-subcommand would be noisy — inspect the rendered `--help` text.
#[test]
fn read_only_subcommands_hide_write_integrity_flags_in_help() {
    let read_subs: &[&[&str]] = &[
        &["parse", "--help"],
        &["get", "--help"],
        &["validate", "--help"],
        &["items", "list", "--help"],
        &["items", "get", "--help"],
        &["items", "find-duplicates", "--help"],
        &["items", "fingerprint", "--help"],
        &["items", "orphans", "--help"],
        &["items", "next-id", "--help"],
        &["items", "clusters", "--help"],
        &["backlog", "check", "--help"],
        &["backlog", "list", "--help"],
        &["backlog", "show", "--help"],
        &["backlog", "next", "--help"],
        &["backlog", "cluster", "--help"],
        &["backlog", "evidence", "audit", "--help"],
        // `backlog evidence dir` resolves its id against the store, so it
        // carries the read bundle; the one file it writes is a non-TOML
        // marker with no sidecar, so it carries none of the write bundle —
        // including `--allow-outside`, which repo policy denies.
        &["backlog", "evidence", "dir", "--help"],
        &["tasks", "show", "--help"],
        &["tasks", "list", "--help"],
        &["tasks", "edges", "--help"],
        &["tasks", "ready", "--help"],
        &["tasks", "batches", "--help"],
        &["tasks", "train", "--help"],
        &["tasks", "closure", "--help"],
        &["tasks", "check", "--help"],
        // `tasks render` writes derived plan markdown with no sidecar and
        // resolves its target from the flow context rather than a free
        // argument, so — like `backlog evidence dir` — it carries the read
        // bundle and none of the write bundle.
        &["tasks", "render", "--help"],
        &["tasks", "snapshot", "--help"],
        &["agents", "list", "--help"],
        &["inputs", "list", "--help"],
        &["review", "list", "--help"],
        &["review", "show", "--help"],
        &["review", "anchor", "--help"],
        &["review", "reproduce-status", "--help"],
        &["review", "digest", "--help"],
        // `review report` writes derived markdown with no sidecar, like
        // `tasks render`; its `--out` takes `--allow-outside`, exempted below.
        &["review", "report", "--help"],
        &["review", "run", "list", "--help"],
        &["review", "run", "show", "--help"],
        &["review", "stats", "--help"],
        &["review", "catalogue", "--help"],
        &["review", "schema", "--help"],
        &["plan", "check", "--help"],
        &["plan", "view", "--help"],
        &["plan", "stage", "--help"],
        &["plan", "gate", "--help"],
        &["plan", "drift", "--help"],
    ];
    for path in read_subs {
        let mut cmd = Command::cargo_bin("tomlctl").unwrap();
        for a in *path {
            cmd.arg(a);
        }
        let assert = cmd.write_stdin("").assert().success();
        let stdout = String::from_utf8_lossy(&assert.get_output().stdout).to_string();
        for required in ["--verify-integrity", "--strict-read"] {
            assert!(
                stdout.contains(required),
                "read-only sub `{}` must list `{}` in --help; got:\n{}",
                path.join(" "),
                required,
                stdout
            );
        }
        for banned in [
            "--allow-outside",
            "--no-write-integrity",
            "--strict-integrity",
        ] {
            // `review report --out` shares `review plan --out`'s containment rule.
            if *path == ["review", "report", "--help"] && banned == "--allow-outside" {
                continue;
            }
            assert!(
                !stdout.contains(banned),
                "read-only sub `{}` must NOT list `{}` in --help; got:\n{}",
                path.join(" "),
                banned,
                stdout
            );
        }
    }
}

/// Write subcommands MUST list every integrity flag in `--help` — the
/// complement of the read-side ban above.
#[test]
fn write_subcommands_expose_all_integrity_flags_in_help() {
    let write_subs: &[&[&str]] = &[
        &["set", "--help"],
        &["set-json", "--help"],
        &["array-append", "--help"],
        &["items", "add", "--help"],
        &["items", "update", "--help"],
        &["items", "remove", "--help"],
        &["items", "apply", "--help"],
        &["items", "add-many", "--help"],
        &["items", "sweep", "--help"],
        &["backlog", "add", "--help"],
        &["backlog", "add-many", "--help"],
        &["backlog", "relate", "--help"],
        &["backlog", "triage", "--help"],
        &["backlog", "focus", "--help"],
        &["backlog", "compact", "--help"],
        &["backlog", "reconcile", "--help"],
        &["agents", "record", "--help"],
        &["flow", "record", "--help"],
        &["inputs", "add", "--help"],
        &["inputs", "ack", "--help"],
        &["inputs", "handle", "--help"],
        &["inputs", "withdraw", "--help"],
        &["inputs", "answer", "--help"],
        &["review", "sync-v1", "--help"],
        &["review", "run", "start", "--help"],
        &["review", "run", "update", "--help"],
        &["review", "run", "finish", "--help"],
        &["review", "survey", "--help"],
        &["review", "plan", "--help"],
        &["review", "cover", "--help"],
        &["review", "add", "--help"],
        &["review", "verdict", "--help"],
        &["review", "resolve", "--help"],
        &["review", "reproduce", "--help"],
        &["review", "triage", "--help"],
        &["review", "settle", "--help"],
        &["review", "export-v1", "--help"],
        &["review", "schedule", "--help"],
        &["review", "reconcile", "--help"],
        &["review", "apply", "--help"],
        &["plan", "open", "--help"],
        &["plan", "decide", "--help"],
        &["plan", "contract", "--help"],
        &["plan", "handover", "set", "--help"],
        &["plan", "handover", "done", "--help"],
        &["plan", "handover", "reopen", "--help"],
        &["plan", "run", "start", "--help"],
        &["plan", "run", "finish", "--help"],
        &["plan", "run", "abandon", "--help"],
        &["plan", "run", "skip", "--help"],
        &["plan", "milestone", "add", "--help"],
        &["plan", "milestone", "update", "--help"],
        &["plan", "probes", "--help"],
        &["plan", "approve", "--help"],
    ];
    for path in write_subs {
        let mut cmd = Command::cargo_bin("tomlctl").unwrap();
        for a in *path {
            cmd.arg(a);
        }
        let assert = cmd.write_stdin("").assert().success();
        let stdout = String::from_utf8_lossy(&assert.get_output().stdout).to_string();
        for required in [
            "--allow-outside",
            "--no-write-integrity",
            "--verify-integrity",
            "--strict-integrity",
        ] {
            assert!(
                stdout.contains(required),
                "write sub `{}` must list `{}` in --help; got:\n{}",
                path.join(" "),
                required,
                stdout
            );
        }
    }
}

/// `--count`, `--count-by`, `--group-by`, `--pluck` are declared as a
/// mutually exclusive clap ArgGroup on `items list`. Two of them on the
/// same command must fail at parse time with clap's "cannot be used with"
/// error — not silently collapse to one shape via the `build_query`
/// priority ladder. `--ndjson` is orthogonal (a separate output encoding,
/// not a shape) and is NOT in the group.
#[test]
fn items_list_shape_flags_are_mutually_exclusive_at_parse_time() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count")
        .arg("--count-by")
        .arg("status")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("cannot be used with") || stderr.contains("argument cannot be used"),
        "expected clap mutex error, got stderr:\n{stderr}"
    );
    // --ndjson + --count-by must still be parse-accepted (they're orthogonal;
    // the runtime may still reject it via validate_query, but it MUST NOT be
    // rejected by the ArgGroup). Only assert that stderr does NOT carry the
    // ArgGroup mutex phrase for this pair.
    let out2 = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count-by")
        .arg("status")
        .arg("--ndjson")
        .write_stdin("")
        .assert();
    // Accept either success OR a validate-layer runtime error — just not
    // the clap ArgGroup "cannot be used" phrase, which would mean --ndjson
    // leaked into the shape group by mistake.
    let stderr2 = String::from_utf8_lossy(&out2.get_output().stderr).to_string();
    assert!(
        !stderr2.contains("cannot be used with"),
        "--ndjson must stay OUTSIDE the shape ArgGroup; got stderr:\n{stderr2}"
    );
}

// ---------------------------------------------------------------------------
// `items list --count-distinct <FIELD>` is a scalar-cardinality aggregate
// emitting `{"count_distinct":N,"field":"<name>"}`. Null/missing field values
// are excluded (`--pluck` semantics). The flag is a member of the `shape`
// ArgGroup, so pairwise-mutex with every other aggregation shape is enforced
// at clap parse time.
// ---------------------------------------------------------------------------

#[test]
fn items_list_count_distinct_emits_expected_object() {
    let stdout = run_list_query(&["--count-distinct", "category"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    assert_eq!(
        v.get("count_distinct").and_then(|n| n.as_u64()),
        Some(4),
        "QUERY_FIXTURE has 4 distinct categories (style, bug, perf, security); got stdout:\n{stdout}"
    );
    assert_eq!(
        v.get("field").and_then(|s| s.as_str()),
        Some("category"),
        "`field` must echo the flag arg back; got stdout:\n{stdout}"
    );
}

/// `--count-distinct` composes with `--where` — the distinct count is
/// over the FILTERED set. Same contract as Count / CountBy.
#[test]
fn items_list_count_distinct_composes_with_where() {
    // QUERY_FIXTURE open items: R1 (style), R2 (bug), R4 (perf), R6
    // (security) → 4 distinct categories.
    let stdout = run_list_query(&["--where", "status=open", "--count-distinct", "category"]);
    let v: serde_json::Value = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout must be JSON: {e}; stdout:\n{stdout}"));
    assert_eq!(
        v.get("count_distinct").and_then(|n| n.as_u64()),
        Some(4),
        "open items span 4 distinct categories; got stdout:\n{stdout}"
    );
}

/// `--count-distinct` and `--pluck` both in the same call
/// must error at clap parse time (via the `shape` ArgGroup), NOT
/// silently collapse via the build_query priority ladder.
#[test]
fn count_distinct_and_pluck_are_mutex_at_parse_time() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--pluck")
        .arg("id")
        .arg("--count-distinct")
        .arg("category")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("cannot be used with") || stderr.contains("argument cannot be used"),
        "expected clap ArgGroup mutex error on --pluck + --count-distinct; got stderr:\n{stderr}"
    );
}

/// `--count-distinct` + `--count` errors at clap: both belong to the one
/// `shape` ArgGroup, not to two disjoint groups.
#[test]
fn count_distinct_with_count_errors_at_clap() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count")
        .arg("--count-distinct")
        .arg("category")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("cannot be used with") || stderr.contains("argument cannot be used"),
        "expected clap ArgGroup mutex error on --count + --count-distinct; got stderr:\n{stderr}"
    );
}

/// `--count-distinct` + `--select` errors via `validate_query`, tagged
/// `kind=validation`. Assert both the human-readable mutex wording and
/// (with `--error-format json`) the structured kind tag.
#[test]
fn count_distinct_with_select_errors_via_validate_query() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);

    // Text mode: anyhow chain contains both flag names.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count-distinct")
        .arg("category")
        .arg("--select")
        .arg("id")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("--select") && stderr.contains("--count-distinct"),
        "text-mode error must name both flags; got stderr:\n{stderr}"
    );

    // JSON mode: `kind=validation` tag surfaces.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("--error-format")
        .arg("json")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count-distinct")
        .arg("category")
        .arg("--select")
        .arg("id")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let envelope: serde_json::Value = serde_json::from_str(stderr.trim())
        .unwrap_or_else(|e| panic!("json-mode stderr must parse: {e}; stderr:\n{stderr}"));
    assert_eq!(
        envelope
            .get("error")
            .and_then(|e| e.get("kind"))
            .and_then(|s| s.as_str()),
        Some("validation"),
        "expected kind=validation; got stderr:\n{stderr}"
    );
}

// ---------------------------------------------------------------------------
// `--lines` is a discoverable spelling of `--ndjson` for the Pluck case;
// both flags enable one-value-per-line streaming. Aggregation shapes
// silently treat the bit as a no-op.
// ---------------------------------------------------------------------------

/// 4-row fixture whose items each carry a `x` string field. Kept as a
/// module-local const to avoid dragging the generic `QUERY_FIXTURE` into
/// tests that only need a tiny pluck surface.
const PLUCK_FIXTURE: &str = r#"schema_version = 1

[[items]]
id = "R1"
x = "v1"

[[items]]
id = "R2"
x = "v2"

[[items]]
id = "R3"
x = "v3"

[[items]]
id = "R4"
x = "v4"
"#;

/// `--pluck x --lines` emits one quoted JSON string per line. Asserts the
/// exact byte sequence, so a refactor that emits bare strings (`--raw`
/// territory) trips this test rather than silently changing the contract.
#[test]
fn lines_with_pluck_emits_one_json_value_per_line() {
    let stdout = run_list_query_with(PLUCK_FIXTURE, &["--pluck", "x", "--lines"]);
    assert_eq!(stdout, "\"v1\"\n\"v2\"\n\"v3\"\n\"v4\"\n");
}

/// `--pluck x --ndjson` is byte-identical to `--pluck x --lines`.
/// The two spellings are aliases at the semantic level — this test pins
/// the identity so future work can't accidentally diverge them.
#[test]
fn ndjson_with_pluck_is_byte_identical_to_lines_with_pluck() {
    let lines_out = run_list_query_with(PLUCK_FIXTURE, &["--pluck", "x", "--lines"]);
    let ndjson_out = run_list_query_with(PLUCK_FIXTURE, &["--pluck", "x", "--ndjson"]);
    assert_eq!(
        lines_out, ndjson_out,
        "--lines and --ndjson must be byte-identical on --pluck"
    );
}

/// `--lines` composes with `--distinct` and `--sort-by`. The slow-path
/// branch of `run_streaming` handles these; this test pins that sort/distinct
/// still apply in the streaming emit order.
#[test]
fn lines_with_pluck_distinct_and_sort() {
    let fixture = r#"schema_version = 1

[[items]]
id = "R1"
x = "gamma"

[[items]]
id = "R2"
x = "alpha"

[[items]]
id = "R3"
x = "alpha"

[[items]]
id = "R4"
x = "beta"
"#;
    let stdout = run_list_query_with(
        fixture,
        &[
            "--pluck",
            "x",
            "--lines",
            "--distinct",
            "--sort-by",
            "x:asc",
        ],
    );
    assert_eq!(stdout, "\"alpha\"\n\"beta\"\n\"gamma\"\n");
}

/// `--lines` composes with `--limit` — exactly N lines in the output.
/// Catches a regression where the streaming slow path fails to honour
/// `apply_window`.
#[test]
fn lines_with_pluck_and_limit() {
    let stdout = run_list_query_with(PLUCK_FIXTURE, &["--pluck", "x", "--lines", "--limit", "2"]);
    let line_count = stdout.lines().count();
    assert_eq!(
        line_count, 2,
        "expected 2 lines with --limit 2; got:\n{stdout}"
    );
    assert_eq!(stdout, "\"v1\"\n\"v2\"\n");
}

/// `--lines` shows up in `items list --help` as a discrete entry.
/// Clap aliases don't render in help, so this test is the structural guard
/// against someone "simplifying" the flag into `alias = "lines"`.
#[test]
fn lines_flag_listed_in_items_list_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("list")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--lines"),
        "items list --help must list --lines as a discrete flag; got:\n{stdout}"
    );
    // Both flags must stay visible — --ndjson and --lines coexist; neither
    // replaces the other.
    assert!(
        stdout.contains("--ndjson"),
        "items list --help must still list --ndjson alongside --lines; got:\n{stdout}"
    );
}

/// `--lines` on a non-Pluck/non-Array shape is a silent no-op. For
/// Count the output is a single `{"count": N}` object regardless — per-line
/// decomposition has no meaning. Agents can blanket-add `--lines` to
/// scripts without branching on shape.
#[test]
fn lines_on_count_shape_is_noop_single_object() {
    let stdout = run_list_query_with(PLUCK_FIXTURE, &["--count", "--lines"]);
    let v: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_else(|e| {
        panic!("stdout must parse as a single JSON value: {e}; stdout:\n{stdout}")
    });
    assert_eq!(
        v.get("count").and_then(|n| n.as_u64()),
        Some(4),
        "expected {{count: 4}}; got:\n{stdout}"
    );
    // Structural guard: the whole stdout is a single parseable JSON object,
    // not a sequence of per-line JSON values. The pretty-print formatter
    // splits the object across multiple display lines — that's fine, what
    // matters is that there's exactly one top-level JSON value.
    assert!(
        v.is_object(),
        "Count + --lines must emit a single top-level JSON object; got:\n{stdout}"
    );
    // Byte-identical parity vs the same query without `--lines` — proves
    // --lines is a true no-op on Count.
    let stdout_no_lines = run_list_query_with(PLUCK_FIXTURE, &["--count"]);
    assert_eq!(
        stdout, stdout_no_lines,
        "--lines on --count must be a byte-identical no-op"
    );
}

/// Null/missing plucked values are dropped in streaming — same
/// contract as `apply_pluck` in the non-streaming path. Pins the parity
/// constraint that motivated mirroring the `None | Some(JsonValue::Null)`
/// match in `run_streaming`.
#[test]
fn lines_with_pluck_drops_null_and_missing_fields() {
    let fixture = r#"schema_version = 1

[[items]]
id = "R1"
x = "v1"

[[items]]
id = "R2"

[[items]]
id = "R3"
x = "v3"
"#;
    // R2 is missing `x` entirely — it must not appear as `null\n` or as an
    // empty line in the output.
    let stdout = run_list_query_with(fixture, &["--pluck", "x", "--lines"]);
    assert_eq!(stdout, "\"v1\"\n\"v3\"\n");
    // Non-streaming path must drop the same items (byte-set parity).
    let stdout_array = run_list_query_with(fixture, &["--pluck", "x"]);
    let arr: serde_json::Value = serde_json::from_str(&stdout_array).unwrap_or_else(|e| {
        panic!("--pluck x (no lines) must be JSON: {e}; stdout:\n{stdout_array}")
    });
    assert_eq!(arr, serde_json::json!(["v1", "v3"]));
}

// ---------------------------------------------------------------------------
// `--error-format {text,json}` global flag + closed `ErrorKind` taxonomy.
// Tagged call sites:
//   - io.rs `read_toml` / `read_toml_str` missing-file      -> kind=not_found
//   - io.rs `read_toml` / `read_doc_borrowed` TOML parse    -> kind=parse
//   - integrity.rs `verify_integrity` sidecar failure       -> kind=integrity
//   - query.rs `validate_query` mutex violations            -> kind=validation
//   - items.rs `items_next_id` prefix-shape validation      -> kind=validation
// Every other `bail!` / `anyhow!` falls through to kind=other. Exit code
// stays 1 regardless of format; text mode emits the plain
// `eprintln!("tomlctl: {:#}", err)` stream.
// ---------------------------------------------------------------------------

/// Missing-file path -> `kind=not_found`. `items get` on a
/// nonexistent file is the cleanest trigger — it goes straight through
/// `read_toml`'s NotFound arm with the path known, so the envelope also
/// carries a non-null `file` field.
#[test]
fn error_format_json_missing_file_tagged_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let missing = claude.join("nope.toml");

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("get")
        .arg(&missing)
        .arg("R1")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("not_found"));
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("No such file")
            || message.contains("not found")
            || message.contains("cannot find"),
        "expected missing-file prose in message, got: {message}"
    );
    let file = err["file"]
        .as_str()
        .expect("file must be populated on not_found");
    assert!(
        file.contains("nope.toml"),
        "file field must carry the target path, got: {file}"
    );
}

/// Sidecar hash mismatch -> `kind=integrity`. Write a valid TOML
/// with a deliberately-wrong sidecar; `--verify-integrity` triggers
/// `integrity.rs::verify_integrity` which tags the mismatch.
#[test]
fn error_format_json_sidecar_mismatch_tagged_integrity() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let file = claude.join("data.toml");
    fs::write(&file, "key = \"value\"\n").unwrap();
    // A 64-hex-char digest that will NEVER match the real hash of the file.
    let mut sidecar = file.clone().into_os_string();
    sidecar.push(".sha256");
    fs::write(
        &sidecar,
        "deadbeef00000000000000000000000000000000000000000000000000000000  data.toml\n",
    )
    .unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("get")
        .arg(&file)
        .arg("key")
        .arg("--verify-integrity")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("integrity"));
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("integrity check failed")
            && message.contains("expected")
            && message.contains("actual"),
        "expected dual-digest message, got: {message}"
    );
    let file_field = err["file"].as_str().unwrap();
    assert!(
        file_field.contains("data.toml"),
        "file must name the verified path, got: {file_field}"
    );
}

/// TOML parse error -> `kind=parse`. Malformed TOML, `parse`
/// subcommand. Exercises the borrowed fast-path (`read_doc_borrowed`) since
/// `--verify-integrity` is absent. Owned path (`read_toml`) is covered
/// transitively by any `items list` / `get` / `items get` on the same bad
/// fixture; the parse subcommand is the cleanest fixture here.
#[test]
fn error_format_json_bad_toml_tagged_parse() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let file = claude.join("bad.toml");
    // A clearly invalid TOML: bare `=` with no RHS.
    fs::write(&file, "malformed = =\n").unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("parse")
        .arg(&file)
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("parse"));
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("parse")
            && (message.contains("borrowed TOML") || message.contains("parsing")),
        "expected TOML parse prose, got: {message}"
    );
}

/// Query mutex violation -> `kind=validation`. `items list
/// --select x --exclude y` is rejected inside `validate_query`'s first
/// branch. Uses an existing (empty-items) ledger so the file read succeeds
/// and the error genuinely comes from `validate_query`, not `read_toml`.
#[test]
fn error_format_json_query_mutex_tagged_validation() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let file = claude.join("empty.toml");
    fs::write(&file, "schema_version = 1\n").unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&file)
        .arg("--select")
        .arg("a")
        .arg("--exclude")
        .arg("b")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("--select and --exclude are mutually exclusive"),
        "expected validate_query mutex prose, got: {message}"
    );
    assert!(err["file"].is_null(), "query validation has no file hint");
}

/// `items_next_id` prefix validation -> `kind=validation`. Pass `--prefix ""`
/// against an EXISTING (empty-items) ledger so control reaches
/// `items_next_id`'s empty-prefix check — the cli.rs missing-file fast path
/// has its own untagged bail and is not a tag site.
#[test]
fn error_format_json_next_id_empty_prefix_tagged_validation() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let file = claude.join("ledger.toml");
    fs::write(&file, "schema_version = 1\n").unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("next-id")
        .arg(&file)
        .arg("--prefix")
        .arg("")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("validation"));
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("prefix must not be empty"),
        "expected prefix-empty validation message, got: {message}"
    );
}

/// Untagged error -> `kind=other`. `items get <file> <missing-id>` errors
/// inside `items_get_from`, which is not on the tagged-call-site list above,
/// so it falls through to the generic `other` bucket — the default for every
/// un-annotated bail in the codebase.
#[test]
fn error_format_json_untagged_fallback_kind_other() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let file = claude.join("ledger.toml");
    fs::write(
        &file,
        r#"schema_version = 1

[[items]]
id = "R1"
summary = "present"
"#,
    )
    .unwrap();

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("get")
        .arg(&file)
        .arg("R999")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(
        err["kind"],
        serde_json::json!("other"),
        "untagged errors must fall through to kind=other"
    );
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("no item with id = R999"),
        "expected item-not-found prose in other-kind message, got: {message}"
    );
    assert!(
        err["file"].is_null(),
        "other-kind errors have no file hint (no TaggedError in chain)"
    );
}

/// Text mode: when `--error-format` is absent the stderr stream is the plain
/// `tomlctl: {:#}` line. Spot checks three of the tagged kinds (not_found,
/// validation-query, validation-next-id) to pin no-prefix /
/// no-bracketed-annotation rendering.
#[test]
fn error_format_text_mode_byte_identical_across_tag_kinds() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let empty_ledger = claude.join("empty.toml");
    fs::write(&empty_ledger, "schema_version = 1\n").unwrap();
    let missing = claude.join("missing.toml");

    // Spot 1: not_found — missing-file path via items get.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("get")
        .arg(&missing)
        .arg("R1")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.starts_with("tomlctl: reading "),
        "text-mode `tomlctl: reading ` prefix must be unchanged, got: {stderr:?}"
    );
    assert!(
        !stderr.contains("[not_found]") && !stderr.contains("{\"error\""),
        "text mode must NOT leak tag prefix or JSON envelope, got: {stderr:?}"
    );

    // Spot 2: validation — query mutex.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&empty_ledger)
        .arg("--select")
        .arg("a")
        .arg("--exclude")
        .arg("b")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert_eq!(
        stderr.trim_end(),
        "tomlctl: --select and --exclude are mutually exclusive",
        "text-mode validation output must be byte-identical"
    );

    // Spot 3: validation — next-id empty prefix on existing file.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("next-id")
        .arg(&empty_ledger)
        .arg("--prefix")
        .arg("")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert_eq!(
        stderr.trim_end(),
        "tomlctl: prefix must not be empty — use a letter like R, O, or A",
        "text-mode next-id validation output must be byte-identical"
    );
}

/// `--error-format json` is a global flag — caller can place it BEFORE
/// or AFTER the subcommand name with identical behaviour. Pin both positions
/// against a missing-file trigger so the `global = true` attribute doesn't
/// silently regress.
#[test]
fn error_format_json_flag_position_is_global() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let missing = claude.join("missing.toml");

    // Flag BEFORE subcommand.
    let out_before = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("--error-format")
        .arg("json")
        .arg("items")
        .arg("get")
        .arg(&missing)
        .arg("R1")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr_before = String::from_utf8_lossy(&out_before.get_output().stderr).to_string();
    let env_before = parse_json_error_envelope(&stderr_before);
    assert_eq!(env_before["kind"], serde_json::json!("not_found"));

    // Flag AFTER subcommand (and after the file/id args).
    let out_after = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("get")
        .arg(&missing)
        .arg("R1")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr_after = String::from_utf8_lossy(&out_after.get_output().stderr).to_string();
    let env_after = parse_json_error_envelope(&stderr_after);
    assert_eq!(env_after["kind"], serde_json::json!("not_found"));

    // Envelopes match byte-for-byte: both placements produce the same JSON.
    assert_eq!(
        stderr_before, stderr_after,
        "flag position must not affect the JSON envelope"
    );
}

// ---------------------------------------------------------------------------
// `--strict-read` on every read subcommand — surface `kind=not_found` on a
// missing file instead of returning an empty default. The only read path with
// a "missing → silent default" branch is `items next-id --prefix <P>`
// (returns `<P>1`); every other read subcommand already errors on a missing
// file via `read_toml`'s tagged NotFound, so `--strict-read` is a no-op there
// but accepted uniformly so callers can pass it without branching on
// subcommand.
//
// Default (flag absent) behaviour: `items next-id --prefix R <missing>` still
// mints `R1` for flows that bootstrap the ledger lazily.
//
// Layering: `--strict-read` fires BEFORE `--verify-integrity`, so
// `items list <missing> --strict-read --verify-integrity` produces
// `kind=not_found`, NOT `kind=integrity`. This is the ordering the README's
// "File state contract" subsection guarantees.
// ---------------------------------------------------------------------------

/// Default (flag absent) behaviour on `items next-id` with a missing ledger:
/// `R1` is the lazy-bootstrap fast path, and the strict-read gate must not
/// disturb it. Duplicates `items_next_id_on_missing_file_prints_prefix_one`
/// in spirit, but lives beside the strict-read tests so a regression in the
/// gate surfaces here rather than in a distant module.
#[test]
fn strict_read_default_preserves_next_id_missing_file_fast_path() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-ledger.toml");
    assert!(!missing.exists());

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("next-id")
        .arg(&missing)
        .arg("--prefix")
        .arg("R")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert_eq!(
        stdout.trim(),
        "R1",
        "default (non-strict) next-id on missing file must still mint a bare R1"
    );
}

/// `--strict-read` on a missing-file `items next-id` errors with the
/// documented "file does not exist" prose on stderr and exits 1. Without the
/// flag the command succeeds with `R1` (covered above).
#[test]
fn strict_read_next_id_missing_file_errors_with_not_found_prose() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-ledger.toml");

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("next-id")
        .arg(&missing)
        .arg("--prefix")
        .arg("R")
        .arg("--strict-read")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("file does not exist:"),
        "stderr must carry the \"file does not exist\" not_found prose, got:\n{stderr}"
    );
    assert!(
        stderr.contains("no-such-ledger.toml"),
        "stderr must name the missing path, got:\n{stderr}"
    );
}

/// `--strict-read` composes with `--error-format json` — the stderr
/// envelope's `error.kind` is `"not_found"` and the `file` field is populated
/// with the missing path. Uses `items list` to cover the "benign no-op"
/// dispatch arm: `items list` already errors on a missing file via
/// `read_toml`, so `--strict-read` doesn't change the outcome there, but it
/// MUST still surface `kind=not_found` through the strict-read gate rather
/// than letting `read_toml`'s own NotFound win — behaviourally identical, but
/// it would bypass the ordering contract pinned by
/// `strict_read_fires_before_verify_integrity_on_missing_file`.
#[test]
fn strict_read_items_list_missing_file_json_envelope_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-ledger.toml");

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&missing)
        .arg("--strict-read")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], serde_json::json!("not_found"));
    let message = err["message"].as_str().unwrap();
    assert!(
        message.contains("file does not exist:"),
        "message must be the strict-read \"file does not exist\" prose, got: {message}"
    );
    let file_field = err["file"].as_str().expect("file must be populated");
    assert!(
        file_field.contains("no-such-ledger.toml"),
        "file field must carry the missing path, got: {file_field}"
    );
}

/// Layering: `--strict-read` fires BEFORE `--verify-integrity`.
/// A missing file under both flags surfaces `kind=not_found`, NOT
/// `kind=integrity`, even though the sidecar verify would also have failed
/// (the sidecar is trivially missing too). Pins the ordering documented in
/// the README's "File state contract" subsection so a future refactor that
/// reordered `strict_read_check` past `maybe_verify_integrity` trips this
/// test rather than silently reclassifying the error.
#[test]
fn strict_read_fires_before_verify_integrity_on_missing_file() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-ledger.toml");

    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&missing)
        .arg("--strict-read")
        .arg("--verify-integrity")
        .arg("--error-format")
        .arg("json")
        .write_stdin("")
        .assert()
        .failure()
        .code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err = parse_json_error_envelope(&stderr);
    assert_eq!(
        err["kind"],
        serde_json::json!("not_found"),
        "strict-read must win over verify-integrity on a missing file"
    );
    let message = err["message"].as_str().unwrap();
    assert!(
        !message.contains("sidecar") && !message.contains("integrity check failed"),
        "message must be the not_found prose, not an integrity-sidecar message, got: {message}"
    );
}

/// `--strict-read` is accepted on every read subcommand and emits
/// a consistent `kind=not_found` envelope. Spot-check `parse`, `get`,
/// `validate`, `items get`, `items orphans`, `items find-duplicates` and
/// `items clusters` — each is a different dispatch arm that flattens `ReadIntegrityArgs`.
/// A single array-driven test keeps the arity manageable and pins the
/// uniform surface without bloating the test count.
#[test]
fn strict_read_uniform_across_read_subcommands() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-ledger.toml");

    // Each entry is the argv after the binary name. `--strict-read`
    // `--error-format json` are appended inside the loop so the test
    // body reads flat.
    let cases: &[&[&str]] = &[
        &["parse", ""],
        &["get", "", "some.path"],
        &["validate", ""],
        &["items", "get", "", "R1"],
        &["items", "orphans", ""],
        &["items", "find-duplicates", ""],
        &["items", "clusters", ""],
    ];

    for argv in cases {
        let mut cmd = Command::cargo_bin("tomlctl").unwrap();
        cmd.env("TOMLCTL_ROOT", dir.path());
        // Replace the empty-string placeholder with the missing path. The
        // argv shape above pins placement (file arg is always the first
        // empty string) so a future subcommand added with a different
        // layout would need an explicit entry.
        for a in *argv {
            if a.is_empty() {
                cmd.arg(&missing);
            } else {
                cmd.arg(a);
            }
        }
        cmd.arg("--strict-read")
            .arg("--error-format")
            .arg("json")
            .write_stdin("");
        let out = cmd.assert().failure().code(1);
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        let err = parse_json_error_envelope(&stderr);
        assert_eq!(
            err["kind"],
            serde_json::json!("not_found"),
            "subcommand {:?} must surface kind=not_found under --strict-read, got envelope: {err}",
            argv
        );
    }
}

// ---------------------------------------------------------------------------
// `--raw` bare-scalar output for `items list --count` / `--count-distinct` /
// `--pluck` (N=1 or `--lines`-streamed) and for `get <file> <scalar-path>`:
// agents piping counts or single-scalar `get` results into a bash
// `read -r N` loop want the bare integer/string on stdout, not the
// JSON-wrapped form. Error strings on invalid compositions are load-bearing
// — the tests below assert them byte-for-byte, so a downstream script
// matching an exact substring stays stable across releases.
// ---------------------------------------------------------------------------

/// `items list --count --raw` emits a bare integer plus a single
/// trailing newline. Byte-identity check — the whole point of `--raw` is
/// that the stdout is parseable by `read -r N` without jq.
#[test]
fn items_list_count_raw_emits_bare_integer() {
    let stdout = run_list_query(&["--count", "--raw"]);
    assert_eq!(
        stdout, "6\n",
        "QUERY_FIXTURE has 6 rows; expected bare `6\\n`"
    );
}

/// `items list --count-distinct foo --raw` emits the bare count,
/// dropping the `field` key. Stdout is a single integer line with no
/// JSON wrapping.
#[test]
fn items_list_count_distinct_raw_emits_bare_integer() {
    let stdout = run_list_query(&["--count-distinct", "category", "--raw"]);
    // QUERY_FIXTURE categories: style, bug, bug, perf, style, security → 4.
    assert_eq!(stdout, "4\n", "expected bare `4\\n`; got:\n{stdout}");
}

/// `--pluck foo --raw` with N=1 (string) emits the unquoted string.
/// Uses the `symbol` field from QUERY_FIXTURE which only R2 carries.
#[test]
fn items_list_pluck_raw_n_eq_1_string_emits_unquoted() {
    let stdout = run_list_query(&["--where-has", "symbol", "--pluck", "symbol", "--raw"]);
    // QUERY_FIXTURE R2 has symbol = "old::fn".
    assert_eq!(
        stdout, "old::fn\n",
        "expected bare `old::fn\\n`; got:\n{stdout}"
    );
}

/// `--pluck foo --raw` with N=1 (integer) emits the bare integer.
/// Exercise the JsonValue::Number arm of `emit_raw` with a genuine integer
/// coming out of toml's `Integer` type.
#[test]
fn items_list_pluck_raw_n_eq_1_integer_emits_bare() {
    let fixture = r#"schema_version = 1

[[items]]
id = "R1"
n = 42
"#;
    let stdout = run_list_query_with(fixture, &["--pluck", "n", "--raw"]);
    assert_eq!(stdout, "42\n", "expected bare `42\\n`; got:\n{stdout}");
}

/// `--pluck foo --raw` on a 0-item result errors with the exact pinned
/// wording. Tests assert byte-for-byte — a reword to
/// "no items matched" or "empty result" would break agent scripts.
#[test]
fn items_list_pluck_raw_n_eq_0_errors_with_exact_message() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        // Nothing matches `status=absent` → 0 rows → 0 plucked values.
        .arg("--where")
        .arg("status=absent")
        .arg("--pluck")
        .arg("id")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("--raw requires single-value output (got 0 items)"),
        "exact error string expected; got stderr:\n{stderr}"
    );
}

/// `--pluck foo --raw` on N>1 rows errors with the pinned wording
/// (including the suggested `--lines` remediation). Substitutes the
/// actual N in — asserts on the literal `(got 6 items)` so a drift in
/// count arithmetic would be caught.
#[test]
fn items_list_pluck_raw_n_gt_1_errors_with_exact_message_and_count() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--pluck")
        .arg("id")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains(
            "--raw requires single-value output (got 6 items); use --lines for newline-delimited"
        ),
        "exact error string expected; got stderr:\n{stderr}"
    );
}

/// `--pluck foo --raw --lines` emits one bare value per line. The
/// streaming path threads `q.raw` through to the per-item emit point,
/// so strings come out unquoted. Pin the byte sequence to catch any
/// regression that accidentally re-quotes.
#[test]
fn items_list_pluck_raw_with_lines_emits_bare_per_line() {
    let stdout = run_list_query_with(PLUCK_FIXTURE, &["--pluck", "x", "--raw", "--lines"]);
    assert_eq!(
        stdout, "v1\nv2\nv3\nv4\n",
        "expected 4 bare lines; got:\n{stdout}"
    );
}

/// `tomlctl get <file> <scalar-path> --raw` emits the bare value on
/// a scalar target (integer here). Covers the `Cmd::Get` raw branch.
#[test]
fn get_raw_on_integer_scalar_emits_bare_integer() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let doc = claude.join("context.toml");
    fs::write(&doc, "[tasks]\ntotal = 7\nname = \"launch\"\n").unwrap();
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("get")
        .arg(&doc)
        .arg("tasks.total")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert_eq!(stdout, "7\n", "expected bare `7\\n`; got:\n{stdout}");
}

/// `get <file> <table-path> --raw` errors with the exact pinned wording.
/// `[tasks]` is a TOML table, so navigating to `tasks` returns a JSON
/// object — `emit_raw` rejects it.
#[test]
fn get_raw_on_table_errors_with_exact_message() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let doc = claude.join("context.toml");
    fs::write(&doc, "[tasks]\ntotal = 7\n").unwrap();
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("get")
        .arg(&doc)
        .arg("tasks")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("--raw requires a scalar target") && stderr.contains("got table"),
        "exact error string expected; got stderr:\n{stderr}"
    );
}

/// `get <file> <array-path> --raw` errors with the exact wording.
/// `scope` below is a TOML array.
#[test]
fn get_raw_on_array_errors_with_exact_message() {
    let dir = tempfile::tempdir().unwrap();
    let claude = dir.path().join(".claude");
    fs::create_dir_all(&claude).unwrap();
    let doc = claude.join("context.toml");
    fs::write(&doc, "scope = [\"a\", \"b\"]\n").unwrap();
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("get")
        .arg(&doc)
        .arg("scope")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("--raw requires a scalar target") && stderr.contains("got array"),
        "exact error string expected; got stderr:\n{stderr}"
    );
}

/// `items list --count-by foo --raw` is rejected at `validate_query`
/// with the exact canonical message. `--count-by` emits a map, which has
/// no bare-scalar form.
#[test]
fn items_list_count_by_with_raw_errors_with_exact_message() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count-by")
        .arg("status")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains(
            "--raw is not supported on --count-by / --group-by (output is a map, not a scalar)"
        ),
        "exact error string expected; got stderr:\n{stderr}"
    );
}

/// Same error for `--group-by foo --raw`. Pins that validation hits
/// both shapes — not just CountBy by accident.
#[test]
fn items_list_group_by_with_raw_errors_with_exact_message() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--group-by")
        .arg("status")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains(
            "--raw is not supported on --count-by / --group-by (output is a map, not a scalar)"
        ),
        "exact error string expected; got stderr:\n{stderr}"
    );
}

/// `--pluck foo --distinct --raw` — distinct narrows the pluck
/// array to 1 row; raw then emits that lone bare value. Covers the
/// interaction between the pluck-field dedup path and the N==1 raw
/// happy case, which has a non-obvious code path (dedup runs in the
/// slow path of `run()` since `--distinct` is engaged).
#[test]
fn items_list_pluck_distinct_raw_n_eq_1_emits_bare() {
    // Fixture has three identical x values — dedup collapses to one.
    let fixture = r#"schema_version = 1

[[items]]
id = "R1"
x = "only"

[[items]]
id = "R2"
x = "only"

[[items]]
id = "R3"
x = "only"
"#;
    let stdout = run_list_query_with(fixture, &["--pluck", "x", "--distinct", "--raw"]);
    assert_eq!(stdout, "only\n", "expected bare `only\\n`; got:\n{stdout}");
}

/// `--count --raw --error-format json` on a HAPPY path emits the
/// bare integer on stdout — the `--error-format json` flag only affects
/// errors. Pins that `--raw` output is NOT JSON-wrapped just because the
/// error-format is `json`.
#[test]
fn items_list_count_raw_with_error_format_json_still_bare_on_happy_path() {
    let (dir, ledger) = seed_ledger(QUERY_FIXTURE);
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("--error-format")
        .arg("json")
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert_eq!(
        stdout, "6\n",
        "happy-path --raw stdout must be bare; --error-format json only affects errors; got:\n{stdout}"
    );
}

/// `--strict-read` wins against `--raw`-N=0: a missing ledger must surface
/// `kind=not_found`, NOT the "(got 0 items)" raw-validation error, because
/// the strict-read gate fires BEFORE the query pipeline runs.
#[test]
fn items_list_pluck_raw_strict_read_on_missing_file_wins() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join(".claude").join("no-ledger.toml");
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .arg("--error-format")
        .arg("json")
        .arg("items")
        .arg("list")
        .arg(&missing)
        .arg("--pluck")
        .arg("id")
        .arg("--raw")
        .arg("--strict-read")
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let envelope: serde_json::Value = serde_json::from_str(stderr.trim())
        .unwrap_or_else(|e| panic!("json-mode stderr must parse: {e}; stderr:\n{stderr}"));
    assert_eq!(
        envelope
            .get("error")
            .and_then(|e| e.get("kind"))
            .and_then(|s| s.as_str()),
        Some("not_found"),
        "strict-read must surface kind=not_found (not raw-validation); got stderr:\n{stderr}"
    );
}

/// `--pluck foo --raw` with N=1 boolean emits `true` / `false` bare.
/// Covers the JsonValue::Bool arm of `emit_raw`.
#[test]
fn items_list_pluck_raw_n_eq_1_bool_emits_true() {
    let fixture = r#"schema_version = 1

[[items]]
id = "R1"
active = true
"#;
    let stdout = run_list_query_with(fixture, &["--pluck", "active", "--raw"]);
    assert_eq!(stdout, "true\n", "expected bare `true\\n`; got:\n{stdout}");
}

// ---------------------------------------------------------------------------
// `tomlctl capabilities` emits a JSON description of the binary's
// user-facing surface so downstream flow-command templates can feature-gate
// cleanly without parsing `--help` prose. The `version` key is pinned
// against `tomlctl/Cargo.toml` by `capabilities_version_matches_cargo_toml`.
// ---------------------------------------------------------------------------

/// `tomlctl capabilities` writes a JSON object to stdout with the
/// three top-level keys the spec pins (`version`, `features`, `subcommands`).
/// Also asserts it parses cleanly as JSON — no trailing garbage, no BOM.
#[test]
fn capabilities_output_parses_as_json() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!("capabilities stdout must parse as JSON: {e}; stdout:\n{stdout}")
    });
    let obj = v
        .as_object()
        .expect("capabilities output must be a JSON object");
    assert!(obj.contains_key("version"), "missing `version` key: {v}");
    assert!(obj.contains_key("features"), "missing `features` key: {v}");
    assert!(
        obj.contains_key("subcommands"),
        "missing `subcommands` key: {v}"
    );
    assert!(
        obj.contains_key("commands"),
        "capabilities output must include `commands` key (agent_context schema)"
    );
}

/// The global output flags appear once, under the root `global_flags` key,
/// rather than in any `.commands` entry.
#[test]
fn capabilities_global_flags_lists_every_output_flag() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));
    let flags = v
        .get("global_flags")
        .and_then(|f| f.as_object())
        .unwrap_or_else(|| panic!("`global_flags` must be a JSON object; got {v}"));
    for name in [
        "--select",
        "--limit",
        "--lines",
        "--get",
        "--template",
        "--quiet",
        "--rows",
        "--header",
        "--max-chars",
        "--omit",
        "--text-view",
        "--where",
        "--where-not",
        "--where-in",
        "--where-has",
        "--where-missing",
        "--where-gt",
        "--where-gte",
        "--where-lt",
        "--where-lte",
        "--where-contains",
        "--where-prefix",
        "--where-suffix",
        "--where-regex",
    ] {
        assert!(
            flags.contains_key(name),
            "global_flags must list `{name}`; got {flags:?}"
        );
    }
}

/// The `features` array advertises the whole feature vocabulary. The expected
/// list duplicates the names from `cli::FEATURES` deliberately — if the const
/// drifts (a feature removed or renamed), this test fails rather than
/// silently shipping a half-advertised capability set.
#[test]
fn capabilities_features_contains_every_plan_feature() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));
    let features = v
        .get("features")
        .and_then(|f| f.as_array())
        .expect("`features` must be a JSON array");
    let features: Vec<&str> = features.iter().filter_map(|e| e.as_str()).collect();

    // Exhaustive list duplicated from cli::FEATURES — drift between the
    // two is caught here in review.
    let expected = [
        "count_distinct",
        "raw",
        "lines",
        "infer_prefix",
        "dedupe_by",
        "dedup_id_auto",
        "find_duplicates_across",
        "fingerprint",
        "capabilities",
        "error_format_json",
        "strict_read",
        "dry_run",
        "backfill_dedup_id",
        "integrity_refresh", // sidecar bootstrap / recovery primitive
        "agent_context",     // capabilities .commands flag schema
        // The flow / json subcommand cluster.
        "flow_resolve",
        "flow_active",
        "flow_doctor",
        "flow_init",
        "flow_ensure_artifact",
        "flow_envelope_build",
        "flow_stale",
        "flow_find_plans",
        "flow_list",
        "flow_render_progress_log",
        "json_ops",
        // Repo-scoped capture log: the `backlog` subcommand cluster.
        "backlog_capture", // the `add` verb
        "backlog_add_many",
        "backlog_check",
        "backlog_cluster",
        "backlog_compact",
        "backlog_evidence",
        "backlog_list",
        "backlog_show",
        "backlog_relate",
        "backlog_triage",
        "backlog_triage_expect", // `triage --expect-status`
        "backlog_reconcile",
        // Per-flow task DAG store: the `tasks` subcommand cluster.
        "tasks_import_plan",
        "tasks_add",
        "tasks_add_many",
        "tasks_update",
        "tasks_remove",
        "tasks_show",
        "tasks_list",
        "tasks_edges",
        "tasks_ready",
        "tasks_batches",
        "tasks_closure",
        "tasks_check",
        "tasks_render",
        "tasks_snapshot",
        // Hook-written agent lifecycle store: the `agents` subcommand cluster.
        "agents_record",
        "agents_list",
        // Repo-scoped input store: the `inputs` subcommand cluster.
        "inputs",
        // Per-op `expect` precondition and `--on-stale` on `items apply`.
        "items_apply_expect",
        // Regex sweep over tracked files and the ledger verbs built on it.
        "sweep",
        "items_sweep",
        "items_clusters",
        "orphans_instances",
        "output_options", // the root's global output flags
        // Write ergonomics.
        "next_id_bare",
        "id_prefix",
        "auto_last_updated",
        "multi_id",
        // Output shaping.
        "path_wildcard",
        "rows_header",
        "global_where",
        "array_predicates",
        "max_chars",
        "omit",
        "template_width",
        "list_limited",
        // Field flags and schema-aware writes.
        "field_flags",
        "flow_record",
        "multi_set",
        "context_updated_stamp",
        "apply_id_prefix",
        "id_high_water",
        // Task and backlog conveniences.
        "tasks_train",
        "show_absent",
        "update_ref",
        "backlog_check_batch",
        // Vocabulary recovery.
        "suggestions",
        // The v2 review store: the `review` subcommand cluster.
        "review_store",
        "review_survey",
        "review_cells",
        "review_add",
        "review_verdict",
        "review_resolve",
        "review_digest",
        "review_triage",
        "review_stats",
        "review_sync_v1",
        "review_export_v1",
        "review_catalogue",
        "review_schema",
        "review_apply",
        "review_targets",
        "review_plan_outcomes",
        "review_run_list",
        // Agent ergonomics: prose payloads, batch writes, consistent reads.
        "regex_unicode",
        "template_escapes",
        "text_view",
        "relaxed_refusals",
        "items_get_multi",
        "list_grep",
        "reconcile_counts",
        "toml_records",
        "tasks_update_batch",
        "backlog_triage_batch",
        "flow_record_row_task",
        "backlog_get",
        "backlog_edit",
        "backlog_next",
        "backlog_focus",
        "backlog_tier",
        "backlog_datetime_stamps",
        "owned_store_guard",
        // The v2 plan store: the `plan` subcommand cluster.
        "plan_store",
        // The v2 execution engine's task and plan surface.
        "task_status_parked",
        "tasks_ready_checkpoint",
        "premise_probes_scoped",
        "premise_probe_record",
        "plan_drift_uncommitted",
        "plan_view_writes_build",
        // Review v2 run bounds, run read-back, rule-outs and duplicate links.
        "review_run_head",
        "review_run_show",
        "review_ruled_out",
        "review_same_as_link",
        // Native apply of review findings through a v2 flow's task store.
        "tasks_finding_links",
        "review_schedule",
        "review_reconcile",
        "review_anchor",
        "review_reproduce",
        "review_stats_apply",
        // Findings blocked on what they lack, and the verbs that answer a block.
        "review_blocked_on",
        "review_settle",
        "review_triage_answer",
        // Fix files on findings, author-addressed plan findings, digest arrays
        // on request, the add dry run and checker reproductions.
        "review_fix_files",
        "review_addressed",
        "review_digest_with",
        "review_add_dry_run",
        "review_reproduce_checker",
        // Accept-check owners, the milestone reproduce check, gate probes, the
        // engine's emit verbs and the worker command audit.
        "accept_run_by",
        "reproduce_status_milestone",
        "gate_probes",
        "plan_emit",
        "agents_audit",
        "plan_emit_lane_check",
        "plan_emit_commit_paths",
        "effect_mark",
        "plan_run_gate_blocks",
        "milestone_schedule",
        // Plan records in the snapshot, run records, authored files, agent
        // usage and single-finding reads.
        "snapshot_plan_records",
        "plan_run_records",
        "plan_run_visual",
        "plan_close",
        "authored_files",
        "agent_usage",
        "review_finding_read",
        // Decision classes on questions, the UI look records and the plan-ledger
        // inputs.
        "decision_class",
        "ui_look",
        "inputs_plan_ledger",
        // Mid-run worker requests and the generator config.
        "plan_request",
        "generated_config",
        // Review cell proposals, the plan ceiling, escalations and yield
        // stats.
        "review_propose_kinds",
        "review_plan_ceiling",
        "review_escalations",
        "review_stats_yield",
        // Milestone A harness gates, handovers, run-note sources and plan digests.
        "gate_base_rerun",
        "gate_accept",
        "gate_list_after_round",
        "worker_build_check",
        "baseline_gates",
        "launch_args_builds",
        "handover_blocks",
        "drift_affected_decisions",
        "run_note_sources",
        "review_plan_digest",
        // `plan decide --new` and its `updated` list.
        "plan_decide_new",
        // `review schedule --max-findings` and the dry run's `tasks` rows.
        "review_schedule_tasks",
        // Folder entries, gate-block refusals, run verbs, query fallbacks,
        // review verbs and the one-call feature check.
        "path_folder_entries",
        "lane_check_preflight",
        "gate_blocks_strict",
        "plan_records_new",
        "handover_reopen",
        "run_report_include",
        "tasks_show_auto_with",
        "header_fallback",
        "tasks_update_echo",
        "tasks_update_dry_run",
        "review_same_as_advisory",
        "review_schedule_constraint",
        "tasks_show_ref",
        "capabilities_require",
        // Gate runs, the base tree, apply picks, request writes, tracked-store
        // reports, commit notes and the next-step printout.
        "gate_metadata",
        "gate_narrow",
        "gate_reap",
        "gate_base",
        "review_apply_digest_refresh",
        "review_converted_from",
        "review_apply_picks",
        "plan_request_writes",
        "report_tracked_stores",
        "plan_emit_commit_notes",
        "plan_next",
        // The gates config, the runner module and the verbs built on it.
        "gates_config",
        "gate_runner",
        "gate_extract",
        "gate_run_list",
        "gate_base_overlay",
        "plan_gate_proofs",
        "plan_task_check",
        "plan_view_latest_holder",
        "plan_request_declared_configs",
        "flow_tracking",
        "commit_paths_stage",
        "audit_ref",
        "drift_stale_stamps",
        "milestone_before",
        "gate_resume",
        "gate_progress",
        "transient_scope",
        "rerun_budget",
        "dotnet_proofs",
        "wrapper_runners",
        "narrow_owned",
        "closing_run",
        "task_expected_s",
        "plan_progress",
        "plan_drain",
        "review_flow_bounds",
        "report_kept_transcripts",
    ];
    for name in expected {
        assert!(
            features.contains(&name),
            "expected feature `{name}` in capabilities output; got {features:?}"
        );
    }
    assert_eq!(
        features.len(),
        expected.len(),
        "feature count drift: expected {} entries, got {} ({features:?})",
        expected.len(),
        features.len()
    );
}

/// The expected `version` is a literal, not a read of Cargo.toml: the pin is
/// what makes a semver bump a deliberate two-sided edit. Bump both in lockstep.
#[test]
fn capabilities_version_matches_cargo_toml() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));
    let version = v
        .get("version")
        .and_then(|s| s.as_str())
        .expect("`version` must be a string");
    assert_eq!(
        version, "0.31.0",
        "expected version `0.31.0` (the minor bump for flow tracking, the gate progress feed, the rerun budget and the milestone drain); got `{version}`"
    );
}

/// The `subcommands` array includes the metadata subcommand itself
/// (so `tomlctl capabilities | jq '.subcommands | index("capabilities")'`
/// is truthy) plus at least one real data-path subcommand (`items`). Both
/// sanity-check the list is populated and not an empty placeholder.
#[test]
fn capabilities_subcommands_contains_capabilities_and_items() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));
    let subs = v
        .get("subcommands")
        .and_then(|s| s.as_array())
        .expect("`subcommands` must be a JSON array");
    let subs: Vec<&str> = subs.iter().filter_map(|e| e.as_str()).collect();
    assert!(
        subs.contains(&"capabilities"),
        "subcommands must include `capabilities`; got {subs:?}"
    );
    assert!(
        subs.contains(&"items"),
        "subcommands must include `items`; got {subs:?}"
    );
}

/// The features added with `capabilities --require` are all advertised, and
/// `--require` itself accepts each of them.
#[test]
fn require_lists_every_new_feature() {
    let names = [
        "path_folder_entries",
        "lane_check_preflight",
        "gate_blocks_strict",
        "plan_records_new",
        "handover_reopen",
        "run_report_include",
        "tasks_show_auto_with",
        "header_fallback",
        "tasks_update_echo",
        "tasks_update_dry_run",
        "review_same_as_advisory",
        "review_schedule_constraint",
        "tasks_show_ref",
        "capabilities_require",
    ];
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let v: serde_json::Value =
        serde_json::from_slice(&out.get_output().stdout).expect("capabilities stdout is JSON");
    let features: Vec<&str> = v["features"]
        .as_array()
        .expect("`features` is an array")
        .iter()
        .filter_map(|e| e.as_str())
        .collect();
    for name in names {
        assert!(
            features.contains(&name),
            "expected feature `{name}`; got {features:?}"
        );
    }
    Command::cargo_bin("tomlctl")
        .unwrap()
        .args(["capabilities", "--require", &names.join(",")])
        .write_stdin("")
        .assert()
        .success();
}

/// `--require` over present features and subcommands prints `{"ok":true}`
/// and nothing of the capabilities document.
#[test]
fn require_of_present_names_prints_ok() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .args(["capabilities", "--require", "plan_store,tasks_show,plan"])
        .write_stdin("")
        .assert()
        .success();
    let v: serde_json::Value =
        serde_json::from_slice(&out.get_output().stdout).expect("stdout is JSON");
    assert_eq!(v, serde_json::json!({"ok": true}));
}

/// A missing name fails with exit 1, naming every missing entry and the
/// reinstall command, and never naming a present one.
#[test]
fn require_of_missing_names_fails_naming_each() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .args([
            "capabilities",
            "--require",
            "plan_store,no_such_feature,also_missing",
        ])
        .write_stdin("")
        .assert()
        .code(1);
    let output = out.get_output();
    assert!(
        output.stdout.is_empty(),
        "a failed --require prints nothing on stdout"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    for expected in [
        "no_such_feature",
        "also_missing",
        "cargo xtask install tomlctl",
    ] {
        assert!(
            stderr.contains(expected),
            "stderr must name `{expected}`; got {stderr}"
        );
    }
    assert!(
        !stderr.contains("plan_store"),
        "stderr must not name a present feature; got {stderr}"
    );
}

/// `MUTEX_GROUPS` is advertising only, so the one group `plan probes` publishes
/// is checked against the refusal clap actually makes.
#[test]
fn plan_probes_advertises_the_one_mutex_clap_enforces() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let v: serde_json::Value = serde_json::from_slice(&out.get_output().stdout)
        .expect("capabilities stdout must parse as JSON");
    let groups: Vec<std::collections::BTreeSet<&str>> =
        v["commands"]["plan"]["subcommands"]["probes"]["mutex_groups"]
            .as_array()
            .expect("plan probes must publish a mutex_groups array")
            .iter()
            .map(|group| {
                group
                    .as_array()
                    .expect("a mutex group is an array of clap ids")
                    .iter()
                    .filter_map(|id| id.as_str())
                    .collect()
            })
            .collect();
    assert_eq!(
        groups,
        [std::collections::BTreeSet::from(["emit", "record"])],
        "plan probes must publish exactly the --emit / --record group"
    );

    let dir = tempfile::tempdir().unwrap();
    let refused = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .args(["plan", "probes", "--slug", "x", "--emit", "--record", "out"])
        .write_stdin("")
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&refused.get_output().stderr);
    assert!(
        stderr.contains("cannot be used with"),
        "--emit with --record must be a clap refusal; got stderr:\n{stderr}"
    );
}

// ---------------------------------------------------------------------------
// One `--help` snapshot test per agent-facing flag: invoke the relevant
// subcommand with `--help`, then `assert!(stdout.contains("--flag"))`, so a
// clap refactor that silently drops or hides a flag fails here in CI rather
// than during an agent-facing invocation. `--error-format` is the only
// truly global flag (it attaches at the top-level clap::Parser), so it is
// asserted against `tomlctl --help`. The other "global-ish" flags
// (`--strict-read`, `--dry-run`) are flattened into ReadIntegrityArgs /
// WriteIntegrityArgs which hang off specific subcommands — each test picks
// one representative subcommand where the flag is surfaced.
// ---------------------------------------------------------------------------

/// `items list --help` lists `--count-distinct` as a discrete flag. Paired
/// with `lines_flag_listed_in_items_list_help` and
/// `raw_flag_listed_in_items_list_help` to pin every `items list` query flag
/// against clap drift.
#[test]
fn count_distinct_flag_listed_in_items_list_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("list")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--count-distinct"),
        "items list --help must list --count-distinct as a discrete flag; got:\n{stdout}"
    );
}

/// `items list --help` lists `--raw` as a discrete flag. `--raw` also appears
/// on `get --help`, but `items list` is the primary surface (bare-scalar
/// output for counts / single-pluck).
#[test]
fn raw_flag_listed_in_items_list_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("list")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--raw"),
        "items list --help must list --raw as a discrete flag; got:\n{stdout}"
    );
}

/// `items next-id --help` lists `--infer-from-file` as a discrete flag.
/// `--prefix` and `--infer-from-file` form a required mutex via an ArgGroup
/// — clap renders both as unadorned in the usage line, so a substring match
/// on the flag name is the stable assertion.
#[test]
fn infer_from_file_flag_listed_in_items_next_id_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("next-id")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--infer-from-file"),
        "items next-id --help must list --infer-from-file as a discrete flag; got:\n{stdout}"
    );
}

/// `items add --help` lists `--dedupe-by` as a discrete flag.
/// The same flag is also defined on `items add-many`; `add` is chosen as
/// the representative surface because it is the single-item path agents
/// reach for first.
#[test]
fn dedupe_by_flag_listed_in_items_add_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("add")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--dedupe-by"),
        "items add --help must list --dedupe-by as a discrete flag; got:\n{stdout}"
    );
}

/// `items find-duplicates --help` lists `--across` as a discrete flag.
/// Cross-ledger duplicate detection is the sole surface
/// `--across` attaches to.
#[test]
fn across_flag_listed_in_items_find_duplicates_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("find-duplicates")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--across"),
        "items find-duplicates --help must list --across as a discrete flag; got:\n{stdout}"
    );
}

/// Top-level `tomlctl --help` lists `--error-format` as a
/// discrete flag. `--error-format` is defined on the top-level Cli struct
/// with `global = true`, so it renders in the root help block — the
/// natural surface for a stderr-format selector that predates any
/// subcommand dispatch.
#[test]
fn error_format_flag_listed_in_top_level_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--error-format"),
        "tomlctl --help must list --error-format as a discrete global flag; got:\n{stdout}"
    );
}

/// `items next-id --help` lists `--strict-read` as a discrete
/// flag. `--strict-read` lives on `ReadIntegrityArgs` which is flattened
/// into every read subcommand; `next-id` is the representative surface
/// because the flag's documented purpose — errorring on a missing ledger
/// instead of minting `<prefix>1` — is specifically about `next-id`'s
/// bootstrapping fast path.
#[test]
fn strict_read_flag_listed_in_items_next_id_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("next-id")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--strict-read"),
        "items next-id --help must list --strict-read as a discrete flag; got:\n{stdout}"
    );
}

/// `items remove --help` lists `--dry-run` as a discrete flag. `--dry-run` is
/// defined on every write subcommand; `remove` is chosen as the
/// representative surface because it is the smallest command and the one
/// most likely to be invoked ad-hoc where a preview matters.
#[test]
fn dry_run_flag_listed_in_items_remove_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("items")
        .arg("remove")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert!(
        stdout.contains("--dry-run"),
        "items remove --help must list --dry-run as a discrete flag; got:\n{stdout}"
    );
}

/// `flow envelope build --help` lists every documented flag as a discrete
/// entry, so a clap refactor that silently drops or hides one of the envelope
/// flags fails here in CI rather than during an agent-facing invocation.
#[test]
fn flow_envelope_build_flags_listed_in_help() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("flow")
        .arg("envelope")
        .arg("build")
        .arg("--help")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    for flag in [
        "--command",
        "--path-arg",
        "--require-artifact",
        "--staleness-threshold",
        "--flow-override",
    ] {
        assert!(
            stdout.contains(flag),
            "flow envelope build --help must list `{flag}` as a discrete flag; got:\n{stdout}"
        );
    }
}

// ---------------------------------------------------------------------------
// End-to-end contract linking `items backfill-dedup-id` to the query
// surface. Seed a ledger with N items that are all missing `dedup_id` (via
// `TOMLCTL_NO_DEDUP_ID=1` during seeding, to defeat the auto-populate on
// `add`), run backfill, then assert N distinct dedup_id values are visible.
//
// `--pluck` and `--count-distinct` are members of the same clap `shape`
// ArgGroup and so cannot be combined; `items list --count-distinct dedup_id
// --raw` is the single-shape query that carries the contract.
// ---------------------------------------------------------------------------

/// After `items backfill-dedup-id` on an N-item legacy ledger, `items list
/// --count-distinct dedup_id --raw` reports exactly N: the backfill path
/// populates *distinct* dedup_id values (not duplicates) on every item,
/// visible from the agent-facing query surface.
#[test]
fn items_backfill_dedup_id_then_count_distinct_reports_n() {
    let (dir, ledger) = seed_ledger("schema_version = 1\n");
    // Seed three items with the kill switch engaged so the add path
    // skips auto-populate, giving us a legacy-shaped ledger (identical
    // seeding pattern to items_backfill_dedup_id_populates_every_missing_item).
    for (id, summary) in &[("R1", "alpha"), ("R2", "beta"), ("R3", "gamma")] {
        Command::cargo_bin("tomlctl")
            .unwrap()
            .env("TOMLCTL_ROOT", dir.path())
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .env("TOMLCTL_NO_DEDUP_ID", "1")
            .arg("items")
            .arg("add")
            .arg(&ledger)
            .arg("--json")
            .arg(format!(
                r#"{{"id":"{id}","file":"src/a.rs","summary":"{summary}","severity":"warning","category":"quality"}}"#,
            ))
            .write_stdin("")
            .assert()
            .success();
    }

    // Backfill — kill switch off, every item gets a dedup_id.
    Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .env_remove("TOMLCTL_NO_DEDUP_ID")
        .arg("items")
        .arg("backfill-dedup-id")
        .arg(&ledger)
        .write_stdin("")
        .assert()
        .success();

    // Count of distinct dedup_id values must equal N (3).
    // `--raw` emits the bare integer plus a trailing newline, byte-identical
    // to the existing items_list_count_distinct_raw_emits_bare_integer test.
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .env("TOMLCTL_ROOT", dir.path())
        .arg("items")
        .arg("list")
        .arg(&ledger)
        .arg("--count-distinct")
        .arg("dedup_id")
        .arg("--raw")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    assert_eq!(
        stdout, "3\n",
        "after backfill, --count-distinct dedup_id --raw must report exactly N=3; got:\n{stdout}"
    );
}

/// `items fingerprint` is the only path that observes a unique row's tier-B
/// digest — `find-duplicates --tier B` drops every group of fewer than two
/// members. The digest is pinned by shape rather than by value: a literal hex
/// would make every fixture edit a two-sided change and catch no more.
#[test]
fn items_fingerprint_emits_the_digest_and_the_fields_that_fed_it() {
    let (dir, ledger) = seed_ledger(
        r#"schema_version = 1

[[items]]
id = "R2"
status = "open"
file = "src/auth.rs"
summary = "token not refreshed"
severity = "high"
category = "correctness"
symbol = "refresh_token"
"#,
    );
    let out = cli(dir.path())
        .arg("items")
        .arg("fingerprint")
        .arg(&ledger)
        .arg("R2")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("fingerprint stdout must parse as JSON: {e}; got:\n{stdout}"));
    let obj = v.as_object().expect("fingerprint output is a JSON object");

    // `preserve_order` makes the emitted key order observable, so the whole
    // top-level shape is one assertion rather than four presence checks.
    let keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        ["id", "tier", "dedup_id", "fields"],
        "unexpected top-level shape; got:\n{stdout}"
    );
    assert_eq!(obj["id"], serde_json::json!("R2"));
    assert_eq!(obj["tier"], serde_json::json!("B"));

    let dedup_id = obj["dedup_id"]
        .as_str()
        .unwrap_or_else(|| panic!("dedup_id must be a string; got:\n{stdout}"));
    assert_eq!(
        dedup_id.len(),
        16,
        "tier-B digest is a 16-char hex string, got {dedup_id:?}"
    );
    assert!(
        dedup_id.chars().all(|c| c.is_ascii_hexdigit()),
        "tier-B digest must be hex, got {dedup_id:?}"
    );

    assert_eq!(
        obj["fields"],
        serde_json::json!({
            "file": "src/auth.rs",
            "summary": "token not refreshed",
            "severity": "high",
            "category": "correctness",
            "symbol": "refresh_token",
        }),
        "`fields` must echo the five fingerprinted values the row carries; got:\n{stdout}"
    );
}

// ---------------------------------------------------------------------------
// The capabilities `.commands` key describes every subcommand's flag surface
// (types, defaults, mutex groups) so downstream agents can introspect the CLI
// without parsing `--help`. `build_agent_context` walks the live
// `<Cli as CommandFactory>::command()` tree at runtime; these tests pin the
// user-facing shape: `--count` is bool on `items list`, the shape ArgGroup
// surfaces as a mutex_groups entry, and clap-derive flags like `--dry-run`
// show up automatically without per-flag wiring.
// ---------------------------------------------------------------------------

/// `tomlctl capabilities` emits a non-empty `commands` JSON object.
/// Pins the bare existence of the schema before any of the
/// per-flag assertions run — a regression that wiped `commands` would
/// fail here loudly rather than producing confusing per-flag failures.
#[test]
fn capabilities_emits_commands_key() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).unwrap_or_else(|e| {
        panic!("capabilities stdout must parse as JSON: {e}; stdout:\n{stdout}")
    });
    let commands = v
        .get("commands")
        .expect("capabilities output must carry a top-level `commands` key");
    let obj = commands
        .as_object()
        .expect("`commands` must be a JSON object");
    assert!(
        !obj.is_empty(),
        "`commands` must be a non-empty object — clap-reflection produced 0 subcommands; raw:\n{stdout}"
    );
}

/// `commands.items.subcommands.list.flags["--count"]` exists and has
/// `type == "bool"`. Pins the user-facing flag-schema shape on a
/// concrete representative flag (the `items list --count` boolean is one
/// of the oldest agent-facing surfaces in the binary). A clap reflection
/// regression that flipped this to "string" or "enum" would fail here.
#[test]
fn capabilities_commands_includes_items_list_with_count_flag() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));

    let count = v
        .get("commands")
        .and_then(|c| c.get("items"))
        .and_then(|i| i.get("subcommands"))
        .and_then(|s| s.get("list"))
        .and_then(|l| l.get("flags"))
        .and_then(|f| f.get("--count"))
        .expect("commands.items.subcommands.list.flags['--count'] must be present");
    assert_eq!(
        count.get("type").and_then(|t| t.as_str()),
        Some("bool"),
        "`--count` must be type=bool; got: {count}"
    );
}

/// `commands.items.subcommands.list.mutex_groups` is an array containing a
/// group set-equal to `[count, count_by, group_by, pluck,
/// count_distinct]` (the shape ArgGroup declared on `ItemsOp::List`). Set
/// equality (not order-equality) — clap doesn't promise a stable ordering
/// when emitting group members, and the const-supplemented `MUTEX_GROUPS`
/// fallback in `src/capabilities.rs` lists them in declaration order which
/// happens to match clap's ordering today, but pinning a specific order
/// would couple this test to an implementation detail.
#[test]
fn capabilities_commands_includes_mutex_groups_for_items_list() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));

    let groups = v
        .get("commands")
        .and_then(|c| c.get("items"))
        .and_then(|i| i.get("subcommands"))
        .and_then(|s| s.get("list"))
        .and_then(|l| l.get("mutex_groups"))
        .and_then(|m| m.as_array())
        .expect("commands.items.subcommands.list.mutex_groups must be an array");

    let expected: std::collections::BTreeSet<&str> =
        ["count", "count_by", "group_by", "pluck", "count_distinct"]
            .into_iter()
            .collect();
    let found = groups.iter().any(|g| {
        let names: std::collections::BTreeSet<&str> = g
            .as_array()
            .map(|arr| arr.iter().filter_map(|n| n.as_str()).collect())
            .unwrap_or_default();
        names == expected
    });
    assert!(
        found,
        "expected a mutex group with members {:?}; got groups: {:?}",
        expected, groups
    );
}

/// `commands.set.flags["--dry-run"]["type"]` is `"bool"`. The agent-context
/// builder picks `--dry-run` up via clap-reflection with no per-flag
/// allowlist; this pins that the reflection path covers it — a regression
/// that hid `--dry-run` from the `set` schema would fail here even though
/// `--help` still showed the flag.
#[test]
fn capabilities_commands_set_arm_includes_dry_run_flag() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));

    let dry_run = v
        .get("commands")
        .and_then(|c| c.get("set"))
        .and_then(|s| s.get("flags"))
        .and_then(|f| f.get("--dry-run"))
        .expect("commands.set.flags['--dry-run'] must be present");
    assert_eq!(
        dry_run.get("type").and_then(|t| t.as_str()),
        Some("bool"),
        "set --dry-run must be type=bool; got: {dry_run}"
    );
}

/// `tasks show` carries a hidden `--id` recovery alias; `capabilities` must
/// not advertise it, while the visible `--slug` flag stays listed.
#[test]
fn capabilities_omits_hidden_arguments() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));

    let flags = v
        .get("commands")
        .and_then(|c| c.get("tasks"))
        .and_then(|t| t.get("subcommands"))
        .and_then(|s| s.get("show"))
        .and_then(|s| s.get("flags"))
        .and_then(|f| f.as_object())
        .expect("commands.tasks.subcommands.show.flags must be an object");
    assert!(
        flags.contains_key("--slug"),
        "tasks show must list its visible `--slug` flag; got {flags:?}"
    );
    assert!(
        !flags.contains_key("--id"),
        "tasks show must not list the hidden `--id` alias; got {flags:?}"
    );
}

// ---------------------------------------------------------------------------
// README ↔ `capabilities` feature-vocabulary parity. The vocabulary is
// transcribed in three places besides `cli::FEATURES`: the sample
// `capabilities` stdout block in tomlctl/README.md, that file's "Feature
// meanings" table, and the `expected` array above. Only the array was gated,
// and it gates against the binary, so either README copy could drift with the
// suite green. Both parsers below assert a non-zero yield — a parse that
// silently matches nothing is a gate that passes while checking nothing.
// ---------------------------------------------------------------------------

fn readme_markdown() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("README.md must be readable at {}: {e}", path.display()))
}

/// Feature names transcribed in the sample `capabilities` stdout block: the
/// quoted entries of its `"features": [ ... ]` array.
fn features_in_readme_sample(markdown: &str) -> Vec<String> {
    const KEY: &str = "\"features\": [";
    let Some(open) = markdown.find(KEY) else {
        return Vec::new();
    };
    let body = &markdown[open + KEY.len()..];
    let Some(close) = body.find(']') else {
        return Vec::new();
    };
    body[..close]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// The version string transcribed in the sample `capabilities` stdout block:
/// the quoted value of its `"version": "..."` entry.
fn version_in_readme_sample(markdown: &str) -> String {
    const KEY: &str = "\"version\": \"";
    let Some(open) = markdown.find(KEY) else {
        return String::new();
    };
    let body = &markdown[open + KEY.len()..];
    body.split('"').next().unwrap_or("").to_string()
}

/// Feature names transcribed in the "Feature meanings" table: the backticked
/// first cell of every data row. The `|---|---|` separator has no backticks,
/// so it drops out without a special case.
fn features_in_readme_table(markdown: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut in_table = false;
    for line in markdown.lines() {
        if line.starts_with("| Feature ") && line.contains("| What it enables") {
            in_table = true;
            continue;
        }
        if !in_table {
            continue;
        }
        if !line.starts_with('|') {
            break;
        }
        let cell = line.split('|').nth(1).unwrap_or("").trim();
        if let Some(name) = cell.strip_prefix('`').and_then(|c| c.strip_suffix('`')) {
            names.push(name.to_string());
        }
    }
    names
}

fn reject_vacuous(names: Vec<String>, source: &str) -> Vec<String> {
    assert!(
        !names.is_empty(),
        "{source} yielded 0 feature names — the parse matched nothing, so the parity assertion it feeds would be vacuous"
    );
    names
}

/// Both README transcriptions of the feature vocabulary agree with the set the
/// binary advertises. Without this the sample-output block and the table can
/// each drift silently: only `capabilities_features_contains_every_plan_feature`
/// is gated, and it reads the binary, never the README.
#[test]
fn readme_feature_transcriptions_match_capabilities_features() {
    let out = Command::cargo_bin("tomlctl")
        .unwrap()
        .arg("capabilities")
        .write_stdin("")
        .assert()
        .success();
    let stdout = String::from_utf8_lossy(&out.get_output().stdout).to_string();
    let v: serde_json::Value = serde_json::from_str(stdout.trim())
        .unwrap_or_else(|e| panic!("capabilities stdout must parse as JSON: {e}"));
    let advertised: std::collections::BTreeSet<String> = v
        .get("features")
        .and_then(|f| f.as_array())
        .expect("`features` must be a JSON array")
        .iter()
        .filter_map(|e| e.as_str())
        .map(str::to_string)
        .collect();
    assert!(
        !advertised.is_empty(),
        "`tomlctl capabilities` advertised 0 features; stdout:\n{stdout}"
    );

    let markdown = readme_markdown();
    let sample = "the README `capabilities` sample-output block";
    let table = "the README \"Feature meanings\" table";
    for (source, names) in [
        (
            sample,
            reject_vacuous(features_in_readme_sample(&markdown), sample),
        ),
        (
            table,
            reject_vacuous(features_in_readme_table(&markdown), table),
        ),
    ] {
        let transcribed: std::collections::BTreeSet<String> = names.iter().cloned().collect();
        assert_eq!(
            transcribed.len(),
            names.len(),
            "{source} lists a feature name more than once: {names:?}"
        );
        let missing: Vec<&String> = advertised.difference(&transcribed).collect();
        let unadvertised: Vec<&String> = transcribed.difference(&advertised).collect();
        assert!(
            missing.is_empty() && unadvertised.is_empty(),
            "{source} has drifted from `tomlctl capabilities` .features — \
             advertised but missing from the README: {missing:?}; \
             in the README but not advertised: {unadvertised:?}"
        );
    }
}

/// The README sample block's `version` tracks Cargo.toml directly, so a semver
/// bump that forgets the README fails here rather than shipping a stale sample.
#[test]
fn readme_sample_version_matches_cargo_toml() {
    let expected = env!("CARGO_PKG_VERSION");
    let transcribed = version_in_readme_sample(&readme_markdown());
    assert!(
        !transcribed.is_empty(),
        "the README `capabilities` sample-output block yielded no `version` string — the parse matched nothing"
    );
    assert_eq!(
        transcribed, expected,
        "the README `capabilities` sample-output block says version `{transcribed}` but Cargo.toml says `{expected}`"
    );
}

#[test]
#[should_panic(expected = "yielded 0 feature names")]
fn readme_sample_parse_yielding_nothing_is_rejected_as_vacuous() {
    let markdown = "# tomlctl\n\nA README carrying no `capabilities` sample block.\n";
    reject_vacuous(
        features_in_readme_sample(markdown),
        "the README `capabilities` sample-output block",
    );
}

#[test]
#[should_panic(expected = "yielded 0 feature names")]
fn readme_table_parse_yielding_nothing_is_rejected_as_vacuous() {
    let markdown = "| Flag | What it does |\n|---|---|\n| `--raw` | bare scalar |\n";
    reject_vacuous(
        features_in_readme_table(markdown),
        "the README \"Feature meanings\" table",
    );
}
