//! The `tomlctl capabilities --require` lists in the `/implement-v2` and
//! `/apply-v2` carriers: apply-v2 hands its milestones to the implement-v2
//! engine, so its list must hold every name implement-v2's does, and every
//! name in either list must be one the verb reports.

use std::collections::BTreeSet;
use std::path::Path;

use crate::cli::{FEATURES, SUBCOMMANDS};

/// The names after `tomlctl capabilities --require ` up to the closing backtick.
fn required_names(text: &str) -> BTreeSet<String> {
    let marker = "tomlctl capabilities --require ";
    let start = text
        .find(marker)
        .unwrap_or_else(|| panic!("no `{marker}` in the carrier"))
        + marker.len();
    let end = text[start..]
        .find('`')
        .unwrap_or_else(|| panic!("unterminated `--require` list"));
    text[start..start + end]
        .split(',')
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

#[test]
fn carrier_capability_lists_agree_and_are_reported() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root");
    let read = |rel: &str| {
        std::fs::read_to_string(repo_root.join(rel))
            .unwrap_or_else(|e| panic!("cannot read {rel}: {e}"))
    };
    if !repo_root.join("claude").exists() {
        eprintln!("carrier_capabilities: claude/ dir not found, skipping");
        return;
    }
    let implement = required_names(&read("claude/commands/implement-v2.md"));
    let apply = required_names(&read("claude/commands/apply-v2.md"));

    let not_in_apply: Vec<&String> = implement.difference(&apply).collect();
    assert!(
        not_in_apply.is_empty(),
        "apply-v2's capability list lacks names implement-v2 requires: {not_in_apply:?}"
    );

    let unknown: Vec<&String> = implement
        .union(&apply)
        .filter(|name| !FEATURES.contains(&name.as_str()) && !SUBCOMMANDS.contains(&name.as_str()))
        .collect();
    assert!(
        unknown.is_empty(),
        "capability names the verb does not report: {unknown:?}"
    );
}
