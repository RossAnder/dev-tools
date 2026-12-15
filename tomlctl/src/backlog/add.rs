//! `backlog add` — capture a discovery, or bump an already-known one.
//!
//! Identity is content-derived, so "is this already known" is answered by the
//! fingerprint rather than by the caller: the same discovery captured twice
//! folds onto one row. `--on-duplicate` chooses what folding means.
//!
//! `add_item` is the whole decision, and it takes a `&mut TomlValue` rather
//! than a path: the live write runs it inside `schema::mutate_store`'s lock
//! and `--dry-run` runs it against a clone, so the preview and the write
//! cannot disagree about what would happen.

use std::path::Path;

use anyhow::{Context, Result, anyhow};
use serde_json::{Map as JsonMap, Value as JsonValue};
use toml::Value as TomlValue;

use super::fields::{self, Content, Field, Given, Shape, Writer};
use super::ids;
use super::schema::{
    self, ARRAY_BACKLOG, ARRAY_COMPACTED, BacklogError, FIELD_AREA, FIELD_BASE_SHA, FIELD_CONTEXT,
    FIELD_CREATED, FIELD_DEDUP_ID, FIELD_DUPLICATE_OF, FIELD_EVIDENCE, FIELD_FINGERPRINTS,
    FIELD_FLOW, FIELD_FOCUS, FIELD_ID, FIELD_KIND, FIELD_LAST_SEEN, FIELD_LAST_UPDATED,
    FIELD_ORIGIN, FIELD_PROBLEM, FIELD_RELATED, FIELD_SEEN_COUNT, FIELD_STATUS, FIELD_SUMMARY,
    FIELD_SUPERSEDES, FIELD_TAGS, KIND_UNSORTED, ROW_KINDS, STATUS_OPEN,
};
use crate::cli::{OnDuplicate, WriteIntegrityArgs};
use crate::convert::{json_to_toml, json_type_name, toml_to_json};
use crate::errors::{ErrorKind, TaggedError, tagged_err};
use crate::io::advise;
use crate::io::{self, OnMissing, items_array, items_array_mut, on_missing_for, read_json_arg};
use crate::items::MutationPlan;
use crate::output::{build_dry_run_plan_envelope, print_json_compact};

/// Payload fields read into `AddRequest`'s named slots; every other accepted
/// key rides in `extra` and is written verbatim.
const CONSUMED_FIELDS: [&str; 10] = [
    FIELD_KIND,
    FIELD_SUMMARY,
    FIELD_AREA,
    FIELD_TAGS,
    FIELD_STATUS,
    FIELD_ORIGIN,
    FIELD_FLOW,
    FIELD_PROBLEM,
    FIELD_EVIDENCE,
    FIELD_RELATED,
];

/// A replayed `dedup_id` is dropped as any minted field is.
const RETIRED_KEYS: [&str; 1] = [FIELD_DEDUP_ID];

/// The first payload key that names no live-row field, if any. Refused rather
/// than stored, so a typo'd key cannot land as a stray field.
fn unknown_payload_key(map: &JsonMap<String, JsonValue>) -> Option<&str> {
    map.keys()
        .map(String::as_str)
        .find(|key| !RETIRED_KEYS.contains(key) && !fields::field(key).is_some_and(Field::is_live))
}

/// A caller's `kind` as the row stores it, the tag that keeps a name outside
/// the vocabulary, and the advisory to raise for one. No kind at all is
/// unsorted without a word.
pub(super) fn settle_kind(raw: &str) -> (String, Option<String>, Option<String>) {
    if raw.is_empty() || ROW_KINDS.contains(&raw) {
        let kind = if raw.is_empty() { KIND_UNSORTED } else { raw };
        return (kind.to_string(), None, None);
    }
    (
        KIND_UNSORTED.to_string(),
        Some(raw.to_string()),
        Some(format!(
            "unknown backlog kind `{raw}` — recorded as `{KIND_UNSORTED}`, tagged `{raw}`"
        )),
    )
}

/// Resolve the commit a capture is made against: an explicit `--base-sha` wins,
/// `--auto-base-sha` asks git, and neither records nothing.
///
/// Auto-resolution is deliberately best-effort. Outside a repo, on an unborn
/// HEAD, or with no git on PATH there is no answer, and a capture is worth more
/// than its provenance — so the field is dropped rather than the add failing.
pub(super) fn resolve_base_sha(explicit: Option<String>, auto: bool) -> Option<String> {
    if let Some(sha) = explicit {
        return Some(sha);
    }
    if !auto {
        return None;
    }
    let out = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sha = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!sha.is_empty()).then_some(sha)
}

/// One capture, resolved from either the flags or a `--json` payload. `kind`
/// is already settled and `today` already resolved, so `add_item` is a
/// pure function of this plus the document.
pub(super) struct AddRequest {
    kind: String,
    /// One line per retired or unknown spelling the caller used, carried so
    /// `advisories` can put it in the envelope, which is where a caller
    /// reading a pipe sees it.
    respelled: Vec<String>,
    summary: String,
    area: String,
    tags: Vec<String>,
    status: String,
    origin: Option<String>,
    flow: Option<String>,
    problem: Option<String>,
    /// Commit the capture was made against, when the caller recorded one.
    /// `None` writes no field, which is what every pre-existing row looks like.
    base_sha: Option<String>,
    evidence: Vec<String>,
    related: Vec<String>,
    /// Fields the caller gave that have no slot above. Disjoint from the rest
    /// by construction.
    extra: toml::Table,
    on_duplicate: OnDuplicate,
    today: toml::value::Datetime,
    /// Capture instant (UTC, `Z`) written to `created` and `last_seen`.
    stamp: toml::value::Datetime,
}

pub(super) enum AddOutcome {
    Added { id: String, fingerprint: String },
    Bumped { id: String, seen_count: i64 },
    Skipped { id: String },
}

impl AddOutcome {
    pub(super) fn id(&self) -> &str {
        match self {
            Self::Added { id, .. } | Self::Bumped { id, .. } | Self::Skipped { id } => id,
        }
    }

    /// The per-capture envelope keys `add` and `add-many` share, appended to
    /// `out` in their stable order.
    pub(super) fn extend_envelope(&self, out: &mut JsonMap<String, JsonValue>) {
        let (action, detail): (&str, Option<(&str, JsonValue)>) = match self {
            Self::Added { fingerprint, .. } => {
                ("added", Some(("fingerprint", fingerprint.as_str().into())))
            }
            Self::Bumped { seen_count, .. } => {
                ("bumped", Some(("seen_count", (*seen_count).into())))
            }
            Self::Skipped { .. } => ("skipped", None),
        };
        out.insert("action".to_string(), action.into());
        out.insert("id".to_string(), self.id().into());
        if let Some((key, value)) = detail {
            out.insert(key.to_string(), value);
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn dispatch(
    summary: Option<String>,
    kind: Option<String>,
    area: Option<String>,
    tag: Vec<String>,
    evidence: Vec<String>,
    related: Vec<String>,
    origin: Option<String>,
    flow: Option<String>,
    base_sha: Option<String>,
    auto_base_sha: bool,
    set: Vec<String>,
    set_file: Vec<String>,
    on_duplicate: OnDuplicate,
    json: Option<String>,
    dry_run: bool,
    integrity: WriteIntegrityArgs,
) -> Result<()> {
    let file = schema::backlog_path()?;
    let req = build_request(
        &file,
        summary,
        kind,
        area,
        tag,
        evidence,
        related,
        origin,
        flow,
        base_sha,
        auto_base_sha,
        set,
        set_file,
        on_duplicate,
        json,
    )?;
    // Also carried in the success envelope below: a capture that ships a
    // credential to every clone is the one advisory whose loss on a pipe is
    // worse than the stderr line it would otherwise emit there.
    let advisories = advisories(&req);
    for advisory in &advisories {
        advise!("tomlctl: {advisory}");
    }

    if dry_run {
        let mut doc = preview_doc(&file, &integrity)?;
        let outcome = add_item(&mut doc, &req, &file)?;
        // The preview rides the same advisories as the write it previews: a
        // caller using `--dry-run` as its review step would otherwise see
        // strictly less than one that skipped the review. The live envelope's
        // `action`/`id` keys ride along too, so one `--template` reads both.
        let mut envelope = build_dry_run_plan_envelope(&preview_plan(doc, [&outcome]));
        if let Some(map) = envelope.as_object_mut() {
            outcome.extend_envelope(map);
            map.insert("advisories".to_string(), serde_json::json!(advisories));
        }
        return print_json_compact(&envelope);
    }

    let mut outcome: Option<AddOutcome> = None;
    let write = schema::mutate_store(&file, &integrity, |doc| {
        let result = add_item(doc, &req, &file)?;
        // `skip` must leave the file AND its sidecar untouched.
        let persist = !matches!(result, AddOutcome::Skipped { .. });
        outcome = Some(result);
        Ok(persist)
    })?;

    let outcome =
        outcome.ok_or_else(|| anyhow!("backlog add reached the write path without a decision"))?;
    let mut envelope = JsonMap::new();
    envelope.insert("ok".to_string(), true.into());
    outcome.extend_envelope(&mut envelope);
    if matches!(outcome, AddOutcome::Added { .. }) {
        let path = io::relativise(&io::repo_or_cwd_root()?, &file);
        envelope.insert("created".to_string(), write.created.into());
        envelope.insert("path".to_string(), serde_json::json!(path));
    }
    envelope.insert("advisories".to_string(), serde_json::json!(advisories));
    let mut envelope = JsonValue::Object(envelope);
    write.report_into(&mut envelope);
    print_json_compact(&envelope)
}

/// Apply one capture to `doc`. Mutates nothing on the `skip` and `fail`
/// branches, so a caller that declines to persist leaves a doc identical to
/// the one it read.
pub(super) fn add_item(doc: &mut TomlValue, req: &AddRequest, file: &Path) -> Result<AddOutcome> {
    resolve_related(doc, req, file)?;
    let fingerprint = ids::fingerprint(&req.area, &req.summary);

    if let Some(idx) = ids::position_to_fold(doc, &fingerprint) {
        let id = stored_id(doc, ARRAY_BACKLOG, idx);
        return match req.on_duplicate {
            OnDuplicate::Skip => Ok(AddOutcome::Skipped { id }),
            OnDuplicate::Fail => Err(tagged_err(
                ErrorKind::Validation,
                Some(file.to_path_buf()),
                format!(
                    "backlog item \"{id}\" already carries fingerprint {fingerprint}; \
                     re-run with --on-duplicate bump or skip"
                ),
            )),
            OnDuplicate::Bump => {
                stamp_root(doc, req.today)?;
                let seen_count = bump_row(
                    doc,
                    idx,
                    &Sighting {
                        stamp: req.stamp,
                        tags: &req.tags,
                        evidence: &req.evidence,
                        related: &req.related,
                    },
                )?;
                Ok(AddOutcome::Bumped { id, seen_count })
            }
        };
    }

    // An aged-out item was decided once, so minting it again would lose that
    // answer. Name the incumbent instead.
    if let Some(idx) = ids::position_of(doc, ARRAY_COMPACTED, &fingerprint) {
        let id = stored_id(doc, ARRAY_COMPACTED, idx);
        return Err(tagged_err(
            ErrorKind::Validation,
            Some(file.to_path_buf()),
            format!(
                "backlog item \"{id}\" carries fingerprint {fingerprint} in [[compacted]] — this \
                 discovery was decided and aged out; inspect it with `backlog show {id}`. No \
                 verb restores a compacted row: if that decision no longer holds, capture the \
                 new situation under a different summary and pass `--related {id}`"
            ),
        ));
    }

    let id = ids::mint_id(doc, &fingerprint);
    let row = build_row(req, &id, &fingerprint);
    schema::validate(&toml_to_json(&row)).map_err(|e| e.into_tagged(Some(file.to_path_buf())))?;
    stamp_root(doc, req.today)?;
    items_array_mut(doc, ARRAY_BACKLOG)?.push(row);
    schema::validate_ids_unique(doc).map_err(|e| e.into_tagged(Some(file.to_path_buf())))?;
    Ok(AddOutcome::Added { id, fingerprint })
}

/// A capture's relation fields may only name ids that resolve, the same rule
/// `relate` enforces on its endpoints. Compacted rows count here — an id that
/// aged out is still a real pointer — and the check runs before any mutation,
/// so a typo leaves the document untouched.
fn resolve_related(doc: &TomlValue, req: &AddRequest, file: &Path) -> Result<()> {
    let edges = [FIELD_DUPLICATE_OF, FIELD_SUPERSEDES]
        .into_iter()
        .filter_map(|field| req.extra.get(field)?.as_str());
    for wanted in req.related.iter().map(String::as_str).chain(edges) {
        let known = [ARRAY_BACKLOG, ARRAY_COMPACTED].into_iter().any(|array| {
            items_array(doc, array)
                .iter()
                .any(|row| row.get(FIELD_ID).and_then(TomlValue::as_str) == Some(wanted))
        });
        if !known {
            return Err(tagged_err(
                ErrorKind::NotFound,
                Some(file.to_path_buf()),
                format!("no backlog item with id \"{wanted}\""),
            ));
        }
    }
    Ok(())
}

fn stored_id(doc: &TomlValue, array: &str, idx: usize) -> String {
    items_array(doc, array)[idx]
        .get(FIELD_ID)
        .and_then(TomlValue::as_str)
        .unwrap_or_default()
        .to_string()
}

pub(super) fn stamp_root(doc: &mut TomlValue, today: toml::value::Datetime) -> Result<()> {
    let root = doc
        .as_table_mut()
        .context("backlog.toml root is not a table")?;
    root.insert(FIELD_LAST_UPDATED.to_string(), TomlValue::Datetime(today));
    Ok(())
}

/// What meeting a known item again adds to its row.
pub(super) struct Sighting<'a> {
    pub(super) stamp: toml::value::Datetime,
    pub(super) tags: &'a [String],
    pub(super) evidence: &'a [String],
    pub(super) related: &'a [String],
}

/// Fold a repeat sighting into an existing row: counters and the arrays move,
/// `summary` and `status` do not — a bump says the item was met again, not
/// what it is or what was decided about it.
pub(super) fn bump_row(doc: &mut TomlValue, idx: usize, sighting: &Sighting) -> Result<i64> {
    let row = items_array_mut(doc, ARRAY_BACKLOG)?
        .get_mut(idx)
        .and_then(TomlValue::as_table_mut)
        .ok_or_else(|| anyhow!("backlog row {idx} is not a table"))?;
    let seen_count = row
        .get(FIELD_SEEN_COUNT)
        .and_then(TomlValue::as_integer)
        .unwrap_or(1)
        .saturating_add(1);
    row.insert(FIELD_SEEN_COUNT.to_string(), TomlValue::Integer(seen_count));
    row.insert(
        FIELD_LAST_SEEN.to_string(),
        TomlValue::Datetime(sighting.stamp),
    );
    union_into(row, FIELD_TAGS, sighting.tags);
    union_into(row, FIELD_EVIDENCE, sighting.evidence);
    union_into(row, FIELD_RELATED, sighting.related);
    Ok(seen_count)
}

fn union_into(row: &mut toml::Table, field: &str, incoming: &[String]) {
    if incoming.is_empty() {
        return;
    }
    let mut merged: Vec<TomlValue> = row
        .get(field)
        .and_then(TomlValue::as_array)
        .cloned()
        .unwrap_or_default();
    for value in incoming {
        if !merged
            .iter()
            .any(|held| held.as_str() == Some(value.as_str()))
        {
            merged.push(TomlValue::String(value.clone()));
        }
    }
    row.insert(field.to_string(), TomlValue::Array(merged));
}

fn build_row(req: &AddRequest, id: &str, fingerprint: &str) -> TomlValue {
    let mut row = toml::Table::new();
    row.insert(FIELD_ID.to_string(), TomlValue::String(id.to_string()));
    row.insert(FIELD_KIND.to_string(), TomlValue::String(req.kind.clone()));
    row.insert(
        FIELD_SUMMARY.to_string(),
        TomlValue::String(req.summary.clone()),
    );
    row.insert(FIELD_AREA.to_string(), TomlValue::String(req.area.clone()));
    row.insert(FIELD_TAGS.to_string(), string_array(&req.tags));
    row.insert(
        FIELD_STATUS.to_string(),
        TomlValue::String(req.status.clone()),
    );
    row.insert(FIELD_CREATED.to_string(), TomlValue::Datetime(req.stamp));
    row.insert(FIELD_LAST_SEEN.to_string(), TomlValue::Datetime(req.stamp));
    row.insert(FIELD_SEEN_COUNT.to_string(), TomlValue::Integer(1));
    row.insert(
        FIELD_FINGERPRINTS.to_string(),
        string_array(&[fingerprint.to_string()]),
    );
    for (field, value) in [
        (FIELD_ORIGIN, &req.origin),
        (FIELD_FLOW, &req.flow),
        (FIELD_PROBLEM, &req.problem),
        (FIELD_BASE_SHA, &req.base_sha),
    ] {
        if let Some(value) = value {
            row.insert(field.to_string(), TomlValue::String(value.clone()));
        }
    }
    for (field, values) in [
        (FIELD_EVIDENCE, &req.evidence),
        (FIELD_RELATED, &req.related),
    ] {
        if !values.is_empty() {
            row.insert(field.to_string(), string_array(values));
        }
    }
    for (field, value) in &req.extra {
        row.insert(field.clone(), value.clone());
    }
    TomlValue::Table(row)
}

fn string_array(values: &[String]) -> TomlValue {
    TomlValue::Array(values.iter().cloned().map(TomlValue::String).collect())
}

/// Token prefixes that carry a credential often enough to be worth a look.
const CREDENTIAL_MARKERS: [&str; 6] = ["ghp_", "gho_", "sk-", "AKIA", "Bearer ", "-----BEGIN"];

/// Path shapes that only exist on the machine that captured them.
const LOCAL_PATH_MARKERS: [&str; 2] = ["/Users/", "/home/"];

/// A marker counts only where a token starts, so ordinary prose — "task-",
/// "risk-" — does not read as the `sk-` shape.
fn carries_marker(value: &str, marker: &str) -> bool {
    value.match_indices(marker).any(|(at, _)| {
        at == 0 || {
            let before = value.as_bytes()[at - 1];
            !before.is_ascii_alphanumeric() && before != b'_'
        }
    })
}

fn looks_machine_local(value: &str) -> bool {
    LOCAL_PATH_MARKERS.iter().any(|m| value.contains(m))
        || value
            .as_bytes()
            .windows(3)
            .any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && w[2] == b'\\')
}

/// The advisory for one stored `field` value that reads as a credential or a
/// machine-local path. Names the field only, never echoing the value.
pub(super) fn field_advisory(field: &str, value: &str) -> Option<String> {
    let shape = if CREDENTIAL_MARKERS.iter().any(|m| carries_marker(value, m)) {
        "a credential"
    } else if looks_machine_local(value) {
        "a machine-local path"
    } else {
        return None;
    };
    Some(format!(
        "`{field}` looks like {shape}; .claude/backlog.toml is tracked and ships to every clone"
    ))
}

/// One line per respelled key or `kind` and per field value that reads as a
/// credential or a machine-local path. Pure and advisory: the store is a
/// tracked file in a public repository, so the caller is told what it is about
/// to publish and the write proceeds regardless — the prose rule, not this
/// scan, is the control.
pub(super) fn advisories(req: &AddRequest) -> Vec<String> {
    let mut out = req.respelled.clone();
    let mut scan = |field: &str, value: &str| out.extend(field_advisory(field, value));
    scan(FIELD_SUMMARY, &req.summary);
    if let Some(problem) = &req.problem {
        scan(FIELD_PROBLEM, problem);
    }
    for tag in &req.tags {
        scan(FIELD_TAGS, tag);
    }
    for evidence in &req.evidence {
        scan(FIELD_EVIDENCE, evidence);
    }
    for (field, value) in &req.extra {
        if fields::field(field).is_some_and(|f| f.scanned)
            && let Some(text) = value.as_str()
        {
            scan(field, text);
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn build_request(
    file: &Path,
    summary: Option<String>,
    kind: Option<String>,
    area: Option<String>,
    tag: Vec<String>,
    evidence: Vec<String>,
    related: Vec<String>,
    origin: Option<String>,
    flow: Option<String>,
    base_sha: Option<String>,
    auto_base_sha: bool,
    set: Vec<String>,
    set_file: Vec<String>,
    on_duplicate: OnDuplicate,
    json: Option<String>,
) -> Result<AddRequest> {
    let today = crate::time::today_toml_date()?;
    let stamp = crate::time::now_toml_datetime()?;
    let req = match json {
        Some(raw) => {
            // Not clap `conflicts_with`: the clash has to reach the caller as a
            // tagged `kind=validation` envelope, where a parser rejection would
            // exit 2 with usage prose no `--error-format json` reader can branch on.
            let conflicting: Vec<&str> = [
                ("--summary", summary.is_some()),
                ("--kind", kind.is_some()),
                ("--area", area.is_some()),
                ("--tag", !tag.is_empty()),
                ("--evidence", !evidence.is_empty()),
                ("--related", !related.is_empty()),
                ("--origin", origin.is_some()),
                ("--flow", flow.is_some()),
                // --auto-base-sha is deliberately absent: it supplies no content,
                // it resolves provenance from the environment the way `today`
                // does, so a staged payload can still pick up its base commit.
                ("--base-sha", base_sha.is_some()),
                ("--set", !set.is_empty()),
                ("--set-file", !set_file.is_empty()),
            ]
            .into_iter()
            .filter_map(|(name, given)| given.then_some(name))
            .collect();
            if !conflicting.is_empty() {
                return Err(tagged_err(
                    ErrorKind::Validation,
                    Some(file.to_path_buf()),
                    format!(
                        "--json carries the whole item; drop {} or drop --json",
                        conflicting.join(", ")
                    ),
                ));
            }
            let payload: JsonValue =
                serde_json::from_str(&read_json_arg(&raw)?).context("parsing --json")?;
            return payload_request(
                payload,
                on_duplicate,
                today,
                stamp,
                resolve_base_sha(None, auto_base_sha),
                file,
            );
        }
        None => {
            let list = |values: Vec<String>| (!values.is_empty()).then_some(Given::List(values));
            let mut content = Content::from_flags(
                [
                    (FIELD_SUMMARY, summary.map(Given::Text)),
                    (FIELD_KIND, kind.map(Given::Text)),
                    (FIELD_AREA, area.map(Given::Text)),
                    (FIELD_TAGS, list(tag)),
                    (FIELD_EVIDENCE, list(evidence)),
                    (FIELD_ORIGIN, origin.map(Given::Text)),
                    (FIELD_FLOW, flow.map(Given::Text)),
                    (FIELD_BASE_SHA, base_sha.map(Given::Text)),
                ],
                set,
                set_file,
                &[],
            )?;
            let raw_kind = content.take_text(FIELD_KIND).unwrap_or_default();
            let (kind, kind_tag, advisory) = settle_kind(&raw_kind);
            AddRequest {
                kind,
                respelled: advisory.into_iter().collect(),
                summary: content.take_text(FIELD_SUMMARY).unwrap_or_default(),
                area: content.take_text(FIELD_AREA).unwrap_or_default(),
                tags: with_tag(content.take_list(FIELD_TAGS), kind_tag),
                status: STATUS_OPEN.to_string(),
                origin: content.take_text(FIELD_ORIGIN),
                flow: content.take_text(FIELD_FLOW),
                problem: content.take_text(FIELD_PROBLEM),
                base_sha: resolve_base_sha(content.take_text(FIELD_BASE_SHA), auto_base_sha),
                evidence: content.take_list(FIELD_EVIDENCE),
                related,
                extra: stored_fields(&content),
                on_duplicate,
                today,
                stamp,
            }
        }
    };
    require_summary(req, file)
}

/// What is left in `content`, as a row stores it.
fn stored_fields(content: &Content) -> toml::Table {
    content
        .iter()
        .filter_map(|(name, given)| match given {
            Given::Text(text) => Some((name.to_string(), TomlValue::String(text.clone()))),
            Given::List(entries) => Some((name.to_string(), string_array(entries))),
            Given::Cleared => None,
        })
        .collect()
}

fn require_summary(req: AddRequest, file: &Path) -> Result<AddRequest> {
    if req.summary.trim().is_empty() {
        return Err(BacklogError::MissingField {
            field: FIELD_SUMMARY,
        }
        .into_tagged(Some(file.to_path_buf())));
    }
    Ok(req)
}

/// One whole-item payload as a capture — the `--json` form of `add` and one
/// line of `add-many`. `base_sha` is the resolved `--auto-base-sha` value; a
/// payload carrying its own keeps it, because `extra` is written after this
/// field and the recorded vintage wins over whatever HEAD happens to be now.
pub(super) fn payload_request(
    payload: JsonValue,
    on_duplicate: OnDuplicate,
    today: toml::value::Datetime,
    stamp: toml::value::Datetime,
    base_sha: Option<String>,
    file: &Path,
) -> Result<AddRequest> {
    let mut req = request_from_payload(payload, on_duplicate, today, stamp, file)?;
    req.base_sha = base_sha;
    require_summary(req, file)
}

fn with_tag(mut tags: Vec<String>, tag: Option<String>) -> Vec<String> {
    tags.extend(tag.filter(|tag| !tags.contains(tag)));
    tags
}

/// Read a whole-item payload. Content fields are the caller's; the minted ones
/// are dropped and recomputed, so replaying a `show` output re-derives
/// identity rather than resurrecting a stale copy of it.
fn request_from_payload(
    payload: JsonValue,
    on_duplicate: OnDuplicate,
    today: toml::value::Datetime,
    stamp: toml::value::Datetime,
    file: &Path,
) -> Result<AddRequest> {
    let JsonValue::Object(map) = payload else {
        return Err(BacklogError::NotAnObject {
            got: json_type_name(&payload),
        }
        .into_tagged(Some(file.to_path_buf())));
    };
    if map.contains_key(FIELD_CONTEXT) {
        return Err(tagged_err(
            ErrorKind::Validation,
            Some(file.to_path_buf()),
            format!("`{FIELD_CONTEXT}` is no longer a key; carry `{FIELD_PROBLEM}`"),
        ));
    }
    if let Some(key) = unknown_payload_key(&map) {
        return Err(tagged_err(
            ErrorKind::Validation,
            Some(file.to_path_buf()),
            format!("unknown key `{key}`; a payload carries only fields a backlog row stores"),
        ));
    }
    let mut extra = toml::Table::new();
    for (field, value) in &map {
        let Some(known) = fields::field(field) else {
            continue;
        };
        if CONSUMED_FIELDS.contains(&known.name)
            || known.writer == Writer::Minted
            || known.name == FIELD_FOCUS
        {
            continue;
        }
        if let Some(value) = payload_value(known, value, file)? {
            extra.insert(field.clone(), value);
        }
    }
    let text = |field| string_of(&map, field, file);
    let list = |field| strings_of(&map, field, file);
    let (kind, kind_tag, advisory) = settle_kind(text(FIELD_KIND)?.unwrap_or_default());
    Ok(AddRequest {
        // A --json payload's own base_sha rides in `extra`, written verbatim by
        // build_row -- so replaying a `show` preserves the original vintage.
        base_sha: None,
        kind,
        respelled: advisory.into_iter().collect(),
        summary: text(FIELD_SUMMARY)?.unwrap_or_default().to_string(),
        area: text(FIELD_AREA)?.unwrap_or_default().to_string(),
        tags: with_tag(list(FIELD_TAGS)?, kind_tag),
        status: text(FIELD_STATUS)?.unwrap_or(STATUS_OPEN).to_string(),
        origin: text(FIELD_ORIGIN)?.map(str::to_string),
        flow: text(FIELD_FLOW)?.map(str::to_string),
        problem: text(FIELD_PROBLEM)?
            .filter(|text| !text.is_empty())
            .map(str::to_string),
        evidence: list(FIELD_EVIDENCE)?,
        related: list(FIELD_RELATED)?,
        extra,
        on_duplicate,
        today,
        stamp,
    })
}

/// The value a payload gives `field`, or `None` when it is empty. A date
/// arrives from JSON as a string; stored as one it would sort as text and
/// never answer `compact --older-than`.
fn payload_value(field: &Field, value: &JsonValue, file: &Path) -> Result<Option<TomlValue>> {
    if value.is_null() || value.as_str() == Some("") {
        return Ok(None);
    }
    let name = field.name;
    let stored = match field.shape {
        Shape::Text | Shape::OneOf(_) => {
            TomlValue::String(text_value(name, value, file)?.to_string())
        }
        Shape::List => string_array(&list_value(name, value, file)?),
        // A bare time parses as a `Datetime` too, and names no day.
        Shape::Date => text_value(name, value, file)?
            .parse::<toml::value::Datetime>()
            .ok()
            .filter(|parsed| parsed.date.is_some())
            .map(TomlValue::Datetime)
            .ok_or_else(|| {
                wrong_shape(name, "a TOML date or datetime", &value.to_string(), file)
            })?,
        Shape::Count => json_to_toml(value)?,
    };
    Ok(Some(stored))
}

fn wrong_shape(field: &str, expected: &str, got: &str, file: &Path) -> anyhow::Error {
    tagged_err(
        ErrorKind::Validation,
        Some(file.to_path_buf()),
        format!("`{field}` must be {expected}; got {got}"),
    )
}

fn text_value<'a>(field: &str, value: &'a JsonValue, file: &Path) -> Result<&'a str> {
    value
        .as_str()
        .ok_or_else(|| wrong_shape(field, "a string", json_type_name(value), file))
}

fn list_value(field: &str, value: &JsonValue, file: &Path) -> Result<Vec<String>> {
    let refused = |got: &str| wrong_shape(field, "an array of strings", got, file);
    value
        .as_array()
        .ok_or_else(|| refused(json_type_name(value)))?
        .iter()
        .map(|entry| match entry {
            JsonValue::String(text) => Ok(text.clone()),
            other => Err(refused(&format!(
                "an array holding {}",
                json_type_name(other)
            ))),
        })
        .collect()
}

/// The text a payload gives `field`; `null` is absent.
fn string_of<'a>(
    map: &'a JsonMap<String, JsonValue>,
    field: &str,
    file: &Path,
) -> Result<Option<&'a str>> {
    map.get(field)
        .filter(|value| !value.is_null())
        .map(|value| text_value(field, value, file))
        .transpose()
}

/// The entries a payload gives `field`; `null` is absent.
fn strings_of(map: &JsonMap<String, JsonValue>, field: &str, file: &Path) -> Result<Vec<String>> {
    map.get(field)
        .filter(|value| !value.is_null())
        .map_or_else(|| Ok(Vec::new()), |value| list_value(field, value, file))
}

/// The document `--dry-run` reasons over: the stored one in the current
/// format, or the seed a live run would have started from. No lock and no
/// sidecar write, so the preview leaves an absent store absent.
pub(super) fn preview_doc(file: &Path, integrity: &WriteIntegrityArgs) -> Result<TomlValue> {
    match schema::read_for_preview(file, integrity) {
        Ok(doc) => Ok(doc),
        Err(e) if is_not_found(&e) => match on_missing_for(file, integrity.no_create)? {
            OnMissing::Create(seed) => Ok(seed),
            OnMissing::Error => Err(e),
        },
        Err(e) => Err(e),
    }
}

fn is_not_found(err: &anyhow::Error) -> bool {
    err.downcast_ref::<TaggedError>()
        .is_some_and(|tagged| matches!(tagged.kind, ErrorKind::NotFound))
}

/// `outcomes` holds each capture's outcome in input order. A row minted
/// earlier in the same batch and bumped later is still one new row, so it
/// counts under `added` only.
pub(super) fn preview_plan<'a>(
    new_doc: TomlValue,
    outcomes: impl IntoIterator<Item = &'a AddOutcome>,
) -> MutationPlan {
    let mut plan = MutationPlan {
        new_doc,
        added: Vec::new(),
        updated: Vec::new(),
        removed: Vec::new(),
        skipped: Vec::new(),
    };
    for outcome in outcomes {
        let id = outcome.id().to_string();
        match outcome {
            AddOutcome::Added { .. } => plan.added.push(id),
            AddOutcome::Bumped { .. } => {
                if !plan.added.contains(&id) && !plan.updated.contains(&id) {
                    plan.updated.push(id);
                }
            }
            AddOutcome::Skipped { .. } => plan.skipped.push(id),
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::with_root;
    use std::fs;
    use std::path::PathBuf;

    fn wargs() -> WriteIntegrityArgs {
        WriteIntegrityArgs {
            allow_outside: false,
            no_write_integrity: false,
            verify_integrity: false,
            strict_integrity: false,
            no_create: false,
        }
    }

    struct Capture<'a> {
        summary: Option<&'a str>,
        kind: Option<&'a str>,
        area: Option<&'a str>,
        tags: &'a [&'a str],
        evidence: &'a [&'a str],
        related: &'a [&'a str],
        on_duplicate: OnDuplicate,
        json: Option<&'a str>,
        dry_run: bool,
    }

    impl Default for Capture<'_> {
        fn default() -> Self {
            Self {
                summary: None,
                kind: None,
                area: None,
                tags: &[],
                evidence: &[],
                related: &[],
                on_duplicate: OnDuplicate::Bump,
                json: None,
                dry_run: false,
            }
        }
    }

    fn run(c: Capture<'_>) -> Result<()> {
        let owned = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        dispatch(
            c.summary.map(str::to_string),
            c.kind.map(str::to_string),
            c.area.map(str::to_string),
            owned(c.tags),
            owned(c.evidence),
            owned(c.related),
            None,
            None,
            None,
            false,
            Vec::new(),
            Vec::new(),
            c.on_duplicate,
            c.json.map(str::to_string),
            c.dry_run,
            wargs(),
        )
    }

    fn capture(summary: &str) -> Capture<'_> {
        Capture {
            summary: Some(summary),
            kind: Some("debt"),
            area: Some("lumina/server/tests/pty_readiness_probe.rs"),
            ..Capture::default()
        }
    }

    fn store_path(root: &Path) -> PathBuf {
        root.join(".claude").join("backlog.toml")
    }

    fn store(root: &Path) -> TomlValue {
        toml::from_str(&fs::read_to_string(store_path(root)).unwrap()).unwrap()
    }

    fn rows(root: &Path) -> Vec<TomlValue> {
        items_array(&store(root), ARRAY_BACKLOG).to_vec()
    }

    fn modified(file: &Path) -> std::time::SystemTime {
        fs::metadata(file).unwrap().modified().unwrap()
    }

    fn kind_of(err: &anyhow::Error) -> &'static str {
        err.downcast_ref::<TaggedError>()
            .map_or("other", |tagged| tagged.kind.as_str())
    }

    #[test]
    fn a_fresh_mint_writes_every_required_field() {
        with_root(|root| {
            run(capture("PTY readiness probe flakes on slow CI")).unwrap();
            let doc = store(root);
            assert_eq!(doc["schema_version"].as_integer(), Some(2));
            assert!(doc.get(FIELD_LAST_UPDATED).unwrap().as_datetime().is_some());

            let rows = items_array(&doc, ARRAY_BACKLOG);
            assert_eq!(rows.len(), 1);
            let row = &rows[0];
            let id = row[FIELD_ID].as_str().unwrap();
            assert_eq!(row[FIELD_FINGERPRINTS].as_array().unwrap().len(), 1);
            let fingerprint = row[FIELD_FINGERPRINTS][0].as_str().unwrap();
            assert_eq!(id, format!("B-{}", &fingerprint[..8]));
            assert_eq!(fingerprint.len(), 16);
            assert!(id.len() == 10 && id[2..].chars().all(|c| c.is_ascii_hexdigit()));
            assert_eq!(row[FIELD_STATUS].as_str(), Some(STATUS_OPEN));
            assert_eq!(row[FIELD_KIND].as_str(), Some("debt"));
            assert_eq!(row[FIELD_SEEN_COUNT].as_integer(), Some(1));
            assert!(row[FIELD_CREATED].as_datetime().is_some());
            assert!(row[FIELD_LAST_SEEN].as_datetime().is_some());
            assert_eq!(row[FIELD_TAGS].as_array().map(Vec::len), Some(0));
            // `validate` is what stands between a half-built row and the
            // store, so the written row must satisfy it.
            assert_eq!(schema::validate(&toml_to_json(&rows[0])), Ok(()));
        });
    }

    #[test]
    fn a_fresh_mint_stamps_created_and_last_seen_as_utc_datetimes() {
        with_root(|root| {
            run(capture("capture instants carry a time")).unwrap();
            let rows = rows(root);
            for field in [FIELD_CREATED, FIELD_LAST_SEEN] {
                let rendered = rows[0][field].as_datetime().unwrap().to_string();
                assert!(
                    rendered.contains('T') && rendered.ends_with('Z'),
                    "{field}: {rendered}"
                );
            }
        });
    }

    #[test]
    fn a_payload_tier_is_stored_and_an_invalid_one_is_refused() {
        with_root(|root| {
            run(Capture {
                json: Some(r#"{"summary":"tiered capture","tier":"lite"}"#),
                ..Capture::default()
            })
            .unwrap();
            assert_eq!(rows(root)[0]["tier"].as_str(), Some("lite"));

            let err = run(Capture {
                json: Some(r#"{"summary":"badly tiered capture","tier":"cheap"}"#),
                ..Capture::default()
            })
            .unwrap_err();
            assert_eq!(kind_of(&err), "validation", "{err:#}");
            assert_eq!(rows(root).len(), 1);
        });
    }

    #[test]
    fn a_payload_focus_does_not_reach_the_row() {
        with_root(|root| {
            run(Capture {
                json: Some(r#"{"summary":"replayed queued row","focus":3}"#),
                ..Capture::default()
            })
            .unwrap();
            assert!(rows(root)[0].get(FIELD_FOCUS).is_none());
        });
    }

    #[test]
    fn a_punctuation_variant_bumps_the_incumbent() {
        with_root(|root| {
            run(Capture {
                tags: &["ci"],
                ..capture("PTY readiness probe flakes on slow CI")
            })
            .unwrap();
            run(Capture {
                tags: &["windows", "ci"],
                ..capture("  the PTY readiness-probe FLAKES, on slow CI!! ")
            })
            .unwrap();

            let rows = rows(root);
            assert_eq!(rows.len(), 1, "a punctuation variant must not mint");
            let row = rows[0].as_table().unwrap();
            assert_eq!(row[FIELD_SEEN_COUNT].as_integer(), Some(2));
            assert_eq!(
                row[FIELD_SUMMARY].as_str(),
                Some("PTY readiness probe flakes on slow CI"),
                "a bump must not restate the summary"
            );
            let tags: Vec<&str> = row[FIELD_TAGS]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(TomlValue::as_str)
                .collect();
            assert_eq!(tags, ["ci", "windows"]);
        });
    }

    #[test]
    fn a_bump_unions_evidence_without_duplicating_it() {
        with_root(|root| {
            let summary = "guard_write_path refuses a symlinked leaf";
            run(Capture {
                evidence: &["tomlctl/src/io.rs:88"],
                ..capture(summary)
            })
            .unwrap();
            run(Capture {
                evidence: &["tomlctl/src/io.rs:88", "repro.log"],
                ..capture(summary)
            })
            .unwrap();
            let rows = rows(root);
            let evidence: Vec<&str> = rows[0][FIELD_EVIDENCE]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(TomlValue::as_str)
                .collect();
            assert_eq!(evidence, ["tomlctl/src/io.rs:88", "repro.log"]);
        });
    }

    #[test]
    fn on_duplicate_fail_names_the_incumbent() {
        with_root(|root| {
            let summary = "sidecar rename loses to the indexer";
            run(capture(summary)).unwrap();
            let id = rows(root)[0][FIELD_ID].as_str().unwrap().to_string();
            let err = run(Capture {
                on_duplicate: OnDuplicate::Fail,
                ..capture(summary)
            })
            .unwrap_err();
            assert_eq!(kind_of(&err), "validation");
            assert!(format!("{err:#}").contains(&id), "{err:#}");
            assert_eq!(rows(root).len(), 1);
        });
    }

    #[test]
    fn on_duplicate_skip_leaves_the_store_and_sidecar_untouched() {
        with_root(|root| {
            let summary = "compact drops the terminal reason";
            run(capture(summary)).unwrap();
            let file = store_path(root);
            let sidecar = crate::integrity::sidecar_path(&file);
            let before = fs::read(&file).unwrap();
            let before_sidecar = fs::read(&sidecar).unwrap();
            let before_mtime = modified(&file);

            run(Capture {
                on_duplicate: OnDuplicate::Skip,
                tags: &["ignored"],
                ..capture(summary)
            })
            .unwrap();

            assert_eq!(fs::read(&file).unwrap(), before);
            assert_eq!(fs::read(&sidecar).unwrap(), before_sidecar);
            // Re-serialising an unchanged doc yields the same bytes, so only
            // the mtime separates "wrote nothing" from "wrote the same thing".
            assert_eq!(modified(&file), before_mtime);
        });
    }

    /// A fingerprint that survives only in `[[compacted]]` still owns its id,
    /// so the capture is refused by name rather than minting a row that the
    /// uniqueness check would then reject under an id nobody chose.
    #[test]
    fn a_compacted_fingerprint_is_named_rather_than_re_minted() {
        with_root(|root| {
            let summary = "aged out, then rediscovered";
            let fingerprint =
                ids::fingerprint("lumina/server/tests/pty_readiness_probe.rs", summary);
            fs::write(
                store_path(root),
                format!(
                    "schema_version = 2\n\n[[compacted]]\nid = \"B-0000dead\"\n\
                     fingerprints = [\"{fingerprint}\"]\nsummary = \"{summary}\"\n\
                     status = \"resolved\"\n"
                ),
            )
            .unwrap();

            let err = run(capture(summary)).unwrap_err();
            assert_eq!(kind_of(&err), "validation");
            let rendered = format!("{err:#}");
            assert!(rendered.contains("B-0000dead"), "{rendered}");
            assert!(rendered.contains("backlog show B-0000dead"), "{rendered}");
            assert!(rendered.contains("--related B-0000dead"), "{rendered}");
            assert!(rows(root).is_empty(), "the backlog array must be untouched");
        });
    }

    #[test]
    fn a_related_id_that_resolves_to_nothing_is_rejected() {
        with_root(|root| {
            run(capture("an item worth pointing at")).unwrap();
            let file = store_path(root);
            let before = fs::read(&file).unwrap();

            let err = run(Capture {
                related: &["B-nope"],
                ..capture("a capture naming a typo'd edge")
            })
            .unwrap_err();
            assert_eq!(kind_of(&err), "not_found");
            assert!(format!("{err:#}").contains("B-nope"), "{err:#}");
            assert_eq!(fs::read(&file).unwrap(), before);
        });
    }

    #[test]
    fn a_payload_relation_that_resolves_to_nothing_is_rejected() {
        with_root(|root| {
            run(capture("an item worth pointing at")).unwrap();
            let before = fs::read(store_path(root)).unwrap();
            for payload in [
                r#"{"summary":"x","duplicate_of":"B-nope"}"#,
                r#"{"summary":"x","supersedes":"B-nope"}"#,
            ] {
                let err = run(Capture {
                    json: Some(payload),
                    ..Capture::default()
                })
                .unwrap_err();
                assert_eq!(kind_of(&err), "not_found", "{payload}: {err:#}");
                assert!(format!("{err:#}").contains("B-nope"), "{err:#}");
            }
            assert_eq!(fs::read(store_path(root)).unwrap(), before);
        });
    }

    #[test]
    fn a_resolvable_related_id_is_stored() {
        with_root(|root| {
            run(capture("the item being pointed at")).unwrap();
            let id = rows(root)[0][FIELD_ID].as_str().unwrap().to_string();
            run(Capture {
                related: &[&id],
                ..capture("the item doing the pointing")
            })
            .unwrap();
            let rows = rows(root);
            assert_eq!(rows[1][FIELD_RELATED].as_array().unwrap().len(), 1);
            assert_eq!(rows[1][FIELD_RELATED][0].as_str(), Some(id.as_str()));
            // Storage is one-directional: `relate --as relates-to` is what
            // writes the back-edge.
            assert!(rows[0].get(FIELD_RELATED).is_none());
        });
    }

    #[test]
    fn a_bump_unions_related_without_replacing_it() {
        with_root(|root| {
            run(capture("the first item being pointed at")).unwrap();
            run(capture("the second item being pointed at")).unwrap();
            let first = rows(root)[0][FIELD_ID].as_str().unwrap().to_string();
            let second = rows(root)[1][FIELD_ID].as_str().unwrap().to_string();

            let summary = "an item whose edges accrue across sightings";
            run(Capture {
                related: &[&first],
                ..capture(summary)
            })
            .unwrap();
            // Incoming leads with the new id and repeats the held one, so the
            // expected order separates a union from both a replacement
            // (`[second, first]`) and a duplicating append.
            run(Capture {
                related: &[&second, &first],
                ..capture(summary)
            })
            .unwrap();

            let rows = rows(root);
            let related: Vec<&str> = rows[2][FIELD_RELATED]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(TomlValue::as_str)
                .collect();
            assert_eq!(related, [first.as_str(), second.as_str()]);
        });
    }

    #[test]
    fn credential_and_machine_local_shapes_raise_an_advisory_each() {
        let req =
            |summary: &str, tags: &[&str], evidence: &[&str], problem: Option<&str>| AddRequest {
                kind: "defect".to_string(),
                respelled: Vec::new(),
                summary: summary.to_string(),
                area: "C:\\Users\\someone\\repo".to_string(),
                tags: tags.iter().map(|t| (*t).to_string()).collect(),
                status: STATUS_OPEN.to_string(),
                origin: None,
                flow: None,
                base_sha: None,
                problem: problem.map(str::to_string),
                evidence: evidence.iter().map(|e| (*e).to_string()).collect(),
                related: Vec::new(),
                extra: toml::Table::new(),
                on_duplicate: OnDuplicate::Bump,
                today: "2026-09-02".parse().unwrap(),
                stamp: "2026-09-02T00:00:00Z".parse().unwrap(),
            };

        let flagged = advisories(&req(
            "repro log names C:\\Users\\someone\\repro.txt",
            &["ghp_placeholder"],
            &["/home/someone/trace.log"],
            Some("retry with the Bearer token from the vault"),
        ));
        assert_eq!(flagged.len(), 4, "{flagged:?}");
        assert!(flagged[0].contains(FIELD_SUMMARY), "{flagged:?}");
        assert!(flagged[1].contains(FIELD_PROBLEM), "{flagged:?}");
        assert!(flagged[2].contains(FIELD_TAGS), "{flagged:?}");
        assert!(flagged[3].contains(FIELD_EVIDENCE), "{flagged:?}");
        // No value is echoed back — the advisory names the field only.
        assert!(!flagged.iter().any(|line| line.contains("placeholder")));
        // `area` carries the same shape and is deliberately not scanned: it is
        // a repo-relative prefix the store already constrains.
        assert!(!flagged.iter().any(|line| line.contains(FIELD_AREA)));

        // Prose that merely embeds a marker mid-token is not a credential.
        assert!(
            advisories(&req(
                "task-store carrier renders no rows",
                &["risk-low"],
                &["tomlctl/src/io.rs:88"],
                Some("disk-full on the runner"),
            ))
            .is_empty()
        );
    }

    #[test]
    fn dry_run_leaves_an_absent_store_absent() {
        with_root(|root| {
            run(Capture {
                dry_run: true,
                ..capture("nothing should land")
            })
            .unwrap();
            let file = store_path(root);
            assert!(!file.exists(), "{}", file.display());
            assert!(!crate::integrity::sidecar_path(&file).exists());
        });
    }

    #[test]
    fn dry_run_leaves_an_existing_store_byte_identical() {
        with_root(|root| {
            run(capture("first capture")).unwrap();
            let file = store_path(root);
            let sidecar = crate::integrity::sidecar_path(&file);
            let before = fs::read(&file).unwrap();
            let before_sidecar = fs::read(&sidecar).unwrap();

            run(Capture {
                dry_run: true,
                ..capture("second capture")
            })
            .unwrap();
            run(Capture {
                dry_run: true,
                ..capture("first capture")
            })
            .unwrap();

            assert_eq!(fs::read(&file).unwrap(), before);
            assert_eq!(fs::read(&sidecar).unwrap(), before_sidecar);
        });
    }

    #[test]
    fn a_json_payload_mints_and_re_derives_identity() {
        with_root(|root| {
            run(capture("the item this one repeats")).unwrap();
            let original = rows(root)[0][FIELD_ID].as_str().unwrap().to_string();
            let payload = serde_json::json!({
                "id": "B-deadbeef", "dedup_id": "0000000000000000", "seen_count": 97,
                "kind": "defect", "summary": "json payload mints", "area": "tomlctl/src",
                "tags": ["cli"], "problem": "pass --json - to stream it",
                "duplicate_of": original,
            });
            run(Capture {
                json: Some(&payload.to_string()),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            let row = &rows[1];
            assert_ne!(row[FIELD_ID].as_str(), Some("B-deadbeef"));
            assert!(row.get(FIELD_DEDUP_ID).is_none());
            assert_eq!(
                row[FIELD_FINGERPRINTS][0].as_str(),
                Some(ids::fingerprint("tomlctl/src", "json payload mints").as_str())
            );
            assert_eq!(row[FIELD_SEEN_COUNT].as_integer(), Some(1));
            assert_eq!(row[FIELD_KIND].as_str(), Some("defect"));
            assert_eq!(row[FIELD_STATUS].as_str(), Some(STATUS_OPEN));
            assert_eq!(
                row[FIELD_PROBLEM].as_str(),
                Some("pass --json - to stream it")
            );
            assert_eq!(row["duplicate_of"].as_str(), Some(original.as_str()));
            assert_eq!(schema::validate(&toml_to_json(row)), Ok(()));
        });
    }

    #[test]
    fn a_json_payload_stores_origin_and_flow() {
        with_root(|root| {
            run(Capture {
                json: Some(
                    r#"{"summary":"provenance reaches the stored row","kind":"bug",
                        "area":"tomlctl/src","origin":"implement",
                        "flow":"lumina-pty-hardening"}"#,
                ),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            assert_eq!(rows[0][FIELD_ORIGIN].as_str(), Some("implement"));
            assert_eq!(rows[0][FIELD_FLOW].as_str(), Some("lumina-pty-hardening"));
            assert_eq!(schema::validate(&toml_to_json(&rows[0])), Ok(()));
        });
    }

    #[test]
    fn a_json_payload_carrying_a_terminal_status_keeps_its_date_typed() {
        with_root(|root| {
            run(Capture {
                json: Some(
                    r#"{"summary":"already resolved elsewhere","kind":"bug",
                        "status":"resolved","resolved":"2026-09-01",
                        "resolution":"fixed in abc123"}"#,
                ),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            assert!(rows[0]["resolved"].as_datetime().is_some());
            assert_eq!(schema::validate(&toml_to_json(&rows[0])), Ok(()));
        });
    }

    #[test]
    fn json_and_the_field_flags_are_mutually_exclusive() {
        with_root(|_| {
            let err = run(Capture {
                summary: Some("both at once"),
                json: Some(r#"{"summary":"payload"}"#),
                ..Capture::default()
            })
            .unwrap_err();
            assert_eq!(kind_of(&err), "validation");
            assert!(format!("{err:#}").contains("--summary"), "{err:#}");
        });
    }

    #[test]
    fn an_empty_or_blank_summary_is_rejected() {
        with_root(|root| {
            // Whitespace-only is the case `schema::validate` alone lets
            // through: it reads `"   "` as present, so the guard has to run
            // before the row is built.
            for payload in [
                r#"{"kind":"bug","area":"tomlctl/src"}"#,
                r#"{"kind":"bug","summary":"   "}"#,
            ] {
                let err = run(Capture {
                    json: Some(payload),
                    ..Capture::default()
                })
                .unwrap_err();
                assert_eq!(kind_of(&err), "validation", "{err:#}");
            }
            assert!(!store_path(root).exists());
        });
    }

    #[test]
    fn an_unknown_kind_is_unsorted_and_kept_as_a_tag() {
        with_root(|root| {
            run(Capture {
                kind: Some("regression"),
                ..capture("kind falls back rather than failing")
            })
            .unwrap();
            let rows = rows(root);
            assert_eq!(rows[0][FIELD_KIND].as_str(), Some("unsorted"));
            assert_eq!(rows[0][FIELD_TAGS], TomlValue::from(vec!["regression"]));
        });
    }

    #[test]
    fn a_kind_is_settled_with_an_advisory_only_when_unknown() {
        assert_eq!(settle_kind("defect"), ("defect".into(), None, None));
        assert_eq!(settle_kind(""), ("unsorted".into(), None, None));
        for old in ["bug", "flaky-test", "annoyance", "other"] {
            let (kind, tag, advisory) = settle_kind(old);
            assert_eq!((kind.as_str(), tag.as_deref()), ("unsorted", Some(old)));
            assert!(advisory.unwrap().contains("unknown backlog kind"), "{old}");
        }
    }

    /// `kind` is in no fingerprint, so the same wording under another kind is
    /// the same item.
    #[test]
    fn a_capture_folds_by_any_fingerprint_whatever_its_kind() {
        with_root(|root| {
            let area = "tomlctl/src/io.rs";
            let held = ids::fingerprint(area, "an earlier wording");
            fs::write(
                store_path(root),
                format!(
                    "schema_version = 2\n\n[[backlog]]\nid = \"B-00000001\"\n\
                     fingerprints = [\"aaaaaaaaaaaaaaaa\", \"{held}\"]\nkind = \"debt\"\n\
                     summary = \"a corrected wording\"\narea = \"{area}\"\nstatus = \"open\"\n"
                ),
            )
            .unwrap();
            run(Capture {
                summary: Some("an earlier wording"),
                kind: Some("question"),
                area: Some(area),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0][FIELD_SEEN_COUNT].as_integer(), Some(2));
            assert_eq!(rows[0][FIELD_KIND].as_str(), Some("debt"));
        });
    }

    #[test]
    fn a_payload_carries_the_new_fields_and_empty_ones_are_left_out() {
        with_root(|root| {
            run(Capture {
                json: Some(
                    r#"{"summary":"a proposal","kind":"direction","need":"waiting",
                        "waits_on":"the next release","problem":"what is missing",
                        "proposal":"what to do","value":"","settled_by":null,
                        "taken":"2026-09-01"}"#,
                ),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            let row = rows[0].as_table().unwrap();
            assert_eq!(row["need"].as_str(), Some("waiting"));
            assert_eq!(row["waits_on"].as_str(), Some("the next release"));
            assert_eq!(row["problem"].as_str(), Some("what is missing"));
            assert_eq!(row["proposal"].as_str(), Some("what to do"));
            assert!(row["taken"].as_datetime().is_some());
            assert!(!row.contains_key("value") && !row.contains_key("settled_by"));
        });
    }

    #[test]
    fn a_payload_whose_fields_do_not_fit_is_refused() {
        with_root(|root| {
            for (payload, named) in [
                (r#"{"summary":"x","proposal":5}"#, "`proposal`"),
                (r#"{"summary":"x","need":"waiting"}"#, "`waits_on`"),
                (r#"{"summary":"x","need":"soon"}"#, "unknown need"),
                (r#"{"summary":"x","context":"a"}"#, "`problem`"),
                (r#"{"summary":"x","terminal_reason":"a"}"#, "unknown key"),
            ] {
                let err = run(Capture {
                    json: Some(payload),
                    ..Capture::default()
                })
                .unwrap_err();
                assert_eq!(kind_of(&err), "validation", "{err:#}");
                assert!(format!("{err:#}").contains(named), "{payload}: {err:#}");
            }
            assert!(!store_path(root).exists());
        });
    }

    #[test]
    fn a_payload_value_of_the_wrong_shape_is_refused_by_field() {
        with_root(|root| {
            for (field, value) in [
                ("summary", r#"5"#),
                ("kind", r#"5"#),
                ("area", r#"["a"]"#),
                ("status", r#"7"#),
                ("origin", r#"5"#),
                ("flow", r#"{}"#),
                ("problem", r#"["p"]"#),
                ("tags", r#""windows""#),
                ("tags", r#"["a", 5]"#),
                ("evidence", r#""a.rs:1""#),
                ("related", r#""B-1""#),
                ("resolved", r#""yesterday""#),
                ("resolved", r#""10:00:00""#),
                ("resolved", r#"20260901"#),
                ("resolved_tasks", r#""T1""#),
                ("resolved_commits", r#"[1]"#),
            ] {
                let payload = match field {
                    "summary" => format!(r#"{{"summary":{value}}}"#),
                    _ => format!(r#"{{"summary":"x","{field}":{value}}}"#),
                };
                let err = run(Capture {
                    json: Some(&payload),
                    ..Capture::default()
                })
                .unwrap_err();
                assert_eq!(kind_of(&err), "validation", "{payload}: {err:#}");
                let named = format!("`{field}` must be");
                assert!(format!("{err:#}").contains(&named), "{payload}: {err:#}");
            }
            assert!(!store_path(root).exists());
        });
    }

    #[test]
    fn a_null_payload_field_is_absent() {
        with_root(|root| {
            run(Capture {
                json: Some(
                    r#"{"summary":"a sparse payload","kind":null,"area":null,"tags":null,
                        "status":null,"origin":null,"problem":null,"evidence":null,
                        "related":null,"resolved":null,"resolved_tasks":null}"#,
                ),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            let row = rows[0].as_table().unwrap();
            assert_eq!(row[FIELD_KIND].as_str(), Some("unsorted"));
            assert_eq!(row[FIELD_STATUS].as_str(), Some(STATUS_OPEN));
            for field in ["origin", "problem", "evidence", "related", "resolved"] {
                assert!(!row.contains_key(field), "{field}");
            }
        });
    }

    #[test]
    fn a_missing_kind_is_unsorted_and_a_missing_area_is_empty() {
        with_root(|root| {
            run(Capture {
                summary: Some("bare capture"),
                ..Capture::default()
            })
            .unwrap();
            let rows = rows(root);
            assert_eq!(rows[0][FIELD_KIND].as_str(), Some("unsorted"));
            assert!(rows[0][FIELD_TAGS].as_array().unwrap().is_empty());
            assert_eq!(rows[0][FIELD_AREA].as_str(), Some(""));
        });
    }

    #[test]
    fn a_hand_written_store_without_root_scalars_still_round_trips() {
        with_root(|root| {
            let file = store_path(root);
            fs::write(
                &file,
                "[[backlog]]\nid = \"B-00000000\"\ndedup_id = \"0000000000000000\"\n\
                 summary = \"hand written\"\nstatus = \"open\"\n",
            )
            .unwrap();
            run(capture("appended beside a hand-written row")).unwrap();
            let doc = store(root);
            assert_eq!(doc["schema_version"].as_integer(), Some(2));
            assert!(doc.get(FIELD_LAST_UPDATED).unwrap().as_datetime().is_some());
            assert_eq!(items_array(&doc, ARRAY_BACKLOG).len(), 2);
        });
    }

    #[test]
    fn two_distinct_captures_get_distinct_ids() {
        with_root(|root| {
            run(capture("first distinct discovery")).unwrap();
            run(capture("second distinct discovery")).unwrap();
            let rows = rows(root);
            assert_eq!(rows.len(), 2);
            assert_ne!(rows[0][FIELD_ID], rows[1][FIELD_ID]);
            assert_eq!(schema::validate_ids_unique(&store(root)), Ok(()));
        });
    }
}
