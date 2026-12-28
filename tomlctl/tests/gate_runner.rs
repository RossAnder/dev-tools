//! `gate extract` and `gate rerun`. Each `extract/<name>.out` and `.ids`
//! beside the fixture logs is what the `verification` agent's shell
//! extractor printed and wrote for that log under `LC_ALL=C`, so the verb is
//! held to it byte for byte. Logs and goldens are read with carriage returns
//! dropped, so a checkout that converts line endings compares the same.

use std::fs;
use std::path::{Path, PathBuf};

use crate::common::cli;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gate_runner")
}

/// Each golden's stem and the log it was made from.
const LOGS: &[(&str, &str)] = &[
    ("cargo-libtest", "cargo/libtest.log"),
    ("cargo-nextest", "cargo/nextest.log"),
    ("dotnet-mtp", "dotnet/mtp.log"),
    ("dotnet-vstest", "dotnet/vstest.log"),
    ("js-bun", "js/bun.log"),
    ("js-jest", "js/jest.log"),
    ("js-vitest", "js/vitest.log"),
    ("python-pytest", "python/pytest.log"),
    ("python-rerun", "python/rerun.log"),
    ("generic", "extract/generic.log"),
    ("many", "extract/many.log"),
];

fn lf(bytes: Vec<u8>) -> Vec<u8> {
    bytes.into_iter().filter(|b| *b != b'\r').collect()
}

fn read_lf(path: &Path) -> Vec<u8> {
    lf(fs::read(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display())))
}

/// Runs `gate extract` over a copy of `log` in `dir`, giving its stdout and
/// the copy's path.
fn extract(dir: &Path, log: &[u8], extra: &[&str]) -> (Vec<u8>, PathBuf) {
    let copy = dir.join("c1.log");
    fs::write(&copy, log).unwrap();
    let out = cli(dir)
        .args(["gate", "extract", "--log"])
        .arg(&copy)
        .args(extra)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "gate extract failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    (out.stdout, copy)
}

fn sibling(log: &Path, suffix: &str) -> PathBuf {
    let mut name = log.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn extract_prints_the_shell_extractors_lines_for_each_fixture_log() {
    let root = fixtures();
    for (stem, log) in LOGS {
        let dir = tempfile::tempdir().unwrap();
        let (stdout, copy) = extract(dir.path(), &read_lf(&root.join(log)), &[]);
        let want = read_lf(&root.join(format!("extract/{stem}.out")));
        assert_eq!(text(&stdout), text(&want), "{stem}: printed lines");
        let ids = read_lf(&root.join(format!("extract/{stem}.ids")));
        assert_eq!(
            text(&fs::read(sibling(&copy, ".ids")).unwrap()),
            text(&ids),
            "{stem}: ids file"
        );
    }
}

#[test]
fn extract_writes_the_passed_ids_in_byte_order() {
    let dir = tempfile::tempdir().unwrap();
    let log = read_lf(&fixtures().join("cargo/libtest.log"));
    let (_, copy) = extract(dir.path(), &log, &[]);
    assert_eq!(
        text(&fs::read(sibling(&copy, ".passed")).unwrap()),
        "gate::runner::rerun::tests::a_filled_template\n\
         plan_check::a_checked_plan\nplan_check::another_checked_plan\n"
    );
}

#[test]
fn extract_reads_a_missing_log_as_empty_and_creates_it() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("absent.log");
    let out = cli(dir.path())
        .args(["gate", "extract", "--log"])
        .arg(&log)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        text(&out.stdout),
        "SUMMARY: none\nPASSED_ANY: no\nFAILED_COUNT: 0\nFAILED_IDS: \n\
         FLAKY_MARKERS: 0\n--- tail ---\n"
    );
    assert_eq!(fs::read(&log).unwrap(), b"");
    assert_eq!(fs::read(sibling(&log, ".ids")).unwrap(), b"");
    assert_eq!(fs::read(sibling(&log, ".passed")).unwrap(), b"");
}

#[test]
fn extract_with_a_runner_reads_only_that_runners_format() {
    let dir = tempfile::tempdir().unwrap();
    let log = read_lf(&fixtures().join("extract/generic.log"));
    let (stdout, _) = extract(dir.path(), &log, &["--runner", "nextest"]);
    let stdout = text(&stdout);
    assert!(stdout.starts_with("SUMMARY: none\nPASSED_ANY: no\nFAILED_COUNT: 0\n"));
}

fn rerun(dir: &Path, template: &str, ids: &str) -> std::process::Output {
    let file = dir.join("c1.log.ids");
    fs::write(&file, ids).unwrap();
    cli(dir)
        .args(["gate", "rerun", "--form", template, "--ids-file"])
        .arg(&file)
        .output()
        .unwrap()
}

#[test]
fn rerun_prints_the_template_filled_with_the_ids() {
    let dir = tempfile::tempdir().unwrap();
    let out = rerun(
        dir.path(),
        "cargo nextest run -E {ids_regex} -- {ids}",
        "a::b\r\n\nc > d.e\n",
    );
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(
        text(&out.stdout),
        "cargo nextest run -E 'a::b|c d\\.e' -- 'a::b' 'c > d.e'\n"
    );
}

#[test]
fn rerun_skips_a_line_of_spaces() {
    let dir = tempfile::tempdir().unwrap();
    let out = rerun(dir.path(), "cargo test {ids}", "a::b\n   \nc::d\n");
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), "cargo test 'a::b' 'c::d'\n");
}

#[test]
fn rerun_exits_1_when_the_ids_cannot_fill_the_template() {
    let dir = tempfile::tempdir().unwrap();
    for ids in ["", "\n", "a\nit's\n"] {
        let out = rerun(dir.path(), "cargo test {ids}", ids);
        assert_eq!(out.status.code(), Some(1), "ids {ids:?}");
        assert!(out.stdout.is_empty(), "ids {ids:?}");
    }
}
