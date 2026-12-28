//! `backlog seen` — record a repeat of an item the caller has read and judged
//! to be the same problem, whatever words it was met under.
//!
//! The count, the date and the lists move as `add` moves them on a duplicate,
//! and the wording is learned as `edit` learns a correction, so both rules
//! live with those verbs. Status, summary and area are left alone: a repeat
//! of a decided item is a fact about it, not a new decision.

use anyhow::{Context, Result};
use serde_json::{Map as JsonMap, Value as JsonValue, json};
use toml::Value as TomlValue;

use super::add::{Sighting, bump_row, field_advisory};
use super::edit::{LIVE_ROWS_ONLY, know_wording};
use super::schema::{
    self, ARRAY_BACKLOG, FIELD_AREA, FIELD_EVIDENCE, FIELD_ID, FIELD_SUMMARY, FIELD_TAGS,
};
use crate::cli::WriteIntegrityArgs;
use crate::convert::item_str;
use crate::errors::{ErrorKind, tagged_arg_err};
use crate::io::{advise, items_array, read_ndjson_source, relativise, repo_or_cwd_root};
use crate::items::{check_row_keys, parse_ndjson_batch, row_err, row_string, row_strings};
use crate::output::{Rows, print_rows_compact};

const ROW_KEYS: [&str; 5] = [
    FIELD_ID,
    FIELD_SUMMARY,
    FIELD_AREA,
    FIELD_EVIDENCE,
    FIELD_TAGS,
];

/// The words a repeat was met under. Without an `area` they are read in the
/// item's own.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Wording {
    summary: String,
    area: Option<String>,
}

impl Wording {
    /// An `area` alone is refused, since it says nothing that could be found
    /// again.
    fn given(
        summary: Option<String>,
        area: Option<String>,
    ) -> std::result::Result<Option<Self>, &'static str> {
        match (summary, area) {
            (Some(summary), _) if summary.trim().is_empty() => Err("`summary` is blank"),
            (Some(summary), area) => Ok(Some(Self { summary, area })),
            (None, Some(_)) => Err("`area` needs the `summary` the problem was met under"),
            (None, None) => Ok(None),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Repeat {
    id: String,
    wording: Option<Wording>,
    evidence: Vec<String>,
    tags: Vec<String>,
    /// The batch line it came from, which a refusal names.
    line: Option<usize>,
}

impl Repeat {
    /// The wording is not scanned: only its digest is stored.
    fn advisories(&self) -> impl Iterator<Item = String> {
        [(FIELD_EVIDENCE, &self.evidence), (FIELD_TAGS, &self.tags)]
            .into_iter()
            .flat_map(|(field, values)| values.iter().map(move |value| (field, value)))
            .filter_map(|(field, value)| field_advisory(field, value))
            .map(|line| format!("{}: {line}", self.id))
    }
}

/// Record one repeat and return the item's new `seen_count`. A refusal can
/// leave `doc` partly changed across a batch, so the caller persists only on
/// success.
fn record(doc: &mut TomlValue, repeat: &Repeat, stamp: toml::value::Datetime) -> Result<i64> {
    let index = schema::live_index(doc, &repeat.id, LIVE_ROWS_ONLY)?;
    if let Some(wording) = &repeat.wording {
        let area = match &wording.area {
            Some(area) => area.clone(),
            None => item_str(&items_array(doc, ARRAY_BACKLOG)[index], FIELD_AREA).to_string(),
        };
        know_wording(doc, index, &repeat.id, &area, &wording.summary)?;
    }
    bump_row(
        doc,
        index,
        &Sighting {
            stamp,
            tags: &repeat.tags,
            evidence: &repeat.evidence,
            related: &[],
        },
    )
}

fn run(repeats: &[Repeat], integrity: &WriteIntegrityArgs) -> Result<()> {
    let path = schema::backlog_path()?;
    let today = crate::time::today_toml_date()?;
    let stamp = crate::time::now_toml_datetime()?;
    let advisories: Vec<String> = repeats.iter().flat_map(Repeat::advisories).collect();
    for advisory in &advisories {
        advise!("tomlctl: {advisory}");
    }
    let mut rows: Vec<JsonValue> = Vec::with_capacity(repeats.len());
    let write = schema::mutate_store(&path, integrity, |doc| {
        for repeat in repeats {
            let recorded = record(doc, repeat, stamp);
            let seen_count = match repeat.line {
                Some(line) => recorded.with_context(|| format!("line {line}"))?,
                None => recorded?,
            };
            rows.push(json!({"id": repeat.id, "seen_count": seen_count}));
        }
        schema::stamp_root(doc, today)?;
        Ok(true)
    })?;

    let mut out = json!({
        "ok": true,
        "path": relativise(&repo_or_cwd_root()?, &path),
        "rows": rows,
        "advisories": advisories,
    });
    write.report_into(&mut out);
    print_rows_compact(&out, Rows::Field("rows"))
}

fn said(mut values: Vec<String>) -> Vec<String> {
    values.retain(|value| !value.trim().is_empty());
    values
}

/// The flag form: one id and what its repeat adds.
pub(crate) fn dispatch(
    id: Option<String>,
    summary: Option<String>,
    area: Option<String>,
    evidence: Vec<String>,
    tags: Vec<String>,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let refused = |arg, msg| tagged_arg_err(ErrorKind::Validation, arg, msg);
    let id = id.ok_or_else(|| refused("id", "`backlog seen` needs an id"))?;
    let wording = Wording::given(summary, area).map_err(|msg| refused("summary", msg))?;
    run(
        &[Repeat {
            id,
            wording,
            evidence: said(evidence),
            tags: said(tags),
            line: None,
        }],
        &integrity,
    )
}

/// `backlog seen --ndjson`: every row is checked before the store is locked,
/// and all of them are recorded in one write, or none. One id may be named
/// more than once, each line being its own repeat.
pub(crate) fn dispatch_batch(src: &str, integrity: WriteIntegrityArgs) -> Result<()> {
    let repeats = parse_ndjson_batch(&read_ndjson_source(src)?)?
        .iter()
        .map(|(line, row)| parse_row(*line, row))
        .collect::<Result<Vec<_>>>()?;
    run(&repeats, &integrity)
}

fn parse_row(line: usize, row: &JsonMap<String, JsonValue>) -> Result<Repeat> {
    check_row_keys(line, row, &ROW_KEYS)?;
    let text = |key: &str| row_string(line, key, row.get(key));
    let list = |key: &str| {
        row_strings(line, key, row.get(key)).map(|values| said(values.unwrap_or_default()))
    };
    let id = text(FIELD_ID)?
        .filter(|id| !id.trim().is_empty())
        .ok_or_else(|| row_err(line, "needs a non-empty string `id`"))?;
    Ok(Repeat {
        id,
        wording: Wording::given(text(FIELD_SUMMARY)?, text(FIELD_AREA)?)
            .map_err(|msg| row_err(line, msg))?,
        evidence: list(FIELD_EVIDENCE)?,
        tags: list(FIELD_TAGS)?,
        line: Some(line),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_with_two_stray_keys_is_refused_naming_both() {
        let row = json!({"id": "B-1", "stray": 1, "extra": 2});
        let err = parse_row(3, row.as_object().unwrap()).unwrap_err();
        assert_eq!(
            err.to_string(),
            "line 3: unknown keys `stray`, `extra` — expected one of id, summary, area, evidence, \
             tags"
        );
    }
}
