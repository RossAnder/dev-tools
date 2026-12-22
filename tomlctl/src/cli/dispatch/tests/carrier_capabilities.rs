//! The capability names in the `flow-preflight` skill's table: each engine
//! hands its row to `tomlctl capabilities --require`, so every name must be
//! one the verb reports.

use std::path::Path;

use crate::cli::{FEATURES, SUBCOMMANDS};

/// The names in the last cell of each table row, a row being a line whose
/// first cell opens with a code span. A dash cell holds none.
fn table_names(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| line.starts_with("| `"))
        .filter_map(|line| line.trim_end().trim_end_matches('|').rsplit('|').next())
        .filter_map(|cell| cell.trim().strip_prefix('`')?.strip_suffix('`'))
        .flat_map(|names| names.split(','))
        .map(str::trim)
        .collect()
}

#[test]
fn preflight_table_names_are_reported() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root");
    if !repo_root.join("claude").exists() {
        eprintln!("carrier_capabilities: claude/ dir not found, skipping");
        return;
    }
    let path = repo_root.join("claude/skills/flow-preflight/SKILL.md");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));

    let names = table_names(&text);
    assert!(
        !names.is_empty(),
        "no capability names found in the flow-preflight table"
    );
    let unknown: Vec<&str> = names
        .into_iter()
        .filter(|name| !FEATURES.contains(name) && !SUBCOMMANDS.contains(name))
        .collect();
    assert!(
        unknown.is_empty(),
        "capability names the verb does not report: {unknown:?}"
    );
}
