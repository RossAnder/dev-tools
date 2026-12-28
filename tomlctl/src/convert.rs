//! TOML↔JSON conversion, scalar parsing, date-coercion, and dotted-path
//! traversal helpers. Pure functions only — no I/O and no CLI coupling.
//!
//! Public surface:
//! - `one_line` — prose folded to a single line, and `same_text`, which compares
//!   two texts so folded without case
//! - `distinct` — values without repeats, in first-seen order
//! - `telling_words` — the words that say what a text is about
//! - `str_field` / `item_str` — a stored row's text field, empty when absent
//! - `put_text` — store a text under a key, leaving an empty one out
//! - `site_path` — the path of a `path:line` site
//! - `base64` — bytes as padded standard-alphabet base64
//! - `ScalarType` — explicit scalar-type override for `set`
//! - `parse_scalar` / `infer_type` / `looks_like_date`
//! - `toml_to_json` / `json_to_toml`
//! - `maybe_date_coerce` + `DATE_KEYS`
//! - `navigate` / `set_at_path`
//! - `navigate_json` / `navigate_json_all` / `project` / `validate_paths` —
//!   the JSON dotted-path reads shared by `json`, `query` and `output`
//! - `path_not_found` — the refusal of a dotted path that holds nothing

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use clap::ValueEnum;
use serde_json::Value as JsonValue;
use toml::Value as TomlValue;

use crate::errors::{ErrorKind, tagged_err};

/// `text` trimmed, with every whitespace run, newlines included, folded to one
/// space.
pub(crate) fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether the two say the same, however either is spaced, wrapped or cased.
pub(crate) fn same_text(a: &str, b: &str) -> bool {
    one_line(a).to_lowercase() == one_line(b).to_lowercase()
}

/// `values` without their repeats, in the order each is first seen.
pub(crate) fn distinct<T: Ord + Clone>(values: impl IntoIterator<Item = T>) -> Vec<T> {
    let mut seen = BTreeSet::new();
    values
        .into_iter()
        .filter(|value| seen.insert(value.clone()))
        .collect()
}

/// The words of `text` that say what it is about, in lower case.
pub(crate) fn telling_words(text: &str) -> BTreeSet<String> {
    const COMMON: [&str; 8] = [
        "from", "into", "that", "their", "them", "this", "when", "with",
    ];
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 3 && !COMMON.contains(word))
        .map(str::to_string)
        .collect()
}

/// The text of `row`'s field `key`, or empty text when it is absent or no
/// string.
pub(crate) fn str_field<'a>(row: &'a toml::Table, key: &str) -> &'a str {
    row.get(key).and_then(TomlValue::as_str).unwrap_or_default()
}

/// [`str_field`] for a row held as a value; one that is no table has no fields.
pub(crate) fn item_str<'a>(item: &'a TomlValue, key: &str) -> &'a str {
    item.as_table().map_or("", |row| str_field(row, key))
}

/// Store `text` under `key` as given; an empty text is left out.
pub(crate) fn put_text(table: &mut toml::Table, key: &str, text: &str) {
    if !text.is_empty() {
        table.insert(key.to_string(), TomlValue::String(text.to_string()));
    }
}

/// The path `site` names, less the line, range, column or comma list written
/// after it: `a.rs:3-9`, `a.rs:12:7` and `a.rs:1,5-9` are all `a.rs`. A site
/// that is a position alone, such as `:44`, stays whole.
pub(crate) fn site_path(site: &str) -> &str {
    let mut path = site.trim();
    while let Some((head, tail)) = path.rsplit_once(':')
        && !head.is_empty()
        && tail.starts_with(|c: char| c.is_ascii_digit())
        && tail
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'-' | b','))
    {
        path = head;
    }
    path
}

/// RFC 4648 base64 in the standard alphabet, padded with `=`.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |index: usize| chunk.get(index).copied().map_or(0, u32::from);
        let group = at(0) << 16 | at(1) << 8 | at(2);
        for place in 0..4 {
            if place <= chunk.len() {
                let six = group >> (18 - 6 * place) & 63;
                out.push(char::from(ALPHABET[six as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum ScalarType {
    Str,
    Int,
    Float,
    Bool,
    Date,
    Datetime,
}

/// Keys whose JSON-string values are automatically coerced to a TOML
/// `Datetime` when they parse as an ISO-8601 date/date-time.
///
/// The set spans every store the JSON write path reaches. A compacted row's
/// `terminal_date` / `compacted_on` stay out: `backlog compact` builds them
/// as native datetimes, so no JSON string for either reaches this funnel.
/// When a schema gains a date field written as JSON, extend this list and
/// the tomlctl skill's `write` reference in lockstep.
///
/// `date_keys_roundtrip_as_toml_datetime` and `backlog_date_keys_coerce`
/// pin the behaviour, so swapping an entry back to a raw TOML string fails
/// CI.
pub(crate) const DATE_KEYS: &[&str] = &[
    "created",
    "updated",
    "last_updated",
    "resolved",
    "date",
    "promoted",
    "dismissed",
    "last_seen",
    "parked",
    "taken",
];

/// Read-side dotted-path traversal. Each segment either:
///   - indexes the current table by its key, OR
///   - when the current value is an array and the segment parses as a
///     `usize`, indexes the array. No negative indices, no slice syntax —
///     an out-of-bounds index returns `None` like a missing key does.
pub(crate) fn navigate<'a>(root: &'a TomlValue, path: &str) -> Option<&'a TomlValue> {
    let mut cur = root;
    for part in path.split('.') {
        cur = match cur {
            TomlValue::Table(tbl) => tbl.get(part)?,
            TomlValue::Array(arr) => {
                let idx: usize = part.parse().ok()?;
                arr.get(idx)?
            }
            _ => return None,
        };
    }
    Some(cur)
}

/// JSON-side dotted-path read. Mirrors `navigate` for TOML, but over
/// `serde_json::Value`. Each segment indexes by string key on objects, or by
/// `usize` index on arrays. Returns `None` on any missing segment or type
/// mismatch (e.g. trying to descend into a scalar / null).
pub(crate) fn navigate_json<'a>(root: &'a JsonValue, path: &str) -> Option<&'a JsonValue> {
    if path.is_empty() {
        return Some(root);
    }
    let mut cur = root;
    for seg in path.split('.') {
        cur = match cur {
            JsonValue::Object(map) => map.get(seg)?,
            JsonValue::Array(arr) => {
                let idx: usize = seg.parse().ok()?;
                arr.get(idx)?
            }
            _ => return None,
        };
    }
    Some(cur)
}

/// The `not_found` refusal of a dotted path that holds nothing in `file`.
/// `is_json` picks the verbs the message offers; the file's extension cannot,
/// since `json get` reads a file of any extension but `.toml`.
pub(crate) fn path_not_found(file: &Path, path: &str, is_json: bool) -> anyhow::Error {
    let hint = if is_json {
        "run `tomlctl json get <file> ''` to print the whole doc"
    } else {
        "run `tomlctl parse <file>` to inspect the document tree, or `tomlctl get <file>` with no path to print the whole doc"
    };
    tagged_err(
        ErrorKind::NotFound,
        Some(file.to_path_buf()),
        format!("key path `{path}` not found ({hint})"),
    )
}

/// The `*` path segment: every element of an array, every value of an object.
pub(crate) const WILDCARD: &str = "*";

/// Whether `path` holds a `*` segment, and so resolves to a list of matches.
pub(crate) fn is_wildcard_path(path: &str) -> bool {
    path.split('.').any(|s| s == WILDCARD)
}

/// The segments of `path` before its first `*`, or `path` itself when it has
/// none; empty when the path opens with `*`.
fn wildcard_prefix(path: &str) -> &str {
    let mut end = 0;
    for seg in path.split('.') {
        if seg == WILDCARD {
            return path[..end].trim_end_matches('.');
        }
        end += seg.len() + 1;
    }
    path
}

/// `navigate_json` with `*` segments. A `*` fans out over every element of an
/// array or every value of an object, and a branch that fails to resolve is
/// dropped rather than failing the whole walk. Matches come back in document
/// order; a path without `*` yields at most one.
pub(crate) fn navigate_json_all<'a>(root: &'a JsonValue, path: &str) -> Vec<&'a JsonValue> {
    let mut cur = vec![root];
    if path.is_empty() {
        return cur;
    }
    for seg in path.split('.') {
        let mut next = Vec::with_capacity(cur.len());
        for v in cur {
            match (v, seg) {
                (JsonValue::Array(arr), WILDCARD) => next.extend(arr.iter()),
                (JsonValue::Object(map), WILDCARD) => next.extend(map.values()),
                (JsonValue::Object(map), _) => next.extend(map.get(seg)),
                (JsonValue::Array(arr), _) => {
                    next.extend(seg.parse::<usize>().ok().and_then(|i| arr.get(i)))
                }
                _ => {}
            }
        }
        if next.is_empty() {
            return next;
        }
        cur = next;
    }
    cur
}

/// Keep only `paths` of `row`, each keyed by its path string; a path the row
/// lacks is left out. A `*` path projects to the array of its matches, empty
/// when nothing below the `*` resolves, and is left out only when the
/// segments before the `*` are missing.
pub(crate) fn project(row: &JsonValue, paths: &[String]) -> JsonValue {
    let mut out = serde_json::Map::new();
    for p in paths {
        if is_wildcard_path(p) {
            if navigate_json(row, wildcard_prefix(p)).is_some() {
                let matches = navigate_json_all(row, p).into_iter().cloned().collect();
                out.insert(p.clone(), JsonValue::Array(matches));
            }
        } else if let Some(v) = navigate_json(row, p) {
            out.insert(p.clone(), v.clone());
        }
    }
    JsonValue::Object(out)
}

/// Up to three `parent.path` spellings of `path` on `rows`: a top-level key
/// whose object value carries `path`'s first segment.
fn nested_path_hints(rows: &[JsonValue], path: &str) -> Vec<String> {
    let first = path.split('.').next().unwrap_or(path);
    let mut hints: Vec<String> = Vec::new();
    for obj in rows.iter().filter_map(JsonValue::as_object) {
        for (k, v) in obj {
            if hints.len() == 3 {
                return hints;
            }
            let hint = format!("{k}.{path}");
            if v.as_object().is_some_and(|m| m.contains_key(first)) && !hints.contains(&hint) {
                hints.push(hint);
            }
        }
    }
    hints
}

/// Refuse `paths` when no row carries any of them, naming the first and the
/// top-level keys that do exist, plus a `did you mean` for the same path one
/// object level down. A path absent from every row passes beside one that
/// matches, so an optional field (`promoted_to`, `advisories`) projects to
/// absent instead of failing. A `*` path passes when its segments before the
/// `*` resolve, even if nothing matches below. A path that names a field of an
/// array and matches nowhere is refused even so. An empty row set validates
/// nothing.
pub(crate) fn validate_paths<'a>(
    rows: &[JsonValue],
    paths: impl IntoIterator<Item = &'a str>,
    flag: &str,
) -> Result<()> {
    validate_row_paths(rows, None, paths, flag)
}

/// The header a row report's rows were taken from, and the field that held
/// them: a path that resolves there but not on a row is pointed at `--header`.
#[derive(Clone, Copy)]
pub(crate) struct RowHeader<'a> {
    pub(crate) report: &'a JsonValue,
    pub(crate) rows_field: &'a str,
}

impl RowHeader<'_> {
    fn carries(&self, path: &str) -> bool {
        let under_rows = path == self.rows_field
            || path
                .strip_prefix(self.rows_field)
                .is_some_and(|rest| rest.starts_with('.'));
        !under_rows && navigate_json(self.report, wildcard_prefix(path)).is_some()
    }
}

/// The hint for a path that steps into an array by name, which never
/// resolves; `None` when it takes no such step. The fix steps each array with
/// `*` (with `0` under `--rows`, which takes one array) and is offered only
/// when it resolves or the arrays are empty; otherwise the hint names what the
/// elements do carry, so following it never lands on a silent empty result.
fn array_step_hint(rows: &[JsonValue], path: &str, flag: &str) -> Option<String> {
    let step = if flag == "--rows" { "0" } else { WILDCARD };
    let mut fixed: Vec<&str> = Vec::new();
    let mut stepped = false;
    for seg in path.split('.') {
        if !fixed.is_empty() && seg != WILDCARD && seg.parse::<usize>().is_err() {
            let prefix = fixed.join(".");
            if rows
                .iter()
                .any(|r| navigate_json_all(r, &prefix).iter().any(|v| v.is_array()))
            {
                fixed.push(step);
                stepped = true;
            }
        }
        fixed.push(seg);
    }
    if !stepped {
        return None;
    }
    let fix = fixed.join(".");
    let matches = |path: &str| -> Vec<&JsonValue> {
        rows.iter()
            .flat_map(|r| navigate_json_all(r, path))
            .collect()
    };
    // The deepest prefix of the fix that still resolves on some row.
    let reached = (1..fixed.len())
        .rev()
        .map(|k| fixed[..k].join("."))
        .find(|prefix| !matches(prefix).is_empty());
    let Some(reached) = reached.filter(|_| matches(&fix).is_empty()) else {
        let how = if step == WILDCARD {
            "`*` walks every element, a number indexes one"
        } else {
            "`--rows` takes one array; a number indexes an element"
        };
        return Some(format!("did you mean `{fix}`? ({how})"));
    };
    let found = matches(&reached);
    if found
        .iter()
        .all(|v| v.as_array().is_some_and(Vec::is_empty))
    {
        return Some(format!("did you mean `{fix}`? (`{reached}` is empty here)"));
    }
    let mut keys: Vec<&str> = Vec::new();
    for k in found
        .iter()
        .filter_map(|v| v.as_object())
        .flat_map(|m| m.keys())
    {
        if !keys.contains(&k.as_str()) {
            keys.push(k);
        }
    }
    Some(if keys.is_empty() {
        format!("`{reached}` holds no fields to name")
    } else {
        format!("`{reached}` carries: {}", keys.join(", "))
    })
}

/// The `paths` that resolve on no row of `rows`, each once, by the same test
/// `validate_row_paths` applies; that function refuses only when every path
/// misses, so a path beside a matching one is reported here instead.
pub(crate) fn unmatched_row_paths<'a>(
    rows: &[JsonValue],
    paths: impl IntoIterator<Item = &'a str>,
) -> Vec<&'a str> {
    distinct(paths)
        .into_iter()
        .filter(|p| {
            !rows
                .iter()
                .any(|r| navigate_json(r, wildcard_prefix(p)).is_some())
        })
        .collect()
}

/// `validate_paths`, adding a `--header` hint when the unmatched path names a
/// field of `header` instead of a row field. With no rows the row shape is
/// unknown, so only a path set the header carries in full is refused, and a
/// clean report's empty rows cannot hide a header read behind silence.
pub(crate) fn validate_row_paths<'a>(
    rows: &[JsonValue],
    header: Option<RowHeader<'_>>,
    paths: impl IntoIterator<Item = &'a str>,
    flag: &str,
) -> Result<()> {
    let paths: Vec<&str> = paths.into_iter().collect();
    if rows.is_empty() {
        return match (header, paths.first()) {
            (Some(h), Some(first)) if paths.iter().all(|p| h.carries(p)) => Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!(
                    "{flag} path `{first}` matches no field; available fields: (none); \
                     it is a header field — add --header"
                ),
            )),
            _ => Ok(()),
        };
    }
    for p in &paths {
        if rows.iter().all(|r| navigate_json_all(r, p).is_empty())
            && let Some(hint) = array_step_hint(rows, p, flag)
        {
            return Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!("{flag} path `{p}` names a field of an array; {hint}"),
            ));
        }
    }
    let mut unmatched = None;
    for p in paths {
        if rows
            .iter()
            .any(|r| navigate_json(r, wildcard_prefix(p)).is_some())
        {
            return Ok(());
        }
        unmatched.get_or_insert(p);
    }
    if let Some(p) = unmatched {
        let mut keys: Vec<&str> = Vec::new();
        for r in rows {
            if let Some(obj) = r.as_object() {
                for k in obj.keys() {
                    if !keys.contains(&k.as_str()) {
                        keys.push(k);
                    }
                }
            }
        }
        let available = if keys.is_empty() {
            "(none)".to_string()
        } else {
            keys.join(", ")
        };
        let hints = nested_path_hints(rows, p);
        let mut hint = if hints.is_empty() {
            String::new()
        } else {
            let quoted: Vec<String> = hints.iter().map(|h| format!("`{h}`")).collect();
            format!("; did you mean {}?", quoted.join(", "))
        };
        if header.is_some_and(|h| h.carries(p)) {
            hint.push_str("; it is a header field — add --header");
        }
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("{flag} path `{p}` matches no field; available fields: {available}{hint}"),
        ));
    }
    Ok(())
}

pub(crate) fn set_at_path(root: &mut TomlValue, path: &str, value: TomlValue) -> Result<()> {
    let parts: Vec<&str> = path.split('.').collect();
    let (last, parents) = parts
        .split_last()
        .ok_or_else(|| anyhow!("empty key path; path must be a non-empty `.`-separated dotted path (e.g. `nested.inner.key`)"))?;

    let mut cur: &mut TomlValue = root;
    for p in parents {
        // Parent traversal also supports integer-indexed arrays, matching
        // `navigate`. Auto-vivification of array slots is NOT supported — the
        // array index must already exist.
        if cur.is_array() {
            let idx: usize = p.parse().with_context(|| {
                format!("path segment `{}` is not a valid array index (must be a non-negative integer; e.g. `items.0.id`)", p)
            })?;
            let arr = cur
                .as_array_mut()
                .ok_or_else(|| anyhow!("array lost during traversal"))?;
            let len = arr.len();
            cur = arr
                .get_mut(idx)
                .ok_or_else(|| anyhow!("array index `{}` out of bounds (len {}; use `tomlctl get <file> <parent>` to inspect the array)", idx, len))?;
            continue;
        }
        let tbl = cur
            .as_table_mut()
            .ok_or_else(|| anyhow!("path segment `{}` has a non-table parent (intermediate path segments must resolve to TOML tables; only the array-index form `parent.<n>` may descend into an array)", p))?;
        cur = tbl
            .entry((*p).to_string())
            .or_insert_with(|| TomlValue::Table(toml::Table::new()));
    }
    // Final segment: if the parent is an array and `last` parses as an index,
    // overwrite that slot; otherwise insert into the parent table by key.
    if cur.is_array() {
        let idx: usize = last.parse().with_context(|| {
            format!("final path segment `{}` is not a valid array index (must be a non-negative integer; e.g. `items.0`)", last)
        })?;
        let arr = cur
            .as_array_mut()
            .ok_or_else(|| anyhow!("array lost during traversal"))?;
        if idx >= arr.len() {
            bail!("array index `{}` out of bounds (len {})", idx, arr.len());
        }
        arr[idx] = value;
        return Ok(());
    }
    let tbl = cur
        .as_table_mut()
        .ok_or_else(|| anyhow!("target parent is not a table (cannot insert by key into a TOML scalar/array — final segment must address a table)"))?;
    tbl.insert((*last).to_string(), value);
    Ok(())
}

pub(crate) fn parse_scalar(input: &str, explicit: Option<ScalarType>) -> Result<TomlValue> {
    let ty = explicit.unwrap_or_else(|| infer_type(input));
    match ty {
        ScalarType::Str => Ok(TomlValue::String(input.to_string())),
        ScalarType::Int => Ok(TomlValue::Integer(
            input
                .parse::<i64>()
                .with_context(|| format!("`{}` is not a valid int (must parse as i64; range -9_223_372_036_854_775_808..=9_223_372_036_854_775_807)", input))?,
        )),
        ScalarType::Float => Ok(TomlValue::Float(
            input
                .parse::<f64>()
                .with_context(|| format!("`{}` is not a valid float (must parse as a finite f64; e.g. `1.5`, `-2.0e3`)", input))?,
        )),
        ScalarType::Bool => Ok(TomlValue::Boolean(
            input
                .parse::<bool>()
                .with_context(|| format!("`{}` is not a valid bool (expected `true` or `false`)", input))?,
        )),
        ScalarType::Date | ScalarType::Datetime => {
            let dt: toml::value::Datetime = input
                .parse()
                .with_context(|| format!("`{}` is not a valid TOML datetime (expected ISO-8601 date `YYYY-MM-DD` or datetime `YYYY-MM-DDTHH:MM:SSZ`)", input))?;
            Ok(TomlValue::Datetime(dt))
        }
    }
}

pub(crate) fn infer_type(s: &str) -> ScalarType {
    if s == "true" || s == "false" {
        ScalarType::Bool
    } else if looks_like_date(s) {
        ScalarType::Date
    } else if s.parse::<i64>().is_ok() {
        ScalarType::Int
    } else {
        ScalarType::Str
    }
}

pub(crate) fn looks_like_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[..4].iter().all(|c| c.is_ascii_digit())
        && b[5..7].iter().all(|c| c.is_ascii_digit())
        && b[8..10].iter().all(|c| c.is_ascii_digit())
}

pub(crate) fn toml_to_json(v: &TomlValue) -> JsonValue {
    match v {
        TomlValue::String(s) => JsonValue::String(s.clone()),
        TomlValue::Integer(i) => JsonValue::from(*i),
        TomlValue::Float(f) => serde_json::Number::from_f64(*f)
            .map(JsonValue::Number)
            .unwrap_or(JsonValue::Null),
        TomlValue::Boolean(b) => JsonValue::Bool(*b),
        TomlValue::Datetime(dt) => JsonValue::String(dt.to_string()),
        // `collect::<Vec<_>>()` presizes from the `ExactSizeIterator` hint, so
        // this arm needs no explicit `with_capacity`.
        TomlValue::Array(a) => JsonValue::Array(a.iter().map(toml_to_json).collect()),
        TomlValue::Table(t) => {
            // `serde_json::Map::with_capacity` is available only because
            // `serde_json` is built with `preserve_order` (Cargo.toml), which
            // backs `Map` with `IndexMap`. Saves the grow/rehash chain on
            // every nested table conversion.
            let mut m = serde_json::Map::with_capacity(t.len());
            for (k, v) in t.iter() {
                m.insert(k.clone(), toml_to_json(v));
            }
            JsonValue::Object(m)
        }
    }
}

/// Decodes a value stored as JSON text, as the review store keeps record values
/// since TOML holds no null. An absent value is null, and a non-string legacy
/// value converts through [`toml_to_json`].
pub(crate) fn decode_json_text(value: Option<&TomlValue>) -> JsonValue {
    match value {
        Some(TomlValue::String(raw)) => json_from_text(raw),
        Some(other) => toml_to_json(other),
        None => JsonValue::Null,
    }
}

/// `raw` parsed as JSON, or `raw` itself as a string when it is not JSON.
pub(crate) fn json_from_text(raw: &str) -> JsonValue {
    serde_json::from_str(raw).unwrap_or_else(|_| JsonValue::String(raw.to_string()))
}

/// The JSON text [`decode_json_text`] reads back as `value`.
pub(crate) fn encode_json_text(value: &JsonValue) -> String {
    value.to_string()
}

/// Borrowed-lifetime sibling of `toml_to_json`. Walks the
/// `toml::de::DeTable<'a>` produced by `io::read_doc_borrowed` and emits an
/// owned `serde_json::Value`. The key win over `toml_to_json` is that
/// `DeTable` leaves unescaped strings as `Cow::Borrowed(&'a str)`; here we
/// `.to_string()` them only once at the leaf (into the owned `JsonValue`),
/// avoiding the intermediate `String` clone that `toml::from_str::<TomlValue>`
/// makes unconditionally on every string node. Integers and floats are
/// preserved by round-tripping through their text representation — `DeInteger`
/// / `DeFloat` expose `as_str()` + `radix()` rather than a decoded numeric
/// value, so the cheapest parser-faithful path is a single `i64::from_str`
/// / `f64::from_str` per scalar, which matches what `toml::from_str` does
/// internally.
///
/// Fails, tagged `Parse`, wherever the owned parse fails: on an integer
/// outside `i64` or a float literal that overflows to infinity.
pub(crate) fn detable_to_json(table: &toml::de::DeTable<'_>) -> Result<JsonValue> {
    detable_to_json_at(table).map_err(OutOfRange::into_error)
}

/// `DeValue` → `JsonValue`. Mirrors `toml_to_json`'s arm shape so
/// JSON output for a borrowed parse is byte-identical to the owned parse,
/// and fails on the same out-of-range numbers as `detable_to_json`.
pub(crate) fn devalue_to_json(v: &toml::de::DeValue<'_>) -> Result<JsonValue> {
    devalue_to_json_at(v).map_err(OutOfRange::into_error)
}

/// A number literal the owned parse rejects. `path` is collected leaf-first
/// as the recursion unwinds, so a successful conversion builds no path.
struct OutOfRange {
    literal: String,
    reason: &'static str,
    path: Vec<String>,
}

impl OutOfRange {
    fn new(literal: String, reason: &'static str) -> Self {
        Self {
            literal,
            reason,
            path: Vec::new(),
        }
    }

    fn at(mut self, segment: impl ToString) -> Self {
        self.path.push(segment.to_string());
        self
    }

    fn into_error(mut self) -> anyhow::Error {
        self.path.reverse();
        let msg = if self.path.is_empty() {
            format!("`{}` {}", self.literal, self.reason)
        } else {
            format!(
                "`{}` at `{}` {}",
                self.literal,
                self.path.join("."),
                self.reason
            )
        };
        crate::errors::tagged_err(crate::errors::ErrorKind::Parse, None, msg)
    }
}

fn detable_to_json_at(table: &toml::de::DeTable<'_>) -> Result<JsonValue, OutOfRange> {
    let mut m = serde_json::Map::with_capacity(table.len());
    for (k, v) in table.iter() {
        // `k` is `Spanned<DeString<'_>>` where `DeString = Cow<'_, str>`.
        // `get_ref()` returns the inner `Cow`; deref to `&str` then own once.
        let key: &str = k.get_ref();
        let value = devalue_to_json_at(v.get_ref()).map_err(|e| e.at(key))?;
        m.insert(key.to_string(), value);
    }
    Ok(JsonValue::Object(m))
}

fn devalue_to_json_at(v: &toml::de::DeValue<'_>) -> Result<JsonValue, OutOfRange> {
    use toml::de::DeValue;
    match v {
        DeValue::String(s) => {
            // `DeString<'i> = Cow<'i, str>`; `.as_ref()` yields `&str`.
            Ok(JsonValue::String((s.as_ref() as &str).to_string()))
        }
        DeValue::Integer(n) => {
            // `DeInteger::as_str()` has already dropped the sign `+` and the
            // `_` separators, so it is `from_str_radix`-ready.
            i64::from_str_radix(n.as_str(), n.radix())
                .map(JsonValue::from)
                .map_err(|_| {
                    OutOfRange::new(
                        n.to_string(),
                        "is out of range: TOML integers must fit in a signed 64-bit integer",
                    )
                })
        }
        DeValue::Float(f) => {
            let txt = f.as_str();
            match txt.parse::<f64>() {
                // An explicit `inf` / `nan` literal is valid TOML and maps to
                // null exactly as `toml_to_json` maps it.
                Ok(x) if !x.is_infinite() || txt.contains("inf") => {
                    Ok(serde_json::Number::from_f64(x)
                        .map(JsonValue::Number)
                        .unwrap_or(JsonValue::Null))
                }
                _ => Err(OutOfRange::new(txt.to_string(), "overflows a 64-bit float")),
            }
        }
        DeValue::Boolean(b) => Ok(JsonValue::Bool(*b)),
        DeValue::Datetime(dt) => Ok(JsonValue::String(dt.to_string())),
        DeValue::Array(arr) => {
            let mut out: Vec<JsonValue> = Vec::with_capacity(arr.len());
            for (i, item) in arr.iter().enumerate() {
                out.push(devalue_to_json_at(item.get_ref()).map_err(|e| e.at(i))?);
            }
            Ok(JsonValue::Array(out))
        }
        DeValue::Table(tbl) => detable_to_json_at(tbl),
    }
}

pub(crate) fn json_to_toml(v: &JsonValue) -> Result<TomlValue> {
    match v {
        JsonValue::Null => bail!(
            "TOML has no null type; remove the field or replace with an explicit empty value (`\"\"` for strings, `[]` for arrays)"
        ),
        JsonValue::Bool(b) => Ok(TomlValue::Boolean(*b)),
        JsonValue::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(TomlValue::Integer(i))
            } else if let Some(f) = n.as_f64() {
                Ok(TomlValue::Float(f))
            } else {
                bail!(
                    "JSON number `{}` is not representable as TOML int or float (must fit i64 or be finite f64)",
                    n
                )
            }
        }
        JsonValue::String(s) => Ok(TomlValue::String(s.clone())),
        JsonValue::Array(a) => {
            // `Result<Vec<_>>::from_iter` short-circuits on `Err` and
            // does NOT honour `size_hint`, so build the Vec explicitly with
            // a presized buffer and push, propagating errors as we go.
            let mut items: Vec<TomlValue> = Vec::with_capacity(a.len());
            for v in a.iter() {
                items.push(json_to_toml(v)?);
            }
            Ok(TomlValue::Array(items))
        }
        JsonValue::Object(m) => {
            // Presize via `toml::Table::with_capacity` — available
            // because `toml` is built with `preserve_order` (Cargo.toml),
            // backing `Table` with `IndexMap`.
            let mut t = toml::Table::with_capacity(m.len());
            for (k, v) in m.iter() {
                t.insert(k.clone(), json_to_toml(v)?);
            }
            Ok(TomlValue::Table(t))
        }
    }
}

/// Jump-table membership test mirroring `DATE_KEYS` exactly — the hot-path
/// lookup used per key on every JSON object inserted. `DATE_KEYS` remains the
/// enumerable form, iterated by `items/mod.rs` in the
/// `date_keys_roundtrip_as_toml_datetime` parity test. Extend this `matches!`
/// and `DATE_KEYS` together: the `debug_assert_eq!` in `maybe_date_coerce`
/// turns drift between them into a test failure rather than a runtime one.
#[inline]
pub(crate) fn is_date_key(key: &str) -> bool {
    matches!(
        key,
        "created"
            | "updated"
            | "last_updated"
            | "resolved"
            | "date"
            | "promoted"
            | "dismissed"
            | "last_seen"
            | "parked"
            | "taken"
    )
}

pub(crate) fn maybe_date_coerce(key: &str, v: &JsonValue) -> Result<TomlValue> {
    debug_assert_eq!(
        is_date_key(key),
        DATE_KEYS.contains(&key),
        "is_date_key must stay in sync with DATE_KEYS (key = {key:?})"
    );
    if is_date_key(key)
        && let JsonValue::String(s) = v
        && let Ok(dt) = s.parse::<toml::value::Datetime>()
    {
        return Ok(TomlValue::Datetime(dt));
    }
    json_to_toml(v)
}

/// Return the JSON type-name discriminant for a `serde_json::Value`
/// without echoing any user-supplied content. Used in error messages on
/// apply-op parse failures, where the value could be an agent-generated
/// `resolution` / `wontfix_rationale` string and would otherwise land on
/// stderr verbatim.
pub(crate) fn json_type_name(v: &JsonValue) -> &'static str {
    match v {
        JsonValue::Null => "null",
        JsonValue::Bool(_) => "bool",
        JsonValue::Number(_) => "number",
        JsonValue::String(_) => "string",
        JsonValue::Array(_) => "array",
        JsonValue::Object(_) => "object",
    }
}

/// Recognised `@type:` prefix tags for the query-engine RHS grammar.
/// Single source of truth shared by `parse_typed_value`, `compare_typed`,
/// and `query::eq_typed` so the tag list doesn't drift across three call
/// sites.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeHint {
    Date,
    DateTime,
    Int,
    Float,
    Bool,
    Str,
}

/// If `s` opens with a recognised `@<tag>:` prefix, return
/// `Some((hint, rest_after_prefix))`. Otherwise `None`.
///
/// Tags recognised: `date`, `datetime`, `int`, `float`, `bool`,
/// `string`, `str`. Both `@string:` and `@str:` map to `TypeHint::Str`.
pub(crate) fn split_type_hint(s: &str) -> Option<(TypeHint, &str)> {
    if let Some(rest) = s.strip_prefix("@date:") {
        return Some((TypeHint::Date, rest));
    }
    if let Some(rest) = s.strip_prefix("@datetime:") {
        return Some((TypeHint::DateTime, rest));
    }
    if let Some(rest) = s.strip_prefix("@int:") {
        return Some((TypeHint::Int, rest));
    }
    if let Some(rest) = s.strip_prefix("@float:") {
        return Some((TypeHint::Float, rest));
    }
    if let Some(rest) = s.strip_prefix("@bool:") {
        return Some((TypeHint::Bool, rest));
    }
    if let Some(rest) = s.strip_prefix("@string:") {
        return Some((TypeHint::Str, rest));
    }
    if let Some(rest) = s.strip_prefix("@str:") {
        return Some((TypeHint::Str, rest));
    }
    None
}

/// Parse a query-engine RHS string into a JSON scalar using the `@type:`
/// prefix convention documented in the plan:
///
/// * `@date:YYYY-MM-DD` / `@datetime:…` → JSON string, as written once it
///   parses; the query engine compares it by `cmp_datetime`.
/// * `@int:N`                            → JSON integer.
/// * `@float:X`                          → JSON number (float).
/// * `@bool:true|false`                  → JSON bool.
/// * `@string:…` / `@str:…`              → JSON string (explicit opt-out of
///   native-type coercion on the field side).
/// * No prefix                           → JSON string; the caller handles
///   native-type coercion based on the field's actual TOML type.
pub(crate) fn parse_typed_value(s: &str) -> Result<JsonValue> {
    let Some((hint, rest)) = split_type_hint(s) else {
        return Ok(JsonValue::String(s.to_string()));
    };
    match hint {
        TypeHint::Date => {
            let _dt: toml::value::Datetime = rest.parse().with_context(|| {
                format!(
                    "`{}` is not a valid ISO date (expected `YYYY-MM-DD` after `@date:`)",
                    rest
                )
            })?;
            Ok(JsonValue::String(rest.to_string()))
        }
        TypeHint::DateTime => {
            let _dt: toml::value::Datetime = rest
                .parse()
                .with_context(|| format!("`{}` is not a valid ISO datetime (expected `YYYY-MM-DDTHH:MM:SSZ` after `@datetime:`)", rest))?;
            Ok(JsonValue::String(rest.to_string()))
        }
        TypeHint::Int => {
            let n: i64 = rest.parse().with_context(|| {
                format!(
                    "`{}` is not a valid int (expected an integer after `@int:`, e.g. `@int:42`)",
                    rest
                )
            })?;
            Ok(JsonValue::from(n))
        }
        TypeHint::Float => {
            let f: f64 = rest
                .parse()
                .with_context(|| format!("`{}` is not a valid float (expected a finite float after `@float:`, e.g. `@float:1.5`)", rest))?;
            Ok(JsonValue::from(f))
        }
        TypeHint::Bool => {
            let b: bool = rest.parse().with_context(|| {
                format!(
                    "`{}` is not a valid bool (expected `true` or `false` after `@bool:`)",
                    rest
                )
            })?;
            Ok(JsonValue::Bool(b))
        }
        TypeHint::Str => Ok(JsonValue::String(rest.to_string())),
    }
}

/// Order a datetime field against a query RHS. A bare-date RHS compares the
/// field's date component only, so every time on that day is `Equal`. Two
/// datetimes that both name an instant compare as instants; any other pairing
/// compares Display strings.
pub(crate) fn cmp_datetime(
    field: &toml::value::Datetime,
    rhs: &toml::value::Datetime,
) -> std::cmp::Ordering {
    match (rhs.date, rhs.time, field.date) {
        (Some(rhs_date), None, Some(field_date)) if rhs.offset.is_none() => {
            field_date.cmp(&rhs_date)
        }
        _ => match (crate::time::instant(field), crate::time::instant(rhs)) {
            (Some(field_at), Some(rhs_at)) => field_at.cmp(&rhs_at),
            _ => field.to_string().cmp(&rhs.to_string()),
        },
    }
}

/// Ordered comparison between a TOML field and a raw RHS string. Used by the
/// query engine's Gt/Gte/Lt/Lte predicates.
///
/// Dispatch:
///   * RHS has an `@type:` prefix → parse RHS per the prefix, coerce to the
///     field's native type if possible, compare.
///   * RHS has no prefix → use the field's native type to drive parsing
///     (Integer → parse RHS as i64, Datetime → parse RHS as Datetime via
///     `cmp_datetime`, etc.). Strings compare lexicographically.
pub(crate) fn compare_typed(field: &TomlValue, rhs_raw: &str) -> Result<std::cmp::Ordering> {
    use std::cmp::Ordering;

    // Strip any @type: prefix first so we treat `@int:5` the same as bare
    // `5` when the field is an Integer.
    let (hint, body): (Option<TypeHint>, &str) = match split_type_hint(rhs_raw) {
        Some((h, rest)) => (Some(h), rest),
        None => (None, rhs_raw),
    };

    match field {
        TomlValue::Integer(i) => {
            let n: i64 = body
                .parse()
                .with_context(|| format!("`{}` is not comparable as int (RHS must parse as i64 to compare against an Integer field)", body))?;
            if hint.is_some() && !matches!(hint, Some(TypeHint::Int)) {
                bail!(
                    "type hint `{:?}` rejected; expected one of: int, float (TOML's only numeric types). Field is Integer — use `@int:` or omit the prefix.",
                    hint
                );
            }
            Ok(i.cmp(&n))
        }
        TomlValue::Float(f) => {
            let x: f64 = body
                .parse()
                .with_context(|| format!("`{}` is not comparable as float (RHS must parse as a finite f64 to compare against a Float field)", body))?;
            if hint.is_some() && !matches!(hint, Some(TypeHint::Float)) {
                bail!(
                    "type hint `{:?}` rejected; expected one of: int, float (TOML's only numeric types). Field is Float — use `@float:` or omit the prefix.",
                    hint
                );
            }
            Ok(f.partial_cmp(&x).unwrap_or(Ordering::Equal))
        }
        TomlValue::Boolean(b) => {
            let c: bool = body.parse().with_context(|| {
                format!(
                    "`{}` is not comparable as bool (expected `true` or `false`)",
                    body
                )
            })?;
            Ok(b.cmp(&c))
        }
        TomlValue::Datetime(dt) => {
            let parsed: toml::value::Datetime = body
                .parse()
                .with_context(|| format!("`{}` is not a valid TOML datetime (expected ISO-8601 date `YYYY-MM-DD` or datetime `YYYY-MM-DDTHH:MM:SSZ`)", body))?;
            Ok(cmp_datetime(dt, &parsed))
        }
        TomlValue::String(s) => Ok(s.as_str().cmp(body)),
        _ => bail!(
            "field is not a scalar; cannot compare with --where-gt/gte/lt/lte (only String, Integer, Float, Boolean, Datetime fields are orderable)"
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_keeps_the_first_of_each_in_order() {
        assert_eq!(
            distinct(["R10", "R3", "R10", "a", "R3"]),
            ["R10", "R3", "a"]
        );
        assert!(distinct(Vec::<u32>::new()).is_empty());
    }

    #[test]
    fn a_text_field_reads_empty_when_absent_or_no_string() {
        let row: TomlValue = toml::from_str("name = \"x\"\ncount = 3\n").unwrap();
        for (key, text) in [("name", "x"), ("count", ""), ("absent", "")] {
            assert_eq!(item_str(&row, key), text, "{key}");
            assert_eq!(str_field(row.as_table().unwrap(), key), text, "{key}");
        }
        assert_eq!(item_str(&TomlValue::String("name".into()), "name"), "");
    }

    #[test]
    fn a_blank_text_is_left_out_of_the_table() {
        let mut table = toml::Table::new();
        put_text(&mut table, "why", "");
        put_text(&mut table, "word", "a\r\nb ");
        assert!(!table.contains_key("why"));
        assert_eq!(str_field(&table, "word"), "a\r\nb ");
    }

    #[test]
    fn a_site_names_one_path_however_its_position_is_written() {
        for site in [
            "src/x.ts",
            " src/x.ts ",
            "src/x.ts:44",
            "src/x.ts:44-50",
            "src/x.ts:44:7",
            "src/x.ts:1,5-9",
        ] {
            assert_eq!(site_path(site), "src/x.ts", "{site}");
        }
        for whole in ["src/x.ts:render", "src/x.ts:", "src/x.ts:-5", ":44", ""] {
            assert_eq!(site_path(whole), whole);
        }
    }

    #[test]
    fn base64_matches_the_rfc_4648_vectors() {
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"foobar", "Zm9vYmFy"),
            (b"\xfb\xff\xfe", "+//+"),
        ] {
            assert_eq!(base64(bytes), text, "{bytes:?}");
        }
    }

    #[test]
    fn json_text_round_trips_and_reads_its_edge_cases() {
        for value in [
            JsonValue::Null,
            serde_json::json!("x"),
            serde_json::json!(["a", 1]),
        ] {
            let stored = TomlValue::String(encode_json_text(&value));
            assert_eq!(decode_json_text(Some(&stored)), value);
        }
        let not_json = TomlValue::String("plain text".into());
        assert_eq!(
            decode_json_text(Some(&not_json)),
            JsonValue::from("plain text")
        );
        assert_eq!(
            decode_json_text(Some(&TomlValue::Integer(3))),
            JsonValue::from(3)
        );
        assert_eq!(decode_json_text(None), JsonValue::Null);
    }

    #[test]
    fn navigate_json_walks_objects_and_arrays() {
        let v: JsonValue =
            serde_json::from_str(r#"{"permissions":{"allow":["a","b","c"]}}"#).unwrap();
        assert_eq!(
            navigate_json(&v, "permissions.allow.1"),
            Some(&JsonValue::String("b".to_string()))
        );
        assert_eq!(navigate_json(&v, "missing"), None);
        assert_eq!(navigate_json(&v, "permissions.deny"), None);
    }

    #[test]
    fn wildcard_projects_deps_refs_skipping_missing() {
        let row = serde_json::json!({
            "id": 1,
            "deps": [{ "ref": "a" }, { "id": 9 }, { "ref": "c" }, "bare"],
        });
        let paths = vec!["deps.*.ref".to_string(), "id".to_string()];
        assert_eq!(
            project(&row, &paths),
            serde_json::json!({ "deps.*.ref": ["a", "c"], "id": 1 })
        );
        let no_refs = serde_json::json!({ "deps": [{ "id": 9 }] });
        assert_eq!(
            project(&no_refs, &paths),
            serde_json::json!({ "deps.*.ref": [] })
        );
        let no_deps = serde_json::json!({ "id": 2 });
        assert_eq!(project(&no_deps, &paths), serde_json::json!({ "id": 2 }));
        let rows = [no_deps.clone(), no_refs.clone()];
        assert!(validate_paths(&rows, ["deps.*.ref"], "--select").is_ok());
        assert!(validate_paths(&[no_deps], ["deps.*.ref"], "--select").is_err());
    }

    #[test]
    fn an_array_step_fix_is_offered_only_when_it_resolves() {
        let rows = [serde_json::json!({
            "checks": [{ "name": "a", "ok": true }],
            "files": ["x.rs"],
        })];
        let err = validate_paths(&rows, ["checks", "checks.nme"], "--select")
            .unwrap_err()
            .to_string();
        assert!(err.ends_with("`checks.*` carries: name, ok"), "{err}");
        let err = validate_paths(&rows, ["files.name"], "--select")
            .unwrap_err()
            .to_string();
        assert!(err.ends_with("`files.*` holds no fields to name"), "{err}");
    }

    #[test]
    fn a_named_segment_into_an_array_is_refused_beside_a_valid_path() {
        let empty = serde_json::json!({ "ok": true, "findings": [] });
        let err = validate_paths(&[empty], ["ok", "findings.class"], "--select")
            .unwrap_err()
            .to_string();
        assert!(err.contains("did you mean `findings.*.class`?"), "{err}");

        let nested = [serde_json::json!({ "groups": [{ "deps": [{ "ref": "a" }] }] })];
        let err = validate_paths(&nested, ["groups.*.deps.ref"], "--get")
            .unwrap_err()
            .to_string();
        assert!(err.contains("`groups.*.deps.*.ref`"), "{err}");

        let err = validate_paths(&nested, ["groups.deps.ref"], "--get")
            .unwrap_err()
            .to_string();
        assert!(err.contains("did you mean `groups.*.deps.*.ref`?"), "{err}");
        let err = validate_paths(&nested, ["groups.deps"], "--rows")
            .unwrap_err()
            .to_string();
        assert!(err.contains("did you mean `groups.0.deps`?"), "{err}");

        assert!(validate_paths(&nested, ["groups.0.deps.0.ref"], "--get").is_ok());
        assert!(validate_paths(&nested, ["groups.*.deps.*.ref"], "--get").is_ok());
    }

    #[test]
    fn wildcard_over_object_values() {
        let v = serde_json::json!({
            "lanes": { "a": { "n": 1 }, "b": { "m": 0 }, "c": { "n": 3 } },
        });
        let ns: Vec<&JsonValue> = navigate_json_all(&v, "lanes.*.n");
        assert_eq!(ns, [&serde_json::json!(1), &serde_json::json!(3)]);
        assert_eq!(navigate_json_all(&v, "*").len(), 1);
        assert_eq!(navigate_json_all(&v, "lanes.*").len(), 3);
        assert!(navigate_json_all(&v, "lanes.*.z").is_empty());
        assert_eq!(navigate_json_all(&v, "lanes.b.m"), [&serde_json::json!(0)]);
    }

    #[test]
    fn wildcard_hint_suggests_item_summary() {
        let rows = [serde_json::json!({
            "item": { "id": "B-1", "summary": "s" },
            "verdict": "novel",
        })];
        let err = validate_paths(&rows, ["summary"], "--get")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "--get path `summary` matches no field; available fields: item, verdict; \
             did you mean `item.summary`?"
        );
        let err = validate_paths(&rows, ["nope"], "--get")
            .unwrap_err()
            .to_string();
        assert!(!err.contains("did you mean"), "{err}");
    }

    #[test]
    fn empty_rows_refuse_only_a_path_set_the_header_carries() {
        let report = serde_json::json!({ "ok": true, "findings": [] });
        let header = || {
            Some(RowHeader {
                report: &report,
                rows_field: "findings",
            })
        };
        let err = validate_row_paths(&[], header(), ["ok"], "--get")
            .unwrap_err()
            .to_string();
        assert_eq!(
            err,
            "--get path `ok` matches no field; available fields: (none); \
             it is a header field — add --header"
        );
        for paths in [
            vec!["class"],
            vec!["ok", "class"],
            vec!["findings"],
            vec!["findings.class"],
        ] {
            assert!(
                validate_row_paths(&[], header(), paths.iter().copied(), "--select").is_ok(),
                "{paths:?}"
            );
        }
        assert!(validate_row_paths(&[], None, ["ok"], "--get").is_ok());
    }

    /// `detable_to_json` over a borrowed `DeTable` must produce the same JSON
    /// shape as `toml_to_json` over an owned `TomlValue` for
    /// every scalar kind the flow schemas exercise (string, integer, float,
    /// bool, date, nested table, array-of-tables). Pins the borrowed
    /// fast-path byte-identical to the owned path so a regression in either
    /// converter surfaces immediately.
    #[test]
    fn detable_to_json_matches_toml_to_json_shape_for_every_scalar() {
        let src = r#"
schema_version = 1
last_updated = 2026-04-18
title = "mixed"
ratio = 1.25
ok = true
tags = ["a", "b"]

[[items]]
id = "R1"
file = "src/a.rs"
line = 10
first_flagged = 2026-04-08

[[items]]
id = "R2"
file = "src/b.rs"
line = 20
first_flagged = 2026-04-09

[nested.inner]
key = "value"
count = 3
"#;
        let owned: TomlValue = toml::from_str(src).unwrap();
        let owned_json = toml_to_json(&owned);

        let spanned = toml::de::DeTable::parse(src).unwrap();
        let borrowed_json = detable_to_json(spanned.get_ref()).unwrap();

        assert_eq!(
            owned_json, borrowed_json,
            "detable_to_json must match toml_to_json byte-for-byte; \
             owned={owned_json}, borrowed={borrowed_json}"
        );
    }

    /// Every number the owned parse rejects must fail the borrowed conversion
    /// too, naming the literal and its dotted path, rather than becoming null.
    #[test]
    fn detable_to_json_rejects_numbers_the_owned_parse_rejects() {
        for (src, literal, path) in [
            (
                "[[items]]\nline = 9_223_372_036_854_775_808\n",
                "9223372036854775808",
                "items.0.line",
            ),
            ("n = 0xffff_ffff_ffff_ffff\n", "0xffffffffffffffff", "n"),
            (
                "xs = [1, -9223372036854775809]\n",
                "-9223372036854775809",
                "xs.1",
            ),
            ("[t]\nf = 1e400\n", "1e400", "t.f"),
        ] {
            assert!(
                toml::from_str::<TomlValue>(src).is_err(),
                "owned parse must reject {src:?}"
            );
            let spanned = toml::de::DeTable::parse(src).unwrap();
            let err = format!("{:#}", detable_to_json(spanned.get_ref()).unwrap_err());
            assert!(
                err.contains(&format!("`{literal}` at `{path}`")),
                "error must name the literal and its path; got: {err}"
            );
        }
    }

    /// The range boundaries and explicit non-finite floats still convert,
    /// matching the owned path.
    #[test]
    fn detable_to_json_keeps_in_range_extremes() {
        let src = "max = 9223372036854775807\nmin = -9223372036854775808\n\
                   big = 1.7976931348623157e308\npos = inf\nnot = nan\n";
        let owned = toml_to_json(&toml::from_str::<TomlValue>(src).unwrap());
        let spanned = toml::de::DeTable::parse(src).unwrap();
        assert_eq!(detable_to_json(spanned.get_ref()).unwrap(), owned);
    }

    /// The live backlog row's date fields must serialise as bare TOML date
    /// literals, not quoted strings — `backlog compact --older-than` filters
    /// on `promoted` / `dismissed` and a string sorts as text. A compacted
    /// row's own two dates are absent from `DATE_KEYS` by design; they are
    /// pinned here as strings so re-adding them is a deliberate edit.
    #[test]
    fn backlog_date_keys_coerce() {
        let mut row = toml::Table::new();
        for key in ["promoted", "dismissed", "last_seen", "parked", "taken"] {
            let v = JsonValue::String("2026-09-01".into());
            row.insert(key.to_string(), maybe_date_coerce(key, &v).unwrap());
        }
        for key in ["terminal_date", "compacted_on"] {
            let v = JsonValue::String("2026-09-01".into());
            row.insert(key.to_string(), maybe_date_coerce(key, &v).unwrap());
        }
        let s = toml::to_string(&row).unwrap();
        for key in ["promoted", "dismissed", "last_seen", "parked", "taken"] {
            assert!(
                s.contains(&format!("{key} = 2026-09-01\n")),
                "{key} must serialise as a native TOML date; got:\n{s}"
            );
        }
        for key in ["terminal_date", "compacted_on"] {
            assert!(
                s.contains(&format!("{key} = \"2026-09-01\"\n")),
                "{key} is written natively by `backlog compact` and must not \
                 be coerced here; got:\n{s}"
            );
        }
    }

    /// A type-coercion error must enumerate the acceptable types (or the
    /// parse contract) so an agent reading it knows which RHS forms are
    /// accepted. `parse_scalar` for `ScalarType::Int` on a non-integer input
    /// names the i64 contract directly.
    #[test]
    fn error_message_type_coercion_enumerates_int_contract() {
        let err = parse_scalar("not-a-number", Some(ScalarType::Int))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("not-a-number")
                && err.contains("is not a valid int")
                && err.contains("i64"),
            "type-coercion error must name the bad input AND the i64 contract; got: {err}"
        );
    }

    /// `compare_typed` must reject a type-hint mismatch with an enumeration
    /// of the acceptable hints. Comparing an Integer field with `@string:42`
    /// is the canonical probe — the body parses as i64 (passes the parse
    /// step) but the type hint is rejected by the post-parse `matches!`
    /// check, whose bail message enumerates the acceptable numeric prefixes
    /// (`int, float`).
    #[test]
    fn error_message_type_coercion_enumerates_acceptable_type_hints() {
        let field = TomlValue::Integer(42);
        let err = compare_typed(&field, "@string:42").unwrap_err().to_string();
        assert!(
            err.contains("rejected") && err.contains("int") && err.contains("float"),
            "type-coercion error must enumerate the acceptable numeric hints; got: {err}"
        );
    }

    /// A path-shape error must quote the expected form. `set_at_path` on a
    /// non-numeric segment under an array parent names the array-index shape
    /// (`items.0.id`) so the caller sees a concrete example.
    #[test]
    fn error_message_path_shape_quotes_expected_array_index_form() {
        let mut root: TomlValue = toml::from_str(
            r#"
[[items]]
id = "R1"
"#,
        )
        .unwrap();
        // `items.notanindex.id` triggers the parent-array index-parse branch
        // because the parent traversal must convert `notanindex` to a usize
        // to descend into the array.
        let err = set_at_path(
            &mut root,
            "items.notanindex.id",
            TomlValue::String("x".into()),
        )
        .unwrap_err()
        .to_string();
        assert!(
            err.contains("not a valid array index") && err.contains("items.0"),
            "path-shape error must quote the expected array-index form; got: {err}"
        );
    }

    /// A partial-enum error extends the original message with actionable
    /// context: `set_at_path` on an out-of-bounds array index suggests the
    /// discovery command (`tomlctl get <file> <parent>`).
    #[test]
    fn error_message_partial_enum_array_oob_suggests_discovery_command() {
        // Build a doc with a small array under `items`, then attempt to set
        // an element at index 99 via a parent traversal that hits the
        // pre-final-segment OOB branch.
        let mut root: TomlValue = toml::from_str(
            r#"
[[items]]
id = "R1"
"#,
        )
        .unwrap();
        // Path `items.99.id` triggers the parent-array OOB branch because
        // the traversal must descend into `items[99]` to reach `id`.
        let err = set_at_path(&mut root, "items.99.id", TomlValue::String("x".into()))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("out of bounds") && err.contains("tomlctl get") && !err.contains("--path"),
            "partial-enum error must extend with discovery suggestion; got: {err}"
        );
    }
}
