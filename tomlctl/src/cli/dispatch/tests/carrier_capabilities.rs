//! The capability names in the `flow-preflight` skill's table: each engine
//! hands its row to `tomlctl capabilities --require`, so every name must be
//! one the verb reports.

use std::path::Path;

use crate::cli::{FEATURES, SUBCOMMANDS};

/// One table row. A dash in either of the last two cells reads as `None`.
struct Row<'a> {
    engine: &'a str,
    checks: Vec<&'a str>,
    names_of: Option<&'a str>,
    own: Option<&'a str>,
}

/// The inside of a cell that is exactly one closed code span.
fn code_span(cell: &str) -> Option<&str> {
    cell.strip_prefix('`')?
        .strip_suffix('`')
        .filter(|inner| !inner.contains('`'))
}

/// Every table row, a row being a line whose first cell opens with a code
/// span. A cell that cannot be read fails the test instead of being dropped.
fn table_rows(text: &str) -> Vec<Row<'_>> {
    text.lines()
        .filter(|line| line.starts_with("| `"))
        .map(|line| {
            let cells: Vec<&str> = line[1..]
                .trim_end()
                .trim_end_matches('|')
                .split('|')
                .map(str::trim)
                .collect();
            let [engine, checks, names_of, own] = cells[..] else {
                panic!("table row does not have four cells: {line}");
            };
            let optional = |cell| match cell {
                "—" => None,
                _ => Some(
                    code_span(cell)
                        .unwrap_or_else(|| panic!("cell is not a dash or one code span: {line}")),
                ),
            };
            Row {
                engine: code_span(engine)
                    .unwrap_or_else(|| panic!("engine cell is not one code span: {line}")),
                checks: checks.split(',').map(str::trim).collect(),
                names_of: optional(names_of),
                own: optional(own),
            }
        })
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

    let rows = table_rows(&text);
    let row = |engine: &str| rows.iter().find(|row| row.engine == engine);
    for (engine, other) in [
        ("apply", "implement"),
        ("optimise", "review"),
        ("review-plan", "review"),
    ] {
        assert_eq!(
            row(engine).and_then(|row| row.names_of),
            Some(other),
            "the `{engine}` row must require the names of `{other}`"
        );
    }
    let checks = |engine: &str| {
        &row(engine)
            .unwrap_or_else(|| panic!("no `{engine}` row in the flow-preflight table"))
            .checks
    };
    let applied = checks("apply");
    let missing: Vec<&str> = checks("implement")
        .iter()
        .copied()
        .filter(|check| !applied.contains(check))
        .collect();
    assert!(
        missing.is_empty(),
        "the `apply` row lacks checks the `implement` row runs: {missing:?}"
    );
    for other in rows.iter().filter_map(|row| row.names_of) {
        assert!(
            row(other).is_some_and(|row| row.own.is_some()),
            "`{other}` is named under Names of but has no row with names of its own"
        );
    }

    let names: Vec<&str> = rows
        .iter()
        .filter_map(|row| row.own)
        .flat_map(|names| names.split(','))
        .map(str::trim)
        .collect();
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
