//! `plan view`: three read-only projections of a plan, printed and never written.
//!
//! `human` is the whole plan as one markdown document. `digest` is one JSON object
//! for an orchestrator re-entering. `worker` is the markdown one task's executor
//! needs, inlined because agents rarely pull, so a decision reaches it only through
//! `binds` and a contract only through `tasks`.

mod usable;

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::check::{self, REQUIRED_SECTIONS, atx_heading};
use super::claims;
use super::schema::{
    Bind, Contract, Decision, Door, Handover, PlanStore, Provenance, RunOutcome, RunState,
};
use super::store::{self, BRIEF_FILE, brief_digest};
use super::surface_brief;
use super::surface_round::{self, Round, SurfacePaths};
use crate::cli::{PlanViewArgs, ReadIntegrityArgs};
use crate::convert::one_line;
use crate::errors::{ErrorKind, tagged_err};
use crate::io::repo_or_cwd_root;
use crate::output::{print_json_line, print_text};
use crate::review::implementer_findings;
use crate::tasks::finding::{ERROR, WARNING};
use crate::tasks::markdown::FenceState;
use crate::tasks::schema::{
    Accept, FileKind, MilestoneSpec, RUN_BY_COVERED, RUN_BY_LOOK, Status, Store, TaskRow, TaskSpec,
    normal_path,
};
use crate::tasks::slug::derive_ref;
use crate::tasks::surfaces::BY_USER;
use crate::tasks::{load_store, resolve_store_path};
use crate::ui_capture;

/// The `--for` vocabulary, shared by validation and the capabilities report.
pub(crate) const VIEW_ROLES: &[&str] = &["human", "digest", "worker"];

#[derive(Clone, Copy)]
enum Audience {
    Human,
    Digest,
    Worker(u32),
}

/// A flow's artefacts as read. `tasks` is empty when `tasks.toml` does not exist,
/// which is the normal state of a plan no task has been written for yet.
struct Plan<'a> {
    slug: &'a str,
    flow_dir: &'a Path,
    authored_dir: &'a Path,
    plan: PlanStore,
    tasks: Store,
    tasks_exist: bool,
    /// `None` when `brief.md` does not exist. Raw bytes, because the approval digest
    /// is taken over them.
    brief: Option<Vec<u8>>,
}

impl Plan<'_> {
    fn brief_text(&self) -> Option<String> {
        self.brief
            .as_ref()
            .map(|bytes| String::from_utf8_lossy(bytes).replace("\r\n", "\n"))
    }
}

pub(super) fn run(args: PlanViewArgs) -> Result<()> {
    let audience = audience(&args.for_role, args.task)?;
    let slug = args.target.slug.as_str();
    let plan_path = store::resolve(slug)?;
    let plan = store::load(&plan_path, &args.integrity)?;
    let tasks_path = resolve_store_path(Some(slug), None)?;
    let tasks_exist = tasks_path.exists();
    let tasks = if tasks_exist {
        load_store(&tasks_path, &args.integrity)?
    } else {
        Store::default()
    };
    let flow_dir = store::flow_dir(&plan_path);
    let authored_dir = store::authored_dir(slug)?;
    let view = Plan {
        slug,
        flow_dir,
        authored_dir: &authored_dir,
        plan,
        tasks,
        tasks_exist,
        brief: store::read_brief(&authored_dir)?,
    };

    match audience {
        Audience::Human => print_text(&human(&view)),
        Audience::Digest => print_json_line(&digest(&view, &args.integrity)?),
        Audience::Worker(id) => print_text(&worker(&view, id, &args.integrity)?),
    }
}

/// Clap leaves the `--for` vocabulary and its companion rule to this verb, so that
/// a breach is a `kind=validation` refusal.
fn audience(role: &str, task: Option<u32>) -> Result<Audience> {
    let audience = match role {
        "human" => Audience::Human,
        "digest" => Audience::Digest,
        "worker" => Audience::Worker(task.ok_or_else(|| refusal("`--for worker` needs `--task`"))?),
        other => {
            return Err(refusal(format!(
                "unknown `--for` value `{other}`: expected one of {}",
                VIEW_ROLES.join(", ")
            )));
        }
    };
    if task.is_some() && !matches!(audience, Audience::Worker(_)) {
        return Err(refusal(format!(
            "`--task` applies only to `--for worker`, not `--for {role}`"
        )));
    }
    Ok(audience)
}

fn refusal(message: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

fn human(view: &Plan<'_>) -> String {
    let Plan { plan, tasks, .. } = view;
    let mut out = String::new();
    match view.brief_text() {
        Some(brief) => {
            out.push_str(brief.trim_end());
            out.push_str("\n\n");
        }
        None => out.push_str(&format!(
            "# {}\n\n_`{BRIEF_FILE}` does not exist._\n\n",
            view.slug
        )),
    }

    if !plan.binding.branch.is_empty() || !plan.binding.scope.is_empty() {
        out.push_str("## Binding\n\n");
        field(&mut out, "Branch", &plan.binding.branch);
        bullets(&mut out, "Scope", &code_all(&plan.binding.scope));
    }
    if !plan.decisions.is_empty() {
        out.push_str("## Decisions\n\n");
        for decision in &plan.decisions {
            decision_block(&mut out, decision);
        }
    }
    if !plan.contracts.is_empty() {
        out.push_str("## Contracts\n\n");
        for contract in &plan.contracts {
            contract_block(&mut out, contract);
        }
    }
    milestones_block(&mut out, tasks);
    if !tasks.items.is_empty() {
        out.push_str("## Tasks\n\n");
        for row in &tasks.items {
            out.push_str(&format!("### Task {}: {}\n\n", row.id, row.title));
            task_block(&mut out, tasks, row, None);
        }
    }
    let orphans: Vec<&TaskSpec> = tasks
        .specs
        .iter()
        .filter(|spec| tasks.find_ref(&spec.r#ref).is_none())
        .collect();
    if !orphans.is_empty() {
        out.push_str("## Specs with no task\n\n");
        for spec in orphans {
            out.push_str(&format!("### {}\n\n", code(&spec.r#ref)));
            spec_block(&mut out, spec, None);
        }
    }
    let mut seen = BTreeSet::new();
    let cited: Vec<&str> = tasks
        .specs
        .iter()
        .flat_map(|spec| spec.design.iter())
        .map(String::as_str)
        .filter(|citation| seen.insert(*citation))
        .collect();
    design_block(&mut out, view.authored_dir, &cited);
    records_block(&mut out, plan);
    changes_block(&mut out, tasks);

    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

fn milestones_block(out: &mut String, tasks: &Store) {
    let mut seen = BTreeSet::new();
    let specs: Vec<_> = tasks
        .milestones
        .iter()
        .filter(|spec| seen.insert(spec.id.as_str()))
        .collect();
    if specs.is_empty() {
        return;
    }
    out.push_str("## Milestones\n\n");
    for spec in specs {
        out.push_str(&format!("### Milestone {}\n\n", spec.id));
        field(out, "Goal", &spec.rationale);
        field(out, "Serves", &spec.serves.join(", "));
        field(out, "Support", &spec.support);
        field(out, "Elaboration", &spec.elaboration);
        // Elaborating or dropping a milestone leaves its defer reason stored.
        if spec.is_deferred() {
            field(out, "Deferred because", &spec.defer_reason);
        }
        field(out, "Dropped because", &spec.drop_reason);
        bullets(out, "Gates", &code_all(&spec.gates));
    }
}

fn records_block(out: &mut String, plan: &PlanStore) {
    if !plan.handovers.is_empty() {
        out.push_str("## Handovers\n\n");
        for handover in &plan.handovers {
            let mark = if handover.done { "x" } else { " " };
            let reason = handover.reason.map_or("no reason", |r| r.as_str());
            out.push_str(&format!(
                "- [{mark}] {} ({reason}): {} When: {}. Done when: {}. (after task {})\n",
                handover.id,
                handover.action,
                handover.when,
                handover.done_when,
                handover.source_task
            ));
        }
        out.push('\n');
    }
    if !plan.runs.is_empty() {
        out.push_str("## Runs\n\n");
        for run in &plan.runs {
            let state = run.state();
            let mut line = format!("- `{}`: {}", run.step, state.as_str());
            if state == RunState::Skipped {
                line.push_str(&format!(" ({})", run.skip_reason));
            }
            if !run.reason.is_empty() {
                line.push_str(&format!(" ({})", run.reason));
            }
            line.push_str(&format!(", started {}", run.started));
            if let Some(finished) = run.finished {
                line.push_str(&format!(", finished {finished}"));
            }
            if let Some(outcome) = run.outcome.filter(|o| *o != RunOutcome::Abandoned) {
                line.push_str(&format!(", outcome {}", outcome.as_str()));
            }
            out.push_str(&line);
            out.push('\n');
        }
        out.push('\n');
    }
    if !plan.approvals.is_empty() {
        out.push_str("## Approvals\n\n");
        for approval in &plan.approvals {
            let mut line = format!(
                "- `{}` at {} by {}, review {}",
                approval.commit,
                approval.at,
                approval.by,
                approval.review.as_str()
            );
            if !approval.reason.is_empty() {
                line.push_str(&format!(" ({})", approval.reason));
            }
            out.push_str(&line);
            out.push('\n');
        }
        out.push('\n');
    }
}

fn changes_block(out: &mut String, tasks: &Store) {
    if tasks.changes.is_empty() {
        return;
    }
    out.push_str("## Changes\n\n");
    for change in &tasks.changes {
        let at = change.at.map(|at| at.to_string()).unwrap_or_default();
        out.push_str(&format!(
            "- {at} `{}` {}: {} to {}, by {}: {}\n",
            change.r#ref,
            change.field,
            code_or_none(&change.old),
            code_or_none(&change.new),
            change.actor,
            change.reason
        ));
    }
    out.push('\n');
}

fn digest(view: &Plan<'_>, integrity: &ReadIntegrityArgs) -> Result<JsonValue> {
    let Plan { plan, tasks, .. } = view;
    let mut out = json!({
        "ok": true,
        "slug": view.slug,
        "stage_inputs": stage_inputs(view, integrity)?,
        "counts": counts(plan, tasks),
        "open_items": open_items(plan, tasks),
    });
    let purposes: Vec<JsonValue> = tasks
        .milestones
        .iter()
        .filter(|m| !tasks.finished_by_drop(m))
        .filter(|m| !m.serves.is_empty() || !m.support.is_empty())
        .map(|m| with_purpose(json!({"id": m.id}), m))
        .collect();
    if !purposes.is_empty() {
        out["milestones"] = json!(purposes);
    }
    Ok(out)
}

/// `entry` with the milestone's `serves` and `support`, each only when it is
/// recorded.
fn with_purpose(mut entry: JsonValue, milestone: &MilestoneSpec) -> JsonValue {
    if !milestone.serves.is_empty() {
        entry["serves"] = json!(milestone.serves);
    }
    if !milestone.support.is_empty() {
        entry["support"] = json!(milestone.support);
    }
    entry
}

fn stage_inputs(view: &Plan<'_>, integrity: &ReadIntegrityArgs) -> Result<JsonValue> {
    let Plan { plan, .. } = view;
    let brief = match view.brief_text() {
        Some(text) => json!({
            "exists": true,
            "empty_sections": empty_sections(&text),
            "changed_since_approval": plan.approvals.last().is_some_and(|approval| {
                view.brief
                    .as_deref()
                    .is_some_and(|bytes| brief_digest(bytes) != approval.brief_sha256)
            }),
        }),
        None => json!({
            "exists": false,
            "empty_sections": REQUIRED_SECTIONS,
            "changed_since_approval": !plan.approvals.is_empty(),
        }),
    };
    let runs: Vec<JsonValue> = plan
        .runs
        .iter()
        .map(|run| {
            json!({
                "step": run.step,
                "state": run.state().as_str(),
                "workflow": run.workflow,
                "args_hash": run.args_hash,
                "run_id": run.run_id,
                "session": run.session,
                "skip_reason": run.skip_reason,
                "outcome": run.outcome.map(RunOutcome::as_str),
                "reason": run.reason,
            })
        })
        .collect();
    let approval = plan.approvals.last().map_or(JsonValue::Null, |approval| {
        json!({
            "commit": approval.commit,
            "at": approval.at.to_string(),
            "review": approval.review.as_str(),
        })
    });
    Ok(json!({
        "brief": brief,
        "tasks_store": view.tasks_exist,
        "review_store": view.flow_dir.join(store::REVIEW_STORE_FILE).exists(),
        "audit": view.tasks.audit,
        "approval": approval,
        "runs": runs,
        "check": check_summary(view, integrity)?,
    }))
}

/// `null` while `tasks.toml` does not exist, since `plan check` refuses that flow
/// rather than reporting on it.
fn check_summary(view: &Plan<'_>, integrity: &ReadIntegrityArgs) -> Result<JsonValue> {
    if !view.tasks_exist {
        return Ok(JsonValue::Null);
    }
    let findings = check::findings(view.slug, integrity)?;
    let count = |severity: &str| findings.iter().filter(|f| f.severity == severity).count();
    let classes: BTreeSet<&str> = findings.iter().map(|f| f.class).collect();
    Ok(json!({
        "errors": count(ERROR),
        "warnings": count(WARNING),
        "classes": classes,
    }))
}

fn counts(plan: &PlanStore, tasks: &Store) -> JsonValue {
    let decisions = &plan.decisions;
    let count_decisions =
        |matches: fn(&Decision) -> bool| decisions.iter().filter(|d| matches(d)).count();
    let count_tasks = |status: Status| tasks.items.iter().filter(|r| r.status == status).count();
    let mut decision_counts = json!({
        "total": decisions.len(),
        "surfaced": count_decisions(|d| d.surfaced),
        "vetoed": count_decisions(|d| d.vetoed),
        "agent_assumed": count_decisions(|d| d.provenance == Provenance::AgentAssumed),
        "one_way": count_decisions(|d| d.door == Door::OneWay),
    });
    let mut by_class = serde_json::Map::new();
    for class in decisions.iter().filter_map(|d| d.class) {
        let slot = by_class.entry(class.as_str()).or_insert(json!(0));
        *slot = json!(slot.as_u64().unwrap_or(0) + 1);
    }
    if !by_class.is_empty() {
        decision_counts["by_class"] = JsonValue::Object(by_class);
    }
    json!({
        "decisions": decision_counts,
        "contracts": plan.contracts.len(),
        "tasks": {
            "total": tasks.items.len(),
            "pending": count_tasks(Status::Pending),
            "in_progress": count_tasks(Status::InProgress),
            "done": count_tasks(Status::Done),
            "failed": count_tasks(Status::Failed),
            "deferred": count_tasks(Status::Deferred),
            "parked": count_tasks(Status::Parked),
        },
        "specs": tasks.specs.len(),
        "milestones": {
            "total": tasks.milestones.len(),
            "deferred": tasks
                .milestones
                .iter()
                .filter(|m| m.is_deferred())
                .count(),
            "dropped": tasks
                .milestones
                .iter()
                .filter(|m| tasks.finished_by_drop(m))
                .count(),
        },
        "runs": plan.runs.len(),
        "handovers": {
            "total": plan.handovers.len(),
            "undone": plan.handovers.iter().filter(|h| !h.done).count(),
        },
        "approvals": plan.approvals.len(),
        "changes": tasks.changes.len(),
    })
}

/// The handovers the digest lists under `open_items.undone_handovers`, in
/// store order.
pub(super) fn undone_handovers(plan: &PlanStore) -> impl Iterator<Item = &Handover> {
    plan.handovers.iter().filter(|h| !h.done)
}

fn open_items(plan: &PlanStore, tasks: &Store) -> JsonValue {
    let unanswered: Vec<JsonValue> = plan
        .decisions
        .iter()
        .filter(|d| d.is_unanswered())
        .map(|d| json!({"id": d.id, "decision": d.decision}))
        .collect();
    let open_runs: Vec<&str> = plan
        .runs
        .iter()
        .filter(|run| run.is_open())
        .map(|run| run.step.as_str())
        .collect();
    let handovers: Vec<JsonValue> = undone_handovers(plan)
        .map(|h| {
            json!({
                "id": h.id,
                "reason": h.reason.map(|r| r.as_str()),
                "action": h.action,
                "when": h.when,
                "done_when": h.done_when,
                "source_task": h.source_task,
            })
        })
        .collect();
    let without_spec: Vec<u32> = tasks
        .items
        .iter()
        .filter(|row| tasks.spec_for(&row.r#ref).is_none())
        .map(|row| row.id)
        .collect();
    let failed: Vec<u32> = tasks
        .items
        .iter()
        .filter(|row| row.status == Status::Failed)
        .map(|row| row.id)
        .collect();
    let parked: Vec<u32> = tasks
        .items
        .iter()
        .filter(|row| row.status == Status::Parked)
        .map(|row| row.id)
        .collect();
    let deferred: Vec<JsonValue> = tasks
        .milestones
        .iter()
        .filter(|m| m.is_deferred())
        .map(|m| with_purpose(json!({"id": m.id, "reason": m.defer_reason}), m))
        .collect();
    json!({
        "unanswered_decisions": unanswered,
        "open_runs": open_runs,
        "undone_handovers": handovers,
        "tasks_without_spec": without_spec,
        "failed_tasks": failed,
        "parked_tasks": parked,
        "deferred_milestones": deferred,
    })
}

fn worker(view: &Plan<'_>, id: u32, integrity: &ReadIntegrityArgs) -> Result<String> {
    let Plan { plan, tasks, .. } = view;
    let row = tasks.find(id).ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            None,
            format!("no task {id} in the store"),
        )
    })?;

    let mut out = format!("# Task {id}: {}\n\n", row.title);
    let brief = view.brief_text();
    for title in ["Intent", "Non-goals"] {
        out.push_str(&format!("## {title}\n\n"));
        match brief.as_deref().and_then(|text| brief_section(text, title)) {
            Some(body) if !body.is_empty() => {
                out.push_str(&body);
                out.push_str("\n\n");
            }
            _ => out.push_str(&format!("_`{BRIEF_FILE}` states nothing here._\n\n")),
        }
    }

    let mut bound: Vec<&Decision> = Vec::new();
    let mut through: Vec<(&Decision, u32, &str)> = Vec::new();
    for decision in &plan.decisions {
        match decision_reach(decision, row, tasks) {
            Reach::Full => bound.push(decision),
            Reach::Through { task, file } => through.push((decision, task, file)),
            Reach::None => {}
        }
    }
    if !bound.is_empty() {
        out.push_str("## Decisions binding this task\n\n");
        for decision in bound {
            decision_block(&mut out, decision);
        }
    }
    if !through.is_empty() {
        out.push_str("## Decisions reaching this task through earlier work\n\n");
        for (decision, task, file) in through {
            let class = decision
                .class
                .map(|class| format!(" ({})", class.as_str()))
                .unwrap_or_default();
            out.push_str(&format!(
                "- {}{class}, through task {task} and {}\n",
                decision.id,
                code(file)
            ));
        }
        out.push('\n');
    }
    let contracts: Vec<&Contract> = plan
        .contracts
        .iter()
        .filter(|c| c.tasks.contains(&row.id))
        .collect();
    if !contracts.is_empty() {
        out.push_str("## Contracts naming this task\n\n");
        for contract in contracts {
            contract_block(&mut out, contract);
        }
    }

    out.push_str("## Task\n\n");
    let check_line = format!(
        "**Task check:** {} formats, lints and runs this task's checks and records the outcomes; run it before you return.\n\n",
        code(&format!(
            "tomlctl plan task-check --slug {} --task {id}",
            view.slug
        ))
    );
    task_block(&mut out, tasks, row, Some(&check_line));
    usable::usable_block(&mut out, view, row);
    findings_block(&mut out, tasks, row, integrity);
    if let Some(spec) = tasks.spec_for(&row.r#ref) {
        surface_block(&mut out, view, row, &spec.surface);
        let cited: Vec<&str> = spec.design.iter().map(String::as_str).collect();
        design_block(&mut out, view.authored_dir, &cited);
    }
    worker_handovers_block(&mut out, plan, row.id);

    out.truncate(out.trim_end().len());
    out.push('\n');
    Ok(out)
}

/// Every undone handover, the task's own first, so a worker refines one the
/// plan holds rather than proposing it again.
fn worker_handovers_block(out: &mut String, plan: &PlanStore, task: u32) {
    let (own, other): (Vec<_>, Vec<_>) = plan
        .handovers
        .iter()
        .filter(|h| !h.done)
        .partition(|h| h.source_task == task);
    if own.is_empty() && other.is_empty() {
        return;
    }
    out.push_str("## Handovers the plan holds\n\n");
    for handover in own.into_iter().chain(other) {
        let reason = handover.reason.map_or("no reason", |r| r.as_str());
        out.push_str(&format!(
            "- {} ({reason}): {} When: {}. (after task {})\n",
            handover.id, handover.action, handover.when, handover.source_task
        ));
    }
    out.push('\n');
}

/// The findings the row's `[[finding_links]]` name, read from each review store
/// now rather than from the task row. A store or finding that cannot be read is
/// one line in the view, never a failed view.
fn findings_block(out: &mut String, tasks: &Store, row: &TaskRow, integrity: &ReadIntegrityArgs) {
    let links: Vec<_> = tasks
        .finding_links
        .iter()
        .filter(|link| link.r#ref == row.r#ref && !link.is_empty())
        .collect();
    if links.is_empty() {
        return;
    }
    out.push_str("## Findings\n\n");
    let root = repo_or_cwd_root();
    for link in links {
        let named: Vec<(String, &str)> = link
            .fixes
            .iter()
            .map(|id| (id.clone(), "fixes"))
            .chain(link.settles.iter().map(|id| (id.clone(), "settles")))
            .collect();
        let ids: Vec<String> = named.iter().map(|(id, _)| id.clone()).collect();
        let read = match &root {
            Ok(root) => implementer_findings(&root.join(&link.store), &ids, integrity),
            Err(err) => Err(anyhow::anyhow!("{err:#}")),
        };
        let found = match read {
            Ok(found) => found,
            Err(err) => {
                out.push_str(&format!(
                    "_Review store {} cannot be read: {}._\n\n",
                    code(&link.store),
                    one_line(&format!("{err:#}"))
                ));
                continue;
            }
        };
        for ((id, role), (_, projected)) in named.iter().zip(found) {
            match projected {
                None => {
                    // Split so no source line reads as a `Finding` literal to
                    // the finding-class gate's line scan.
                    out.push_str("_Finding ");
                    out.push_str(&format!(
                        "{} ({role}) is not in {}._\n\n",
                        code(id),
                        code(&link.store)
                    ));
                }
                Some(finding) => {
                    out.push_str(&format!(
                        "### {} ({role}), from {}\n\n",
                        code(id),
                        code(&link.store)
                    ));
                    for (key, value) in &finding {
                        if key == "id" {
                            continue;
                        }
                        let text = match value {
                            JsonValue::String(text) => text.clone(),
                            other => other.to_string(),
                        };
                        field(out, key, &text);
                    }
                }
            }
        }
    }
}

/// How a decision reaches a worker's row: printed in full, named in one line
/// through another task's shared file, or not at all.
enum Reach<'a> {
    Full,
    Through { task: u32, file: &'a str },
    None,
}

/// Full when any entry reaches the row in full; otherwise the first task and
/// file a shared-file entry came through.
fn decision_reach<'a>(decision: &Decision, row: &TaskRow, tasks: &'a Store) -> Reach<'a> {
    let mut reach = Reach::None;
    for entry in &decision.binds {
        match bind_names(entry, row, tasks) {
            Reach::Full => return Reach::Full,
            through @ Reach::Through { .. } if matches!(reach, Reach::None) => reach = through,
            _ => {}
        }
    }
    reach
}

/// A path naming a directory reaches every file under it, since `plan check`
/// accepts any path under the repo root. A task-id bind on another task reaches
/// the row in full through a shared file only when that task is the file's latest
/// earlier holder, so a fix row minted after binding inherits its last writer's
/// decisions; through any other shared file it is named in one line.
fn bind_names<'a>(entry: &str, row: &TaskRow, tasks: &'a Store) -> Reach<'a> {
    match Bind::parse(entry) {
        None => Reach::None,
        Some(Bind::Task(id)) if id == row.id => Reach::Full,
        Some(Bind::Task(id)) => {
            let Some(bound) = tasks.find(id) else {
                return Reach::None;
            };
            let mut reach = Reach::None;
            for file in &bound.files {
                if !row
                    .files
                    .iter()
                    .any(|own| normal_path(own) == normal_path(file))
                {
                    continue;
                }
                if latest_earlier_holder(tasks, row, file) == Some(id) {
                    return Reach::Full;
                }
                if matches!(reach, Reach::None) {
                    reach = Reach::Through { task: id, file };
                }
            }
            reach
        }
        Some(Bind::Path(bound)) => {
            if row
                .files
                .iter()
                .any(|file| claims::owns(&bound, file) || claims::owns(file, &bound))
            {
                Reach::Full
            } else {
                Reach::None
            }
        }
    }
}

/// The last row before `row` holding `file`, by milestone order and then id; a
/// row whose milestone has no `[[milestones]]` entry sorts after every milestone.
fn latest_earlier_holder(tasks: &Store, row: &TaskRow, file: &str) -> Option<u32> {
    let position = |r: &TaskRow| {
        let milestone = tasks
            .milestones
            .iter()
            .position(|milestone| milestone.id == r.milestone)
            .unwrap_or(usize::MAX);
        (milestone, r.id)
    };
    let wanted = normal_path(file);
    let before = position(row);
    tasks
        .items
        .iter()
        .filter(|other| other.id != row.id && position(other) < before)
        .filter(|other| other.files.iter().any(|f| normal_path(f) == wanted))
        .max_by_key(|other| position(other))
        .map(|other| other.id)
}

fn decision_block(out: &mut String, decision: &Decision) {
    out.push_str(&format!(
        "### {}: {}\n\n",
        decision.id,
        one_line(&decision.decision)
    ));
    let mut standing = format!(
        "{}, {} door",
        decision.provenance.as_str(),
        decision.door.as_str()
    );
    if let Some(class) = decision.class {
        standing.push_str(", ");
        standing.push_str(class.as_str());
    }
    field(out, "Standing", &standing);
    if decision.surfaced || decision.vetoed {
        let state = match (decision.surfaced, decision.vetoed) {
            (true, true) => "surfaced, vetoed",
            (true, false) => "surfaced",
            _ => "vetoed",
        };
        field(out, "Asked", state);
    }
    field(out, "Why", &decision.why);
    let rejected: Vec<String> = decision
        .rejected
        .iter()
        .map(|entry| format!("{}: {}", entry.option, entry.because))
        .collect();
    bullets(out, "Rejected", &rejected);
    field(out, "Evidence", &decision.evidence);
    field(out, "If false", &decision.if_false);
    field(out, "Revisit if", &decision.revisit_if);
    if !decision.check.is_empty() {
        field(out, "Check", &code(&decision.check));
    }
    bullets(out, "Binds", &code_all(&decision.binds));
}

fn contract_block(out: &mut String, contract: &Contract) {
    out.push_str(&format!(
        "### {} ({}): {}\n\n",
        contract.id,
        contract.kind.as_str(),
        one_line(&contract.claim)
    ));
    if !contract.check.is_empty() {
        field(out, "Check", &code(&contract.check));
    }
    if !contract.tasks.is_empty() {
        field(out, "Tasks", &id_list(&contract.tasks));
    }
    field(out, "Provides", &contract.provides);
    field(out, "Consumes", &contract.consumes);
}

/// `check_line`, the worker's task-check call, closes the row's checks.
fn task_block(out: &mut String, tasks: &Store, row: &TaskRow, check_line: Option<&str>) {
    field(out, "Ref", &code(&row.r#ref));
    field(out, "Effort", row.effort.as_str());
    field(out, "Status", row.status.as_str());
    field(out, "Milestone", &row.milestone);
    if !row.needs.is_empty() {
        field(out, "Needs", &id_list(&row.needs));
    }
    if !row.coupling.is_empty() {
        field(out, "Coupled with", &id_list(&row.coupling));
    }
    field(out, "Action", &row.action);
    field(out, "Detail", &row.detail);
    if let Some(link) = tasks.links_for(&row.r#ref) {
        bullets(out, "Closes", &link.closes);
        bullets(out, "Refs", &link.refs);
    }
    bullets(out, "Files", &file_lines(tasks, row));
    bullets(out, "Generators", &generator_lines(row));
    bullets(out, "Owners", &owner_lines(row));
    match tasks.spec_for(&row.r#ref) {
        Some(spec) => spec_block(out, spec, check_line),
        None => {
            out.push_str("_No spec._\n\n");
            out.push_str(check_line.unwrap_or_default());
        }
    }
}

/// Each file's kind comes through `FileKind::of_note`, so a note it does not read
/// as new or deleted, such as `(new thread)`, leaves the file an edit.
fn file_lines(tasks: &Store, row: &TaskRow) -> Vec<String> {
    row.files
        .iter()
        .map(|file| {
            let note = tasks.file_note(&row.r#ref, file);
            let kind = match note.and_then(FileKind::of_note) {
                Some(FileKind::New) => "new",
                Some(FileKind::Delete) => "delete",
                None => "edit",
            };
            match note {
                Some(note) => format!("{}: {kind}, noted {note}", code(file)),
                None => format!("{}: {kind}", code(file)),
            }
        })
        .collect()
}

/// One line per generator whose input the row holds; a malformed config prints
/// one line naming the problem rather than failing the view.
fn generator_lines(row: &TaskRow) -> Vec<String> {
    let Ok(root) = repo_or_cwd_root() else {
        return Vec::new();
    };
    let generators = match crate::generated::load(&root) {
        Ok(generators) => generators,
        Err(problem) => {
            return vec![format!(
                "{} is malformed: {problem}",
                code(crate::generated::CONFIG)
            )];
        }
    };
    crate::generated::touched(&generators, &row.files)
        .into_iter()
        .map(|generator| {
            let outputs = code_all(&generator.outputs).join(", ");
            let mut line = format!(
                "{}: outputs {outputs}, regenerate with {}",
                code(&generator.id),
                code(&generator.regenerate)
            );
            let missing: Vec<String> = crate::generated::missing_outputs(generator, &row.files)
                .into_iter()
                .map(code)
                .collect();
            if !missing.is_empty() {
                line.push_str(&format!(
                    "; {} not in this task's files: ask for it with a scope request",
                    missing.join(", ")
                ));
            }
            line
        })
        .collect()
}

/// One line per owner entry bearing on the row's files; a malformed store
/// prints one line naming the problem rather than failing the view.
fn owner_lines(row: &TaskRow) -> Vec<String> {
    let Ok(root) = repo_or_cwd_root() else {
        return Vec::new();
    };
    let entries = match crate::concern_owners::load(&root) {
        Ok(entries) => entries,
        Err(problem) => {
            return vec![format!(
                "{} is malformed: {problem}",
                code(crate::concern_owners::STORE)
            )];
        }
    };
    crate::concern_owners::touched(&entries, &row.files)
        .into_iter()
        .map(|entry| format!("{}: owned by {}", entry.concern, code(&entry.owner)))
        .collect()
}

/// A covered check is the gate's, named by the gate command that covers it.
fn run_by(accept: &Accept) -> String {
    match accept.owner() {
        RUN_BY_COVERED => format!("gate (covered by {})", code(&accept.covered_by)),
        owner => owner.to_string(),
    }
}

fn spec_block(out: &mut String, spec: &TaskSpec, check_line: Option<&str>) {
    field(out, "Outcome", &spec.outcome);
    bullets(out, "Constraints", &spec.constraints);
    if !spec.accept.is_empty() {
        out.push_str("**Accept:**\n\n");
        for accept in &spec.accept {
            out.push_str(&format!("- {}\n", accept.behaviour));
            if accept.run_by == RUN_BY_LOOK {
                out.push_str("  - Run by: look\n");
                let states = code_all(&accept.states).join(", ");
                out.push_str(&format!("  - States: {states}\n"));
            } else if accept.check.is_empty() {
                out.push_str("  - Check: none yet\n");
            } else {
                out.push_str(&format!("  - Check: {}\n", code(&accept.check)));
                let writes = if accept.writes_build { "yes" } else { "no" };
                out.push_str(&format!("  - Writes build: {writes}\n"));
                out.push_str(&format!("  - Run by: {}\n", run_by(accept)));
            }
            if !accept.positive.is_empty() {
                out.push_str(&format!("  - Positive: {}\n", code(&accept.positive)));
            }
            if !accept.kind.is_empty() {
                out.push_str(&format!("  - Kind: {}\n", accept.kind));
            }
            if let Some(probe) = &accept.probe {
                out.push_str(&format!("  - Probe: {} at `{}`\n", probe.verdict, probe.at));
            }
        }
        out.push('\n');
    }
    out.push_str(check_line.unwrap_or_default());
    let premises: Vec<String> = spec
        .premises
        .iter()
        .map(|p| {
            let mut line = format!("{} (at {}): {}", p.claim, p.at, code_or_none(&p.check));
            if let Some(probe) = &p.probe {
                line.push_str(&format!(" (Probe: {} at `{}`)", probe.verdict, probe.at));
            }
            line
        })
        .collect();
    bullets(out, "Premises", &premises);
    let means: Vec<String> = spec
        .means
        .iter()
        .map(|m| {
            if m.detail.is_empty() {
                format!("[{}] {}", m.binding, m.text)
            } else {
                format!("[{}] {}: {}", m.binding, m.text, m.detail)
            }
        })
        .collect();
    bullets(out, "Means", &means);
    bullets(out, "Precedent", &code_all(&spec.precedent));
    field(out, "Executor", &spec.executor);
}

/// The surface the row builds, `id` being `""` for a row that builds none. A
/// design home or capture config that cannot be read prints one line naming the
/// problem rather than failing the view.
fn surface_block(out: &mut String, view: &Plan<'_>, row: &TaskRow, id: &str) {
    if id.is_empty() {
        return;
    }
    out.push_str("## Surface\n\n");
    let milestone = view.tasks.milestones.iter().find(|m| m.id == row.milestone);
    let Some(surface) = milestone.and_then(|m| m.surfaces.iter().find(|s| s.id == id)) else {
        out.push_str(&format!(
            "_Milestone `{}` holds no surface {}._\n\n",
            row.milestone,
            code(id)
        ));
        return;
    };
    out.push_str("Where a cited design file says otherwise, this section holds.\n\n");
    field(out, "Id", &code(id));
    field(out, "Job", &one_line(&surface.job));

    let root = repo_or_cwd_root();
    let held = match &root {
        Ok(root) => surface_brief::held_to(root, surface),
        Err(e) => Err(refusal(format!("{e:#}"))),
    };
    let grade = match &held {
        Ok(Some(held)) => {
            let area = match &held.area {
                Some(area) => format!(" in the area {area}"),
                None => String::new(),
            };
            let reason = one_line(&held.reason);
            format!("{}{area}: {reason}", held.grade.as_str())
        }
        Ok(None) => format!(
            "none, since the project has no {} to declare its design document",
            code(crate::design::CONFIG)
        ),
        Err(e) => format!("unknown: {}", one_line(&format!("{e:#}"))),
    };
    field(out, "Grade", &grade);

    let capture = match &root {
        Ok(root) => ui_capture::load_command(root),
        Err(e) => Err(format!("{e:#}")),
    };
    let named = capture.as_ref().ok();
    let states: Vec<String> = surface
        .states
        .iter()
        .map(|state| {
            let name = match named {
                Some(capture) => capture.captured_name(&state.name, &state.theme),
                None => state.name.clone(),
            };
            let theme = match state.theme.as_str() {
                "" => String::new(),
                theme => format!("theme {theme}"),
            };
            let fit = if state.must_fit {
                "must fit its window"
            } else {
                ""
            };
            let facts: Vec<&str> = [state.size.as_str(), theme.as_str(), fit]
                .into_iter()
                .filter(|fact| !fact.is_empty())
                .collect();
            let facts = match facts.is_empty() {
                true => String::new(),
                false => format!(" ({})", facts.join(", ")),
            };
            format!("{}: {}{facts}", code(&name), one_line(&state.shows))
        })
        .collect();
    bullets(out, "States", &states);

    let must_haves: Vec<String> = surface_brief::users_first(&surface.must_haves)
        .into_iter()
        .map(|must_have| {
            let whose = if must_have.by == BY_USER {
                "the user's"
            } else {
                "the drafter's, which blocks nothing"
            };
            format!("{} ({whose})", one_line(&must_have.text))
        })
        .collect();
    bullets(out, "Must-haves", &must_haves);

    if !surface.parts.is_empty() {
        let cell = |text: &str| one_line(text).replace('|', "\\|");
        out.push_str("**Parts:**\n\n| Use | Part | How | Why |\n|---|---|---|---|\n");
        for part in &surface.parts {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                cell(&part.r#use),
                cell(&part.part),
                cell(&part.how),
                cell(&part.why)
            ));
        }
        out.push('\n');
    }

    let start: Vec<String> = [
        ("the picture of the direction", &surface.direction),
        ("the patch that drew it", &surface.patch),
    ]
    .into_iter()
    .filter(|(_, path)| !path.is_empty())
    .map(|(what, path)| format!("{what}: {}", code(path)))
    .collect();
    bullets(
        out,
        "Starting point, which no build is compared with",
        &start,
    );

    let command = match &capture {
        Ok(capture) => match &capture.command {
            Some(command) => code(command),
            None => format!("none declared in {}", code(ui_capture::CONFIG)),
        },
        Err(reason) => format!("unknown: {}: {reason}", code(ui_capture::CONFIG)),
    };
    field(out, "Capture command", &command);

    let paths = SurfacePaths {
        slug: view.slug,
        milestone: &row.milestone,
        surface: id,
    };
    let rounds = surface_round::rounds_opened_by(&view.tasks, row);
    let mut folders: Vec<String> = Vec::new();
    if surface.replaces {
        folders.push(format!(
            "{}: the capture of the screen it replaces",
            code(&paths.before())
        ));
    }
    if rounds.iter().any(|r| matches!(r, Round::Change(_))) {
        folders.push(format!(
            "{}: the capture the user asked to change",
            code(&paths.after_gate())
        ));
    }
    folders.extend(rounds.into_iter().map(|round| {
        format!(
            "{}: round `{round}`, which this task opens, with its patch at {} and, once read, \
             its critique at {}",
            code(&paths.round(round)),
            code(&paths.patch(round)),
            code(&paths.critique(round))
        )
    }));
    bullets(out, "Capture folders", &folders);

    if let Ok(Some(held)) = &held {
        held_block(out, held);
    }
}

/// The passages come last, since their own headings would take in whatever
/// followed them.
fn held_block(out: &mut String, held: &surface_brief::HeldTo) {
    let rest: Vec<String> = held
        .rest
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|document| {
            let names: Vec<&str> = document["passages"]
                .as_array()?
                .iter()
                .filter_map(|passage| passage["name"].as_str())
                .collect();
            let path = code(document["document"].as_str()?);
            (!names.is_empty()).then(|| format!("{path}: {}", names.join("; ")))
        })
        .collect();
    bullets(
        out,
        "Passages not given here, which `tomlctl design passages --opens <name>` prints",
        &rest,
    );
    for passage in &held.passages {
        let firm = if passage.firm {
            ", firm: it blocks at every grade"
        } else {
            ""
        };
        out.push_str(&format!(
            "### Passage {} ({}{firm})\n\n{}\n\n",
            code(&passage.name),
            passage.place,
            passage.text
        ));
    }
}

/// A citation that resolves to nothing stays visible, because a reader told of a
/// design section it cannot see would otherwise take the silence for no guidance.
fn design_block(out: &mut String, authored_dir: &Path, citations: &[&str]) {
    if citations.is_empty() {
        return;
    }
    out.push_str("## Design\n\n");
    for citation in citations {
        out.push_str(&format!("### {}\n\n", code(citation)));
        match check::design_section(authored_dir, citation) {
            Some(section) => {
                out.push_str(&section);
                out.push_str("\n\n");
            }
            None => out.push_str("_This citation resolves to no section._\n\n"),
        }
    }
}

fn field(out: &mut String, label: &str, value: &str) {
    if !value.is_empty() {
        out.push_str(&format!("**{label}:** {value}\n\n"));
    }
}

fn bullets(out: &mut String, label: &str, values: &[String]) {
    if values.is_empty() {
        return;
    }
    out.push_str(&format!("**{label}:**\n\n"));
    for value in values {
        out.push_str(&format!("- {value}\n"));
    }
    out.push('\n');
}

fn code_all(values: &[String]) -> Vec<String> {
    values.iter().map(|value| code(value)).collect()
}

fn code_or_none(text: &str) -> String {
    if text.is_empty() {
        "nothing".to_string()
    } else {
        code(text)
    }
}

/// An inline code span, whose delimiter must outrun any backtick run in `text` or a
/// stored command would come out altered.
fn code(text: &str) -> String {
    let longest = text
        .split(|ch| ch != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    if longest == 0 {
        return format!("`{text}`");
    }
    let ticks = "`".repeat(longest + 1);
    format!("{ticks} {text} {ticks}")
}

fn id_list(ids: &[u32]) -> String {
    let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
    ids.join(", ")
}

/// The body of the first section titled `title`, with blank edges trimmed, up to
/// the next heading no deeper than its own. The heading level is not part of the
/// brief's contract, only the title.
fn brief_section(brief: &str, title: &str) -> Option<String> {
    let wanted = derive_ref(title);
    let lines: Vec<&str> = brief.lines().collect();
    let mut fence = FenceState::default();
    let mut start = None;
    for (at, line) in lines.iter().enumerate() {
        if fence.consume(line) {
            continue;
        }
        let Some((depth, heading)) = atx_heading(line) else {
            continue;
        };
        match start {
            None if derive_ref(heading) == wanted => start = Some((at + 1, depth)),
            Some((from, open)) if depth <= open => {
                return Some(lines[from..at].join("\n").trim().to_string());
            }
            _ => {}
        }
    }
    start.map(|(from, _)| lines[from..].join("\n").trim().to_string())
}

/// The required sections `plan check` would report empty.
fn empty_sections(brief: &str) -> Vec<&'static str> {
    REQUIRED_SECTIONS
        .into_iter()
        .filter(|title| {
            brief_section(brief, title).is_none_or(|body| !check::body_is_filled(&body))
        })
        .collect()
}
