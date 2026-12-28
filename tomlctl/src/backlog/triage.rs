//! `backlog triage` — status transitions and the companion fields each one
//! requires.
//!
//! Every transition rewrites the whole managed cluster through
//! `schema::clear_for_transition`, not just the pair it sets: `resolved` →
//! `dismissed` without clearing `resolved` / `resolution` would produce a row
//! `schema::validate` refuses. The promotion claim survives a move to
//! `resolved` or `dismissed` as history; `reopen` drops it. `take` and `park`
//! refuse a row at any status [`Transition::starts_from`] leaves out, so
//! neither can drop a claim unnoticed.
//!
//! A bulk sweep is all-or-nothing: every id is resolved and every rewritten
//! row validated before the first is stored, so one unknown id leaves the
//! file and its sidecar untouched. The `--ndjson` form carries a transition
//! per row through the same staging, so it shares that guarantee.

use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use super::add::{field_advisory, preview_doc};
use super::fields;
use super::schema;
use super::target::{Resolver, Target};
use crate::cli::{TriageMode, WriteIntegrityArgs};
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::io::{
    LAST_UPDATED, advise, item_id, items_array, items_array_mut, read_ndjson_source, relativise,
    repo_or_cwd_root, restamp,
};
use crate::items::{StaleOp, check_row_keys, parse_ndjson_batch, row_err, row_string};
use crate::layout;
use crate::output::print_json_compact;

/// The chosen mode with its companion value already resolved, so the write
/// path can no longer be handed a `--promote` without a `--to`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Transition {
    Promote(String),
    Dismiss(String),
    Resolve(String),
    Reopen(String),
    Take,
    Park(String),
}

impl Transition {
    fn name(&self) -> &'static str {
        match self {
            Self::Take => "take",
            Self::Park(_) => "park",
            Self::Promote(_) => "promote",
            Self::Dismiss(_) => "dismiss",
            Self::Resolve(_) => "resolve",
            Self::Reopen(_) => "reopen",
        }
    }

    fn status(&self) -> &'static str {
        match self {
            Self::Promote(_) => schema::STATUS_PROMOTED,
            Self::Dismiss(_) => schema::STATUS_DISMISSED,
            Self::Resolve(_) => schema::STATUS_RESOLVED,
            Self::Reopen(_) | Self::Take => schema::STATUS_OPEN,
            Self::Park(_) => schema::STATUS_PARKED,
        }
    }

    /// The date field to stamp (`None` for `reopen`, which lands on `open`
    /// and so may carry no terminal date), and the companion field with its
    /// value (`None` for `take`, which has nothing to explain).
    fn writes(&self) -> (Option<&'static str>, Option<(&'static str, &str)>) {
        match self {
            Self::Promote(v) => (
                Some(schema::FIELD_PROMOTED),
                Some((schema::FIELD_PROMOTED_TO, v)),
            ),
            Self::Dismiss(v) => (
                Some(schema::FIELD_DISMISSED),
                Some((schema::FIELD_DISMISS_REASON, v)),
            ),
            Self::Resolve(v) => (
                Some(schema::FIELD_RESOLVED),
                Some((schema::FIELD_RESOLUTION, v)),
            ),
            Self::Reopen(v) => (None, Some((schema::FIELD_REOPEN_RATIONALE, v))),
            Self::Take => (Some(schema::FIELD_TAKEN), None),
            Self::Park(v) => (
                Some(schema::FIELD_PARKED),
                Some((schema::FIELD_PARK_REASON, v)),
            ),
        }
    }

    /// The statuses a row may be at for this transition; `None` accepts any.
    fn starts_from(&self) -> Option<&'static [&'static str]> {
        match self {
            Self::Take => Some(&[schema::STATUS_OPEN, schema::STATUS_PARKED]),
            Self::Park(_) => Some(&[schema::STATUS_OPEN]),
            _ => None,
        }
    }

    fn ensure_starts_from(&self, row: &TomlValue) -> Result<()> {
        let Some(starts) = self.starts_from() else {
            return Ok(());
        };
        let status = row.get(schema::FIELD_STATUS).and_then(TomlValue::as_str);
        if status.is_some_and(|s| starts.contains(&s)) {
            return Ok(());
        }
        Err(tagged_arg_err(
            ErrorKind::Validation,
            "ids",
            format!(
                "{} is `{}`; --{} takes only a row at {}. Return it to `open` first with \
                 `backlog triage --reopen --rationale <TEXT>`",
                item_id(row).unwrap_or("the row"),
                status.unwrap_or("unknown"),
                self.name(),
                starts.join(" or "),
            ),
        ))
    }

    fn from_cli(
        mode: TriageMode,
        to: Option<String>,
        reason: Option<String>,
        resolution: Option<String>,
        rationale: Option<String>,
    ) -> Result<Self> {
        let TriageMode {
            promote,
            dismiss,
            resolve,
            reopen,
            take,
            park,
        } = mode;
        let given = [
            ("--to", "--promote", to.is_some()),
            ("--reason", "--dismiss and --park", reason.is_some()),
            ("--resolution", "--resolve", resolution.is_some()),
            ("--rationale", "--reopen", rationale.is_some()),
        ];
        // Text the mode would drop is refused, as an `--ndjson` row refuses it.
        let only = |mode_flag: &str, own: Option<&str>| {
            let stray = given
                .iter()
                .find(|(flag, _, present)| *present && Some(*flag) != own);
            match stray {
                None => Ok(()),
                Some((flag, owner, _)) => Err(tagged_err(
                    ErrorKind::Validation,
                    None,
                    format!(
                        "`backlog triage {mode_flag}` does not store `{flag}`, which belongs to \
                         {owner}"
                    ),
                )),
            }
        };
        match (promote, dismiss, resolve, reopen, take, park) {
            (true, false, false, false, false, false) => {
                only("--promote", Some("--to"))?;
                Ok(Self::Promote(companion(to, "--promote", "--to")?))
            }
            (false, true, false, false, false, false) => {
                only("--dismiss", Some("--reason"))?;
                Ok(Self::Dismiss(companion(reason, "--dismiss", "--reason")?))
            }
            (false, false, true, false, false, false) => {
                only("--resolve", Some("--resolution"))?;
                Ok(Self::Resolve(companion(
                    resolution,
                    "--resolve",
                    "--resolution",
                )?))
            }
            (false, false, false, true, false, false) => {
                only("--reopen", Some("--rationale"))?;
                Ok(Self::Reopen(companion(
                    rationale,
                    "--reopen",
                    "--rationale",
                )?))
            }
            (false, false, false, false, true, false) => {
                only("--take", None)?;
                Ok(Self::Take)
            }
            (false, false, false, false, false, true) => {
                only("--park", Some("--reason"))?;
                Ok(Self::Park(companion(reason, "--park", "--reason")?))
            }
            _ => Err(tagged_err(
                ErrorKind::Validation,
                None,
                "`backlog triage` takes exactly one of --promote, --dismiss, --resolve, --reopen, \
                 --take, --park (or --ndjson <SRC> for a transition per row)",
            )),
        }
    }
}

/// A backlog transition the library facade offers, with the companion text
/// it writes. Promotion stays CLI-only: its target needs flow resolution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BacklogTriage {
    Dismiss { reason: String },
    Reopen { rationale: String },
    Resolve { resolution: String },
    Take,
    Park { reason: String },
}

impl From<BacklogTriage> for Transition {
    fn from(t: BacklogTriage) -> Self {
        match t {
            BacklogTriage::Dismiss { reason } => Self::Dismiss(reason),
            BacklogTriage::Reopen { rationale } => Self::Reopen(rationale),
            BacklogTriage::Resolve { resolution } => Self::Resolve(resolution),
            BacklogTriage::Take => Self::Take,
            BacklogTriage::Park { reason } => Self::Park(reason),
        }
    }
}

/// A blank companion is a missing one: `schema::validate` reads `""` as
/// absent, so accepting it would only defer the rejection to the validator.
fn companion(value: Option<String>, mode_flag: &str, flag: &str) -> Result<String> {
    match value {
        Some(v) if !v.trim().is_empty() => Ok(v),
        _ => Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("`backlog triage {mode_flag}` requires a non-empty `{flag}`"),
        )),
    }
}

fn rewrite(row: &mut TomlValue, t: &Transition, today: toml::value::Datetime) -> Result<()> {
    let table = row.as_table_mut().ok_or_else(|| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("`[[{}]]` entry is not a table", schema::ARRAY_BACKLOG),
        )
    })?;
    let (date_field, companion) = t.writes();
    schema::clear_for_transition(table, t.status());
    // `insert` keeps an existing key in place under `preserve_order`, so
    // re-running the same transition does not reshuffle the row.
    table.insert(
        schema::FIELD_STATUS.to_string(),
        TomlValue::String(t.status().to_string()),
    );
    if let Some(field) = date_field {
        table.insert(field.to_string(), TomlValue::Datetime(today));
    }
    if let Some((field, value)) = companion {
        table.insert(field.to_string(), TomlValue::String(value.to_string()));
    }
    if *t == Transition::Take {
        table.insert(
            schema::FIELD_NEED.to_string(),
            TomlValue::String(schema::NEED_READY.to_string()),
        );
        table.remove(schema::FIELD_WAITS_ON);
    }
    Ok(())
}

/// Resolve one row and record what delivered it. The row is validated here;
/// storing it is the caller's.
pub(crate) fn resolve_with_link(
    row: &mut TomlValue,
    resolution: &str,
    link: &schema::ResolutionLink,
    today: toml::value::Datetime,
) -> Result<()> {
    rewrite(row, &Transition::Resolve(resolution.to_string()), today)?;
    if let Some(table) = row.as_table_mut() {
        link.write_to(table);
    }
    schema::validate(&toml_to_json(row)).map_err(|e| e.into_tagged(None))
}

/// Transition every named id, or none of them: ids are resolved and their
/// rewritten rows validated up front, and only then is anything stored.
/// A duplicate id is `check`'s to report rather than triage's to refuse, so
/// an id matching two rows transitions both.
fn apply_transition(
    doc: &mut TomlValue,
    ids: &[String],
    t: &Transition,
    today: toml::value::Datetime,
) -> Result<()> {
    let pairs: Vec<(&str, &Transition)> = ids.iter().map(|id| (id.as_str(), t)).collect();
    apply_rows(doc, &pairs, today)
}

/// [`apply_transition`] with a transition per id, under the same
/// all-or-nothing staging. A row reached twice keeps its first transition.
fn apply_rows(
    doc: &mut TomlValue,
    pairs: &[(&str, &Transition)],
    today: toml::value::Datetime,
) -> Result<()> {
    let mut targets: Vec<(usize, &Transition)> = Vec::new();
    for &(id, t) in pairs {
        let mut found = false;
        for (index, item) in items_array(doc, schema::ARRAY_BACKLOG).iter().enumerate() {
            if item_id(item) != Some(id) {
                continue;
            }
            found = true;
            if !targets.iter().any(|&(i, _)| i == index) {
                targets.push((index, t));
            }
        }
        if !found {
            let rule = "triage only transitions live `[[backlog]]` rows";
            return Err(tagged_arg_err(
                ErrorKind::NotFound,
                "ids",
                schema::missing_live_row(doc, id, rule),
            ));
        }
    }

    let mut staged: Vec<(usize, TomlValue)> = Vec::with_capacity(targets.len());
    for &(index, t) in &targets {
        let mut row = items_array(doc, schema::ARRAY_BACKLOG)[index].clone();
        t.ensure_starts_from(&row)?;
        rewrite(&mut row, t, today)?;
        schema::validate(&toml_to_json(&row)).map_err(|e| e.into_tagged(None))?;
        staged.push((index, row));
    }

    let rows = items_array_mut(doc, schema::ARRAY_BACKLOG)?;
    for (index, row) in staged {
        rows[index] = row;
    }
    restamp(doc, LAST_UPDATED, today)
}

/// Where a promotion target was given. `--external` and `--allow-closed` are
/// refused beside `--ndjson`, so a batch row's refusal names another remedy.
#[derive(Clone, Copy)]
enum PromotedBy {
    Flags { external: bool, allow_closed: bool },
    BatchRow,
}

/// The `promoted_to` value for a `--to` argument or a batch row's `promote`.
/// A value already spelled `external:<text>` passes without `external`, and is
/// not prefixed twice with it.
fn promotion_target(resolver: &Resolver, raw: &str, by: PromotedBy) -> Result<String> {
    let target = match resolver.resolve(raw) {
        t @ Target::External(_) => t,
        _ if matches!(by, PromotedBy::Flags { external: true, .. }) => {
            Target::External(raw.to_string())
        }
        Target::Unknown(v) => {
            let remedy = match by {
                PromotedBy::Flags { .. } => "pass --external".to_string(),
                PromotedBy::BatchRow => {
                    format!("spell the row's `promote` value `external:{v}`")
                }
            };
            return Err(tagged_arg_err(
                ErrorKind::NotFound,
                "to",
                format!(
                    "no flow `{v}` — leave the item open and plan it with \
                     `/plan --from <ids>`, or {remedy}"
                ),
            ));
        }
        t => t,
    };
    if let Target::Flow { slug, status, .. } = &target
        && target.is_closed()
    {
        let remedy = match by {
            PromotedBy::Flags {
                allow_closed: true, ..
            } => return Ok(target.stored_value()),
            PromotedBy::Flags { .. } => "pass --allow-closed to promote into it".to_string(),
            PromotedBy::BatchRow => format!(
                "promote the item in a call of its own, with \
                 `--promote --to {slug} --allow-closed`"
            ),
        };
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "to",
            format!("flow `{slug}` is at `{status}`; {remedy}"),
        ));
    }
    Ok(target.stored_value())
}

/// The ids whose rows hold every `(field, value)` of `expected`, plus one
/// stale record per id that is gone (on `id`, found `null`) or differs, on the
/// first field that does. Every row carrying a repeated id must match for that
/// id to pass.
fn filter_on(
    doc: &TomlValue,
    ids: &[String],
    expected: &[(&str, &str)],
) -> (Vec<String>, Vec<StaleOp>) {
    let mut passed: Vec<String> = Vec::new();
    let mut stale: Vec<StaleOp> = Vec::new();
    for id in ids {
        if passed.contains(id) || stale.iter().any(|s| &s.id == id) {
            continue;
        }
        let rows: Vec<&TomlValue> = items_array(doc, schema::ARRAY_BACKLOG)
            .iter()
            .filter(|item| item_id(item) == Some(id.as_str()))
            .collect();
        if rows.is_empty() {
            stale.push(StaleOp {
                id: id.clone(),
                field: "id".into(),
                expected: JsonValue::String(id.clone()),
                found: JsonValue::Null,
            });
            continue;
        }
        let mismatch = rows.iter().find_map(|row| {
            expected.iter().find_map(|&(field, value)| {
                let found = row.get(field).and_then(TomlValue::as_str);
                (found != Some(value)).then(|| (field, value, json!(found)))
            })
        });
        match mismatch {
            Some((field, value, found)) => stale.push(StaleOp {
                id: id.clone(),
                field: field.into(),
                expected: json!(value),
                found,
            }),
            None => passed.push(id.clone()),
        }
    }
    (passed, stale)
}

/// The publication advisories for the text each move stores, led by its row's
/// id and also printed to stderr.
fn advise_on<'a>(moves: impl IntoIterator<Item = (&'a str, &'a Transition)>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (id, transition) in moves {
        let Some((name, value)) = transition.writes().1 else {
            continue;
        };
        if !fields::field(name).is_some_and(|field| field.scanned) {
            continue;
        }
        if let Some(advisory) = field_advisory(name, value) {
            let line = format!("{id}: {advisory}");
            if !out.contains(&line) {
                advise!("tomlctl: {line}");
                out.push(line);
            }
        }
    }
    out
}

/// Applies `transition` to the store under `root` and returns the envelope
/// the CLI prints. With `expect_status`, only the ids still at that status
/// move, the envelope gains `applied` and `skipped_stale`, and nothing is
/// written when none move; without it the call is all-or-nothing.
pub(crate) fn triage_value(
    root: &Path,
    ids: &[String],
    transition: &Transition,
    expect_status: Option<&str>,
    integrity: &WriteIntegrityArgs,
) -> Result<JsonValue> {
    let expected = expect_status.map(|status| [(schema::FIELD_STATUS, status)]);
    triage_expecting(
        root,
        ids,
        transition,
        expected.as_ref().map(|fields| &fields[..]),
        integrity,
    )
}

/// What a row holds while the flow `slug` claims it.
fn claim_of(slug: &str) -> [(&'static str, &str); 2] {
    [
        (schema::FIELD_STATUS, schema::STATUS_PROMOTED),
        (schema::FIELD_PROMOTED_TO, slug),
    ]
}

/// Reopens those of `ids` that the flow `slug` claims, returning
/// [`triage_value`]'s envelope for a call with an expected status. An item
/// promoted elsewhere or no longer promoted is left as it is.
pub(crate) fn release_claims(
    root: &Path,
    ids: &[String],
    slug: &str,
    rationale: &str,
    integrity: &WriteIntegrityArgs,
) -> Result<JsonValue> {
    triage_expecting(
        root,
        ids,
        &Transition::Reopen(rationale.to_string()),
        Some(&claim_of(slug)),
        integrity,
    )
}

/// Those of `ids` that the flow `slug` claims, or all of them when the
/// backlog cannot be read to tell.
pub(crate) fn claimed_by(
    root: &Path,
    ids: &[String],
    slug: &str,
    integrity: &WriteIntegrityArgs,
) -> Vec<String> {
    match schema::read_for_preview(&root.join(layout::BACKLOG_STORE), integrity) {
        Ok(doc) => filter_on(&doc, ids, &claim_of(slug)).0,
        Err(_) => ids.to_vec(),
    }
}

/// [`triage_value`] with any fields as the condition, read under the same
/// lock as the write.
fn triage_expecting(
    root: &Path,
    ids: &[String],
    transition: &Transition,
    expected: Option<&[(&str, &str)]>,
    integrity: &WriteIntegrityArgs,
) -> Result<JsonValue> {
    let path = root.join(layout::BACKLOG_STORE);
    let today = crate::time::today_toml_date()?;
    let mut applied: Vec<String> = Vec::new();
    let mut stale: Vec<StaleOp> = Vec::new();
    let write = schema::mutate_store(&path, integrity, |doc| {
        let Some(expected) = expected else {
            apply_transition(doc, ids, transition, today)?;
            return Ok(true);
        };
        let (passed, skipped) = filter_on(doc, ids, expected);
        stale = skipped;
        if passed.is_empty() {
            return Ok(false);
        }
        apply_transition(doc, &passed, transition, today)?;
        applied = passed;
        Ok(true)
    })?;
    let moved = if expected.is_some() {
        applied.as_slice()
    } else {
        ids
    };
    let advisories = advise_on(moved.iter().map(|id| (id.as_str(), transition)));
    let mut out = json!({
        "ok": true,
        "transition": transition.name(),
        "ids": ids,
        "path": relativise(root, &path),
        "advisories": advisories,
    });
    if let Transition::Promote(to) = transition {
        out["to"] = json!(to);
    }
    if expected.is_some() {
        out["applied"] = json!(applied);
        out["skipped_stale"] = stale.iter().map(StaleOp::to_json).collect();
    }
    write.report_into(&mut out);
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn dispatch(
    ids: Vec<String>,
    mode: TriageMode,
    to: Option<String>,
    reason: Option<String>,
    resolution: Option<String>,
    rationale: Option<String>,
    external: bool,
    allow_closed: bool,
    expect_status: Option<String>,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let transition = Transition::from_cli(mode, to, reason, resolution, rationale)?;
    let root = repo_or_cwd_root()?;
    let transition = match transition {
        Transition::Promote(raw) => {
            // Ahead of the lookup, so a `--to` naming the skipped flow fails
            // after the line saying why.
            let resolver = Resolver::new(&root)?;
            resolver.advise_skipped();
            let by = PromotedBy::Flags {
                external,
                allow_closed,
            };
            Transition::Promote(promotion_target(&resolver, &raw, by)?)
        }
        other => other,
    };
    let out = triage_value(
        &root,
        &ids,
        &transition,
        expect_status.as_deref(),
        &integrity,
    )?;
    print_json_compact(&out)
}

const MODE_KEYS: [&str; 6] = ["promote", "dismiss", "resolve", "reopen", "take", "park"];
const ROW_KEYS: [&str; 9] = [
    "id",
    "promote",
    "dismiss",
    "resolve",
    "reopen",
    "take",
    "park",
    "rationale",
    "expect_status",
];

/// One `--ndjson` row: an id, its transition, and the status it must still
/// be at to move.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BatchRow {
    id: String,
    transition: Transition,
    expect_status: Option<String>,
}

fn companion_name(mode: &str) -> &'static str {
    match mode {
        "promote" => "target flow slug or external reference",
        "dismiss" | "park" => "reason",
        "resolve" => "resolution",
        _ => "rationale",
    }
}

/// The row's single mode key holds its companion text, or `true` for `take`,
/// which has none. `reopen` may instead be `true` beside a `rationale`, the
/// spelling the flag form uses.
fn row_transition(
    line: usize,
    row: &serde_json::Map<String, JsonValue>,
    mode: &str,
) -> Result<Transition> {
    let rationale = row.get("rationale");
    if mode == "take" {
        return match (row.get(mode), rationale) {
            (Some(JsonValue::Bool(true)), None) => Ok(Transition::Take),
            _ => Err(row_err(
                line,
                "`take` must be `true` and carries no text of its own",
            )),
        };
    }
    if rationale.is_some() && mode != "reopen" {
        return Err(row_err(
            line,
            format!(
                "`rationale` is the `reopen` companion; a `{mode}` row carries its text as the `{mode}` value"
            ),
        ));
    }
    let text = match (row.get(mode), rationale) {
        (Some(JsonValue::String(s)), None) => s.as_str(),
        (Some(JsonValue::Bool(true)), Some(JsonValue::String(s))) => s.as_str(),
        (Some(JsonValue::String(_)), Some(_)) => {
            return Err(row_err(
                line,
                "give the reopen rationale once: as the `reopen` value, or as `rationale` beside `\"reopen\": true`",
            ));
        }
        _ => {
            return Err(row_err(
                line,
                format!("`{mode}` must be its {} as a string", companion_name(mode)),
            ));
        }
    };
    if text.trim().is_empty() {
        return Err(row_err(
            line,
            format!("`{mode}` needs a non-empty {}", companion_name(mode)),
        ));
    }
    let text = text.to_string();
    Ok(match mode {
        "promote" => Transition::Promote(text),
        "dismiss" => Transition::Dismiss(text),
        "resolve" => Transition::Resolve(text),
        "park" => Transition::Park(text),
        _ => Transition::Reopen(text),
    })
}

/// Parse every row before the store is read, so a malformed row fails the
/// batch with nothing written. `default_expect` fills a row's missing
/// `expect_status`.
fn parse_batch(text: &str, default_expect: Option<&str>) -> Result<Vec<BatchRow>> {
    let objects = parse_ndjson_batch(text)?;
    let mut first_line: std::collections::BTreeMap<String, usize> = Default::default();
    let mut rows = Vec::with_capacity(objects.len());
    for (line, row) in objects {
        check_row_keys(line, &row, &ROW_KEYS)?;
        let id = match row.get("id") {
            Some(JsonValue::String(s)) if !s.trim().is_empty() => s.clone(),
            _ => return Err(row_err(line, "needs a non-empty string `id`")),
        };
        if let Some(first) = first_line.get(&id) {
            return Err(row_err(
                line,
                format!("{id} is already named on line {first}; a batch names each id once"),
            ));
        }
        first_line.insert(id.clone(), line);
        let modes: Vec<&str> = MODE_KEYS
            .iter()
            .copied()
            .filter(|k| row.contains_key(*k))
            .collect();
        let [mode] = modes.as_slice() else {
            let got = if modes.is_empty() {
                "none".to_string()
            } else {
                modes.join(", ")
            };
            return Err(row_err(
                line,
                format!("takes exactly one of {}; got {got}", MODE_KEYS.join(", ")),
            ));
        };
        let transition = row_transition(line, &row, mode)?;
        let expect_status = row_string(line, "expect_status", row.get("expect_status"))?
            .or_else(|| default_expect.map(str::to_string));
        rows.push(BatchRow {
            id,
            transition,
            expect_status,
        });
    }
    Ok(rows)
}

/// Rows whose `expect_status` no longer holds are skipped as stale; the rest
/// move together or not at all. Returns the ids that moved and the stale
/// records.
fn apply_batch(
    doc: &mut TomlValue,
    rows: &[BatchRow],
    today: toml::value::Datetime,
) -> Result<(Vec<String>, Vec<StaleOp>)> {
    let mut pending: Vec<(&str, &Transition)> = Vec::new();
    let mut stale: Vec<StaleOp> = Vec::new();
    for row in rows {
        if let Some(expected) = &row.expect_status {
            let expected = [(schema::FIELD_STATUS, expected.as_str())];
            let (passed, skipped) = filter_on(doc, std::slice::from_ref(&row.id), &expected);
            stale.extend(skipped);
            if passed.is_empty() {
                continue;
            }
        }
        pending.push((row.id.as_str(), &row.transition));
    }
    if !pending.is_empty() {
        apply_rows(doc, &pending, today)?;
    }
    let applied = pending.iter().map(|(id, _)| (*id).to_string()).collect();
    Ok((applied, stale))
}

/// Applies a parsed batch to the store under `root` and returns the envelope
/// the CLI prints: the id-list form's keys, with `transition` the shared mode
/// name (`mixed` when rows differ) and a `rows` entry per row.
fn triage_batch_value(
    root: &Path,
    rows: &[BatchRow],
    dry_run: bool,
    integrity: &WriteIntegrityArgs,
) -> Result<JsonValue> {
    let path = root.join(layout::BACKLOG_STORE);
    let today = crate::time::today_toml_date()?;
    let mut write = None;
    let (applied, stale) = if dry_run {
        apply_batch(&mut preview_doc(&path, integrity)?, rows, today)?
    } else {
        let mut outcome = None;
        write = Some(schema::mutate_store(&path, integrity, |doc| {
            let result = apply_batch(doc, rows, today)?;
            let wrote = !result.0.is_empty();
            outcome = Some(result);
            Ok(wrote)
        })?);
        outcome.expect("the closure runs on every success path")
    };

    let first = rows[0].transition.name();
    let transition = if rows.iter().all(|r| r.transition.name() == first) {
        first
    } else {
        "mixed"
    };
    let per_row: Vec<JsonValue> = rows
        .iter()
        .map(|r| {
            let mut v = json!({"id": r.id, "transition": r.transition.name()});
            if let Transition::Promote(to) = &r.transition {
                v["to"] = json!(to);
            }
            v
        })
        .collect();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let advisories = advise_on(
        rows.iter()
            .filter(|r| applied.contains(&r.id))
            .map(|r| (r.id.as_str(), &r.transition)),
    );
    let mut out = json!({
        "ok": true,
        "transition": transition,
        "ids": ids,
        "path": relativise(root, &path),
        "rows": per_row,
        "advisories": advisories,
    });
    if rows.iter().any(|r| r.expect_status.is_some()) {
        out["applied"] = json!(applied);
        out["skipped_stale"] = stale.iter().map(StaleOp::to_json).collect();
    }
    if dry_run {
        out["dry_run"] = json!(true);
    }
    if let Some(write) = write {
        write.report_into(&mut out);
    }
    Ok(out)
}

/// `backlog triage --ndjson`: every row is validated, and every promotion
/// target resolved, before the store is locked.
pub(crate) fn dispatch_batch(
    src: &str,
    expect_status: Option<String>,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let mut rows = parse_batch(&read_ndjson_source(src)?, expect_status.as_deref())?;
    let root = repo_or_cwd_root()?;
    if rows
        .iter()
        .any(|r| matches!(r.transition, Transition::Promote(_)))
    {
        let resolver = Resolver::new(&root)?;
        resolver.advise_skipped();
        for row in &mut rows {
            if let Transition::Promote(raw) = &row.transition {
                let to = promotion_target(&resolver, raw, PromotedBy::BatchRow)
                    .with_context(|| format!("--ndjson row for {}", row.id))?;
                row.transition = Transition::Promote(to);
            }
        }
    }
    let out = triage_batch_value(&root, &rows, dry_run, &integrity)?;
    print_json_compact(&out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::with_root;
    use std::path::{Path, PathBuf};

    const STORE: &str = r#"schema_version = 2
last_updated = 2026-08-01

[[backlog]]
id = "B-aaaaaaaa"
kind = "defect"
summary = "first"
area = "tomlctl/src/io.rs"
status = "open"
created = 2026-08-01
last_seen = 2026-08-01
seen_count = 1
fingerprints = ["aaaaaaaaaaaaaaaa"]

[[backlog]]
id = "B-bbbbbbbb"
kind = "debt"
summary = "second"
area = ""
status = "open"
created = 2026-08-01
last_seen = 2026-08-01
seen_count = 1
fingerprints = ["bbbbbbbbbbbbbbbb"]

[[backlog]]
id = "B-cccccccc"
kind = "question"
summary = "third"
area = ""
status = "open"
created = 2026-08-01
last_seen = 2026-08-01
seen_count = 1
fingerprints = ["cccccccccccccccc"]

[[compacted]]
id = "B-dddddddd"
fingerprints = ["dddddddddddddddd"]
summary = "aged out"
kind = "defect"
area = ""
status = "resolved"
terminal_date = 2026-01-01
terminal_reason = "fixed"
compacted_on = 2026-06-01
"#;

    fn store() -> TomlValue {
        toml::from_str(STORE).unwrap()
    }

    fn today() -> toml::value::Datetime {
        "2026-09-02".parse().unwrap()
    }

    fn row<'a>(doc: &'a TomlValue, id: &str) -> &'a toml::Table {
        items_array(doc, schema::ARRAY_BACKLOG)
            .iter()
            .find(|item| item_id(item) == Some(id))
            .and_then(TomlValue::as_table)
            .unwrap()
    }

    fn field(doc: &TomlValue, id: &str, name: &str) -> Option<String> {
        row(doc, id).get(name).map(ToString::to_string)
    }

    fn kind_of(err: &anyhow::Error) -> &'static str {
        err.downcast_ref::<crate::errors::TaggedError>()
            .map_or("other", |tagged| tagged.kind.as_str())
    }

    fn arg_of(err: &anyhow::Error) -> Option<&'static str> {
        err.downcast_ref::<crate::errors::TaggedError>()
            .and_then(|tagged| tagged.arg)
    }

    fn assert_valid(doc: &TomlValue, id: &str) {
        let item = TomlValue::Table(row(doc, id).clone());
        assert_eq!(
            schema::validate(&toml_to_json(&item)),
            Ok(()),
            "{id} must satisfy its status cluster"
        );
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn each_transition_writes_its_status_date_and_companion() {
        let cases = [
            (
                Transition::Promote("alpha".into()),
                schema::STATUS_PROMOTED,
                Some(schema::FIELD_PROMOTED),
                schema::FIELD_PROMOTED_TO,
            ),
            (
                Transition::Dismiss("not worth it".into()),
                schema::STATUS_DISMISSED,
                Some(schema::FIELD_DISMISSED),
                schema::FIELD_DISMISS_REASON,
            ),
            (
                Transition::Resolve("fixed in 960677b".into()),
                schema::STATUS_RESOLVED,
                Some(schema::FIELD_RESOLVED),
                schema::FIELD_RESOLUTION,
            ),
            (
                Transition::Reopen("resurfaced on CI".into()),
                schema::STATUS_OPEN,
                None,
                schema::FIELD_REOPEN_RATIONALE,
            ),
            (
                Transition::Park("not this quarter".into()),
                schema::STATUS_PARKED,
                Some(schema::FIELD_PARKED),
                schema::FIELD_PARK_REASON,
            ),
            (
                Transition::Take,
                schema::STATUS_OPEN,
                Some(schema::FIELD_TAKEN),
                schema::FIELD_NEED,
            ),
        ];
        for (transition, status, date_field, companion_field) in cases {
            let mut doc = store();
            apply_transition(&mut doc, &ids(&["B-aaaaaaaa"]), &transition, today()).unwrap();
            assert_eq!(
                field(&doc, "B-aaaaaaaa", schema::FIELD_STATUS).as_deref(),
                Some(format!("\"{status}\"").as_str())
            );
            match date_field {
                Some(f) => assert_eq!(
                    field(&doc, "B-aaaaaaaa", f).as_deref(),
                    Some("2026-09-02"),
                    "{status} must stamp `{f}`"
                ),
                None => {
                    for f in schema::TERMINAL_DATE_FIELDS {
                        assert_eq!(field(&doc, "B-aaaaaaaa", f), None);
                    }
                }
            }
            assert!(
                field(&doc, "B-aaaaaaaa", companion_field).is_some(),
                "{status} must write `{companion_field}`"
            );
            assert_valid(&doc, "B-aaaaaaaa");
            assert_eq!(
                doc.get(LAST_UPDATED).map(ToString::to_string).as_deref(),
                Some("2026-09-02")
            );
        }
    }

    #[test]
    fn reopen_clears_the_terminal_date_and_companion() {
        let mut doc = store();
        apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa"]),
            &Transition::Promote("alpha".into()),
            today(),
        )
        .unwrap();
        apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa"]),
            &Transition::Reopen("plan was shelved".into()),
            today(),
        )
        .unwrap();
        assert_eq!(field(&doc, "B-aaaaaaaa", schema::FIELD_PROMOTED), None);
        assert_eq!(field(&doc, "B-aaaaaaaa", schema::FIELD_PROMOTED_TO), None);
        assert_eq!(
            field(&doc, "B-aaaaaaaa", schema::FIELD_REOPEN_RATIONALE).as_deref(),
            Some("\"plan was shelved\"")
        );
        assert_valid(&doc, "B-aaaaaaaa");
    }

    fn promote_then(t: &Transition) -> TomlValue {
        let mut doc = store();
        apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa"]),
            &Transition::Promote("some-flow".into()),
            today(),
        )
        .unwrap();
        apply_transition(&mut doc, &ids(&["B-aaaaaaaa"]), t, today()).unwrap();
        doc
    }

    #[test]
    fn resolve_and_dismiss_keep_the_promotion_claim() {
        for t in [
            Transition::Resolve("shipped".into()),
            Transition::Dismiss("dropped".into()),
        ] {
            let doc = promote_then(&t);
            assert_eq!(
                field(&doc, "B-aaaaaaaa", schema::FIELD_PROMOTED).as_deref(),
                Some("2026-09-02"),
                "{}",
                t.name()
            );
            assert_eq!(
                field(&doc, "B-aaaaaaaa", schema::FIELD_PROMOTED_TO).as_deref(),
                Some("\"some-flow\""),
                "{}",
                t.name()
            );
            assert_valid(&doc, "B-aaaaaaaa");
        }
    }

    fn link() -> schema::ResolutionLink {
        schema::ResolutionLink {
            flow: "some-flow".into(),
            tasks: vec!["add-the-thing".into()],
            commits: vec!["abc1234".into()],
        }
    }

    #[test]
    fn resolve_with_link_writes_the_link_and_keeps_the_claim() {
        let doc = promote_then(&Transition::Promote("some-flow".into()));
        let mut item = TomlValue::Table(row(&doc, "B-aaaaaaaa").clone());
        resolve_with_link(&mut item, "shipped", &link(), today()).unwrap();
        let table = item.as_table().unwrap();
        assert_eq!(
            table.get(schema::FIELD_STATUS).and_then(TomlValue::as_str),
            Some(schema::STATUS_RESOLVED)
        );
        assert_eq!(
            table
                .get(schema::FIELD_RESOLVED_FLOW)
                .and_then(TomlValue::as_str),
            Some("some-flow")
        );
        assert!(table.contains_key(schema::FIELD_RESOLVED_TASKS));
        assert!(table.contains_key(schema::FIELD_RESOLVED_COMMITS));
        assert!(table.contains_key(schema::FIELD_PROMOTED_TO));
    }

    #[test]
    fn a_linked_resolved_row_re_dismissed_drops_the_link() {
        let mut doc = store();
        let rows = items_array_mut(&mut doc, schema::ARRAY_BACKLOG).unwrap();
        resolve_with_link(&mut rows[0], "shipped", &link(), today()).unwrap();
        apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa"]),
            &Transition::Dismiss("was never ours".into()),
            today(),
        )
        .unwrap();
        for f in schema::RESOLUTION_LINK_FIELDS {
            assert_eq!(field(&doc, "B-aaaaaaaa", f), None, "`{f}` must be dropped");
        }
        assert_valid(&doc, "B-aaaaaaaa");
    }

    #[test]
    fn dismiss_after_resolve_clears_the_resolved_pair() {
        let mut doc = store();
        apply_transition(
            &mut doc,
            &ids(&["B-bbbbbbbb"]),
            &Transition::Resolve("fixed upstream".into()),
            today(),
        )
        .unwrap();
        apply_transition(
            &mut doc,
            &ids(&["B-bbbbbbbb"]),
            &Transition::Dismiss("was never ours".into()),
            today(),
        )
        .unwrap();
        assert_eq!(field(&doc, "B-bbbbbbbb", schema::FIELD_RESOLVED), None);
        assert_eq!(field(&doc, "B-bbbbbbbb", schema::FIELD_RESOLUTION), None);
        assert_eq!(
            field(&doc, "B-bbbbbbbb", schema::FIELD_DISMISS_REASON).as_deref(),
            Some("\"was never ours\"")
        );
        assert_valid(&doc, "B-bbbbbbbb");
    }

    #[test]
    fn a_terminal_transition_drops_a_stale_reopen_rationale() {
        let mut doc = store();
        apply_transition(
            &mut doc,
            &ids(&["B-cccccccc"]),
            &Transition::Reopen("came back".into()),
            today(),
        )
        .unwrap();
        apply_transition(
            &mut doc,
            &ids(&["B-cccccccc"]),
            &Transition::Resolve("fixed for real".into()),
            today(),
        )
        .unwrap();
        assert_eq!(
            field(&doc, "B-cccccccc", schema::FIELD_REOPEN_RATIONALE),
            None
        );
        assert_valid(&doc, "B-cccccccc");
    }

    #[test]
    fn an_unknown_id_in_a_bulk_call_mutates_nothing() {
        let mut doc = store();
        let before = doc.clone();
        let err = apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa", "B-nosuchid", "B-bbbbbbbb"]),
            &Transition::Dismiss("sweep".into()),
            today(),
        )
        .unwrap_err();
        assert_eq!(kind_of(&err), "not_found", "{err:#}");
        assert_eq!(arg_of(&err), Some("ids"), "{err:#}");
        assert_eq!(doc, before);
    }

    #[test]
    fn a_row_failing_validation_mid_batch_leaves_the_sweep_unwritten() {
        let hand_edited = format!("{STORE}\n[[backlog]]\nid = \"B-eeeeeeee\"\nstatus = \"open\"\n");
        let mut doc: TomlValue = toml::from_str(&hand_edited).unwrap();
        let before = doc.clone();
        let err = apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa", "B-eeeeeeee"]),
            &Transition::Dismiss("sweep".into()),
            today(),
        )
        .unwrap_err();
        assert_eq!(kind_of(&err), "validation", "{err:#}");
        assert_eq!(doc, before, "the earlier row must not be stored");
    }

    #[test]
    fn a_compacted_only_id_is_not_found() {
        let mut doc = store();
        let before = doc.clone();
        let err = apply_transition(
            &mut doc,
            &ids(&["B-dddddddd"]),
            &Transition::Dismiss("sweep".into()),
            today(),
        )
        .unwrap_err();
        assert_eq!(kind_of(&err), "not_found");
        assert_eq!(arg_of(&err), Some("ids"), "{err:#}");
        assert!(format!("{err:#}").contains("compacted"), "{err:#}");
        assert_eq!(doc, before);
    }

    #[test]
    fn a_bulk_dismiss_applies_to_every_id() {
        let mut doc = store();
        apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa", "B-bbbbbbbb", "B-cccccccc"]),
            &Transition::Dismiss("stale capture sweep".into()),
            today(),
        )
        .unwrap();
        for id in ["B-aaaaaaaa", "B-bbbbbbbb", "B-cccccccc"] {
            assert_eq!(
                field(&doc, id, schema::FIELD_STATUS).as_deref(),
                Some("\"dismissed\""),
                "{id}"
            );
            assert_eq!(
                field(&doc, id, schema::FIELD_DISMISSED).as_deref(),
                Some("2026-09-02")
            );
            assert_valid(&doc, id);
        }
    }

    #[test]
    fn a_repeated_id_is_applied_once_and_is_not_a_miss() {
        let mut doc = store();
        apply_transition(
            &mut doc,
            &ids(&["B-aaaaaaaa", "B-aaaaaaaa"]),
            &Transition::Dismiss("sweep".into()),
            today(),
        )
        .unwrap();
        assert_eq!(
            field(&doc, "B-aaaaaaaa", schema::FIELD_STATUS).as_deref(),
            Some("\"dismissed\"")
        );
    }

    #[test]
    fn a_mode_without_its_companion_is_rejected() {
        let cases = [
            ("promote", "--to"),
            ("dismiss", "--reason"),
            ("resolve", "--resolution"),
            ("reopen", "--rationale"),
            ("park", "--reason"),
        ];
        for (name, flag) in cases {
            let err = Transition::from_cli(mode(name), None, None, None, None).unwrap_err();
            assert_eq!(kind_of(&err), "validation");
            assert!(format!("{err:#}").contains(flag), "{err:#}");
        }
    }

    #[test]
    fn text_that_belongs_to_another_mode_is_refused() {
        const FLAGS: [&str; 4] = ["--to", "--reason", "--resolution", "--rationale"];
        for (name, own) in [
            ("promote", Some("--to")),
            ("dismiss", Some("--reason")),
            ("resolve", Some("--resolution")),
            ("reopen", Some("--rationale")),
            ("take", None),
            ("park", Some("--reason")),
        ] {
            let with = |stray: Option<&str>| {
                let [to, reason, resolution, rationale] = FLAGS.map(|flag| {
                    (Some(flag) == own || Some(flag) == stray).then(|| "text".to_string())
                });
                Transition::from_cli(mode(name), to, reason, resolution, rationale)
            };
            assert!(with(None).is_ok(), "{name}");
            for stray in FLAGS.into_iter().filter(|flag| Some(*flag) != own) {
                let err = with(Some(stray)).unwrap_err();
                assert_eq!(kind_of(&err), "validation");
                let msg = format!("{err:#}");
                assert!(
                    msg.contains(&format!("--{name}")) && msg.contains(stray),
                    "{msg}"
                );
            }
        }
    }

    #[test]
    fn a_blank_companion_counts_as_missing() {
        let err = Transition::from_cli(mode("dismiss"), None, Some("   ".into()), None, None)
            .unwrap_err();
        assert_eq!(kind_of(&err), "validation");
    }

    #[test]
    fn two_mode_flags_conflict_at_the_parser() {
        use clap::Parser;
        let parsed = crate::test_support::on_cli_stack(|| {
            crate::cli::Cli::try_parse_from([
                "tomlctl",
                "backlog",
                "triage",
                "B-x",
                "--dismiss",
                "--resolve",
                "--reason",
                "r",
                "--resolution",
                "r",
            ])
        });
        // `Cli` is not `Debug`, so `unwrap_err` is unavailable here.
        let Err(err) = parsed else {
            panic!("two mode flags must not parse");
        };
        assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
    }

    /// Seed the store under a throwaway sandbox root and hand back its path.
    fn seed(root: &Path) -> PathBuf {
        let file = root.join(".claude").join("backlog.toml");
        std::fs::write(&file, STORE).unwrap();
        file
    }

    fn write_args() -> WriteIntegrityArgs {
        WriteIntegrityArgs {
            allow_outside: false,
            no_write_integrity: false,
            verify_integrity: false,
            strict_integrity: false,
            no_create: false,
        }
    }

    fn mode(flag: &str) -> TriageMode {
        TriageMode {
            promote: flag == "promote",
            dismiss: flag == "dismiss",
            resolve: flag == "resolve",
            reopen: flag == "reopen",
            take: flag == "take",
            park: flag == "park",
        }
    }

    #[test]
    fn a_missing_companion_leaves_the_file_byte_identical() {
        let (err, bytes, sidecar) = with_root(|root| {
            let file = seed(root);
            let err = dispatch(
                ids(&["B-aaaaaaaa"]),
                mode("promote"),
                None,
                None,
                None,
                None,
                false,
                false,
                None,
                write_args(),
            )
            .unwrap_err();
            (
                err,
                std::fs::read(&file).unwrap(),
                file.with_extension("toml.sha256").exists(),
            )
        });
        assert_eq!(kind_of(&err), "validation", "{err:#}");
        assert_eq!(bytes, STORE.as_bytes());
        assert!(!sidecar);
    }

    #[test]
    fn an_unknown_id_leaves_the_file_byte_identical() {
        let (err, bytes) = with_root(|root| {
            let file = seed(root);
            let err = dispatch(
                ids(&["B-aaaaaaaa", "B-nosuchid"]),
                mode("dismiss"),
                None,
                Some("sweep".into()),
                None,
                None,
                false,
                false,
                None,
                write_args(),
            )
            .unwrap_err();
            (err, std::fs::read(&file).unwrap())
        });
        assert_eq!(kind_of(&err), "not_found", "{err:#}");
        assert_eq!(bytes, STORE.as_bytes());
    }

    #[test]
    fn dispatch_persists_the_transition_through_the_store_path() {
        let (text, sidecar) = with_root(|root| {
            let file = seed(root);
            dispatch(
                ids(&["B-bbbbbbbb"]),
                mode("resolve"),
                None,
                None,
                Some("fixed in 960677b".into()),
                None,
                false,
                false,
                None,
                write_args(),
            )
            .unwrap();
            (
                std::fs::read_to_string(&file).unwrap(),
                file.with_file_name("backlog.toml.sha256").exists(),
            )
        });
        let doc: TomlValue = toml::from_str(&text).unwrap();
        assert_eq!(
            field(&doc, "B-bbbbbbbb", schema::FIELD_STATUS).as_deref(),
            Some("\"resolved\"")
        );
        assert_eq!(
            field(&doc, "B-bbbbbbbb", schema::FIELD_RESOLUTION).as_deref(),
            Some("\"fixed in 960677b\"")
        );
        assert_valid(&doc, "B-bbbbbbbb");
        assert!(sidecar);
    }

    #[test]
    fn expect_status_moves_only_the_rows_still_at_it() {
        let (out, text) = with_root(|root| {
            let file = seed(root);
            triage_value(
                root,
                &ids(&["B-aaaaaaaa"]),
                &Transition::Dismiss("first pass".into()),
                None,
                &write_args(),
            )
            .unwrap();
            let out = triage_value(
                root,
                &ids(&["B-aaaaaaaa", "B-bbbbbbbb", "B-nosuchid"]),
                &Transition::Resolve("fixed".into()),
                Some(schema::STATUS_OPEN),
                &write_args(),
            )
            .unwrap();
            (out, std::fs::read_to_string(&file).unwrap())
        });
        assert_eq!(out["applied"], json!(["B-bbbbbbbb"]));
        assert_eq!(
            out["skipped_stale"],
            json!([
                {"id": "B-aaaaaaaa", "field": "status", "expected": "open", "found": "dismissed"},
                {"id": "B-nosuchid", "field": "id", "expected": "B-nosuchid", "found": null},
            ])
        );
        let doc: TomlValue = toml::from_str(&text).unwrap();
        assert_eq!(
            field(&doc, "B-aaaaaaaa", schema::FIELD_STATUS).as_deref(),
            Some("\"dismissed\"")
        );
        assert_eq!(
            field(&doc, "B-bbbbbbbb", schema::FIELD_STATUS).as_deref(),
            Some("\"resolved\"")
        );
        assert_valid(&doc, "B-bbbbbbbb");
    }

    #[test]
    fn expect_status_with_nothing_to_move_writes_nothing() {
        let (out, bytes, sidecar) = with_root(|root| {
            let file = seed(root);
            let out = triage_value(
                root,
                &ids(&["B-aaaaaaaa", "B-nosuchid"]),
                &Transition::Reopen("back".into()),
                Some(schema::STATUS_DISMISSED),
                &write_args(),
            )
            .unwrap();
            (
                out,
                std::fs::read(&file).unwrap(),
                file.with_file_name("backlog.toml.sha256").exists(),
            )
        });
        assert_eq!(out["applied"], json!([]));
        assert_eq!(out["skipped_stale"].as_array().map(Vec::len), Some(2));
        assert_eq!(bytes, STORE.as_bytes());
        assert!(!sidecar);
    }

    #[test]
    fn releasing_claims_reopens_only_what_the_flow_holds() {
        let all = ids(&["B-aaaaaaaa", "B-bbbbbbbb", "B-cccccccc"]);
        let (held, out, text) = with_root(|root| {
            let file = seed(root);
            for (id, flow) in [("B-aaaaaaaa", "alpha"), ("B-bbbbbbbb", "beta")] {
                let to = Transition::Promote(flow.into());
                triage_value(root, &ids(&[id]), &to, None, &write_args()).unwrap();
            }
            let held = claimed_by(root, &all, "alpha", &write_args());
            let out = release_claims(root, &all, "alpha", "dropped", &write_args()).unwrap();
            (held, out, std::fs::read_to_string(&file).unwrap())
        });
        assert_eq!(held, ["B-aaaaaaaa"]);
        assert_eq!(out["applied"], json!(["B-aaaaaaaa"]));
        assert_eq!(
            out["skipped_stale"],
            json!([
                {"id": "B-bbbbbbbb", "field": "promoted_to", "expected": "alpha", "found": "beta"},
                {"id": "B-cccccccc", "field": "status", "expected": "promoted", "found": "open"},
            ])
        );
        let doc: TomlValue = toml::from_str(&text).unwrap();
        assert_eq!(
            field(&doc, "B-bbbbbbbb", schema::FIELD_PROMOTED_TO).as_deref(),
            Some("\"beta\"")
        );
        assert_valid(&doc, "B-aaaaaaaa");
    }

    #[test]
    fn without_expect_status_the_envelope_names_no_stale_ids() {
        let out = with_root(|root| {
            seed(root);
            triage_value(
                root,
                &ids(&["B-aaaaaaaa"]),
                &Transition::Dismiss("dropped".into()),
                None,
                &write_args(),
            )
            .unwrap()
        });
        assert_eq!(
            out,
            json!({
                "ok": true,
                "transition": "dismiss",
                "ids": ["B-aaaaaaaa"],
                "path": ".claude/backlog.toml",
                "advisories": [],
            })
        );
    }

    #[test]
    fn a_triage_row_with_two_stray_keys_names_both() {
        let row = json!({"id": "B-aaaaaaaa", "resolve": "fixed", "resolutoin": "a", "nope": "b"});
        let message = parse_batch(&row.to_string(), None).unwrap_err().to_string();
        assert!(message.contains("`resolutoin`"), "{message}");
        assert!(message.contains("`nope`"), "{message}");
    }

    #[test]
    fn stored_companion_text_is_scanned_for_what_it_would_publish() {
        let leak = "seen under /home/someone/x";
        let (flag_form, batch) = with_root(|root| {
            seed(root);
            let flag_form = triage_value(
                root,
                &ids(&["B-aaaaaaaa", "B-nosuchid"]),
                &Transition::Dismiss(leak.into()),
                Some(schema::STATUS_OPEN),
                &write_args(),
            )
            .unwrap();
            let rows = parse_batch(
                &[
                    json!({"id": "B-aaaaaaaa", "resolve": leak, "expect_status": "open"}),
                    json!({"id": "B-bbbbbbbb", "park": leak}),
                    json!({"id": "B-cccccccc", "resolve": "fixed"}),
                ]
                .map(|row| row.to_string())
                .join("\n"),
                None,
            )
            .unwrap();
            let batch = triage_batch_value(root, &rows, false, &write_args()).unwrap();
            (flag_form, batch)
        });
        // A row left where it was stores nothing, so it raises no line.
        for (out, id, named) in [
            (&flag_form, "B-aaaaaaaa", "`dismiss_reason`"),
            (&batch, "B-bbbbbbbb", "`park_reason`"),
        ] {
            let lines = out["advisories"].as_array().unwrap();
            let [line] = lines.as_slice() else {
                panic!("expected one advisory, got {lines:?}");
            };
            let line = line.as_str().unwrap();
            assert!(line.starts_with(&format!("{id}: ")), "{line}");
            assert!(line.contains(named), "{line}");
            assert!(!line.contains("someone"), "{line}");
        }
    }

    fn seed_flow(root: &Path, slug: &str, status: &str) {
        crate::test_support::write(
            root,
            &format!(".claude/flows/{slug}/context.toml"),
            format!("status = \"{status}\"\nplan_path = \"docs/plans/{slug}.md\"\n").as_bytes(),
        );
    }

    /// Promote `B-aaaaaaaa` through `dispatch` and read back its `promoted_to`.
    fn promote(root: &Path, to: &str, external: bool, allow_closed: bool) -> Result<String> {
        dispatch(
            ids(&["B-aaaaaaaa"]),
            mode("promote"),
            Some(to.into()),
            None,
            None,
            None,
            external,
            allow_closed,
            None,
            write_args(),
        )?;
        let text = std::fs::read_to_string(root.join(".claude").join("backlog.toml")).unwrap();
        let doc: TomlValue = toml::from_str(&text).unwrap();
        Ok(row(&doc, "B-aaaaaaaa")
            .get(schema::FIELD_PROMOTED_TO)
            .and_then(TomlValue::as_str)
            .unwrap()
            .to_string())
    }

    #[test]
    fn an_unknown_promotion_target_is_not_found_and_writes_nothing() {
        let (err, bytes) = with_root(|root| {
            let file = seed(root);
            let err = promote(root, "task-store-polish", false, false).unwrap_err();
            (err, std::fs::read(&file).unwrap())
        });
        assert_eq!(kind_of(&err), "not_found", "{err:#}");
        assert_eq!(arg_of(&err), Some("to"), "{err:#}");
        assert!(format!("{err:#}").contains("--external"), "{err:#}");
        assert_eq!(bytes, STORE.as_bytes());
    }

    #[test]
    fn external_stores_the_prefixed_value_exactly_once() {
        with_root(|root| {
            seed(root);
            assert_eq!(
                promote(root, "task-store-polish", true, false).unwrap(),
                "external:task-store-polish"
            );
            assert_eq!(
                promote(root, "external:GH-12", true, false).unwrap(),
                "external:GH-12"
            );
        });
    }

    #[test]
    fn a_closed_flow_is_refused_unless_allow_closed() {
        with_root(|root| {
            seed(root);
            seed_flow(root, "parked", "complete");
            let err = promote(root, "parked", false, false).unwrap_err();
            assert_eq!(kind_of(&err), "validation", "{err:#}");
            assert_eq!(arg_of(&err), Some("to"), "{err:#}");
            assert!(format!("{err:#}").contains("`complete`"), "{err:#}");
            assert_eq!(promote(root, "parked", false, true).unwrap(), "parked");
        });
    }

    #[test]
    fn a_plan_path_is_not_found_even_when_a_flow_binds_it() {
        let (err, bytes) = with_root(|root| {
            let file = seed(root);
            seed_flow(root, "alpha", "in-progress");
            crate::test_support::write(root, "docs/plans/alpha.md", b"# Plan\n");
            let err = promote(root, "docs/plans/alpha.md", false, false).unwrap_err();
            (err, std::fs::read(&file).unwrap())
        });
        assert_eq!(kind_of(&err), "not_found", "{err:#}");
        assert_eq!(arg_of(&err), Some("to"), "{err:#}");
        assert_eq!(bytes, STORE.as_bytes());
    }
}
