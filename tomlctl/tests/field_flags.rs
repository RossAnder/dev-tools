//! `--set`, `--set-json` and `--set-file` on `review run update`: a dotted key
//! nests, a value read from a file survives the TOML round trip byte for
//! byte, and a key given twice or no flag at all is refused before any write.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};

use crate::common;
use common::{cli, parse_json_error_envelope, sandbox};

const STORE: &str = "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review\"\n\
                     family = \"code\"\ndepth = \"quick\"\nstarted = \"2026-10-12T10:00:00Z\"\n\
                     base = \"abc\"\nscope = [\"src/**\"]\nagents = 2\n";

fn seed_store(root: &Path) -> PathBuf {
    let store = common::scope_review_store_path(root, "t");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    std::fs::write(&store, STORE).unwrap();
    store
}

fn update(root: &Path, flags: &[&str]) -> assert_cmd::assert::Assert {
    cli(root)
        .args([
            "--error-format",
            "json",
            "review",
            "run",
            "update",
            "U1",
            "--scope",
            "t",
        ])
        .args(flags)
        .assert()
}

fn run_row(store: &Path) -> toml::Value {
    let doc: toml::Value = toml::from_str(&std::fs::read_to_string(store).unwrap()).unwrap();
    doc["runs"][0].clone()
}

fn validation_message(assert: assert_cmd::assert::Assert) -> String {
    let out = assert.failure().code(1);
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    let err: Value = parse_json_error_envelope(&stderr);
    assert_eq!(err["kind"], json!("validation"), "{err}");
    err["message"].as_str().unwrap_or_default().to_string()
}

#[test]
fn set_file_prose_round_trips_byte_identical() {
    let (_tmp, root) = sandbox();
    let store = seed_store(&root);
    let prose = "He said \"don't\" -- path C:\\Users\\x\\y.rs\nsecond line with ''' and \"\"\"\n\n\tindented \\n literal";
    let prose_path = root.join("prose.txt");
    std::fs::write(&prose_path, prose).unwrap();

    update(
        &root,
        &[
            "--set-file",
            &format!("baselines.lint={}", prose_path.display()),
        ],
    )
    .success();

    assert_eq!(run_row(&store)["baselines"]["lint"].as_str(), Some(prose));
}

#[test]
fn set_changes_only_the_named_field() {
    let (_tmp, root) = sandbox();
    let store = seed_store(&root);

    update(&root, &["--set", "baselines.fmt=logs/fmt.txt"]).success();

    let run = run_row(&store);
    assert_eq!(run["baselines"]["fmt"].as_str(), Some("logs/fmt.txt"));
    assert_eq!(run["agents"].as_integer(), Some(2));
    assert_eq!(run["depth"].as_str(), Some("quick"));
}

#[test]
fn a_key_given_twice_is_a_validation_error() {
    let (_tmp, root) = sandbox();
    let store = seed_store(&root);
    let before = std::fs::read(&store).unwrap();

    validation_message(update(
        &root,
        &["--set", "agents=3", "--set-json", "agents=4"],
    ));
    assert_eq!(std::fs::read(&store).unwrap(), before);
}

#[test]
fn set_json_reads_an_at_path_file() {
    let (_tmp, root) = sandbox();
    let store = seed_store(&root);
    let waivers_json = root.join("waivers.json");
    std::fs::write(
        &waivers_json,
        "\u{feff}[{\"concern\":\"ripple\",\"reason\":\"no callers\"}]\r\n",
    )
    .unwrap();

    update(
        &root,
        &[
            "--set-json",
            &format!("waivers=@{}", waivers_json.display()),
        ],
    )
    .success();
    let waiver = &run_row(&store)["waivers"][0];
    assert_eq!(waiver["concern"].as_str(), Some("ripple"), "{waiver}");
    assert_eq!(waiver["reason"].as_str(), Some("no callers"), "{waiver}");

    let before = std::fs::read(&store).unwrap();
    let bad = root.join("bad.json");
    std::fs::write(&bad, "[1,").unwrap();
    for (value, expect) in [
        (
            "agents=@".to_string(),
            "`--set-json agents=…` is not valid JSON:".to_string(),
        ),
        (
            format!("agents=@{}", bad.display()),
            format!(
                "`--set-json agents=…` is not valid JSON in `{}`",
                bad.display()
            ),
        ),
    ] {
        let message = validation_message(update(&root, &["--set-json", &value]));
        assert!(message.contains(&expect), "{value}: {message}");
    }
    assert_eq!(std::fs::read(&store).unwrap(), before);
}

#[test]
fn update_without_a_field_flag_is_refused() {
    let (_tmp, root) = sandbox();
    let store = seed_store(&root);
    let before = std::fs::read(&store).unwrap();

    let message = validation_message(update(&root, &[]));
    assert!(message.contains("nothing to update"), "{message}");
    assert_eq!(std::fs::read(&store).unwrap(), before);
}
