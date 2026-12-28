//! The `plan request` leaves: a running worker's one request of its run for
//! files it does not hold and corrections to its own spec, and the
//! orchestrator's rulings on it.
//!
//! `add` rules each path item a command can settle inside the plan.toml write
//! lock, so two concurrent posts cannot both be granted one path: a forbidden
//! path, one the task already holds and one another row could edit alongside
//! it are denied, and a declared generated output of an input the task holds
//! is granted. Everything else stays open for `rule`. Nothing here writes the
//! task store; the drain applies grants and then marks them `applied`.
//!
//! A `writes` item is denied by `add` when its target or staged source breaks
//! a rule, and otherwise left open; `rule` re-checks a granted one and copies
//! its staged content to the target itself, so no other writer touches a
//! protected path.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};

use super::claims;
use super::holders::{self, Holder, fold_key};
use super::run_look::{check_keys, entries, text};
use super::schema::PlanStore;
use super::schema_request::{
    ChangeField, ChangeItem, PathItem, Request, RequestStatus, RuledBy, Ruling, WriteItem,
};
use super::stage::IMPLEMENT_PREFIX;
use super::store;
use crate::cli::{
    PlanRequestAddArgs, PlanRequestAppliedArgs, PlanRequestListArgs, PlanRequestRuleArgs,
};
use crate::errors::refusal;
use crate::generated;
use crate::io::{
    atomic_write, guard_write_path, read_json_value_from_arg, read_ndjson_source, repo_or_cwd_root,
};
use crate::items::{check_row_keys, parse_ndjson_batch, row_err, row_string};
use crate::output::{Rows, print_json_compact, print_report};
use crate::tasks::schema::{RUN_BY_LOOK, Store, TaskRow, TaskSpec, unknown_task};

const PAYLOAD_KEYS: &[&str] = &["paths", "changes", "writes"];
const PATH_KEYS: &[&str] = &["path", "why"];
const CHANGE_KEYS: &[&str] = &["field", "what", "evidence", "accept", "check"];
const WRITE_KEYS: &[&str] = &["path", "from"];
const RULE_KEYS: &[&str] = &["item", "ruling", "reason"];
const MAX_PATHS: usize = 16;

struct Payload {
    paths: Vec<(String, String)>,
    /// Each unruled, its `accept` not yet held against the task's spec.
    changes: Vec<ChangeItem>,
    /// Each `(path, from)`, both canonical.
    writes: Vec<(String, String)>,
}

pub(super) fn add(args: PlanRequestAddArgs) -> Result<()> {
    let PlanRequestAddArgs {
        target,
        task,
        json,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    let payload = parse_payload(&read_json_value_from_arg(&json).context("parsing --json")?)?;
    // A malformed generated-file map must not cost a running worker its one
    // request: without it no output is granted mechanically, so every path
    // stays open for the orchestrator, and the summary names the problem.
    let mut warnings = Vec::new();
    let generators = if payload.paths.is_empty() {
        Vec::new()
    } else {
        generated::load(&repo_or_cwd_root()?).unwrap_or_else(|err| {
            warnings.push(format!(
                "{} is malformed, so no declared output was granted: {err}",
                generated::CONFIG
            ));
            Vec::new()
        })
    };
    let tasks = store::load_tasks(slug, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let at = crate::time::now_toml_datetime()?;

    let request = store::mutate(&store::resolve(slug)?, &integrity, |plan| {
        let (run_id, milestone) = dispatching_run(plan, task)?;
        if let Some(earlier) = plan
            .requests
            .iter()
            .find(|r| r.run_id == run_id && r.task == task)
        {
            return Err(refusal(format!(
                "task {task} already posted request {} in run {run_id}; a task posts one \
                 request per run",
                earlier.id
            )));
        }
        let row = tasks.find(task).ok_or_else(|| unknown_task(task))?;
        let held: Vec<String> = row.files.clone();
        let outputs: BTreeSet<String> = generated::outputs_of(&generators, &row.files)
            .iter()
            .map(|o| fold_key(o))
            .collect();

        let mut paths = Vec::with_capacity(payload.paths.len());
        for (path, why) in &payload.paths {
            let (ruling, by, reason) = rule_path(slug, &tasks, plan, task, path, &held, &outputs)?;
            paths.push(PathItem {
                path: path.clone(),
                why: why.clone(),
                ruling,
                by,
                reason,
            });
        }
        let spec = tasks.spec_for(&row.r#ref);
        for (index, change) in payload.changes.iter().enumerate() {
            if let Some(reason) = accept_entry_refusal(task, spec, change) {
                return Err(refusal(format!("changes[{index}]: {reason}")));
            }
        }
        let writes = payload
            .writes
            .iter()
            .map(|(path, from)| {
                let (ruling, by, reason) = match write_refusal(&root, slug, row, spec, path, from) {
                    Some(reason) => (Ruling::Denied, RuledBy::Tomlctl, reason),
                    None => (Ruling::Open, RuledBy::Unset, String::new()),
                };
                WriteItem {
                    path: path.clone(),
                    from: from.clone(),
                    ruling,
                    by,
                    reason,
                }
            })
            .collect();

        let mut request = Request {
            id: plan.mint_request_id(),
            run_id,
            milestone,
            task,
            at,
            status: RequestStatus::Open,
            ruled_at: None,
            applied: false,
            paths,
            changes: payload.changes.clone(),
            writes,
        };
        settle(&mut request, at);
        plan.requests.push(request.clone());
        Ok(request)
    })?;
    let mut out = summary(&request);
    if !warnings.is_empty() {
        out["warnings"] = json!(warnings);
    }
    print_json_compact(&out)
}

/// Why `change` cannot correct the accept entry it names, or `None` when it
/// names none or can: `task`'s spec holds no such entry, or the entry is one
/// that takes no command.
fn accept_entry_refusal(task: u32, spec: Option<&TaskSpec>, change: &ChangeItem) -> Option<String> {
    let position = change.accept?;
    let entries = spec.map_or(&[][..], |spec| spec.accept.as_slice());
    let Some(entry) = usize::try_from(position).ok().and_then(|i| entries.get(i)) else {
        return Some(format!(
            "task {task} has no accept entry {position}; it holds {}, counted from 0",
            entries.len()
        ));
    };
    (!change.check.is_empty() && entry.owner() == RUN_BY_LOOK).then(|| {
        format!(
            "accept entry {position} of task {task} is judged on captures, so it takes no `check`"
        )
    })
}

/// The run id and milestone of the newest open `implement:<id>` run that
/// dispatched `task`.
fn dispatching_run(plan: &PlanStore, task: u32) -> Result<(String, String)> {
    store::open_runs(plan)
        .into_iter()
        .rev()
        .find_map(|run| {
            let milestone = run.step.strip_prefix(IMPLEMENT_PREFIX)?;
            run.tasks
                .contains(&task)
                .then(|| (run.run_id.clone(), milestone.to_string()))
        })
        .ok_or_else(|| {
            refusal(format!(
                "no open `implement:<milestone>` run lists task {task}; a request is posted \
                 only by a task its milestone's live run dispatched"
            ))
        })
}

/// The mechanical ruling of one path item, in precedence order; an item no
/// rule settles stays open.
fn rule_path(
    slug: &str,
    tasks: &Store,
    plan: &PlanStore,
    task: u32,
    path: &str,
    held: &[String],
    outputs: &BTreeSet<String>,
) -> Result<(Ruling, RuledBy, String)> {
    let key = fold_key(path);
    if let Some(reason) = holders::forbidden(slug, path) {
        return Ok((Ruling::Denied, RuledBy::Tomlctl, reason));
    }
    if already_held(held, path) {
        return Ok((
            Ruling::Denied,
            RuledBy::Tomlctl,
            "already held by this task".to_string(),
        ));
    }
    if let Some(holder) = holders::holder(tasks, plan, task, path)? {
        return Ok((Ruling::Denied, RuledBy::Tomlctl, held_by(&holder)));
    }
    if outputs.contains(&key) {
        return Ok((
            Ruling::Granted,
            RuledBy::Tomlctl,
            format!(
                "a declared output, in {}, of an input this task holds",
                generated::CONFIG
            ),
        ));
    }
    Ok((Ruling::Open, RuledBy::Unset, String::new()))
}

/// Whether one of the task's own `files` entries owns `path`.
fn already_held(held: &[String], path: &str) -> bool {
    held.iter().any(|entry| claims::owns_folded(entry, path))
}

fn held_by(holder: &Holder) -> String {
    match &holder.grant {
        None => format!("held by task {} ({})", holder.task, holder.status),
        Some(id) => format!(
            "granted to task {} ({}) in request {id}",
            holder.task, holder.status
        ),
    }
}

/// Why tomlctl may not copy `from` to `path` for task `row`, or `None` when it
/// may: the target and source rules of [`holders`], then the task naming the
/// target in its `files` or its spec.
fn write_refusal(
    root: &Path,
    slug: &str,
    row: &TaskRow,
    spec: Option<&TaskSpec>,
    path: &str,
    from: &str,
) -> Option<String> {
    holders::unwritable(root, path)
        .or_else(|| {
            (!named_by_task(row, spec, path)).then(|| {
                format!(
                    "`{path}` is named neither by task {}'s files nor by its spec",
                    row.id
                )
            })
        })
        .or_else(|| holders::unstaged(root, slug, from))
}

/// Whether one of the task's `files` entries owns `path`, or its row or spec
/// text names it as a whole path.
fn named_by_task(row: &TaskRow, spec: Option<&TaskSpec>, path: &str) -> bool {
    if already_held(&row.files, path) {
        return true;
    }
    let mut texts: Vec<&str> = vec![&row.title, &row.action, &row.detail];
    if let Some(spec) = spec {
        texts.push(&spec.outcome);
        texts.extend(spec.constraints.iter().map(String::as_str));
        for accept in &spec.accept {
            texts.extend([accept.behaviour.as_str(), accept.check.as_str()]);
        }
        for means in &spec.means {
            texts.extend([means.text.as_str(), means.detail.as_str()]);
        }
        texts.extend(spec.design.iter().map(String::as_str));
    }
    let needle = fold_key(path);
    texts.iter().any(|text| mentions(text, &needle))
}

/// Whether `text`, slashes normalised and case folded, holds `needle` with no
/// path character joined to either end, so `a/b.toml` is not found inside
/// `x/a/b.toml` or `a/b.toml.bak`. A sentence's closing `.` still ends it.
fn mentions(text: &str, needle: &str) -> bool {
    let hay = text.replace('\\', "/").to_lowercase();
    let joins = |c: char| c.is_alphanumeric() || matches!(c, '_' | '-' | '/');
    hay.match_indices(needle).any(|(at, _)| {
        let open = hay[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !joins(c) && c != '.');
        let mut rest = hay[at + needle.len()..].chars();
        let close = match rest.next() {
            None => true,
            Some('.') => rest.next().is_none_or(|c| !joins(c)),
            Some(c) => !joins(c),
        };
        open && close
    })
}

/// Marks the request ruled once no item is left open.
fn settle(request: &mut Request, at: toml::value::Datetime) {
    let open = request.paths.iter().any(|p| p.ruling == Ruling::Open)
        || request.changes.iter().any(|c| c.ruling == Ruling::Open)
        || request.writes.iter().any(|w| w.ruling == Ruling::Open);
    if !open {
        request.status = RequestStatus::Ruled;
        request.ruled_at = Some(at);
    }
}

fn parse_payload(value: &JsonValue) -> Result<Payload> {
    let object = value.as_object().ok_or_else(|| {
        refusal("`--json` must be a JSON object with any of `paths`, `changes` and `writes`")
    })?;
    check_keys(object, PAYLOAD_KEYS, "the payload")?;

    let mut seen = BTreeSet::new();
    let mut paths = Vec::new();
    for (index, entry) in entries(object, "paths")?.into_iter().enumerate() {
        let at = format!("paths[{index}]");
        check_keys(entry, PATH_KEYS, &at)?;
        let raw = text(entry, "path", &at)?;
        let path = generated::canonical_path(&raw);
        if path.is_empty() {
            return Err(refusal(format!("{at}: `{raw}` names no file")));
        }
        if !seen.insert(fold_key(&path)) {
            return Err(refusal(format!(
                "{at}: `{path}` is named twice; name each path once"
            )));
        }
        paths.push((path, text(entry, "why", &at)?));
    }
    if paths.len() > MAX_PATHS {
        return Err(refusal(format!(
            "a request names at most {MAX_PATHS} paths, not {}",
            paths.len()
        )));
    }

    let mut corrected = BTreeSet::new();
    let mut changes = Vec::new();
    for (index, entry) in entries(object, "changes")?.into_iter().enumerate() {
        let at = format!("changes[{index}]");
        check_keys(entry, CHANGE_KEYS, &at)?;
        let raw = text(entry, "field", &at)?;
        let field = ChangeField::parse(&raw).ok_or_else(|| {
            refusal(format!(
                "{at}: unknown field `{raw}` — expected one of {}",
                ChangeField::VOCABULARY.join(", ")
            ))
        })?;
        if field != ChangeField::Accept
            && let Some(key) = ["accept", "check"].iter().find(|k| entry.contains_key(**k))
        {
            return Err(refusal(format!(
                "{at}: `{key}` is allowed only with `field` `accept`, not `{raw}`"
            )));
        }
        let accept = entry
            .get("accept")
            .map(|value| {
                value
                    .as_u64()
                    .and_then(|n| u32::try_from(n).ok())
                    .ok_or_else(|| {
                        refusal(format!(
                            "{at}: `accept` must be the entry's position, a whole number \
                             counted from 0"
                        ))
                    })
            })
            .transpose()?;
        let check = if entry.contains_key("check") {
            if accept.is_none() {
                return Err(refusal(format!(
                    "{at}: `check` needs `accept`, the position of the entry it corrects"
                )));
            }
            text(entry, "check", &at)?
        } else {
            String::new()
        };
        if let Some(position) = accept
            && !corrected.insert(position)
        {
            return Err(refusal(format!(
                "{at}: accept entry {position} is named twice; name each entry once"
            )));
        }
        changes.push(ChangeItem {
            field,
            what: text(entry, "what", &at)?,
            evidence: text(entry, "evidence", &at)?,
            accept,
            check,
            ruling: Ruling::Open,
            by: RuledBy::Unset,
            reason: String::new(),
        });
    }

    let mut seen = BTreeSet::new();
    let mut writes = Vec::new();
    for (index, entry) in entries(object, "writes")?.into_iter().enumerate() {
        let at = format!("writes[{index}]");
        check_keys(entry, WRITE_KEYS, &at)?;
        let mut pair = [String::new(), String::new()];
        for (slot, key) in pair.iter_mut().zip(WRITE_KEYS) {
            let raw = text(entry, key, &at)?;
            *slot = generated::canonical_path(&raw);
            if slot.is_empty() {
                return Err(refusal(format!("{at}: `{key}` `{raw}` names no file")));
            }
        }
        let [path, from] = pair;
        if !seen.insert(fold_key(&path)) {
            return Err(refusal(format!(
                "{at}: `{path}` is written twice; name each target once"
            )));
        }
        writes.push((path, from));
    }
    if writes.len() > MAX_PATHS {
        return Err(refusal(format!(
            "a request names at most {MAX_PATHS} writes, not {}",
            writes.len()
        )));
    }

    if paths.is_empty() && changes.is_empty() && writes.is_empty() {
        return Err(refusal(
            "a request needs at least one item in `paths`, `changes` or `writes`",
        ));
    }
    Ok(Payload {
        paths,
        changes,
        writes,
    })
}

/// One `rule` row: the item it names and the ruling to write.
struct RuleRow {
    line: usize,
    item: String,
    ruling: Ruling,
    reason: String,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ItemRef {
    Path(usize),
    Change(usize),
    Write(usize),
}

pub(super) fn rule(args: PlanRequestRuleArgs) -> Result<()> {
    let PlanRequestRuleArgs {
        id,
        target,
        ndjson,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    let rows = parse_rule_rows(&read_ndjson_source(&ndjson)?)?;
    let tasks = store::load_tasks(slug, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let at = crate::time::now_toml_datetime()?;

    let (request, copied) = store::mutate(&store::resolve(slug)?, &integrity, |plan| {
        let index = plan
            .requests
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| refusal(format!("no request `{id}`")))?;
        let request = &plan.requests[index];
        if request.status != RequestStatus::Open {
            return Err(refusal(format!(
                "request {id} is {}; only an open request is ruled",
                request.status.as_str()
            )));
        }

        let mut named = BTreeSet::new();
        let mut edits = Vec::with_capacity(rows.len());
        for row in &rows {
            let item = item_ref(&row.item)
                .filter(|item| match item {
                    ItemRef::Path(i) => *i < request.paths.len(),
                    ItemRef::Change(i) => *i < request.changes.len(),
                    ItemRef::Write(i) => *i < request.writes.len(),
                })
                .ok_or_else(|| {
                    row_err(row.line, format!("request {id} has no item `{}`", row.item))
                })?;
            if !named.insert(item) {
                return Err(row_err(
                    row.line,
                    format!("item `{}` is ruled twice", row.item),
                ));
            }
            let current = match item {
                ItemRef::Path(i) => request.paths[i].ruling,
                ItemRef::Change(i) => request.changes[i].ruling,
                ItemRef::Write(i) => request.writes[i].ruling,
            };
            if current != Ruling::Open {
                return Err(row_err(
                    row.line,
                    format!(
                        "item `{}` of request {id} is already ruled {}",
                        row.item,
                        current.as_str()
                    ),
                ));
            }
            if row.ruling == Ruling::Granted {
                match item {
                    ItemRef::Path(i) => {
                        let path = &request.paths[i].path;
                        if let Some(holder) = holders::holder(&tasks, plan, request.task, path)? {
                            return Err(row_err(
                                row.line,
                                format!("cannot grant `{path}`: {}", held_by(&holder)),
                            ));
                        }
                    }
                    ItemRef::Write(i) => {
                        let write = &request.writes[i];
                        let owner = tasks
                            .find(request.task)
                            .ok_or_else(|| row_err(row.line, unknown_task(request.task)))?;
                        let spec = tasks.spec_for(&owner.r#ref);
                        if let Some(reason) =
                            write_refusal(&root, slug, owner, spec, &write.path, &write.from)
                        {
                            return Err(row_err(
                                row.line,
                                format!("cannot grant `{}`: {reason}", write.path),
                            ));
                        }
                    }
                    ItemRef::Change(_) => {}
                }
            }
            edits.push((item, row.ruling, row.reason.clone()));
        }

        // Every check has passed, so the copies run before any ruling is
        // stored: a failed copy refuses the batch and the store is not written.
        let mut copied = Vec::new();
        let mut staged = Vec::new();
        for (item, ruling, _) in &edits {
            if let (ItemRef::Write(i), Ruling::Granted) = (item, ruling) {
                let write = &plan.requests[index].writes[*i];
                staged.push(stage_write(&root, write)?);
                copied.push(json!({
                    "item": format!("w{}", i + 1),
                    "from": write.from,
                    "path": write.path,
                }));
            }
        }
        apply_staged(&staged)?;

        let request = &mut plan.requests[index];
        for (item, ruling, reason) in edits {
            let (slot, by, why) = match item {
                ItemRef::Path(i) => {
                    let p = &mut request.paths[i];
                    (&mut p.ruling, &mut p.by, &mut p.reason)
                }
                ItemRef::Change(i) => {
                    let c = &mut request.changes[i];
                    (&mut c.ruling, &mut c.by, &mut c.reason)
                }
                ItemRef::Write(i) => {
                    let w = &mut request.writes[i];
                    (&mut w.ruling, &mut w.by, &mut w.reason)
                }
            };
            *slot = ruling;
            *by = RuledBy::Orchestrator;
            *why = reason;
        }
        settle(request, at);
        Ok((request.clone(), copied))
    })?;
    let mut out = summary(&request);
    out["copied"] = JsonValue::Array(copied);
    print_json_compact(&out)
}

/// A granted `writes` item read and guarded, with the target's prior bytes
/// (`None` when it did not exist) kept so a failed batch can be undone, and
/// its sidecar's prior bytes when one exists, which the copy then refreshes.
struct StagedWrite {
    target: std::path::PathBuf,
    bytes: Vec<u8>,
    prior: Option<Vec<u8>>,
    sidecar_prior: Option<Vec<u8>>,
}

/// The bytes at `path`, or `None` when no file is there.
fn read_if_present(path: &Path) -> Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("reading {}", path.display())),
    }
}

/// Reads a granted `writes` item's staged content and checks its target under
/// the same `.claude/` containment guard every other tomlctl write passes.
/// Content whose digest a sidecar could not hold is refused here, before any
/// target of the batch is written.
fn stage_write(root: &Path, write: &WriteItem) -> Result<StagedWrite> {
    let from = root.join(&write.from);
    let bytes =
        std::fs::read(&from).with_context(|| format!("reading staged {}", from.display()))?;
    let target = root.join(&write.path);
    guard_write_path(&target, false)?;
    let prior = read_if_present(&target)?;
    let sidecar_prior = read_if_present(&crate::integrity::sidecar_path(&target))?;
    if sidecar_prior.is_some() {
        crate::integrity::refuse_crlf_stamp(&target, &bytes)?;
    }
    Ok(StagedWrite {
        target,
        bytes,
        prior,
        sidecar_prior,
    })
}

/// Writes one staged target, then its sidecar when one was there before.
fn write_staged(item: &StagedWrite) -> Result<()> {
    atomic_write(&item.target, &item.bytes)?;
    if item.sidecar_prior.is_some() {
        crate::io::write_sidecar_for(&item.target, &item.bytes)?;
    }
    Ok(())
}

/// Puts one staged target and its sidecar back as they were before the batch.
fn restore_staged(item: &StagedWrite) {
    match &item.prior {
        Some(prior) => {
            let _ = atomic_write(&item.target, prior);
        }
        None => {
            let _ = std::fs::remove_file(&item.target);
        }
    }
    if let Some(prior) = &item.sidecar_prior {
        let _ = atomic_write(&crate::integrity::sidecar_path(&item.target), prior);
    }
}

/// Writes every staged target; when one fails, it and the targets already
/// written are restored from their prior bytes, or removed when they did not
/// exist.
fn apply_staged(staged: &[StagedWrite]) -> Result<()> {
    for (n, item) in staged.iter().enumerate() {
        if let Err(e) = write_staged(item) {
            for done in &staged[..=n] {
                restore_staged(done);
            }
            return Err(e).with_context(|| format!("writing {}", item.target.display()));
        }
    }
    Ok(())
}

/// `p<n>`, `c<n>` or `w<n>`, numbered from 1, as a zero-based index. `<n>` is
/// plain digits with no leading zero, so each item has exactly one spelling.
fn item_ref(item: &str) -> Option<ItemRef> {
    let (kind, number) = item.split_at_checked(1)?;
    if number.starts_with('0') || !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let number: usize = number.parse().ok()?;
    let index = number.checked_sub(1)?;
    match kind {
        "p" => Some(ItemRef::Path(index)),
        "c" => Some(ItemRef::Change(index)),
        "w" => Some(ItemRef::Write(index)),
        _ => None,
    }
}

fn parse_rule_rows(text: &str) -> Result<Vec<RuleRow>> {
    parse_ndjson_batch(text)?
        .iter()
        .map(|(line, row)| {
            let line = *line;
            check_row_keys(line, row, RULE_KEYS)?;
            let item = row_string(line, "item", row.get("item"))?
                .filter(|item| !item.trim().is_empty())
                .ok_or_else(|| row_err(line, "a row needs `item`"))?;
            let raw = row_string(line, "ruling", row.get("ruling"))?
                .ok_or_else(|| row_err(line, "a row needs `ruling`"))?;
            let ruling = Ruling::parse(&raw)
                .filter(|ruling| *ruling != Ruling::Open)
                .ok_or_else(|| {
                    row_err(
                        line,
                        format!(
                            "unknown ruling `{raw}` — expected one of granted, denied, needs-user"
                        ),
                    )
                })?;
            let reason = row_string(line, "reason", row.get("reason"))?
                .map(|reason| reason.trim().to_string())
                .filter(|reason| !reason.is_empty())
                .ok_or_else(|| row_err(line, "a row needs a non-blank `reason`"))?;
            Ok(RuleRow {
                line,
                item: item.trim().to_string(),
                ruling,
                reason,
            })
        })
        .collect()
}

pub(super) fn list(args: PlanRequestListArgs) -> Result<()> {
    let PlanRequestListArgs { target, integrity } = args;
    let plan = store::load(&store::resolve(&target.slug)?, &integrity)?;
    let rows = plan.requests.iter().map(list_row).collect();
    print_report(JsonValue::Array(rows), Rows::Top)
}

fn list_row(request: &Request) -> JsonValue {
    json!({
        "id": request.id,
        "run_id": request.run_id,
        "milestone": request.milestone,
        "task": request.task,
        "at": request.at.to_string(),
        "status": request.status.as_str(),
        "ruled_at": request.ruled_at.map(|at| at.to_string()).unwrap_or_default(),
        "applied": request.applied,
        "paths": request.paths.iter().map(|p| json!({
            "path": p.path,
            "why": p.why,
            "ruling": p.ruling.as_str(),
            "by": p.by.as_str(),
            "reason": p.reason,
        })).collect::<Vec<_>>(),
        "changes": request.changes.iter().map(|c| {
            let mut change = json!({
                "field": c.field.as_str(),
                "what": c.what,
                "evidence": c.evidence,
                "ruling": c.ruling.as_str(),
                "by": c.by.as_str(),
                "reason": c.reason,
            });
            if let Some(accept) = c.accept {
                change["accept"] = json!(accept);
            }
            if !c.check.is_empty() {
                change["check"] = json!(c.check);
            }
            change
        }).collect::<Vec<_>>(),
        "writes": request.writes.iter().map(|w| json!({
            "path": w.path,
            "from": w.from,
            "ruling": w.ruling.as_str(),
            "by": w.by.as_str(),
            "reason": w.reason,
        })).collect::<Vec<_>>(),
    })
}

pub(super) fn applied(args: PlanRequestAppliedArgs) -> Result<()> {
    let PlanRequestAppliedArgs {
        ids,
        target,
        integrity,
    } = args;
    let ids = ids.into_ids();
    let mut unique: Vec<String> = Vec::with_capacity(ids.len());
    for id in ids.into_iter().map(|id| id.trim().to_string()) {
        if !id.is_empty() && !unique.contains(&id) {
            unique.push(id);
        }
    }
    if unique.is_empty() {
        return Err(refusal("name at least one request id"));
    }
    store::mutate(&store::resolve(&target.slug)?, &integrity, |plan| {
        for id in &unique {
            let request = plan
                .requests
                .iter()
                .find(|r| &r.id == id)
                .ok_or_else(|| refusal(format!("no request `{id}`")))?;
            if request.status == RequestStatus::Open {
                return Err(refusal(format!(
                    "request {id} is still open; rule every item before marking it applied"
                )));
            }
        }
        for request in plan.requests.iter_mut() {
            if unique.contains(&request.id) {
                request.applied = true;
            }
        }
        Ok(())
    })?;
    print_json_compact(&json!({"ok": true, "ids": unique}))
}

fn summary(request: &Request) -> JsonValue {
    let paths = request.paths.iter().enumerate().map(|(i, p)| {
        json!({
            "item": format!("p{}", i + 1),
            "ruling": p.ruling.as_str(),
            "by": p.by.as_str(),
            "reason": p.reason,
        })
    });
    let changes = request.changes.iter().enumerate().map(|(i, c)| {
        json!({
            "item": format!("c{}", i + 1),
            "ruling": c.ruling.as_str(),
            "by": c.by.as_str(),
            "reason": c.reason,
        })
    });
    let writes = request.writes.iter().enumerate().map(|(i, w)| {
        json!({
            "item": format!("w{}", i + 1),
            "ruling": w.ruling.as_str(),
            "by": w.by.as_str(),
            "reason": w.reason,
        })
    });
    json!({
        "ok": true,
        "id": request.id,
        "status": request.status.as_str(),
        "items": paths.chain(changes).chain(writes).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(raw: &str) -> Result<Payload> {
        parse_payload(&serde_json::from_str(raw).expect("valid JSON"))
    }

    #[test]
    fn a_payload_with_both_item_kinds_parses_with_normalised_paths() {
        let parsed = payload(
            r#"{"paths":[{"path":".\\src\\a.rs","why":"A caller."}],
                "changes":[{"field":"accept","what":"Fix it.","evidence":"tests/a.rs"}]}"#,
        )
        .expect("parses");
        assert_eq!(
            parsed.paths,
            [("src/a.rs".to_string(), "A caller.".to_string())]
        );
        assert_eq!(parsed.changes.len(), 1);
        assert_eq!(parsed.changes[0].field, ChangeField::Accept);
    }

    #[test]
    fn paths_are_stored_canonical_and_one_naming_no_file_is_refused() {
        let parsed = payload(r#"{"paths":[{"path":"src/./a//b.rs","why":"w"}]}"#).expect("parses");
        assert_eq!(parsed.paths[0].0, "src/a/b.rs");
        for raw in ["./", ".", "././", "./."] {
            let body = format!(r#"{{"paths":[{{"path":"{raw}","why":"w"}}]}}"#);
            assert!(payload(&body).is_err(), "{raw}");
        }
        assert!(
            payload(r#"{"paths":[{"path":"src/a.rs","why":"b"},{"path":"src/./A.rs","why":"c"}]}"#)
                .is_err()
        );
    }

    #[test]
    fn an_unknown_key_is_refused_naming_it_at_every_level() {
        for (raw, key) in [
            (r#"{"paths":[],"extra":1}"#, "extra"),
            (r#"{"paths":[{"path":"a","why":"b","stray":1}]}"#, "stray"),
            (
                r#"{"changes":[{"field":"means","what":"a","evidence":"b","odd":1}]}"#,
                "odd",
            ),
        ] {
            let message = payload(raw).err().expect(key).to_string();
            assert!(message.contains(key), "{message}");
        }
    }

    #[test]
    fn an_empty_or_oversized_or_duplicated_payload_is_refused() {
        assert!(payload(r#"{}"#).is_err());
        assert!(payload(r#"{"paths":[{"path":"a","why":"b"},{"path":"./A","why":"c"}]}"#).is_err());
        let many: Vec<String> = (0..=MAX_PATHS)
            .map(|i| format!(r#"{{"path":"f{i}","why":"w"}}"#))
            .collect();
        assert!(payload(&format!(r#"{{"paths":[{}]}}"#, many.join(","))).is_err());
    }

    #[test]
    fn a_writes_payload_parses_canonical_and_refuses_a_repeated_target() {
        let parsed = payload(
            r#"{"writes":[{"path":".\\.claude\\ui-capture.toml","from":".implement-runs/f/./u.toml"}]}"#,
        )
        .expect("parses");
        assert_eq!(
            parsed.writes,
            [(
                ".claude/ui-capture.toml".to_string(),
                ".implement-runs/f/u.toml".to_string()
            )]
        );
        for bad in [
            r#"{"writes":[{"path":".claude/a","from":"x"},{"path":".Claude/A","from":"y"}]}"#,
            r#"{"writes":[{"path":".claude/a"}]}"#,
            r#"{"writes":[{"path":"./","from":"x"}]}"#,
            r#"{"writes":[{"path":".claude/a","from":"x","why":"w"}]}"#,
        ] {
            assert!(payload(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_path_is_mentioned_only_as_a_whole_path() {
        let needle = ".claude/ui-capture.toml";
        for text in [
            "Declare `.claude/ui-capture.toml`.",
            "Write .Claude\\UI-Capture.toml then stop",
            ".claude/ui-capture.toml",
            "in (.claude/ui-capture.toml).",
        ] {
            assert!(mentions(text, needle), "{text}");
        }
        for text in [
            "x/.claude/ui-capture.toml",
            ".claude/ui-capture.toml.bak",
            ".claude/ui-capture.tomls",
            "a.claude/ui-capture.toml",
        ] {
            assert!(!mentions(text, needle), "{text}");
        }
    }

    #[test]
    fn folder_entry_holds_a_file_beneath_it_case_folded() {
        let held = vec!["Packages".to_string(), "src/a.ts".to_string()];
        assert!(already_held(&held, "packages/x.ts"));
        assert!(already_held(&held, "src/a.ts"));
        assert!(!already_held(&held, "src/b.ts"));
    }

    #[test]
    fn item_refs_number_from_one() {
        assert!(matches!(item_ref("p1"), Some(ItemRef::Path(0))));
        assert!(matches!(item_ref("c3"), Some(ItemRef::Change(2))));
        assert!(matches!(item_ref("p10"), Some(ItemRef::Path(9))));
        assert!(matches!(item_ref("w2"), Some(ItemRef::Write(1))));
        for bad in ["p0", "x1", "p", "", "c-1", "p01", "p+1", "c 1"] {
            assert!(item_ref(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn a_rule_row_needs_a_known_ruling_and_a_reason() {
        assert!(parse_rule_rows(r#"{"item":"p1","ruling":"granted","reason":"ok"}"#).is_ok());
        for bad in [
            r#"{"item":"p1","ruling":"open","reason":"ok"}"#,
            r#"{"item":"p1","ruling":"granted","reason":" "}"#,
            r#"{"item":"p1","ruling":"granted","reason":"ok","by":"me"}"#,
        ] {
            assert!(parse_rule_rows(bad).is_err(), "{bad}");
        }
    }
}
