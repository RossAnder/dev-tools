//! The `plan/surface-*` classes and `plan/design-home-missing`: what a sound
//! plan owes each surface it stores. `plan surface set` keeps a surface's own
//! shape; here it is held against the rows, the decisions, the capture config
//! and the design home.
//!
//! A dropped milestone holding no row raises none of them.

use std::collections::BTreeMap;
use std::path::Path;

use super::{error, milestone_members};
use crate::design::passages::Documents;
use crate::design::{self, CONFIG};
use crate::plan::schema::{Bind, DecisionClass, PlanStore, Provenance};
use crate::plan::surface::in_theme;
use crate::plan::surface_round::{Round, rounds_opened_by};
use crate::tasks::finding::{Finding, WARNING, quoted_list, task_list};
use crate::tasks::schema::{MilestoneSpec, Store};
use crate::tasks::surfaces::{BY_USER, MustHave, Surface};
use crate::ui_capture;

/// The most must-haves of the user's a surface holds before it is reported.
const MOST_MUST_HAVES: usize = 5;

pub(super) fn surface_findings(tasks: &Store, plan: &PlanStore, root: &Path) -> Vec<Finding> {
    let mut findings = unknown_findings(tasks);
    for milestone in &tasks.milestones {
        if tasks.finished_by_drop(milestone) {
            continue;
        }
        for surface in &milestone.surfaces {
            findings.extend(stored_findings(tasks, plan, milestone, surface));
        }
    }
    findings.extend(shared_state_findings(tasks, root));
    findings.extend(design_home_findings(tasks, root));
    findings
}

/// The milestones holding surfaces that are still to land. What is read from the
/// working tree, which goes on changing, is held against these alone.
fn open_milestones(tasks: &Store) -> Vec<&MilestoneSpec> {
    tasks
        .milestones
        .iter()
        .filter(|m| !m.surfaces.is_empty() && !tasks.finished_by_drop(m))
        .filter(|m| !tasks.milestone_committed(&m.id))
        .collect()
}

/// States whose captures would have one name. Which themes are part of a name is
/// the capture config's to say, and it may be written after the surfaces.
fn shared_state_findings(tasks: &Store, root: &Path) -> Vec<Finding> {
    let Ok(command) = ui_capture::load_command(root) else {
        return Vec::new();
    };
    if command.command.is_none() {
        return Vec::new();
    }
    let mut findings = Vec::new();
    for milestone in open_milestones(tasks) {
        for surface in &milestone.surfaces {
            let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for state in &surface.states {
                named
                    .entry(command.captured_name(&state.name, &state.theme))
                    .or_default()
                    .push(format!("`{}` {}", state.name, in_theme(&state.theme)));
            }
            for (name, states) in named.iter().filter(|(_, states)| states.len() > 1) {
                findings.push(error(
                    "plan/surface-state-shared",
                    milestone_members(tasks, &milestone.id),
                    format!(
                        "surface `{}` of milestone `{}` holds states that are all captured as \
                         `{name}`, so only one of them is ever judged: {}. Give one another name, \
                         or declare its theme in `themes` of `{}`, where the first one listed is \
                         what no theme means",
                        surface.id,
                        milestone.id,
                        states.join(", "),
                        ui_capture::CONFIG
                    ),
                ));
            }
        }
    }
    findings
}

fn unknown_findings(tasks: &Store) -> Vec<Finding> {
    let mut findings = Vec::new();
    for row in &tasks.items {
        let Some(named) = tasks.surface_of(row) else {
            continue;
        };
        let held = tasks
            .milestone(&row.milestone)
            .is_some_and(|milestone| milestone.surface(named).is_some());
        if !held {
            findings.push(error(
                "plan/surface-unknown",
                vec![row.id],
                format!(
                    "task {} builds surface `{named}`, which milestone `{}` does not hold",
                    row.id, row.milestone
                ),
            ));
        }
    }
    findings
}

/// The rows that build `surface`, without those minted for a change the user
/// asked for at a finished look, which rework what another row built.
fn builders(tasks: &Store, milestone: &MilestoneSpec, surface: &Surface) -> Vec<u32> {
    tasks
        .items
        .iter()
        .filter(|row| {
            row.milestone == milestone.id
                && tasks.surface_of(row) == Some(surface.id.as_str())
                && !matches!(rounds_opened_by(tasks, row)[..], [Round::Change(_)])
        })
        .map(|row| row.id)
        .collect()
}

fn stored_findings(
    tasks: &Store,
    plan: &PlanStore,
    milestone: &MilestoneSpec,
    surface: &Surface,
) -> Vec<Finding> {
    let builders = builders(tasks, milestone, surface);
    let ids = match builders.as_slice() {
        [] => milestone_members(tasks, &milestone.id),
        rows => rows.to_vec(),
    };
    let who = format!("surface `{}` of milestone `{}`", surface.id, milestone.id);
    let mut findings = Vec::new();

    let miscounted = match builders.as_slice() {
        [_] => None,
        [] => Some("is built by no task: one row names it as its spec's `surface`".to_string()),
        rows => Some(format!(
            "is built by {}: one row builds a surface",
            task_list(rows, "no task")
        )),
    };
    if let Some(problem) = miscounted
        && !milestone.is_deferred()
    {
        findings.push(error(
            "plan/surface-unbuilt",
            ids.clone(),
            format!("{who} {problem}"),
        ));
    }
    if surface.states.is_empty() {
        findings.push(error(
            "plan/surface-no-states",
            ids.clone(),
            format!("{who} has no `states`, so nothing of it is captured or judged"),
        ));
    }

    let users: Vec<&MustHave> = surface
        .must_haves
        .iter()
        .filter(|must_have| must_have.by == BY_USER)
        .collect();
    // With no builder there is no row a decision could bind.
    if !users.is_empty() && !builders.is_empty() && !looked_at(plan, &builders) {
        let texts: Vec<&str> = users.iter().map(|m| m.text.as_str()).collect();
        findings.push(error(
            "plan/surface-must-have-unconfirmed",
            ids.clone(),
            format!(
                "{who} gives {} as the user's, and no decision of class `look` that the user \
                 stated or confirmed binds {}",
                quoted_list(&texts, "nothing"),
                task_list(&builders, "no task")
            ),
        ));
    }
    if users.len() > MOST_MUST_HAVES {
        findings.push(warning(
            "plan/surface-many-must-haves",
            ids.clone(),
            format!(
                "{who} has {} must-haves by the user; more than {MOST_MUST_HAVES} leave its \
                 builder little to improve",
                users.len()
            ),
        ));
    }
    let unexplained: Vec<&str> = surface
        .parts
        .iter()
        .filter(|part| part.why.trim().is_empty())
        .map(|part| part.part.as_str())
        .collect();
    if !unexplained.is_empty() {
        findings.push(warning(
            "plan/surface-part-no-why",
            ids,
            format!(
                "{who} gives no `why` for {}",
                quoted_list(&unexplained, "no part")
            ),
        ));
    }
    findings
}

/// Whether the user's word on a look binds one of `rows`. A vetoed decision
/// counts: its text is then the user's own answer.
fn looked_at(plan: &PlanStore, rows: &[u32]) -> bool {
    plan.decisions.iter().any(|decision| {
        decision.class == Some(DecisionClass::Look)
            && decision.provenance != Provenance::AgentAssumed
            && decision.binds.iter().any(
                |entry| matches!(Bind::parse(entry), Some(Bind::Task(id)) if rows.contains(&id)),
            )
    })
}

fn design_home_findings(tasks: &Store, root: &Path) -> Vec<Finding> {
    let open = open_milestones(tasks);
    if open.is_empty() {
        return Vec::new();
    }
    let read = design::load(root)
        .and_then(|home| home.map(|home| Documents::read(root, &home)).transpose());
    let documents = match read {
        Ok(Some(documents)) => documents,
        Ok(None) => {
            return open
                .into_iter()
                .map(|milestone| {
                    warning(
                        "plan/design-home-missing",
                        milestone_members(tasks, &milestone.id),
                        format!(
                            "milestone `{}` holds surfaces and the project has no `{CONFIG}`, so \
                             no design document or grade holds for them",
                            milestone.id
                        ),
                    )
                })
                .collect();
        }
        Err(problem) => {
            return vec![warning(
                "plan/design-home-missing",
                Vec::new(),
                format!("the project's design home cannot be read: {problem:#}"),
            )];
        }
    };
    let mut findings = Vec::new();
    for milestone in open {
        for surface in &milestone.surfaces {
            let dead: Vec<String> = surface
                .passages
                .iter()
                .filter_map(|name| Some(documents.find(name).err()?.told(name)))
                .collect();
            if !dead.is_empty() {
                findings.push(warning(
                    "plan/surface-passage-dead",
                    milestone_members(tasks, &milestone.id),
                    format!(
                        "surface `{}` of milestone `{}` names passages the design document does \
                         not give: {}",
                        surface.id,
                        milestone.id,
                        dead.join("; ")
                    ),
                ));
            }
        }
    }
    findings
}

fn warning(class: &'static str, ids: Vec<u32>, detail: String) -> Finding {
    Finding {
        class,
        severity: WARNING,
        ids,
        detail,
    }
}
