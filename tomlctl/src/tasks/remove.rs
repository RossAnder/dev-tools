//! The `remove` write verb and the row removal of `plan milestone drop` — the
//! only paths that take a row out of the store.
//!
//! Two removals cost more than they look, and each is refused unless `--force`:
//! a row past `pending` holds work that has started or landed, and a row other
//! rows depend on carries an ordering constraint they still need. A forced
//! removal splices the row's own `needs` into every dependent rather than
//! dropping the edge — a dependent
//! left with one fewer edge would dispatch ahead of work it still waits on,
//! and one left pointing at the removed id would make the store `dag/`
//! error-class.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use serde_json::json;

use super::finding::{NO_TASK, task_list};
use super::schema::{Change, DEFAULT_ACTOR, Status, Store, TaskRow, normal_path, premise_target};
use super::store;
use crate::cli::{ReadIntegrityArgs, WriteIntegrityArgs};
use crate::errors::{ErrorKind, tagged_err};
use crate::plan::schema::{Bind, PlanStore};

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RemoveOutcome {
    pub(crate) id: u32,
    pub(crate) r#ref: String,
    /// Rows whose `needs`/`coupling` were re-pointed at the removed row's own
    /// dependencies, ascending.
    pub(crate) rewired: Vec<u32>,
    /// Records still naming the removed id, reported and left as they are:
    /// `plan.toml`'s decisions, contracts, handovers and unapplied requests,
    /// then other rows' spec premises.
    pub(crate) plan_refs: Vec<PlanRef>,
}

/// One record naming a removed task: `id` is the record's own id, or the
/// holding row's ref for a premise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlanRef {
    pub(crate) kind: &'static str,
    pub(crate) id: String,
    pub(crate) field: &'static str,
}

impl PlanRef {
    fn new(kind: &'static str, id: &str, field: &'static str) -> Self {
        Self {
            kind,
            id: id.to_string(),
            field,
        }
    }
}

pub(crate) fn remove(
    path: &Path,
    integrity: &WriteIntegrityArgs,
    id: u32,
    force: bool,
    reason: Option<&str>,
) -> Result<RemoveOutcome> {
    let mut outcome = store::mutate(path, integrity, |store| retire(store, id, force, reason))?;
    let mut refs: Vec<PlanRef> = plan_records_naming(path, &[id])
        .into_iter()
        .map(|(_, entry)| entry)
        .collect();
    refs.append(&mut outcome.plan_refs);
    outcome.plan_refs = refs;
    Ok(outcome)
}

/// Each of `plan.toml`'s records naming one of `ids`, with the id it names.
/// The removal has already landed, so an absent `plan.toml`, or one that does
/// not read, reports nothing rather than failing the call.
pub(crate) fn plan_records_naming(store_path: &Path, ids: &[u32]) -> Vec<(u32, PlanRef)> {
    let Some(plan_path) = store_path.parent().map(|dir| dir.join("plan.toml")) else {
        return Vec::new();
    };
    let integrity = ReadIntegrityArgs {
        verify_integrity: false,
        strict_read: false,
    };
    crate::plan::store::load(&plan_path, &integrity)
        .map(|plan| {
            ids.iter()
                .flat_map(|id| {
                    records_naming(&plan, *id)
                        .into_iter()
                        .map(|entry| (*id, entry))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn records_naming(plan: &PlanStore, id: u32) -> Vec<PlanRef> {
    let mut refs = Vec::new();
    for decision in &plan.decisions {
        if decision
            .binds
            .iter()
            .any(|entry| Bind::parse(entry) == Some(Bind::Task(id)))
        {
            refs.push(PlanRef::new("decision", &decision.id, "binds"));
        }
    }
    for contract in &plan.contracts {
        if contract.tasks.contains(&id) {
            refs.push(PlanRef::new("contract", &contract.id, "tasks"));
        }
    }
    for handover in &plan.handovers {
        if handover.source_task == id {
            refs.push(PlanRef::new("handover", &handover.id, "source_task"));
        }
        if handover.blocks.contains(&id) {
            refs.push(PlanRef::new("handover", &handover.id, "blocks"));
        }
    }
    for request in &plan.requests {
        if !request.applied && request.task == id {
            refs.push(PlanRef::new("request", &request.id, "task"));
        }
    }
    refs
}

/// What a dropped milestone's rows leave behind.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct RetiredRows {
    /// Ascending.
    pub(crate) ids: Vec<u32>,
    /// The files the rows claimed, in `normal_path` form, sorted.
    pub(crate) files: Vec<String>,
    /// The backlog items the rows were to close, sorted.
    pub(crate) closes: Vec<String>,
}

/// Removes every row of `milestone`, each leaving the tombstone `remove`
/// writes. Refused whole when a row has started or finished, or when a row
/// outside the milestone depends on one of them.
pub(crate) fn retire_milestone(
    store: &mut Store,
    milestone: &str,
    reason: &str,
) -> Result<RetiredRows> {
    let (own, others): (Vec<&TaskRow>, Vec<&TaskRow>) = store
        .items
        .iter()
        .partition(|row| row.milestone == milestone);
    let ids: BTreeSet<u32> = own.iter().map(|row| row.id).collect();

    let worked: Vec<String> = own
        .iter()
        .filter(|row| !never_held(row))
        .map(|row| {
            let held = match row.agent.trim() {
                "" => String::new(),
                agent => format!(", held by `{agent}`"),
            };
            format!("task {} (`{}`, {}{held})", row.id, row.r#ref, row.status)
        })
        .collect();
    if !worked.is_empty() {
        return Err(refuse(format!(
            "milestone `{milestone}` has started or finished work and cannot be dropped: {}",
            worked.join(", ")
        )));
    }

    let mut waiting: Vec<String> = Vec::new();
    for row in others {
        let needed: BTreeSet<u32> = row
            .needs
            .iter()
            .chain(&row.coupling)
            .copied()
            .filter(|id| ids.contains(id))
            .collect();
        let awaited: BTreeSet<u32> = store
            .spec_for(&row.r#ref)
            .into_iter()
            .flat_map(|spec| &spec.premises)
            .filter_map(|premise| premise_target(&premise.at))
            .filter(|id| ids.contains(id))
            .collect();
        for (how, named) in [("needs", needed), ("has a premise after", awaited)] {
            if !named.is_empty() {
                let named: Vec<u32> = named.into_iter().collect();
                waiting.push(format!(
                    "task {} (`{}`, milestone `{}`) {how} {}",
                    row.id,
                    row.r#ref,
                    row.milestone,
                    task_list(&named, NO_TASK)
                ));
            }
        }
    }
    if !waiting.is_empty() {
        return Err(refuse(format!(
            "milestone `{milestone}` holds work other milestones depend on, so re-point them \
             first: {}",
            waiting.join("; ")
        )));
    }

    let files: BTreeSet<String> = own
        .iter()
        .flat_map(|row| &row.files)
        .map(|file| normal_path(file))
        .collect();
    let closes: BTreeSet<String> = own
        .iter()
        .filter_map(|row| store.links_for(&row.r#ref))
        .flat_map(|link| link.closes.iter().cloned())
        .collect();

    // Every edge left on these rows joins two of them or leaves the milestone,
    // so with them gone no removal rewires a row that is itself about to go.
    for row in store.items.iter_mut().filter(|row| ids.contains(&row.id)) {
        row.needs.clear();
        row.coupling.clear();
    }
    for id in &ids {
        retire(store, *id, true, Some(reason))?;
    }
    Ok(RetiredRows {
        ids: ids.into_iter().collect(),
        files: files.into_iter().collect(),
        closes: closes.into_iter().collect(),
    })
}

/// A replan keeps `agent` when it returns a row to `pending`, so a name there
/// means edits may be in the working tree whatever the status says.
fn never_held(row: &TaskRow) -> bool {
    matches!(
        row.status,
        Status::Pending | Status::Deferred | Status::Parked
    ) && row.agent.trim().is_empty()
        && row.commit.trim().is_empty()
}

/// An audited store records every removal as a tombstone, so it refuses one
/// with no `reason`; a forced removal also records each dependent it rewires.
///
/// The id mark rises past the removed row, so the id never names a second
/// task, and the row's notes and links go with it.
fn retire(store: &mut Store, id: u32, force: bool, reason: Option<&str>) -> Result<RemoveOutcome> {
    let reason = reason.map(str::trim).unwrap_or_default();
    if store.audit && reason.is_empty() {
        return Err(refuse(
            "this store is audited: pass --reason <text> to remove a task".to_string(),
        ));
    }
    let index = store
        .items
        .iter()
        .position(|row| row.id == id)
        .ok_or_else(|| refuse(format!("no task {id} in the store")))?;

    let status = store.items[index].status;
    if status != Status::Pending && !force {
        return Err(refuse(format!(
            "task {id} is `{status}`, not pending: work has started or landed under its `ref` \
             `{}` — pass --force to remove it anyway",
            store.items[index].r#ref
        )));
    }

    let dependents: Vec<u32> = store
        .items
        .iter()
        .filter(|row| row.id != id && (row.needs.contains(&id) || row.coupling.contains(&id)))
        .map(|row| row.id)
        .collect();
    if !dependents.is_empty() && !force {
        return Err(refuse(format!(
            "task {id} is a dependency of {}: re-point them first, or pass --force to splice \
             its own dependencies into theirs",
            task_list(&dependents, NO_TASK)
        )));
    }

    let inherited = store.items[index].needs.clone();
    let mut rewired: Vec<u32> = Vec::new();
    let mut needs_changes: Vec<Change> = Vec::new();
    let at = if store.audit {
        Some(crate::time::now_toml_datetime()?)
    } else {
        None
    };
    for row in &mut store.items {
        if row.id == id {
            continue;
        }
        let before = (row.needs.clone(), row.coupling.clone());
        row.coupling.retain(|target| *target != id);
        if row.needs.contains(&id) {
            row.needs.retain(|target| *target != id);
            for target in &inherited {
                if *target != row.id && !row.needs.contains(target) {
                    row.needs.push(*target);
                }
            }
        }
        if before != (row.needs.clone(), row.coupling.clone()) {
            rewired.push(row.id);
            if at.is_some() && before.0 != row.needs {
                needs_changes.push(Change {
                    at,
                    r#ref: row.r#ref.clone(),
                    field: "needs".to_string(),
                    old: json!(before.0).to_string(),
                    new: json!(row.needs).to_string(),
                    actor: DEFAULT_ACTOR.to_string(),
                    reason: reason.to_string(),
                });
            }
        }
    }

    let removed_ref = store.items[index].r#ref.clone();
    let plan_refs: Vec<PlanRef> = store
        .specs
        .iter()
        .filter(|spec| spec.r#ref != removed_ref)
        .filter(|spec| {
            spec.premises
                .iter()
                .any(|premise| premise_target(&premise.at) == Some(id))
        })
        .map(|spec| PlanRef::new("premise", &spec.r#ref, "premises"))
        .collect();

    store.id_high_water = store.id_high_water.max(id);
    let row = store.items.remove(index);
    store.drop_ref_entries(&row.r#ref);
    if at.is_some() {
        store.changes.push(Change {
            at,
            r#ref: row.r#ref.clone(),
            field: "*".to_string(),
            old: row.title.clone(),
            new: String::new(),
            actor: DEFAULT_ACTOR.to_string(),
            reason: reason.to_string(),
        });
        // The tombstone alone does not say which milestone the row left, and
        // `plan emit lane-check` attributes a removal to it by this row.
        if !row.milestone.is_empty() {
            store.changes.push(Change {
                at,
                r#ref: row.r#ref.clone(),
                field: "milestone".to_string(),
                old: row.milestone.clone(),
                new: String::new(),
                actor: DEFAULT_ACTOR.to_string(),
                reason: reason.to_string(),
            });
        }
        store.changes.extend(needs_changes);
    }
    Ok(RemoveOutcome {
        id,
        r#ref: row.r#ref,
        rewired,
        plan_refs,
    })
}

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::schema::{BacklogLink, Effort, FileNote, TaskSpec};

    fn row(id: u32, needs: &[u32], coupling: &[u32]) -> TaskRow {
        TaskRow {
            id,
            r#ref: format!("task-{id}"),
            title: format!("Task {id}"),
            effort: Effort::S,
            status: Status::Pending,
            milestone: String::new(),
            files: Vec::new(),
            needs: needs.to_vec(),
            coupling: coupling.to_vec(),
            action: String::new(),
            detail: String::new(),
            agent: String::new(),
            commit: String::new(),
        }
    }

    fn retire(store: &mut Store, id: u32, force: bool) -> Result<RemoveOutcome> {
        super::retire(store, id, force, None)
    }

    fn retire_with_reason(store: &mut Store, id: u32, force: bool, reason: &str) {
        super::retire(store, id, force, Some(reason)).expect("the row retires");
    }

    fn spec(r#ref: &str) -> TaskSpec {
        TaskSpec {
            r#ref: r#ref.to_string(),
            outcome: String::new(),
            constraints: Vec::new(),
            accept: Vec::new(),
            premises: Vec::new(),
            means: Vec::new(),
            design: Vec::new(),
            precedent: Vec::new(),
            executor: String::new(),
            surface: String::new(),
        }
    }

    fn audited(items: Vec<TaskRow>) -> Store {
        Store {
            audit: true,
            ..store(items)
        }
    }

    fn store(items: Vec<TaskRow>) -> Store {
        Store {
            items,
            ..Store::default()
        }
    }

    #[test]
    fn an_unclaimed_pending_row_leaves_without_a_force_flag() {
        let mut store = store(vec![row(1, &[], &[]), row(2, &[], &[])]);
        let outcome = retire(&mut store, 2, false).expect("the row retires");

        assert_eq!(
            outcome,
            RemoveOutcome {
                id: 2,
                r#ref: "task-2".to_string(),
                rewired: Vec::new(),
                plan_refs: Vec::new(),
            }
        );
        assert_eq!(
            store.items.iter().map(|row| row.id).collect::<Vec<_>>(),
            vec![1]
        );
    }

    #[test]
    fn a_settled_row_needs_the_force_flag() {
        let mut store = store(vec![row(1, &[], &[])]);
        store.items[0].status = Status::Done;

        let message = retire(&mut store, 1, false)
            .expect_err("a done row is refused")
            .to_string();
        assert!(message.contains("task-1"), "{message}");
        assert!(message.contains("--force"), "{message}");
        assert_eq!(store.items.len(), 1, "a refusal removes nothing");

        retire(&mut store, 1, true).expect("--force removes it");
        assert!(store.items.is_empty());
    }

    /// The ordering the dependent held through the removed row is what the
    /// splice preserves: dropping the edge alone would make task 3 dispatchable
    /// before task 1.
    #[test]
    fn a_forced_removal_splices_its_dependencies_into_every_dependent() {
        let mut store = store(vec![
            row(1, &[], &[]),
            row(2, &[1], &[]),
            row(3, &[2], &[2]),
            row(4, &[1], &[]),
        ]);

        let message = retire(&mut store, 2, false)
            .expect_err("a depended-on row is refused")
            .to_string();
        assert!(message.contains("task 3"), "{message}");

        let outcome = retire(&mut store, 2, true).expect("--force removes it");
        assert_eq!(outcome.rewired, vec![3]);
        assert_eq!(store.find(3).expect("task 3 survives").needs, vec![1]);
        assert!(store.find(3).expect("task 3 survives").coupling.is_empty());
        assert_eq!(store.find(4).expect("task 4 survives").needs, vec![1]);
        assert_eq!(store.find(2), None);
    }

    #[test]
    fn an_audited_removal_needs_a_reason() {
        let mut store = audited(vec![row(1, &[], &[])]);
        for reason in [None, Some("  ")] {
            let message = super::retire(&mut store, 1, false, reason)
                .expect_err("no reason is refused")
                .to_string();
            assert!(message.contains("--reason"), "{message}");
        }
        assert_eq!(store.items.len(), 1);
        assert!(store.changes.is_empty());
    }

    #[test]
    fn an_audited_removal_writes_a_tombstone_and_prunes_the_spec() {
        let mut store = audited(vec![row(1, &[], &[]), row(2, &[], &[])]);
        store.specs = vec![spec("task-1"), spec("task-2")];

        retire_with_reason(&mut store, 2, false, "dropped from scope");
        assert_eq!(store.changes.len(), 1);
        let change = &store.changes[0];
        assert_eq!(change.r#ref, "task-2");
        assert_eq!(change.field, "*");
        assert_eq!(change.old, "Task 2");
        assert_eq!(change.new, "");
        assert_eq!(change.reason, "dropped from scope");
        assert!(change.at.is_some());
        assert_eq!(
            store
                .specs
                .iter()
                .map(|s| s.r#ref.as_str())
                .collect::<Vec<_>>(),
            vec!["task-1"]
        );
    }

    #[test]
    fn an_audited_forced_removal_records_each_rewired_needs() {
        let mut store = audited(vec![row(1, &[], &[]), row(2, &[1], &[]), row(3, &[2], &[])]);
        retire_with_reason(&mut store, 2, true, "merged into 1");

        let needs: Vec<_> = store
            .changes
            .iter()
            .filter(|c| c.field == "needs")
            .collect();
        assert_eq!(needs.len(), 1);
        assert_eq!(needs[0].r#ref, "task-3");
        assert_eq!(needs[0].old, "[2]");
        assert_eq!(needs[0].new, "[1]");
    }

    #[test]
    fn an_unaudited_removal_writes_no_change_but_still_prunes_the_spec() {
        let mut store = store(vec![row(1, &[], &[])]);
        store.specs = vec![spec("task-1")];
        retire(&mut store, 1, false).expect("retires");
        assert!(store.changes.is_empty());
        assert!(store.specs.is_empty());
    }

    #[test]
    fn a_removal_retires_its_id_and_a_lower_one_keeps_the_mark() {
        let mut store = audited(vec![row(1, &[], &[]), row(2, &[], &[]), row(3, &[], &[])]);

        retire_with_reason(&mut store, 3, false, "dropped");
        assert_eq!(store.id_high_water, 3);
        assert_eq!(store.next_id(), 4);

        retire_with_reason(&mut store, 1, false, "dropped");
        assert_eq!(store.id_high_water, 3);
        assert_eq!(store.next_id(), 4);
    }

    #[test]
    fn an_unaudited_removal_also_raises_the_mark() {
        let mut store = store(vec![row(1, &[], &[]), row(2, &[], &[])]);

        retire(&mut store, 2, false).expect("the row retires");
        assert_eq!(store.id_high_water, 2);
        assert_eq!(store.next_id(), 3);
    }

    /// Each of the two rows carries one note and one link.
    fn store_with_side_tables() -> Store {
        let mut store = store(vec![row(1, &[], &[]), row(2, &[], &[])]);
        for r#ref in ["task-1", "task-2"] {
            store.file_notes.push(FileNote {
                r#ref: r#ref.to_string(),
                file: "src/a.rs".to_string(),
                note: "(new)".to_string(),
            });
            store.backlog_links.push(BacklogLink {
                r#ref: r#ref.to_string(),
                closes: vec!["B1".to_string()],
                refs: Vec::new(),
            });
        }
        store
    }

    #[test]
    fn a_removal_prunes_the_rows_own_file_notes_and_backlog_links() {
        let mut store = store_with_side_tables();

        retire(&mut store, 2, false).expect("the row retires");

        let note_refs: Vec<&str> = store.file_notes.iter().map(|n| n.r#ref.as_str()).collect();
        let link_refs: Vec<&str> = store
            .backlog_links
            .iter()
            .map(|l| l.r#ref.as_str())
            .collect();
        assert_eq!(note_refs, ["task-1"]);
        assert_eq!(link_refs, ["task-1"]);
    }

    #[test]
    fn a_refused_removal_leaves_the_mark() {
        let mut store = audited(vec![row(1, &[], &[])]);
        store.items[0].status = Status::Done;

        super::retire(&mut store, 1, false, Some("dropped")).expect_err("needs --force");
        assert_eq!(store.id_high_water, 0);
    }

    /// The premise is reported and left in place: the bind stays dangling
    /// for the caller to settle.
    #[test]
    fn another_rows_premise_after_the_removed_id_is_reported() {
        use crate::tasks::schema::Premise;
        let premise = |at: &str| Premise {
            claim: "c".to_string(),
            check: "true".to_string(),
            at: at.to_string(),
            probe: None,
        };
        let mut store = store(vec![row(1, &[], &[]), row(2, &[], &[]), row(3, &[], &[])]);
        store.specs = vec![spec("task-1"), spec("task-2"), spec("task-3")];
        store.specs[0].premises = vec![premise("after:2"), premise("after:2")];
        store.specs[2].premises = vec![premise("after:20"), premise("base")];

        let outcome = retire(&mut store, 2, false).expect("the row retires");
        assert_eq!(
            outcome.plan_refs,
            vec![PlanRef::new("premise", "task-1", "premises")]
        );
        assert_eq!(store.specs[0].premises[0].at, "after:2");
    }

    #[test]
    fn an_absent_id_names_itself() {
        let mut store = store(vec![row(1, &[], &[])]);
        let message = retire(&mut store, 9, true)
            .expect_err("an absent id is refused")
            .to_string();
        assert!(message.contains("no task 9"), "{message}");
    }
}
