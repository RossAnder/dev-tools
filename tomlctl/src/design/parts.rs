//! The "Choosing a part" table of a design document, one row per job a shared
//! part does, and the `Internal:` line naming the parts no screen should pick.

use std::sync::LazyLock;

use regex::Regex;

use super::literal;
use super::passages::{key, visible};

pub(crate) const TITLE: &str = "Choosing a part";

const COLUMNS: [&str; 4] = ["job", "part", "not for", "use instead"];

static NAMED: LazyLock<Regex> = LazyLock::new(|| literal("`([^`]+)`"));
static RULE: LazyLock<Regex> = LazyLock::new(|| literal("^:?-+:?$"));

pub(crate) struct PartTable {
    pub(crate) rows: Vec<PartRow>,
    /// File stems, as in a row's `parts`.
    pub(crate) internal: Vec<String>,
}

pub(crate) struct PartRow {
    pub(crate) job: String,
    /// The file stems in the `Part` cell, empty when it holds none in backticks.
    pub(crate) parts: Vec<String>,
    pub(crate) not_for: String,
    pub(crate) use_instead: String,
}

/// Why the passages headed [`TITLE`] give no table to choose from.
pub(crate) enum NoTable {
    /// No passage has the heading.
    Unwritten,
    /// This many have it.
    Several(usize),
    /// The one that has it holds no table with the four columns.
    Tableless,
}

impl PartTable {
    /// The table in `headed`, the text of each passage headed [`TITLE`].
    pub(crate) fn only(headed: &[impl AsRef<str>]) -> Result<Self, NoTable> {
        match headed {
            [] => Err(NoTable::Unwritten),
            [one] => Self::read(one.as_ref()).ok_or(NoTable::Tableless),
            several => Err(NoTable::Several(several.len())),
        }
    }

    /// Reads the text of the passage, `None` when it holds no table with the
    /// four columns.
    fn read(text: &str) -> Option<Self> {
        let lines: Vec<&str> = text.lines().collect();
        let shown = visible(&lines);
        let lines: Vec<&str> = shown
            .iter()
            .map(|line| line.as_deref().unwrap_or_default().trim())
            .collect();
        let (top, columns) = lines.windows(2).enumerate().find_map(|(at, pair)| {
            let rule = cells(pair[1]);
            let ruled = !rule.is_empty() && rule.iter().all(|cell| RULE.is_match(cell));
            let columns = columns(&cells(pair[0]))?;
            ruled.then_some((at, columns))
        })?;
        let [job, part, not_for, use_instead] = columns;
        let rows = lines[top + 2..]
            .iter()
            .map(|line| cells(line))
            .take_while(|cells| !cells.is_empty())
            .map(|cells| {
                let cell = |at: usize| cells.get(at).map_or("", String::as_str);
                PartRow {
                    job: cell(job).to_string(),
                    parts: named(cell(part)),
                    not_for: cell(not_for).to_string(),
                    use_instead: cell(use_instead).to_string(),
                }
            })
            .collect();
        let internal = lines
            .iter()
            .position(|line| key(line).starts_with("internal:"))
            .map(|at| {
                let wrapped: Vec<&str> = lines[at..]
                    .iter()
                    .copied()
                    .take_while(|line| !line.is_empty())
                    .collect();
                named(&wrapped.join(" "))
            })
            .unwrap_or_default();
        Some(Self { rows, internal })
    }
}

/// Where each of [`COLUMNS`] stands in the header.
fn columns(header: &[String]) -> Option<[usize; 4]> {
    let header: Vec<String> = header.iter().map(|cell| key(cell)).collect();
    let mut at = [0; 4];
    for (slot, column) in at.iter_mut().zip(COLUMNS) {
        *slot = header.iter().position(|cell| cell == column)?;
    }
    Some(at)
}

/// The cells of a table line, none for a line without a `|`. An escaped `\|` is
/// part of its cell.
fn cells(line: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut escaped = false;
    for c in line.chars() {
        if c == '|' && !escaped {
            cells.push(String::new());
        } else if let Some(cell) = cells.last_mut() {
            if c == '|' {
                cell.pop();
            }
            cell.push(c);
        }
        escaped = c == '\\' && !escaped;
    }
    if cells.len() == 1 {
        return Vec::new();
    }
    if line.starts_with('|') {
        cells.remove(0);
    }
    if cells.len() > 1 && cells.last().is_some_and(|cell| cell.trim().is_empty()) {
        cells.pop();
    }
    cells.iter().map(|cell| cell.trim().to_string()).collect()
}

fn named(text: &str) -> Vec<String> {
    NAMED
        .captures_iter(text)
        .map(|name| name[1].trim().to_string())
        .collect()
}
