//! Record targets: the grammar a plan-family finding on a flow names the
//! record it edits in, and the current value of that record, read through the
//! owning store's review reader so it is the value a review edit compares.
//!
//! The fields a target may name are each store's own review fields, so a
//! target parses exactly when the store's review edit would accept its field.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value as JsonValue;

use super::authored::DESIGN_DIR;
use super::schema::{PlanStore, RecordKind};
use super::view::{Reach, decision_reach};
use super::{authored, check, milestone, open, records, store};
use crate::cli::ReadIntegrityArgs;
use crate::errors::refusal as invalid;
use crate::integrity::sha256_hex_crlf_folded;
use crate::review::PlanCover;
use crate::tasks::markdown::FenceState;
use crate::tasks::schema::{Store, TaskRow};
use crate::tasks::slug::{dedupe_refs, derive_ref};
use crate::tasks::{
    REVIEW_ROW_FIELDS, REVIEW_SPEC_FIELDS, REVIEW_SPEC_LISTS, Slot, load_store, resolve_store_path,
    review_current,
};

/// One record a plan finding edits, parsed from its `target`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RecordTarget {
    TaskField {
        r#ref: String,
        field: &'static str,
    },
    SpecField {
        r#ref: String,
        field: &'static str,
    },
    /// A `Slot::At` index is a hint only: the entry edited is the one equal to
    /// `expect`.
    SpecEntry {
        r#ref: String,
        list: &'static str,
        slot: Slot,
    },
    Decision {
        id: String,
        key: &'static str,
    },
    Contract {
        id: String,
        key: &'static str,
    },
    Milestone {
        id: String,
        field: &'static str,
    },
    Handover {
        id: String,
        field: &'static str,
    },
    Brief {
        section: &'static str,
    },
    /// `file` is relative to the flow's authored directory and starts `design/`.
    Design {
        file: String,
        anchor: String,
    },
}

pub(crate) fn parse(raw: &str) -> Result<RecordTarget> {
    let refuse = |why: &str| invalid(format!("target `{raw}`: {why}"));
    if let Some(rest) = raw.strip_prefix("task:") {
        let (r#ref, field) = rest
            .split_once('.')
            .ok_or_else(|| refuse("expected `task:<ref>.<field>`"))?;
        if !is_ref(r#ref) {
            return Err(refuse("the task ref is empty or not a derived ref"));
        }
        let r#ref = r#ref.to_string();
        if let Some(spec) = field.strip_prefix("spec.") {
            return match spec.split_once('[') {
                Some((list, slot)) => {
                    let list = known(list, &REVIEW_SPEC_LISTS)
                        .ok_or_else(|| refuse(&expected("a spec list", &REVIEW_SPEC_LISTS)))?;
                    let slot = slot
                        .strip_suffix(']')
                        .ok_or_else(|| refuse("an entry index ends with `]`"))?;
                    let slot = match slot {
                        "+" => Slot::Append,
                        digits
                            if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) =>
                        {
                            Slot::At(
                                digits
                                    .parse()
                                    .map_err(|_| refuse("the entry index is out of range"))?,
                            )
                        }
                        _ => return Err(refuse("an entry index is `[<n>]` or `[+]`")),
                    };
                    Ok(RecordTarget::SpecEntry { r#ref, list, slot })
                }
                None => Ok(RecordTarget::SpecField {
                    r#ref,
                    field: known(spec, &REVIEW_SPEC_FIELDS)
                        .ok_or_else(|| refuse(&expected("a spec field", &REVIEW_SPEC_FIELDS)))?,
                }),
            };
        }
        if field == "title" {
            return Err(refuse(
                "`title` is not a target, since a retitle can move the ref other findings name",
            ));
        }
        return Ok(RecordTarget::TaskField {
            r#ref,
            field: known(field, &REVIEW_ROW_FIELDS)
                .ok_or_else(|| refuse(&expected("a task field", &REVIEW_ROW_FIELDS)))?,
        });
    }
    for (prefix, letter, kind) in [
        ("decision:", 'D', RecordKind::Decision),
        ("contract:", 'C', RecordKind::Contract),
        ("handover:", 'H', RecordKind::Handover),
    ] {
        let Some(rest) = raw.strip_prefix(prefix) else {
            continue;
        };
        let (id, key) = rest
            .split_once('.')
            .ok_or_else(|| refuse(&format!("expected `{prefix}{letter}<n>.<key>`")))?;
        let numbered = id
            .strip_prefix(letter)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        if !numbered {
            return Err(refuse(&format!("the record id is not `{letter}<n>`")));
        }
        let keys = records::review_keys(kind);
        let key = known(key, &keys).ok_or_else(|| refuse(&expected("a key", &keys)))?;
        let id = id.to_string();
        return Ok(match kind {
            RecordKind::Decision => RecordTarget::Decision { id, key },
            RecordKind::Contract => RecordTarget::Contract { id, key },
            RecordKind::Handover => RecordTarget::Handover { id, field: key },
        });
    }
    if let Some(rest) = raw.strip_prefix("milestone:") {
        let (id, field) = rest
            .rsplit_once('.')
            .ok_or_else(|| refuse("expected `milestone:<id>.<field>`"))?;
        if id.trim().is_empty() || id.trim() != id {
            return Err(refuse("the milestone id is empty"));
        }
        return Ok(RecordTarget::Milestone {
            id: id.to_string(),
            field: known(field, &milestone::REVIEW_FIELDS)
                .ok_or_else(|| refuse(&expected("a milestone field", &milestone::REVIEW_FIELDS)))?,
        });
    }
    if let Some(section) = raw.strip_prefix("brief#") {
        return Ok(RecordTarget::Brief {
            section: known(section, &open::BRIEF_SECTIONS)
                .ok_or_else(|| refuse(&expected("a brief section", &open::BRIEF_SECTIONS)))?,
        });
    }
    if raw.starts_with(DESIGN_DIR) {
        let (file, anchor) = raw
            .split_once('#')
            .ok_or_else(|| refuse("expected `design/<file>.md#<anchor>`"))?;
        if authored::design_id(file).is_none() {
            return Err(refuse(
                "the design file is not a plain `design/<file>.md` path",
            ));
        }
        if anchor.is_empty() {
            return Err(refuse("the design anchor is empty"));
        }
        return Ok(RecordTarget::Design {
            file: file.to_string(),
            anchor: anchor.to_string(),
        });
    }
    Err(refuse(
        "expected `task:`, `decision:`, `contract:`, `milestone:`, `handover:`, `brief#` or `design/`",
    ))
}

fn is_ref(candidate: &str) -> bool {
    !candidate.is_empty()
        && candidate
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

fn known(word: &str, vocabulary: &[&'static str]) -> Option<&'static str> {
    vocabulary.iter().copied().find(|entry| *entry == word)
}

fn expected(what: &str, vocabulary: &[&str]) -> String {
    format!("expected {what}, one of {}", vocabulary.join(", "))
}

impl RecordTarget {
    /// The field the target edits as a `[[changes]]` row names it, so a revert
    /// joins on (`symbol`, `field_name`). Prose has no field and reads `text`.
    pub(crate) fn field_name(&self) -> String {
        match self {
            Self::TaskField { field, .. }
            | Self::Milestone { field, .. }
            | Self::Handover { field, .. } => (*field).to_string(),
            Self::SpecField { field, .. } => format!("spec.{field}"),
            Self::SpecEntry { list, .. } => format!("spec.{list}"),
            Self::Decision { key, .. } | Self::Contract { key, .. } => (*key).to_string(),
            Self::Brief { .. } | Self::Design { .. } => "text".to_string(),
        }
    }
}

impl fmt::Display for RecordTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TaskField { r#ref, field } => write!(f, "task:{}.{field}", r#ref),
            Self::SpecField { r#ref, field } => write!(f, "task:{}.spec.{field}", r#ref),
            Self::SpecEntry { r#ref, list, slot } => match slot {
                Slot::Append => write!(f, "task:{}.spec.{list}[+]", r#ref),
                Slot::At(index) => write!(f, "task:{}.spec.{list}[{index}]", r#ref),
            },
            Self::Decision { id, key } => write!(f, "decision:{id}.{key}"),
            Self::Contract { id, key } => write!(f, "contract:{id}.{key}"),
            Self::Milestone { id, field } => write!(f, "milestone:{id}.{field}"),
            Self::Handover { id, field } => write!(f, "handover:{id}.{field}"),
            Self::Brief { section } => write!(f, "brief#{section}"),
            Self::Design { file, anchor } => write!(f, "{file}#{anchor}"),
        }
    }
}

/// The current value of the store record `target` names in flow `slug`, or
/// `None` for a brief or design target, which is prose. A `SpecEntry` reads as
/// its whole list.
pub(crate) fn current(slug: &str, target: &RecordTarget) -> Result<Option<JsonValue>> {
    let integrity = ReadIntegrityArgs::unverified();
    let missing = |what: String| invalid(format!("target `{target}`: {what}"));
    let value = match target {
        RecordTarget::TaskField { r#ref, .. }
        | RecordTarget::SpecField { r#ref, .. }
        | RecordTarget::SpecEntry { r#ref, .. } => {
            let tasks = load_store(&resolve_store_path(Some(slug), None)?, &integrity)?;
            review_current(&tasks, r#ref, &target.field_name())
                .map_err(|err| err.context(format!("target `{target}`")))?
        }
        RecordTarget::Milestone { id, field } => {
            let tasks = load_store(&resolve_store_path(Some(slug), None)?, &integrity)?;
            milestone::milestone_value(&tasks, id, field)
                .ok_or_else(|| missing(format!("no milestone `{id}`")))?
        }
        RecordTarget::Decision { id, key }
        | RecordTarget::Contract { id, key }
        | RecordTarget::Handover { id, field: key } => {
            let kind = match target {
                RecordTarget::Decision { .. } => RecordKind::Decision,
                RecordTarget::Contract { .. } => RecordKind::Contract,
                _ => RecordKind::Handover,
            };
            let plan = store::load(&store::resolve(slug)?, &integrity)?;
            records::record_value(&plan, kind, id, key)
                .ok_or_else(|| missing(format!("no {} `{id}`", kind_name(kind))))?
        }
        RecordTarget::Brief { .. } | RecordTarget::Design { .. } => return Ok(None),
    };
    Ok(Some(value))
}

fn kind_name(kind: RecordKind) -> &'static str {
    match kind {
        RecordKind::Decision => "decision",
        RecordKind::Contract => "contract",
        RecordKind::Handover => "handover",
    }
}

/// Each field-level plan target, keyed as [`digest_key`] spells it, to the
/// SHA-256 of its current value.
pub(crate) type PlanDigest = BTreeMap<String, String>;

/// The digest of every target flow `slug` holds now. A brief or design file
/// that is absent, or resolves outside the flow's authored directory, adds none.
pub(crate) fn plan_digest(slug: &str) -> Result<PlanDigest> {
    let integrity = ReadIntegrityArgs::unverified();
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, &integrity)?;
    let plan = store::load(&store::resolve(slug)?, &integrity)?;
    digest_of(&plan, &tasks, &store::authored_dir(slug)?)
}

fn digest_of(plan: &PlanStore, tasks: &Store, authored: &Path) -> Result<PlanDigest> {
    let mut digest = PlanDigest::new();
    let mut put = |target: RecordTarget, value: &JsonValue| {
        digest.insert(target.to_string(), hash_json(value));
    };
    for row in &tasks.items {
        for field in REVIEW_ROW_FIELDS {
            let value = review_current(tasks, &row.r#ref, field)?;
            let r#ref = row.r#ref.clone();
            put(RecordTarget::TaskField { r#ref, field }, &value);
        }
        for field in REVIEW_SPEC_FIELDS {
            let value = review_current(tasks, &row.r#ref, &format!("spec.{field}"))?;
            let r#ref = row.r#ref.clone();
            put(RecordTarget::SpecField { r#ref, field }, &value);
        }
    }
    for spec in &tasks.milestones {
        for field in milestone::REVIEW_FIELDS {
            if let Some(value) = milestone::milestone_value(tasks, &spec.id, field) {
                let id = spec.id.clone();
                put(RecordTarget::Milestone { id, field }, &value);
            }
        }
    }
    let ids = |kind: RecordKind| -> Vec<String> {
        match kind {
            RecordKind::Decision => plan.decisions.iter().map(|d| d.id.clone()).collect(),
            RecordKind::Contract => plan.contracts.iter().map(|c| c.id.clone()).collect(),
            RecordKind::Handover => plan.handovers.iter().map(|h| h.id.clone()).collect(),
        }
    };
    for kind in [
        RecordKind::Decision,
        RecordKind::Contract,
        RecordKind::Handover,
    ] {
        for id in ids(kind) {
            for key in records::review_keys(kind) {
                let Some(value) = records::record_value(plan, kind, &id, key) else {
                    continue;
                };
                let id = id.clone();
                let target = match kind {
                    RecordKind::Decision => RecordTarget::Decision { id, key },
                    RecordKind::Contract => RecordTarget::Contract { id, key },
                    RecordKind::Handover => RecordTarget::Handover { id, field: key },
                };
                put(target, &value);
            }
        }
    }
    if let Some(text) = brief_text(authored)? {
        for section in open::BRIEF_SECTIONS {
            if let Some(hash) = brief_section_digest(&text, section) {
                digest.insert(RecordTarget::Brief { section }.to_string(), hash);
            }
        }
    }
    for file in authored::design_files(authored)? {
        let Some(source) = design_text(authored, &file)? else {
            continue;
        };
        for anchor in heading_anchors(&source) {
            if let Some(hash) = section_digest(&source, &anchor) {
                digest.insert(format!("{file}#{anchor}"), hash);
            }
        }
    }
    Ok(digest)
}

/// The part of [`plan_digest`] a review of milestone `id` covers. `kind=not_found`
/// when the store holds no such milestone.
pub(crate) fn milestone_digest(
    slug: &str,
    id: &str,
    integrity: &ReadIntegrityArgs,
) -> Result<PlanDigest> {
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, integrity)?;
    let plan = store::load(&store::resolve(slug)?, integrity)?;
    milestone::milestone_index(&tasks, id)?;
    let mut digest = digest_of(&plan, &tasks, &store::authored_dir(slug)?)?;
    let covered = MilestoneRecords::of(&plan, &tasks, id);
    digest.retain(|key, _| parse(key).is_ok_and(|target| covered.holds(&target)));
    Ok(digest)
}

/// The ids of the records tied to one milestone. A decision is one of them when
/// [`decision_reach`] gives it in full to a row, as the worker view does.
struct MilestoneRecords<'a> {
    id: &'a str,
    refs: BTreeSet<&'a str>,
    decisions: BTreeSet<&'a str>,
    contracts: BTreeSet<&'a str>,
    handovers: BTreeSet<&'a str>,
    /// Design citations, as `design/<file>.md#<anchor>`.
    design: BTreeSet<&'a str>,
}

impl<'a> MilestoneRecords<'a> {
    fn of(plan: &'a PlanStore, tasks: &'a Store, id: &'a str) -> Self {
        let rows: Vec<&TaskRow> = tasks
            .items
            .iter()
            .filter(|row| row.milestone == id)
            .collect();
        let has = |task: &u32| rows.iter().any(|row| row.id == *task);
        Self {
            id,
            refs: tasks.milestone_refs(id),
            decisions: plan
                .decisions
                .iter()
                .filter(|decision| {
                    rows.iter()
                        .any(|row| matches!(decision_reach(decision, row, tasks), Reach::Full))
                })
                .map(|decision| decision.id.as_str())
                .collect(),
            contracts: plan
                .contracts
                .iter()
                .filter(|contract| contract.tasks.iter().any(has))
                .map(|contract| contract.id.as_str())
                .collect(),
            handovers: plan
                .handovers
                .iter()
                .filter(|h| has(&h.source_task) || h.blocks.iter().any(has))
                .map(|handover| handover.id.as_str())
                .collect(),
            design: rows
                .iter()
                .filter_map(|row| tasks.spec_for(&row.r#ref))
                .flat_map(|spec| spec.design.iter().map(String::as_str))
                .collect(),
        }
    }

    fn holds(&self, target: &RecordTarget) -> bool {
        match target {
            RecordTarget::TaskField { r#ref, .. }
            | RecordTarget::SpecField { r#ref, .. }
            | RecordTarget::SpecEntry { r#ref, .. } => self.refs.contains(r#ref.as_str()),
            RecordTarget::Milestone { id, .. } => id == self.id,
            RecordTarget::Decision { id, .. } => self.decisions.contains(id.as_str()),
            RecordTarget::Contract { id, .. } => self.contracts.contains(id.as_str()),
            RecordTarget::Handover { id, .. } => self.handovers.contains(id.as_str()),
            RecordTarget::Brief { .. } => false,
            RecordTarget::Design { .. } => self.design.contains(target.to_string().as_str()),
        }
    }
}

/// The digest entry [`plan_digest`] would give the target `key` names, as
/// flow `slug` holds it now; `None` when `key` is no target or the flow holds
/// no such record or section.
pub(crate) fn record_digest(slug: &str, key: &str) -> Result<Option<String>> {
    let Ok(target) = parse(&digest_key(key)) else {
        return Ok(None);
    };
    let integrity = ReadIntegrityArgs::unverified();
    let value = match &target {
        RecordTarget::TaskField { r#ref, .. }
        | RecordTarget::SpecField { r#ref, .. }
        | RecordTarget::SpecEntry { r#ref, .. } => {
            let tasks = load_store(&resolve_store_path(Some(slug), None)?, &integrity)?;
            if tasks.find_ref(r#ref).is_none() {
                return Ok(None);
            }
            Some(review_current(&tasks, r#ref, &target.field_name())?)
        }
        RecordTarget::Milestone { id, field } => {
            let tasks = load_store(&resolve_store_path(Some(slug), None)?, &integrity)?;
            milestone::milestone_value(&tasks, id, field)
        }
        RecordTarget::Decision { id, key }
        | RecordTarget::Contract { id, key }
        | RecordTarget::Handover { id, field: key } => {
            let kind = match target {
                RecordTarget::Decision { .. } => RecordKind::Decision,
                RecordTarget::Contract { .. } => RecordKind::Contract,
                _ => RecordKind::Handover,
            };
            let plan = store::load(&store::resolve(slug)?, &integrity)?;
            records::record_value(&plan, kind, id, key)
        }
        RecordTarget::Brief { section } => {
            let authored = store::authored_dir(slug)?;
            return Ok(brief_text(&authored)?.and_then(|text| brief_section_digest(&text, section)));
        }
        RecordTarget::Design { file, anchor } => {
            let authored = store::authored_dir(slug)?;
            return Ok(design_text(&authored, file)?.and_then(|text| section_digest(&text, anchor)));
        }
    };
    Ok(value.map(|value| hash_json(&value)))
}

/// `preserve_order` keeps a store reader's key order, which is fixed per field.
fn hash_json(value: &JsonValue) -> String {
    sha256_hex_crlf_folded(value.to_string().as_bytes())
}

fn section_digest(text: &str, anchor: &str) -> Option<String> {
    check::design_section_in(text, anchor).map(|(_, body)| sha256_hex_crlf_folded(body.as_bytes()))
}

fn brief_section_digest(text: &str, section: &str) -> Option<String> {
    check::brief_section(text, section).map(|body| sha256_hex_crlf_folded(body.as_bytes()))
}

/// The brief with CRLF folded to LF, `None` when the flow has none.
fn brief_text(authored: &Path) -> Result<Option<String>> {
    Ok(store::read_brief(authored)?
        .map(|bytes| String::from_utf8_lossy(&bytes).replace("\r\n", "\n")))
}

/// The real path of design file `file` of the flow directory `authored`, by
/// [`authored::design_file`]'s rule. Its anchor comes from the process root, so
/// a thread without one set calls that function itself.
pub(crate) fn design_path(authored: &Path, file: &str) -> Option<PathBuf> {
    authored::design_file(&store::authored_anchor(authored).ok()?, file)
}

/// Design file `file` with CRLF folded to LF, `None` when [`design_path`]
/// refuses it.
fn design_text(authored: &Path, file: &str) -> Result<Option<String>> {
    let Some(path) = design_path(authored, file) else {
        return Ok(None);
    };
    match fs::read(&path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).replace("\r\n", "\n"))),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err).with_context(|| format!("reading {}", path.display())),
    }
}

/// The heading anchors of `source` as `check::design_section_in` resolves them.
fn heading_anchors(source: &str) -> Vec<String> {
    let mut fence = FenceState::default();
    let mut anchors: Vec<String> = source
        .lines()
        .filter(|line| !fence.consume(line))
        .filter_map(|line| check::atx_heading(line).map(|(_, title)| derive_ref(title)))
        .collect();
    dedupe_refs(&mut anchors);
    anchors
}

/// The digest key a target falls under: an entry target is its whole list, and
/// a string that is no target stands for itself.
pub(crate) fn digest_key(raw: &str) -> String {
    match parse(raw) {
        Ok(RecordTarget::SpecEntry { r#ref, list, .. }) => {
            RecordTarget::SpecField { r#ref, field: list }.to_string()
        }
        Ok(target) => target.to_string(),
        Err(_) => raw.to_string(),
    }
}

/// The keys of `current` whose digest differs from, or is absent in, the
/// latest of `finished` holding that key. `finished` runs oldest first; with
/// none, nothing was ever digested and the delta is empty. A run on one milestone
/// makes no claim on the rest of the plan, so beside one, and until some run
/// digested the whole plan, a key no run holds is not in the delta. The keys of
/// [`removed_surfaces`] are in it too.
pub(crate) fn review_delta(
    current: &PlanDigest,
    finished: &[(PlanCover, PlanDigest)],
) -> Vec<String> {
    if finished.is_empty() {
        return Vec::new();
    }
    let any = |cover: PlanCover| finished.iter().any(|(held, _)| *held == cover);
    let covered_only = any(PlanCover::Milestone) && !any(PlanCover::Whole);
    let digests: Vec<&PlanDigest> = finished.iter().map(|(_, digest)| digest).collect();
    let mut delta: Vec<String> = current
        .iter()
        .filter(
            |(key, value)| match digests.iter().rev().find_map(|d| d.get(*key)) {
                Some(reviewed) => reviewed != *value,
                None => !covered_only && !never_digested(key, finished),
            },
        )
        .map(|(key, _)| key.clone())
        .collect();
    delta.extend(removed_surfaces(current, finished).into_keys());
    delta.sort();
    delta
}

/// The `milestone:<id>.surfaces` keys of the milestones whose last surface was
/// taken out since a run in `finished` digested it, each with the hash of JSON
/// null, which a run records to settle the change. A milestone with no surface
/// has no such key in a digest, so `current` shows the removal only by holding
/// another key of the milestone.
pub(crate) fn removed_surfaces(
    current: &PlanDigest,
    finished: &[(PlanCover, PlanDigest)],
) -> PlanDigest {
    let none = hash_json(&JsonValue::Null);
    let latest = |key: &str| {
        finished
            .iter()
            .rev()
            .find_map(|(_, digest)| digest.get(key))
    };
    finished
        .iter()
        .flat_map(|(_, digest)| digest.keys())
        .filter(|key| {
            let Ok(RecordTarget::Milestone {
                id,
                field: "surfaces",
            }) = parse(key)
            else {
                return false;
            };
            let milestone = format!("milestone:{id}.");
            !current.contains_key(*key) && current.keys().any(|held| held.starts_with(&milestone))
        })
        .filter(|key| latest(key) != Some(&none))
        .map(|key| (key.clone(), none.clone()))
        .collect()
}

/// Whether `key` is a handover field some builds left out of the digest, with
/// nothing to compare it with: no whole-plan run in `finished` holds the field
/// for any handover, and one holds this handover. A run on one milestone, or a
/// re-check, holds only what it covers and is evidence of neither.
fn never_digested(key: &str, finished: &[(PlanCover, PlanDigest)]) -> bool {
    fn handover(key: &str) -> Option<(&str, &str)> {
        key.strip_prefix("handover:")?.split_once('.')
    }
    let Some((id, field @ ("blocks" | "ready_check"))) = handover(key) else {
        return false;
    };
    let held = || {
        finished.iter().flat_map(|(cover, digest)| {
            digest
                .keys()
                .filter_map(|key| handover(key))
                .map(move |(id, field)| (*cover, id, field))
        })
    };
    !held().any(|(cover, _, other)| cover == PlanCover::Whole && other == field)
        && held().any(|(cover, other, _)| cover == PlanCover::Whole && other == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn refused(raw: &str) -> String {
        format!("{:#}", parse(raw).expect_err(raw))
    }

    #[test]
    fn every_target_kind_parses_and_prints_back() {
        for raw in [
            "task:parse-it.files",
            "task:parse-it.spec.outcome",
            "task:parse-it.spec.accept[0]",
            "task:parse-it.spec.constraints[+]",
            "decision:D1.why",
            "contract:C2.tasks",
            "milestone:A.gates",
            "handover:H1.action",
            "brief#Scope budget",
            "design/flow/api.md#record-targets",
        ] {
            let target = parse(raw).expect(raw);
            assert_eq!(target.to_string(), raw);
        }
    }

    #[test]
    fn the_field_name_follows_the_record() {
        let name = |raw: &str| parse(raw).unwrap().field_name();
        assert_eq!(name("task:parse-it.spec.accept[3]"), "spec.accept");
        assert_eq!(name("task:parse-it.spec.outcome"), "spec.outcome");
        assert_eq!(name("milestone:A.goal"), "goal");
        assert_eq!(name("decision:D3.why"), "why");
        assert_eq!(name("brief#Intent"), "text");
    }

    #[test]
    fn an_entry_target_carries_its_hint_or_append() {
        assert_eq!(
            parse("task:x.spec.accept[2]").unwrap(),
            RecordTarget::SpecEntry {
                r#ref: "x".to_string(),
                list: "accept",
                slot: Slot::At(2),
            }
        );
        assert_eq!(
            parse("task:x.spec.premises[+]").unwrap(),
            RecordTarget::SpecEntry {
                r#ref: "x".to_string(),
                list: "premises",
                slot: Slot::Append,
            }
        );
    }

    #[test]
    fn malformed_targets_are_refused() {
        assert!(refused("task:parse-it.priority").contains("expected a task field"));
        assert!(refused("task:parse-it.title").contains("`title` is not a target"));
        assert!(refused("task:.action").contains("ref is empty"));
        assert!(refused("task:parse-it.spec.outcome[0]").contains("a spec list"));
        assert!(refused("task:parse-it.spec.accept[x]").contains("`[<n>]` or `[+]`"));
        assert!(refused("decision:3.why").contains("`D<n>`"));
        assert!(refused("decision:D3.id").contains("expected a key"));
        assert!(refused("contract:C3.id").contains("expected a key"));
        assert!(refused("handover:H1.id").contains("expected a key"));
        assert!(refused("milestone:A.status").contains("a milestone field"));
        assert!(refused("brief#Summary").contains("a brief section"));
        assert!(refused("design/../x.md#a").contains("plain"));
        assert!(refused("design/c:/x.md#a").contains("plain"));
        assert!(refused("design/.md#a").contains("plain"));
        assert!(refused("design/x.md#").contains("anchor is empty"));
        assert!(refused("plan#Approach").contains("expected `task:`"));
    }

    const TASKS: &str = r#"
schema_version = 8

[[milestones]]
id = "A"
rationale = "the parser lands"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""

[[specs]]
ref = "parse-it"
outcome = "targets parse"
constraints = ["no new deps", "no new deps"]
executor = "deep"

[[specs.accept]]
behaviour = "parses"
check = "cargo test parse"
kind = "forward"
positive = ""
writes_build = false

[specs.accept.probe]
at = "2026-11-09"
neg_rc = 1
pos_rc = 0
verdict = "healthy"

[[items]]
id = 1
ref = "parse-it"
title = "Parse it"
effort = "S"
status = "pending"
files = ["src/a.rs"]
needs = []
action = "parse"

[[items]]
id = 2
ref = "bare"
title = "Bare"
effort = "M"
status = "pending"
"#;

    const PLAN: &str = r#"
schema_version = 1

[[decision]]
id = "D1"
decision = "one carrier"
why = "fewer moving parts"
provenance = "user-stated"
door = "two-way"

[[contract]]
id = "C2"
kind = "interface"
claim = "targets resolve"
tasks = [1]

[[handover]]
id = "H1"
action = "cargo install --path tomlctl"
source_task = 1
done = false
"#;

    fn tasks() -> crate::tasks::Store {
        let doc: toml::Value = toml::from_str(TASKS).expect("fixture parses");
        crate::tasks::schema::from_toml(&doc).expect("fixture is a task store")
    }

    /// What the task store's reader reports for the record `raw` names.
    fn task(raw: &str) -> JsonValue {
        let store = tasks();
        let target = parse(raw).expect(raw);
        match &target {
            RecordTarget::Milestone { id, field } => milestone::milestone_value(&store, id, field),
            RecordTarget::TaskField { r#ref, .. }
            | RecordTarget::SpecField { r#ref, .. }
            | RecordTarget::SpecEntry { r#ref, .. } => {
                review_current(&store, r#ref, &target.field_name()).ok()
            }
            other => panic!("{other} is not a task-store target"),
        }
        .expect(raw)
    }

    #[test]
    fn task_targets_read_through_the_task_store() {
        assert_eq!(task("task:parse-it.files"), json!(["src/a.rs"]));
        assert_eq!(task("task:parse-it.action"), json!("parse"));
        assert_eq!(task("task:parse-it.spec.outcome"), json!("targets parse"));
        assert_eq!(task("task:bare.spec.accept"), json!([]));
        assert_eq!(task("task:bare.spec.executor"), json!(""));
        assert_eq!(task("task:bare.detail"), json!(""));
        assert_eq!(task("milestone:A.goal"), json!("the parser lands"));
        assert_eq!(task("milestone:A.gates"), json!(["cargo test"]));
        let err = review_current(&tasks(), "gone", "action").unwrap_err();
        assert!(format!("{err:#}").contains("no task with ref `gone`"));
    }

    #[test]
    fn an_accept_entry_reads_without_its_probe() {
        let list = task("task:parse-it.spec.accept[0]");
        assert!(list[0].get("probe").is_none(), "{list}");
        assert_eq!(list[0]["check"], "cargo test parse");
    }

    #[test]
    fn plan_records_read_by_id_and_key() {
        let doc: toml::Value = toml::from_str(PLAN).expect("fixture parses");
        let plan = super::super::schema::from_toml(&doc).expect("fixture is a plan store");
        let value = |raw: &str| match parse(raw).unwrap() {
            RecordTarget::Decision { id, key } => {
                records::record_value(&plan, RecordKind::Decision, &id, key)
            }
            RecordTarget::Contract { id, key } => {
                records::record_value(&plan, RecordKind::Contract, &id, key)
            }
            RecordTarget::Handover { id, field } => {
                records::record_value(&plan, RecordKind::Handover, &id, field)
            }
            other => panic!("{other} is not a plan-store target"),
        };
        assert_eq!(value("decision:D1.why"), Some(json!("fewer moving parts")));
        assert_eq!(value("contract:C2.tasks"), Some(json!([1])));
        assert_eq!(value("handover:H1.done"), Some(json!(false)));
        assert_eq!(value("decision:D9.why"), None);
    }

    fn plan() -> PlanStore {
        let doc: toml::Value = toml::from_str(PLAN).expect("fixture parses");
        super::super::schema::from_toml(&doc).expect("fixture is a plan store")
    }

    #[test]
    fn the_digest_holds_one_key_per_field_level_target() {
        let authored = tempfile::tempdir().expect("tempdir");
        fs::write(
            authored.path().join("brief.md"),
            "## Intent\nStop it.\n\n## Non-goals\nNone.\n",
        )
        .expect("brief");
        fs::create_dir_all(authored.path().join("design/flow")).expect("design dir");
        fs::write(
            authored.path().join("design/flow/api.md"),
            "# API\n\n## Record targets\nOne.\n\n```\n## not a heading\n```\n",
        )
        .expect("design file");
        let digest = digest_of(&plan(), &tasks(), authored.path()).expect("the digest");
        for key in [
            "task:parse-it.files",
            "task:parse-it.spec.accept",
            "task:bare.spec.outcome",
            "milestone:A.gates",
            "decision:D1.why",
            "contract:C2.tasks",
            "handover:H1.blocks",
            "handover:H1.ready_check",
            "handover:H1.done",
            "brief#Intent",
            "brief#Non-goals",
            "design/flow/api.md#api",
            "design/flow/api.md#record-targets",
        ] {
            assert!(digest.contains_key(key), "{key} missing from {digest:?}");
        }
        assert!(!digest.keys().any(|key| key.contains('[')), "{digest:?}");
        assert!(!digest.contains_key("brief#Unknowns"), "an absent section");
        assert!(!digest.contains_key("design/flow/api.md#not-a-heading"));
        assert!(!digest.contains_key("task:parse-it.title"));
    }

    #[test]
    fn a_heading_in_the_request_is_not_the_section_digested() {
        let authored = tempfile::tempdir().expect("tempdir");
        let intent = |theirs: &str, ours: &str| {
            fs::write(
                authored.path().join("brief.md"),
                format!("## Request\n## Intent\n{theirs}\n\n## Intent\n{ours}\n"),
            )
            .expect("brief");
            let digest = digest_of(&plan(), &tasks(), authored.path()).expect("the digest");
            digest["brief#Intent"].clone()
        };
        let before = intent("Theirs.", "Stop it.");
        assert_ne!(intent("Theirs.", "Slow it."), before);
        assert_eq!(intent("Changed.", "Stop it."), before);
    }

    #[cfg(unix)]
    #[test]
    fn a_design_file_linked_out_of_design_is_left_out_by_every_reader() {
        use std::os::unix::fs::symlink;

        crate::test_support::with_root(|root| {
            let flow = crate::layout::flow_docs_dir(root, "linked");
            fs::create_dir_all(flow.join("design")).expect("design dir");
            fs::create_dir_all(flow.join("notes")).expect("notes dir");
            fs::write(root.join("outside.md"), "## Keys\nOutside.\n").expect("outside");
            fs::write(flow.join("notes/nav.md"), "## Keys\nA note.\n").expect("note");
            fs::write(flow.join("design/kept.md"), "## Keys\nKept.\n").expect("design file");
            for (link, to) in [
                ("design/alias.md", flow.join("design/kept.md")),
                ("design/note.md", flow.join("notes/nav.md")),
                ("design/out.md", root.join("outside.md")),
                ("design/folder.md", flow.join("design")),
                ("design/loop.md", flow.join("design/loop.md")),
            ] {
                symlink(to, flow.join(link)).expect(link);
            }

            let listing = authored::list(root, "linked").expect("the listing");
            let listed: Vec<&str> = listing["files"]
                .as_array()
                .expect("files")
                .iter()
                .filter(|file| file["kind"] == "design")
                .map(|file| file["path"].as_str().expect("a path"))
                .collect();
            assert_eq!(listed, ["design/alias.md", "design/kept.md"]);

            let digest = digest_of(&plan(), &tasks(), &flow).expect("the digest");
            for name in ["alias", "kept", "note", "out", "folder", "loop"] {
                let file = format!("design/{name}.md");
                let citation = format!("{file}#keys");
                let taken = listed.contains(&file.as_str());
                assert_eq!(digest.contains_key(&citation), taken, "digest: {file}");
                assert_eq!(
                    check::design_section(&flow, &citation).is_some(),
                    taken,
                    "citation: {file}"
                );
                assert_eq!(
                    design_path(&flow, &file).is_some(),
                    taken,
                    "review edit: {file}"
                );
                assert_eq!(
                    authored::read(root, "linked", &file).is_ok(),
                    taken,
                    "read: {file}"
                );
            }
        });
    }

    #[test]
    fn an_edited_value_changes_only_its_own_digest() {
        let authored = tempfile::tempdir().expect("tempdir");
        let before = digest_of(&plan(), &tasks(), authored.path()).expect("the digest");
        let mut edited = plan();
        edited.decisions[0].why = "a sharper reason".to_string();
        let after = digest_of(&edited, &tasks(), authored.path()).expect("the digest");
        let changed: Vec<&String> = after
            .iter()
            .filter(|(key, value)| before.get(*key) != Some(*value))
            .map(|(key, _)| key)
            .collect();
        assert_eq!(changed, ["decision:D1.why"]);
    }

    #[test]
    fn an_entry_target_digests_under_its_whole_list() {
        assert_eq!(
            digest_key("task:x.spec.accept[2]"),
            "task:x.spec.accept".to_string()
        );
        assert_eq!(
            digest_key("task:x.spec.premises[+]"),
            "task:x.spec.premises"
        );
        assert_eq!(digest_key("decision:D1.why"), "decision:D1.why");
        assert_eq!(digest_key("not a target"), "not a target");
    }

    fn digest(pairs: &[(&str, &str)]) -> PlanDigest {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn the_delta_compares_each_target_with_the_latest_run_holding_it() {
        use PlanCover::{Milestone, Recheck, Whole};
        let delta = |current: &PlanDigest, finished: &[(PlanCover, &PlanDigest)]| {
            let finished: Vec<(PlanCover, PlanDigest)> = finished
                .iter()
                .map(|(cover, digest)| (*cover, (*digest).clone()))
                .collect();
            review_delta(current, &finished)
        };
        let current = digest(&[("a", "1"), ("b", "2"), ("c", "3")]);
        assert!(delta(&current, &[]).is_empty(), "no digested run");

        let full = digest(&[("a", "1"), ("b", "0")]);
        assert_eq!(delta(&current, &[(Whole, &full)]), ["b", "c"]);

        let recheck = digest(&[("b", "2")]);
        assert_eq!(
            delta(&current, &[(Whole, &full), (Recheck, &recheck)]),
            ["c"]
        );
        assert_eq!(
            delta(&current, &[(Recheck, &recheck)]),
            ["a", "c"],
            "the whole review kept no digest"
        );

        let stale = digest(&[("a", "0")]);
        assert_eq!(
            delta(&current, &[(Whole, &full), (Recheck, &stale)]),
            ["a", "b", "c"]
        );
        assert_eq!(delta(&current, &[(Milestone, &stale)]), ["a"]);
        assert_eq!(
            delta(&current, &[(Milestone, &stale), (Recheck, &recheck)]),
            ["a"]
        );
        assert_eq!(
            delta(&current, &[(Whole, &full), (Milestone, &recheck)]),
            ["c"]
        );

        let current = digest(&[
            ("handover:H1.action", "1"),
            ("handover:H1.blocks", "2"),
            ("handover:H1.ready_check", "3"),
        ]);
        let narrow = digest(&[("handover:H1.action", "1")]);
        assert!(delta(&current, &[(Whole, &narrow)]).is_empty());

        let wider = digest(&[("handover:H1.blocks", "0")]);
        assert_eq!(
            delta(&current, &[(Whole, &narrow), (Whole, &wider)]),
            ["handover:H1.blocks"]
        );

        let whole = digest(&[("handover:H1.action", "1"), ("handover:H2.action", "1")]);
        let one = digest(&[("handover:H1.action", "1"), ("handover:H1.blocks", "0")]);
        let current = digest(&[
            ("handover:H1.action", "1"),
            ("handover:H1.blocks", "2"),
            ("handover:H2.action", "1"),
            ("handover:H2.blocks", "2"),
        ]);
        assert_eq!(
            delta(&current, &[(Whole, &whole), (Milestone, &one)]),
            ["handover:H1.blocks"],
            "a run on one milestone says nothing of a handover it does not cover"
        );

        let bare = digest(&[]);
        let action = digest(&[("handover:H1.action", "1")]);
        let current = digest(&[("handover:H1.action", "1"), ("handover:H1.blocks", "2")]);
        assert_eq!(
            delta(&current, &[(Whole, &bare), (Recheck, &action)]),
            ["handover:H1.blocks"],
            "a whole-plan run that saw no handover left no field out"
        );
    }

    #[test]
    fn a_removed_surface_is_seen_only_beside_its_own_milestone() {
        let whole = digest(&[
            ("milestone:A.goal", "1"),
            ("milestone:A.surfaces", "2"),
            ("milestone:B.goal", "3"),
        ]);
        let finished = [(PlanCover::Whole, whole)];
        let removed = |current: &[(&str, &str)]| -> Vec<String> {
            removed_surfaces(&digest(current), &finished)
                .into_keys()
                .collect()
        };
        assert_eq!(
            removed(&[("milestone:A.goal", "1"), ("milestone:B.goal", "3")]),
            ["milestone:A.surfaces"]
        );
        assert!(removed(&[("milestone:B.goal", "3")]).is_empty());
    }
}
