//! `plan close`: marks a flow whose milestones are all committed `complete`,
//! drops it from the active-flow registry, and warns about review findings and
//! backlog claims still open on it. Warnings never block the close.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use super::store;
use crate::cli::{PlanCloseArgs, ReadIntegrityArgs, WriteIntegrityArgs, write_integrity_opts};
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::active::{active_flow_path, find_slug_index};
use crate::io::{OnMissing, items_array, mutate_doc, read_toml, repo_or_cwd_root};
use crate::layout::REVIEW_STORE_FILE;
use crate::output::print_json_compact;
use crate::tasks::{load_store, resolve_store_path};

const CONTEXT_FILE: &str = "context.toml";
const STATUS_COMPLETE: &str = "complete";
const ELABORATE_PREFIX: &str = "elaborate:";
/// The milestone states `plan emit schedule` counts as finished.
const CLOSED_MILESTONE_STATES: [&str; 3] = ["done", "empty", "dropped"];
const OPEN_FINDING_STATUSES: [&str; 3] = ["unverified", "open", "scheduled"];
/// The `backlog reconcile` buckets of a claim whose work the flow has not delivered.
const OPEN_CLAIM_BUCKETS: [&str; 3] = ["unlinked", "stalled", "in-progress"];

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

pub(super) fn run(args: PlanCloseArgs) -> Result<()> {
    let PlanCloseArgs { target, integrity } = args;
    let slug = target.slug.as_str();
    let read_args = ReadIntegrityArgs {
        verify_integrity: integrity.verify_integrity,
        strict_read: false,
    };
    let plan_path = store::resolve(slug)?;
    if !plan_path.is_file() {
        return Err(refuse(format!(
            "flow `{slug}` has no plan.toml; `plan close` refuses a flow with no plan store"
        )));
    }
    let plan = store::load(&plan_path, &read_args)?;
    refuse_unfinished(slug, &plan, &read_args)?;

    let flow_dir = store::flow_dir(&plan_path);
    let context_path = flow_dir.join(CONTEXT_FILE);
    let already_closed = context_status(&context_path)? == STATUS_COMPLETE;

    // Gathered before the status write: reconcile buckets every claim on a
    // complete flow as orphaned.
    let mut warnings = finding_warnings(&flow_dir.join(REVIEW_STORE_FILE))?;
    if !already_closed {
        warnings.extend(backlog_warnings(slug, &read_args)?);
        complete(&context_path, &integrity)?;
    }
    let deregistered = registered(slug)?;
    crate::flow::init::deregister(slug, &integrity)?;

    print_json_compact(&json!({
        "ok": true,
        "slug": slug,
        "status": STATUS_COMPLETE,
        "already_closed": already_closed,
        "deregistered": deregistered,
        "warnings": warnings,
    }))
}

/// Refuses on the first milestone, in store order, that `plan emit schedule`
/// reports as none of `done`, `empty` and `dropped`.
fn refuse_unfinished(
    slug: &str,
    plan: &super::schema::PlanStore,
    read_args: &ReadIntegrityArgs,
) -> Result<()> {
    let elaborating: BTreeSet<String> = store::open_runs(plan)
        .into_iter()
        .filter_map(|run| run.step.strip_prefix(ELABORATE_PREFIX))
        .map(str::to_string)
        .collect();
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, read_args)?;
    let schedule = crate::tasks::milestones::schedule(&tasks, &elaborating)?;
    match schedule
        .milestones
        .iter()
        .find(|m| !CLOSED_MILESTONE_STATES.contains(&m.state))
    {
        Some(m) => Err(refuse(format!(
            "milestone `{}` is `{}`, with {} rows not done; `plan close` needs every \
             milestone done and committed, empty or dropped",
            m.id, m.state, m.left
        ))),
        None => Ok(()),
    }
}

fn context_status(context_path: &Path) -> Result<String> {
    Ok(read_toml(context_path)?
        .get("status")
        .and_then(TomlValue::as_str)
        .unwrap_or_default()
        .to_string())
}

/// One warning per open status that holds findings, with their ids. A flow
/// with no review store has none.
fn finding_warnings(review_path: &Path) -> Result<Vec<JsonValue>> {
    if !review_path.is_file() {
        return Ok(Vec::new());
    }
    let doc = read_toml(review_path)?;
    let rows = items_array(&doc, "findings");
    Ok(OPEN_FINDING_STATUSES
        .iter()
        .filter_map(|status| {
            let ids: Vec<&str> = rows
                .iter()
                .filter(|row| row.get("status").and_then(TomlValue::as_str) == Some(status))
                .filter_map(|row| row.get("id").and_then(TomlValue::as_str))
                .collect();
            (!ids.is_empty()).then(|| json!({ "kind": "findings", "status": status, "ids": ids }))
        })
        .collect())
}

/// One warning per open bucket that holds backlog claims on the flow, with
/// their ids.
fn backlog_warnings(slug: &str, read_args: &ReadIntegrityArgs) -> Result<Vec<JsonValue>> {
    let claims = crate::backlog::reconcile::flow_claims(slug, read_args)?;
    Ok(OPEN_CLAIM_BUCKETS
        .iter()
        .filter_map(|bucket| {
            let ids: Vec<&str> = claims
                .iter()
                .filter(|(_, b)| b == bucket)
                .map(|(id, _)| id.as_str())
                .collect();
            (!ids.is_empty()).then(|| json!({ "kind": "backlog", "bucket": bucket, "ids": ids }))
        })
        .collect())
}

/// Whether the registry holds an entry for `slug` before the close drops it.
fn registered(slug: &str) -> Result<bool> {
    let file = active_flow_path(&repo_or_cwd_root()?);
    if !file.is_file() {
        return Ok(false);
    }
    let doc = read_toml(&file)?;
    Ok(doc
        .get("active")
        .and_then(TomlValue::as_array)
        .is_some_and(|arr| find_slug_index(arr, slug).is_some()))
}

/// `updated` moves with `status`, as `plan approve` moves it.
fn complete(context_path: &Path, integrity: &WriteIntegrityArgs) -> Result<()> {
    let today = crate::time::today_toml_date()?;
    mutate_doc(
        context_path,
        integrity.allow_outside,
        write_integrity_opts(integrity),
        OnMissing::Error,
        |doc| {
            let root = doc
                .as_table_mut()
                .context("context.toml root is not a table")?;
            root.insert(
                "status".to_string(),
                TomlValue::String(STATUS_COMPLETE.to_string()),
            );
            root.insert("updated".to_string(), TomlValue::Datetime(today));
            Ok(())
        },
    )?;
    Ok(())
}
