//! `plan milestone drop`: takes a milestone the user no longer wants out of the
//! flow in one write.
//!
//! Its rows go and its `[[milestones]]` row stays, marked `dropped`, so the id
//! is never reused and the goal and the reason stay readable. The row keeps the
//! removed ids and files, which is how `plan check` tells a record that named
//! them from one naming work that never existed.
//!
//! A dropped milestone holds nothing back, so each milestone after it takes
//! over what it waited on.

use std::collections::BTreeSet;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::milestone::{change, refuse, trimmed};
use super::store;
use crate::cli::PlanMilestoneDropArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::output::print_json_compact;
use crate::tasks::schema::{DEFAULT_ACTOR, ELABORATION_DROPPED, Store};
use crate::tasks::{
    milestones, mutate_store, plan_records_naming, resolve_store_path, retire_milestone,
};

pub(super) fn run(args: PlanMilestoneDropArgs) -> Result<()> {
    let PlanMilestoneDropArgs {
        target,
        id,
        reason,
        integrity,
    } = args;
    let id = id.trim();
    let reason = trimmed(Some(&reason));
    if reason.is_empty() {
        return Err(refuse(
            "`--reason` must say why the milestone is dropped".to_string(),
        ));
    }
    store::require_plan_store(&store::resolve(&target.slug)?)?;
    let path = resolve_store_path(Some(&target.slug), None)?;
    let retired = mutate_store(&path, &integrity, |store: &mut Store| {
        let Some(index) = store.milestones.iter().position(|spec| spec.id == id) else {
            return Err(tagged_err(
                ErrorKind::NotFound,
                None,
                format!("no milestone `{id}` in the store"),
            ));
        };
        if store.milestones[index].is_dropped() {
            return Err(refuse(format!(
                "milestone `{id}` was already dropped: {}",
                store.milestones[index].drop_reason
            )));
        }
        // Read while the rows are still here: their needs are part of the order.
        let waited_on = milestones::upstream(store)?.remove(id).unwrap_or_default();
        let retired = retire_milestone(store, id, reason)?;
        let spec = &mut store.milestones[index];
        let old = std::mem::replace(&mut spec.elaboration, ELABORATION_DROPPED.to_string());
        spec.drop_reason = reason.to_string();
        spec.dropped_rows = retired.ids.clone();
        spec.dropped_files = retired.files.clone();
        if store.audit {
            let empty = || json!([]).to_string();
            let changes = [
                ("elaboration", old, ELABORATION_DROPPED.to_string()),
                ("drop_reason", String::new(), reason.to_string()),
                ("dropped_rows", empty(), json!(retired.ids).to_string()),
                ("dropped_files", empty(), json!(retired.files).to_string()),
            ];
            for (field, old, new) in changes.into_iter().filter(|(_, old, new)| old != new) {
                store
                    .changes
                    .push(change(id, field, old, new, DEFAULT_ACTOR, reason)?);
            }
        }
        hand_on(store, id, &waited_on, reason)?;
        Ok(retired)
    })?;

    let plan_refs: Vec<JsonValue> = plan_records_naming(&path, &retired.ids)
        .into_iter()
        .map(|(task, entry)| {
            json!({
                "task": task,
                "kind": entry.kind,
                "id": entry.id,
                "field": entry.field,
            })
        })
        .collect();
    print_json_compact(&json!({
        "ok": true,
        "id": id,
        "dropped_rows": retired.ids,
        "dropped_files": retired.files,
        "backlog": retired.closes,
        "plan_refs": plan_refs,
    }))
}

/// Adds `waited_on` to the `after` of every milestone that names `dropped`.
/// An id not stored before the milestone is left out, since `plan check`
/// refuses an `after` that points forward.
fn hand_on(
    store: &mut Store,
    dropped: &str,
    waited_on: &BTreeSet<String>,
    reason: &str,
) -> Result<()> {
    let mut earlier: Vec<String> = Vec::new();
    for spec in &mut store.milestones {
        if spec.after.iter().any(|named| named == dropped) {
            let old = json!(spec.after).to_string();
            let gained: Vec<String> = earlier
                .iter()
                .filter(|id| waited_on.contains(*id) && !spec.after.contains(id))
                .cloned()
                .collect();
            if !gained.is_empty() {
                spec.after.extend(gained);
                if store.audit {
                    let new = json!(spec.after).to_string();
                    store
                        .changes
                        .push(change(&spec.id, "after", old, new, DEFAULT_ACTOR, reason)?);
                }
            }
        }
        earlier.push(spec.id.clone());
    }
    Ok(())
}
