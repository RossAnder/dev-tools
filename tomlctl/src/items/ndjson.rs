//! NDJSON batch parsing for the `--ndjson` / `--ops` flags, and the per-row
//! field readers whose refusals name the source line.

use anyhow::{Context, Result};
use serde_json::Value as JsonValue;

use crate::convert::json_type_name;
use crate::errors::{ErrorKind, TaggedError, tagged_arg_err, tagged_err};

/// Parse NDJSON input (one JSON value per line) into a `Vec<JsonValue>`. Blank
/// lines (after trimming) are skipped but counted in the 1-indexed line number
/// used in error messages, so `line N` here matches the source line the caller
/// typed.
///
/// The function is all-or-nothing: on the first malformed line it returns
/// `Err`, so the caller may rely on receiving either a fully parsed batch or
/// no rows at all. No side effects.
pub(crate) fn parse_ndjson(s: &str) -> Result<Vec<JsonValue>> {
    parse_ndjson_lines(
        s,
        r#"expected one JSON object per line; e.g. {"id":"R1","status":"open"}"#,
    )
}

/// Appended to NDJSON syntax errors so prose-heavy rows have a way out of JSON escaping.
const NDJSON_TOML_HINT: &str = "Hint: for prose-heavy rows, write a TOML record file ([[record]] tables with ''' strings) and pass its .toml path to the same flag";

fn parse_ndjson_lines(s: &str, expected: &str) -> Result<Vec<JsonValue>> {
    // Pre-size by newline count so the common case (one JSON row per
    // line, no blanks) fills the Vec without any reallocation. Blank lines
    // over-shoot by at most a handful, and a trailing-newline-absent final
    // row under-shoots by one — both are cheap compared with the geometric
    // regrowth cost of starting at capacity 0 on an N-row batch. The SIMD
    // newline scan in `memchr`-backed iterators runs in nanoseconds for the
    // payload sizes tomlctl sees (agent-generated NDJSON, typically <1 MB).
    let mut rows = Vec::with_capacity(s.as_bytes().iter().filter(|&&b| b == b'\n').count());
    for (n, line) in numbered_lines(s) {
        let v: JsonValue = serde_json::from_str(line)
            .with_context(|| format!("line {n} ({expected}). {NDJSON_TOML_HINT}"))?;
        rows.push(v);
    }
    Ok(rows)
}

/// The non-blank lines of an NDJSON source with their 1-based line numbers.
/// Blank lines are skipped but still counted, so `line N` in an error is the
/// line the caller wrote.
fn numbered_lines(s: &str) -> impl Iterator<Item = (usize, &str)> {
    s.lines()
        .enumerate()
        .map(|(idx, line)| (idx + 1, line))
        .filter(|(_, line)| !line.trim().is_empty())
}

/// Parse NDJSON whose every non-blank line is a JSON object, each paired with
/// its 1-based source line. The first invalid or non-object line is refused
/// with a `line N: ` validation error; an empty source yields no rows, which
/// the caller judges.
pub(crate) fn parse_ndjson_objects(
    s: &str,
) -> Result<Vec<(usize, serde_json::Map<String, JsonValue>)>> {
    numbered_lines(s)
        .map(|(n, line)| match serde_json::from_str::<JsonValue>(line) {
            Ok(JsonValue::Object(map)) => Ok((n, map)),
            Ok(other) => Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!(
                    "line {n}: expected one JSON object per line; got JSON {}",
                    crate::convert::json_type_name(&other)
                ),
            )),
            Err(e) => Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!("line {n}: expected one JSON object per line: {e}. {NDJSON_TOML_HINT}"),
            )),
        })
        .collect()
}

/// Clap id of the `--ndjson` flag, which every batch-row refusal carries as
/// its `arg` so `--error-format json` can tell it from a flag refusal.
const NDJSON_ARG: &str = "ndjson";

/// [`parse_ndjson_objects`] for a batch verb: a source naming no rows is
/// refused rather than written as an empty batch.
pub(crate) fn parse_ndjson_batch(
    s: &str,
) -> Result<Vec<(usize, serde_json::Map<String, JsonValue>)>> {
    let rows = parse_ndjson_objects(s)?;
    if rows.is_empty() {
        return Err(batch_err(
            "the --ndjson batch names no rows; give one JSON object per line",
        ));
    }
    Ok(rows)
}

/// A refusal of the `--ndjson` batch as a whole, such as one whose every row
/// was refused, carrying the same `arg` as a row refusal.
pub(crate) fn batch_err(msg: impl Into<String>) -> anyhow::Error {
    tagged_arg_err(ErrorKind::Validation, NDJSON_ARG, msg)
}

/// A refusal of the `--ndjson` row on source line `line`.
pub(crate) fn row_err(line: usize, msg: impl std::fmt::Display) -> anyhow::Error {
    tagged_arg_err(
        ErrorKind::Validation,
        NDJSON_ARG,
        format!("line {line}: {msg}"),
    )
}

/// [`row_err`] for a refusal raised by validation the batch row shares with a
/// single-entry verb. The text reads as `err` under a `line N` context would,
/// and the refusal keeps `err`'s kind and file; an untagged `err` stays kind
/// `other`.
pub(crate) fn row_context(line: usize, err: anyhow::Error) -> anyhow::Error {
    let (kind, file) = err
        .downcast_ref::<TaggedError>()
        .map_or((ErrorKind::Other, None), |tagged| {
            (tagged.kind.clone(), tagged.file.clone())
        });
    anyhow::Error::new(TaggedError {
        kind,
        file,
        arg: Some(NDJSON_ARG),
        message: format!("line {line}: {err:#}"),
    })
}

/// A row's optional string value. The caller passes `row.get(key)`, or
/// filters out `null` first where its row shape reads `null` as absent.
pub(crate) fn row_string(
    line: usize,
    key: &str,
    value: Option<&JsonValue>,
) -> Result<Option<String>> {
    match value {
        None => Ok(None),
        Some(JsonValue::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err(row_err(
            line,
            format!("`{key}` must be a string, got {}", json_type_name(other)),
        )),
    }
}

/// A row's optional string-array value, under [`row_string`]'s `value` rule.
pub(crate) fn row_strings(
    line: usize,
    key: &str,
    value: Option<&JsonValue>,
) -> Result<Option<Vec<String>>> {
    match value {
        None => Ok(None),
        Some(JsonValue::Array(entries)) => entries
            .iter()
            .map(|entry| match entry {
                JsonValue::String(s) => Ok(s.clone()),
                other => Err(row_err(
                    line,
                    format!(
                        "`{key}` holds a non-string entry ({})",
                        json_type_name(other)
                    ),
                )),
            })
            .collect::<Result<Vec<_>>>()
            .map(Some),
        Some(other) => Err(row_err(
            line,
            format!(
                "`{key}` must be an array of strings, got {}",
                json_type_name(other)
            ),
        )),
    }
}

/// A row's optional task-id array, under [`row_string`]'s `value` rule.
pub(crate) fn row_ids(
    line: usize,
    key: &str,
    value: Option<&JsonValue>,
) -> Result<Option<Vec<u32>>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let entries = raw.as_array().ok_or_else(|| {
        row_err(
            line,
            format!(
                "`{key}` must be an array of task ids, got {}",
                json_type_name(raw)
            ),
        )
    })?;
    entries
        .iter()
        .map(|entry| {
            entry
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or_else(|| row_err(line, format!("`{key}` holds a non-id entry `{entry}`")))
        })
        .collect::<Result<Vec<_>>>()
        .map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ndjson_reports_line_number_on_bad_json() {
        let input = "{\"id\":\"R1\"}\n{\"id\":\"R2\"}\n{not json\n";
        let err = parse_ndjson(input).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("line 3"), "expected 'line 3', got: {msg}");
    }

    #[test]
    fn batch_refusals_carry_the_ndjson_arg_and_the_source_line() {
        let arg_of = |err: &anyhow::Error| {
            err.downcast_ref::<crate::errors::TaggedError>()
                .and_then(|tagged| tagged.arg)
        };
        let empty = parse_ndjson_batch("\n  \n").unwrap_err();
        assert_eq!(arg_of(&empty), Some("ndjson"), "{empty:#}");
        assert!(empty.to_string().contains("names no rows"), "{empty:#}");

        let wrong = row_strings(4, "tags", Some(&serde_json::json!(["a", 1]))).unwrap_err();
        assert_eq!(arg_of(&wrong), Some("ndjson"), "{wrong:#}");
        assert_eq!(
            wrong.to_string(),
            "line 4: `tags` holds a non-string entry (number)"
        );
        assert_eq!(
            row_string(2, "agent", Some(&serde_json::json!(3)))
                .unwrap_err()
                .to_string(),
            "line 2: `agent` must be a string, got number"
        );
    }

    #[test]
    fn row_context_keeps_the_kind_and_file_and_adds_the_ndjson_arg() {
        let inner = tagged_err(
            ErrorKind::NotFound,
            Some(std::path::PathBuf::from("store.toml")),
            "no row `B-1`",
        )
        .context("editing");
        let err = row_context(3, inner);
        assert_eq!(err.to_string(), "line 3: editing: no row `B-1`");
        let tagged = err.downcast_ref::<TaggedError>().unwrap();
        assert_eq!(tagged.kind.as_str(), "not_found");
        assert_eq!(tagged.arg, Some("ndjson"));
        assert!(tagged.file.is_some());

        let plain = row_context(1, anyhow::anyhow!("boom"));
        let tagged = plain.downcast_ref::<TaggedError>().unwrap();
        assert_eq!(tagged.kind.as_str(), "other");
        assert_eq!(plain.to_string(), "line 1: boom");
    }

    #[test]
    fn parse_ndjson_error_carries_toml_hint() {
        let lines_err = parse_ndjson("{not json\n").unwrap_err();
        let msg = format!("{lines_err:#}");
        assert!(msg.contains("TOML record file"), "got: {msg}");
        assert!(msg.contains("line 1"), "got: {msg}");

        let objs_err = parse_ndjson_objects("{not json\n").unwrap_err();
        let msg = format!("{objs_err:#}");
        assert!(msg.contains("TOML record file"), "got: {msg}");

        let non_obj = parse_ndjson_objects("[1]\n").unwrap_err();
        let msg = format!("{non_obj:#}");
        assert!(!msg.contains("TOML record file"), "got: {msg}");
    }

    #[test]
    fn parse_ndjson_skips_blank_lines_but_keeps_line_numbering() {
        // Line 1: valid, line 2: blank (skipped), line 3: malformed.
        // Error must still name line 3, not line 2.
        let input = "{\"id\":\"R1\"}\n\n{bad\n";
        let err = parse_ndjson(input).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("line 3"), "expected 'line 3', got: {msg}");

        // Happy path with a blank line in the middle: 2 rows out.
        let ok_input = "{\"id\":\"R1\"}\n\n{\"id\":\"R2\"}\n";
        let rows = parse_ndjson(ok_input).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["id"], "R1");
        assert_eq!(rows[1]["id"], "R2");
    }
}
