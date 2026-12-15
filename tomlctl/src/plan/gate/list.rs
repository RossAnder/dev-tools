//! The commands a milestone's gate list names, and the whitespace-only carry
//! that moves a previous round's passes out of it.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Result;
use jiff::Timestamp;
use serde_json::{Value as JsonValue, json};
use toml::value::Datetime;

use super::record::whitespace_digest;
use super::run_dir::{RunEntry, TIER_CLEANUP};
use crate::errors::{ErrorKind, tagged_err};
use crate::gate::runner::{build_gates, default_rerun, fill_rerun, narrows_through, recognise};
use crate::gates_config::{self, CONFIG as GATES_CONFIG, GatesConfig, SETUP_TIER, Tier};
use crate::plan::emit::spec_of;
use crate::plan::schema::{
    CommandOutcome, GateAcceptKind, GateCommand, GateOutcome, GateRound, GateScope, PlanStore,
};
use crate::plan::schema_request::{Request, Ruling};
use crate::plan::task_check::{self, files_digest, read_task_result};
use crate::tasks::schema::{
    Accept, KIND_FORWARD, RUN_BY_COVERED, RUN_BY_GATE, RUN_BY_LOOK, Store, TaskRow, normal_path,
};

const EXTERNAL: &str = "external";
/// The `base` mark a gate record gives a failure no base rerun can answer.
const BASE_SKIP: &str = "skip";
const BASE_CLEANUP_SOURCE: &str = "base-cleanup";
/// The tier of a check a task's own check left unpassed, which runs first.
const TIER_TASK: &str = "task";
const TIER_CHEAP: &str = "cheap";

/// Extensions whose whitespace can change what the file means, so a change
/// to it never narrows the gate.
const WHITESPACE_SIGNIFICANT: [&str; 7] = ["py", "yaml", "yml", "md", "sh", "toml", "json"];
const MAKEFILE: &str = "makefile";

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

/// Round `round`'s latest full run of the milestone gate, when every path the
/// milestone's rows name has a digest in its tree and is unchanged since, or
/// changed only in whitespace in a file whose whitespace carries no meaning.
/// A directory entry reads as deleted in every round however its files
/// changed, so a milestone naming one carries nothing.
pub(in crate::plan) fn whitespace_round<'a>(
    plan: &'a PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
) -> Option<&'a GateRound> {
    let run = plan
        .gate_rounds
        .iter()
        .filter(|gate| {
            gate.milestone == milestone && gate.round == round && gate.scope == GateScope::Full
        })
        .max_by_key(|gate| gate.seq)?;
    if run.tree.is_empty() {
        return None;
    }
    let files: BTreeSet<String> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .flat_map(|row| row.files.iter().map(|file| normal_path(file)))
        .filter(|file| !file.is_empty())
        .collect();
    if files.iter().any(|path| root.join(path).is_dir()) {
        return None;
    }
    files
        .iter()
        .all(|path| {
            let Some(entry) = run.tree.iter().find(|entry| entry.path == *path) else {
                return false;
            };
            let (raw, stripped) = whitespace_digest(&root.join(path));
            raw == entry.raw || (stripped == entry.stripped && !whitespace_significant(path))
        })
        .then_some(run)
}

fn whitespace_significant(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.eq_ignore_ascii_case(MAKEFILE)
        || Path::new(name)
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| {
                WHITESPACE_SIGNIFICANT
                    .iter()
                    .any(|known| ext.eq_ignore_ascii_case(known))
            })
}

/// The commands a round's gate list names after the previous round's
/// whitespace-only carry, for `plan run gate` to hold a full record to.
/// Rounds count from 0, so round 1 reads its carry from round 0.
pub(in crate::plan) fn owed_commands(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
) -> Result<Vec<String>> {
    let mut commands = gate_sets(tasks, &plan.requests, milestone, root)?.commands;
    if round > 0
        && let Some(run) = whitespace_round(plan, tasks, milestone, round - 1, root)
    {
        commands = split_carried(commands, run).1;
    }
    Ok(commands
        .iter()
        .filter_map(|entry| entry["command"].as_str().map(str::to_string))
        .collect())
}

pub(in crate::plan) fn split_carried(
    commands: Vec<JsonValue>,
    run: &GateRound,
) -> (Vec<JsonValue>, Vec<JsonValue>) {
    commands.into_iter().partition(|entry| {
        run.commands.iter().any(|ran| {
            entry["command"].as_str() == Some(ran.command.as_str())
                && matches!(ran.outcome, CommandOutcome::Pass | CommandOutcome::Flaky)
        })
    })
}

pub(in crate::plan) struct GateSets {
    pub(in crate::plan) commands: Vec<JsonValue>,
    pub(in crate::plan) held: Vec<JsonValue>,
    pub(in crate::plan) skipped: Vec<JsonValue>,
    pub(in crate::plan) looks: Vec<JsonValue>,
    /// One `{task, accept, gate, pattern}` per accept check a suite gate's
    /// results prove, which is in neither `commands` nor `skipped`.
    pub(in crate::plan) proofs: Vec<JsonValue>,
    /// Whether the gates config was read as committed at `HEAD`.
    pub(in crate::plan) config_at_head: bool,
}

/// The gates config a milestone's gate list and task checks read.
pub(in crate::plan) struct MilestoneConfig {
    pub(in crate::plan) config: GatesConfig,
    pub(in crate::plan) at_head: bool,
}

/// The gates config for `milestone`: as committed at `HEAD` when one of its
/// rows holds the config among its files, or is granted it on one of
/// `requests`, so a milestone never sets the rules of its own gate; the
/// working tree's otherwise. A malformed config is refused.
pub(in crate::plan) fn milestone_config(
    tasks: &Store,
    requests: &[Request],
    milestone: &str,
    root: &Path,
) -> Result<MilestoneConfig> {
    let holds = |path: &str| {
        let path = normal_path(path);
        let dir = path.trim_end_matches('/');
        path == GATES_CONFIG || (!dir.is_empty() && GATES_CONFIG.starts_with(&format!("{dir}/")))
    };
    let rows: BTreeSet<u32> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .map(|row| row.id)
        .collect();
    let in_files = tasks
        .items
        .iter()
        .filter(|row| rows.contains(&row.id))
        .any(|row| row.files.iter().any(|file| holds(file)));
    let granted = requests
        .iter()
        .filter(|request| rows.contains(&request.task))
        .any(|request| {
            request
                .paths
                .iter()
                .any(|item| item.ruling == Ruling::Granted && holds(&item.path))
                || request
                    .writes
                    .iter()
                    .any(|item| item.ruling == Ruling::Granted && holds(&item.path))
        });
    let at_head = in_files || granted;
    let config = if at_head {
        gates_config::load_at_head(root)
    } else {
        gates_config::load(root)
    }
    .map_err(refuse)?;
    Ok(MilestoneConfig { config, at_head })
}

/// The gate list of `milestone` under the gates config [`milestone_config`]
/// reads with `requests`, the plan's, granting it, as the emitted full list
/// reads it.
pub(in crate::plan) fn gate_sets(
    tasks: &Store,
    requests: &[Request],
    milestone: &str,
    root: &Path,
) -> Result<GateSets> {
    let config = milestone_config(tasks, requests, milestone, root)?;
    gate_sets_with(tasks, milestone, root, &config)
}

/// The proof of a gate-owned or covered accept check: the pattern its
/// selection means over the results of one of `suites`, trying the gate a
/// covered check names first, with the `runner` of a wrapper gate whose ids
/// it is judged over. None for a check the runner module cannot
/// translate, which keeps its handling as a command or a skip.
fn proof(
    accept: &Accept,
    task: u32,
    index: usize,
    suites: &[String],
    config: &GatesConfig,
) -> Option<JsonValue> {
    let check = accept.check.as_str();
    if check.trim().is_empty() || accept.effect == EXTERNAL {
        return None;
    }
    let named = suites
        .iter()
        .map(String::as_str)
        .filter(|gate| *gate == accept.covered_by);
    let others = suites
        .iter()
        .map(String::as_str)
        .filter(|gate| *gate != accept.covered_by);
    named.chain(others).find_map(|gate| {
        narrows_through(check, gate, config).map(|(pattern, runner)| {
            let mut found = json!({
                "task": task,
                "accept": index,
                "gate": gate,
                "pattern": pattern.to_string(),
            });
            if let Some(runner) = runner {
                found["runner"] = json!(runner);
            }
            found
        })
    })
}

fn tier_rank(entry: &JsonValue) -> u8 {
    match entry["tier"].as_str() {
        Some(TIER_TASK) => 0,
        Some(TIER_CHEAP) => 1,
        _ => 2,
    }
}

/// Adds the runner facts of `entry`'s command: its `tier`, a `rerun` when it
/// stores none (a `[[gate]]` entry's own, else for a suite no entry matches
/// its runner's default), and `report`, `timeout_s` and `build_lock` when
/// they apply. A command the runner module does not recognise is a suite.
fn annotate(entry: &mut JsonValue, config: &GatesConfig) {
    let Some(command) = entry["command"].as_str().map(str::to_string) else {
        return;
    };
    let recognised = recognise(&command, config);
    let tier = recognised.as_ref().map_or(Tier::Suite, |rec| rec.tier);
    entry["tier"] = json!(tier.as_str());
    let Some(recognised) = recognised else {
        return;
    };
    let declared = recognised
        .configured
        .then(|| config.lookup(&command))
        .flatten();
    if entry.get("rerun").is_none() {
        let rerun = match declared {
            Some(gate) => gate.rerun.clone(),
            None if recognised.tier == Tier::Suite => default_rerun(&recognised),
            None => None,
        };
        if let Some(rerun) = rerun {
            entry["rerun"] = json!(rerun);
        }
    }
    if let Some(report) = &recognised.report {
        entry["report"] = json!({ "args": report.args, "format": report.format.as_str() });
    }
    if let Some(timeout) = declared.and_then(|gate| gate.timeout_s) {
        entry["timeout_s"] = json!(timeout);
    }
    if !recognised.parallel_safe {
        entry["build_lock"] = json!(true);
    }
}

/// The gate list of `milestone` under `config`: its gates in stored order,
/// then each gate-owned accept check of its rows by row id and entry, then
/// each touched generator's check, less every check a suite gate proves, with
/// `commands` ordered task, cheap, suite and stored order kept inside a tier.
pub(in crate::plan) fn gate_sets_with(
    tasks: &Store,
    milestone: &str,
    root: &Path,
    gates: &MilestoneConfig,
) -> Result<GateSets> {
    let config = &gates.config;
    let milestone_spec = tasks.milestones.iter().find(|spec| spec.id == milestone);
    let mut listed: BTreeSet<&str> = BTreeSet::new();
    let mut commands: Vec<JsonValue> = Vec::new();
    let mut held: Vec<JsonValue> = Vec::new();
    let mut skipped: Vec<JsonValue> = Vec::new();
    let mut looks: Vec<JsonValue> = Vec::new();
    let mut marked: BTreeSet<&str> = milestone_spec
        .into_iter()
        .flat_map(|spec| spec.external_gates.iter().map(String::as_str))
        .collect();
    for row in tasks.items.iter().filter(|row| row.milestone == milestone) {
        if let Some(spec) = spec_of(tasks, row) {
            marked.extend(
                spec.accept
                    .iter()
                    .filter(|accept| accept.owner() == RUN_BY_GATE && accept.effect == EXTERNAL)
                    .map(|accept| accept.check.as_str()),
            );
        }
    }
    for gate in tasks
        .milestones
        .iter()
        .filter(|spec| spec.id == milestone)
        .flat_map(|spec| &spec.gates)
    {
        if listed.insert(gate.as_str()) {
            let entry = json!({ "command": gate, "source": "gate" });
            if marked.contains(gate.as_str()) {
                held.push(entry);
            } else {
                commands.push(entry);
            }
        }
    }
    let suites: Vec<String> = commands
        .iter()
        .filter_map(|entry| entry["command"].as_str())
        .filter(|gate| {
            recognise(gate, config).is_some_and(|recognised| recognised.tier == Tier::Suite)
        })
        .map(str::to_string)
        .collect();
    let mut proofs: Vec<JsonValue> = Vec::new();
    let mut members: Vec<&TaskRow> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .collect();
    members.sort_unstable_by_key(|row| row.id);
    for row in members {
        let Some(spec) = spec_of(tasks, row) else {
            continue;
        };
        for (index, accept) in spec.accept.iter().enumerate() {
            if matches!(accept.owner(), RUN_BY_COVERED | RUN_BY_GATE)
                && let Some(found) = proof(accept, row.id, index, &suites, config)
            {
                proofs.push(found);
                continue;
            }
            let reason = match accept.owner() {
                RUN_BY_COVERED => format!("covered_by {}", accept.covered_by),
                RUN_BY_GATE if !accept.check.trim().is_empty() => {
                    if listed.insert(accept.check.as_str()) {
                        let mut entry = json!({
                            "command": accept.check,
                            "source": format!("accept:{}:{index}", row.id),
                        });
                        if let Some(expected) = accept.expected_s {
                            entry["expected_s"] = json!(expected);
                        }
                        if marked.contains(accept.check.as_str()) {
                            held.push(entry);
                        } else {
                            commands.push(entry);
                        }
                        continue;
                    }
                    "duplicate".to_string()
                }
                RUN_BY_LOOK => {
                    looks.push(json!({
                        "task": row.id,
                        "accept": index,
                        "behaviour": accept.behaviour,
                        "states": accept.states,
                    }));
                    continue;
                }
                _ => continue,
            };
            skipped.push(json!({ "task": row.id, "accept": index, "reason": reason }));
        }
    }
    let files: Vec<String> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .flat_map(|row| row.files.iter().cloned())
        .collect();
    let generators = crate::generated::load(root)
        .map_err(|e| refuse(format!("{}: {e}", crate::generated::CONFIG)))?;
    for generator in crate::generated::touched(&generators, &files) {
        if listed.insert(generator.check.as_str()) {
            commands.push(json!({
                "command": generator.check,
                "source": format!("generated:{}", generator.id),
            }));
        }
    }
    if let Some(spec) = milestone_spec {
        for entry in commands.iter_mut().chain(held.iter_mut()) {
            let Some(command) = entry["command"].as_str().map(str::to_string) else {
                continue;
            };
            if let Some(rerun) = spec.gate_reruns.iter().find(|meta| meta.gate == command) {
                entry["rerun"] = json!(rerun.rerun);
            }
            let locks: Vec<&str> = spec
                .gate_locks
                .iter()
                .filter(|meta| meta.gate == command)
                .map(|meta| meta.lock.as_str())
                .collect();
            if !locks.is_empty() {
                entry["locks"] = json!(locks);
            }
        }
    }
    for entry in commands.iter_mut().chain(held.iter_mut()) {
        annotate(entry, config);
    }
    commands.sort_by_key(tier_rank);
    Ok(GateSets {
        commands,
        held,
        skipped,
        looks,
        proofs,
        config_at_head: gates.at_head,
    })
}

/// Puts tier `task` before `sets.commands`: for each of the milestone's rows
/// in id order, each check `plan task-check` would run for it that the row's
/// `task-result.json` under the flow's run directory does not hold as passed over
/// the row's present files. A command the list already names is not added.
pub(in crate::plan) fn add_pending(
    sets: &mut GateSets,
    tasks: &Store,
    milestone: &str,
    slug: &str,
    root: &Path,
    config: &GatesConfig,
) {
    let mut listed: BTreeSet<String> = sets
        .commands
        .iter()
        .chain(&sets.held)
        .filter_map(|entry| entry["command"].as_str().map(str::to_string))
        .collect();
    let mut members: Vec<&TaskRow> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .collect();
    members.sort_unstable_by_key(|row| row.id);
    let mut pending: Vec<JsonValue> = Vec::new();
    for row in members {
        let checks = task_check::build(tasks, row, sets, config, root);
        if checks.is_empty() {
            continue;
        }
        let ran = read_task_result(root, slug, row.id)
            .filter(|result| result.digest == files_digest(root, &row.files));
        for (index, check) in checks.iter().enumerate() {
            let entry = &check.entry;
            let passed = ran
                .as_ref()
                .is_some_and(|ran| ran.credits(check.kind, &entry.command));
            if passed || !listed.insert(entry.command.clone()) {
                continue;
            }
            let mut out = json!({
                "command": entry.command,
                "source": format!("task:{}:c{}", row.id, index + 1),
                "tier": TIER_TASK,
                "kind": check.kind,
            });
            if let Some(rerun) = &entry.rerun {
                out["rerun"] = json!(rerun);
            }
            if !entry.locks.is_empty() {
                out["locks"] = json!(entry.locks);
            }
            if let Some(timeout) = entry.timeout_s {
                out["timeout_s"] = json!(timeout);
            }
            if entry.build_lock {
                out["build_lock"] = json!(true);
            }
            if let Some(fix) = &entry.fix {
                out["fix"] = json!(fix);
            }
            if let Some(expected) = entry.declared_s {
                out["expected_s"] = json!(expected);
            }
            pending.push(out);
        }
    }
    pending.append(&mut sets.commands);
    sets.commands = pending;
}

/// The `duration_s` of the most recent passing run of `command`, this exact
/// text, among `plan`'s gate runs by their `at`, store order breaking ties.
/// A proof's row, sourced `accept:<task>:<n>` with no duration, ran nothing
/// and is passed over.
pub(in crate::plan) fn expected_duration(plan: &PlanStore, command: &str) -> Option<u64> {
    plan.gate_rounds
        .iter()
        .enumerate()
        .flat_map(|(index, run)| run.commands.iter().map(move |ran| (index, run, ran)))
        .filter(|(_, _, ran)| {
            ran.command == command
                && matches!(ran.outcome, CommandOutcome::Pass | CommandOutcome::Flaky)
                && !(ran.source.starts_with("accept:") && ran.duration_s == 0)
        })
        .max_by_key(|(index, run, _)| (instant(&run.at), *index))
        .map(|(_, _, ran)| ran.duration_s)
}

/// Sets each entry's `expected_s` from [`expected_duration`], keeping the
/// figure it carries when `plan` records no passing run of its command.
pub(in crate::plan) fn size_entries(entries: &mut [RunEntry], plan: &PlanStore) {
    for entry in entries.iter_mut().filter(|entry| !entry.skip) {
        if let Some(recorded) = expected_duration(plan, &entry.command) {
            entry.expected_s = Some(recorded);
        }
    }
}

/// The latest recorded run of a round, of either scope.
pub(in crate::plan) fn latest_run<'a>(
    plan: &'a PlanStore,
    milestone: &str,
    round: u32,
) -> Option<&'a GateRound> {
    plan.gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone && gate.round == round)
        .max_by_key(|gate| gate.seq)
}

/// Whether the milestone's gate stands passed, by its latest run by round then
/// `seq`: a full run that passed or failed only on routed base failures with
/// nothing but proofs left `not_run`, a
/// narrow run [`Closing::closes`] lets stand, or any run of a round an
/// `accept` settled. `plan run gate`, `plan next` and the snapshot all read
/// the gate through this one function.
pub(crate) fn gate_passed(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<bool> {
    let Some(latest) = plan
        .gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone)
        .max_by_key(|gate| (gate.round, gate.seq))
    else {
        return Ok(false);
    };
    let accepted = plan.gate_accepts.iter().any(|accept| {
        accept.milestone == milestone
            && accept.round == latest.round
            && accept.kind == GateAcceptKind::Accept
    });
    if accepted {
        return Ok(true);
    }
    match latest.scope {
        GateScope::Full => Ok(latest.outcome == GateOutcome::Pass
            || (none_unrun(latest) && {
                let stands = stands_for(plan, tasks, latest, root)?;
                only_routed_base(plan, milestone, latest, &stands)
            })),
        GateScope::Narrow => Ok(closing_run(plan, tasks, latest, root)?.closes()),
    }
}

/// The closing-run rule's facts for a narrow run R, read against F, the
/// milestone's latest full run before it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Closing {
    /// R is narrow, its round is F's plus one, and F is its round's latest run.
    pub(crate) order: bool,
    /// R passed, or failed only on base failures a `base` acceptance waives
    /// and left nothing but proofs `not_run`.
    pub(crate) outcome: bool,
    /// F left nothing `not_run`, and R ran a narrowing of each command F
    /// failed and each command F timed out whole.
    pub(crate) coverage: bool,
    /// Every command the milestone's gate list names now was among F's.
    pub(crate) commands: bool,
    /// Every row added after F is one of F's fix rows, and none came after R.
    pub(crate) rows: bool,
    /// Every external command of the milestone passed in its latest recorded
    /// run, up to R. A full list never owes one, so F may lack its row.
    pub(crate) external: bool,
    /// Another milestone, not finished, follows this one in schedule order.
    pub(crate) later: bool,
    /// The gates config sets `close = "full"`.
    pub(crate) close_full: bool,
}

impl Closing {
    /// R stands as a passing gate, so no closing full run is owed.
    pub(crate) fn closes(&self) -> bool {
        self.accepts() && self.outcome && self.external && self.later && !self.close_full
    }

    /// A user's `accept` may settle R's failures without a full run.
    pub(crate) fn accepts(&self) -> bool {
        self.order && self.coverage && self.commands && self.rows
    }
}

/// [`Closing`] for `run`; every fact is false for a full run or one with no
/// full run before it.
pub(crate) fn closing_run(
    plan: &PlanStore,
    tasks: &Store,
    run: &GateRound,
    root: &Path,
) -> Result<Closing> {
    let mut closing = Closing::default();
    let milestone = run.milestone.as_str();
    if run.scope != GateScope::Narrow {
        return Ok(closing);
    }
    let Some(full) = plan
        .gate_rounds
        .iter()
        .filter(|gate| {
            gate.milestone == milestone
                && gate.scope == GateScope::Full
                && (gate.round, gate.seq) < (run.round, run.seq)
        })
        .max_by_key(|gate| (gate.round, gate.seq))
    else {
        return Ok(closing);
    };
    closing.order = run.round == full.round.saturating_add(1)
        && latest_run(plan, milestone, full.round).is_some_and(|last| last.seq == full.seq);

    let stands = stands_for(plan, tasks, run, root)?;
    closing.outcome = run.outcome == GateOutcome::Pass
        || (none_unrun(run) && only_routed_base(plan, milestone, run, &stands));

    // A rerun of only the ids a timed-out command failed before its budget ran
    // out leaves every test it never reached unproved.
    closing.coverage = !full
        .commands
        .iter()
        .any(|ran| ran.outcome == CommandOutcome::NotRun)
        && full
            .commands
            .iter()
            .filter(|ran| matches!(ran.outcome, CommandOutcome::Fail | CommandOutcome::Timeout))
            .all(|failed| {
                run.commands.iter().any(|ran| match failed.outcome {
                    CommandOutcome::Timeout => ran.command == failed.command,
                    _ => full_commands(&stands, &ran.command).contains(&failed.command.as_str()),
                })
            });

    let gates = milestone_config(tasks, &plan.requests, milestone, root)?;
    closing.close_full = gates.config.close_full;
    let sets = gate_sets_with(tasks, milestone, root, &gates)?;
    closing.commands = sets
        .commands
        .iter()
        .filter_map(|entry| entry["command"].as_str())
        .all(|command| full.commands.iter().any(|ran| ran.command == command));
    closing.external = held_passed(plan, tasks, &sets.held, run, root)?;

    closing.rows = rows_since(tasks, milestone, full, run);

    let upstream = crate::tasks::milestones::upstream(tasks)?;
    let before = upstream.get(milestone);
    closing.later = crate::tasks::milestones::schedule(tasks, &BTreeSet::new())?
        .milestones
        .iter()
        .any(|other| {
            other.id != milestone
                && !other.is_finished()
                && !before.is_some_and(|ups| ups.contains(&other.id))
        });
    Ok(closing)
}

/// Each command of `held` passed the last time a gate run of `run`'s
/// milestone, `run` or an earlier one, ran it whole or narrowed.
fn held_passed(
    plan: &PlanStore,
    tasks: &Store,
    held: &[JsonValue],
    run: &GateRound,
    root: &Path,
) -> Result<bool> {
    if held.is_empty() {
        return Ok(true);
    }
    let mut runs: Vec<&GateRound> = plan
        .gate_rounds
        .iter()
        .filter(|gate| {
            gate.milestone == run.milestone && (gate.round, gate.seq) <= (run.round, run.seq)
        })
        .collect();
    runs.sort_unstable_by_key(|gate| (gate.round, gate.seq));
    let mut passed: BTreeSet<String> = BTreeSet::new();
    for gate in runs {
        let stands = stands_for(plan, tasks, gate, root)?;
        for ran in &gate.commands {
            for command in full_commands(&stands, &ran.command) {
                match ran.outcome {
                    CommandOutcome::Pass | CommandOutcome::Flaky => {
                        passed.insert(command.to_string());
                    }
                    CommandOutcome::Fail | CommandOutcome::Timeout => {
                        passed.remove(command);
                    }
                    CommandOutcome::NotRun => {}
                }
            }
        }
    }
    Ok(held
        .iter()
        .filter_map(|entry| entry["command"].as_str())
        .all(|command| passed.contains(command)))
}

/// Every row of the milestone added after `full` is one of its fix rows, and
/// was added no later than `run`. An add entry with no time is not judged.
fn rows_since(tasks: &Store, milestone: &str, full: &GateRound, run: &GateRound) -> bool {
    let (Some(full_at), Some(run_at)) = (instant(&full.at), instant(&run.at)) else {
        return false;
    };
    let refs: BTreeSet<&str> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .map(|row| row.r#ref.as_str())
        .collect();
    let fixes: BTreeSet<&str> = fix_rows(tasks, milestone, full.round, &full.at)
        .iter()
        .map(|row| row.r#ref.as_str())
        .collect();
    tasks
        .changes
        .iter()
        .filter(|change| {
            change.field == "*" && change.old.is_empty() && refs.contains(change.r#ref.as_str())
        })
        .filter_map(|change| Some((change.r#ref.as_str(), instant(change.at.as_ref()?)?)))
        .all(|(added, at)| at <= full_at || (at <= run_at && fixes.contains(added)))
}

/// Every failing command of `run` is a base failure the milestone's `base`
/// acceptances cover; a timeout is never one. Each base-failing id must be
/// listed by some waiver of the command, and a whole base failure needs a
/// waiver listing no ids. A waiver names a full command, one of those
/// `stands_for` maps a narrow run's text to, or the exact text an older record
/// holds.
pub(in crate::plan) fn only_routed_base(
    plan: &PlanStore,
    milestone: &str,
    run: &GateRound,
    stands_for: &BTreeMap<String, Vec<String>>,
) -> bool {
    let mut failing = run
        .commands
        .iter()
        .filter(|c| matches!(c.outcome, CommandOutcome::Fail | CommandOutcome::Timeout))
        .peekable();
    failing.peek().is_some()
        && failing.all(|command| {
            if !is_base_failure(command) {
                return false;
            }
            let fulls = full_commands(stands_for, &command.command);
            let waivers: Vec<&Vec<String>> = plan
                .gate_accepts
                .iter()
                .filter(|accept| {
                    accept.milestone == milestone && accept.kind == GateAcceptKind::Base
                })
                .flat_map(|accept| &accept.commands)
                .filter(|c| fulls.contains(&c.command.as_str()) || c.command == command.command)
                .map(|c| &c.failed_ids)
                .collect();
            let whole = command.base_whole_failed && waivers.iter().any(|ids| ids.is_empty());
            let failed: BTreeSet<&String> = command.failed_ids.iter().collect();
            let base: BTreeSet<&String> = command.base_failed_ids.iter().collect();
            let by_ids = !base.is_empty()
                && failed == base
                && command
                    .base_failed_ids
                    .iter()
                    .all(|id| waivers.iter().any(|ids| ids.contains(id)));
            whole || by_ids
        })
}

/// `run` left no command `not_run` other than a proof, the rule a recorded
/// round's outcome applies, so a tier its failure stopped keeps it from passing.
fn none_unrun(run: &GateRound) -> bool {
    !run.commands
        .iter()
        .any(|c| c.outcome == CommandOutcome::NotRun && c.source.is_empty())
}

/// The rule `plan run gate --base` records against, as `plan run gate` reads it.
fn is_base_failure(command: &GateCommand) -> bool {
    if command.outcome != CommandOutcome::Fail || !command.base_checked {
        return false;
    }
    let ids: BTreeSet<&String> = command.failed_ids.iter().collect();
    let base: BTreeSet<&String> = command.base_failed_ids.iter().collect();
    (!ids.is_empty() && ids == base) || command.base_whole_failed
}

/// A fix round's narrow list, less what the milestone no longer owns.
pub(in crate::plan) struct NarrowList {
    pub(in crate::plan) commands: Vec<JsonValue>,
    /// `{command, source, reason}` per full command taken out.
    pub(in crate::plan) dropped: Vec<JsonValue>,
}

const DROPPED_UNOWNED: &str = "unowned";

/// [`narrow_owned`]'s commands.
pub(in crate::plan) fn narrow_list(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
) -> Result<Vec<JsonValue>> {
    Ok(narrow_owned(plan, tasks, milestone, round, root)?.commands)
}

/// The narrow list of the fix round after round `round` failed, keeping only
/// the full commands the milestone still owns: one its full list names as a
/// command or held, a check a proof proves, or a check `plan task-check`
/// builds for a current row. Each entry's build gates, by
/// [`build_gates`], go first, in the milestone's `gates` order.
pub(in crate::plan) fn narrow_owned(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
) -> Result<NarrowList> {
    let gates = milestone_config(tasks, &plan.requests, milestone, root)?;
    let full = gate_sets_with(tasks, milestone, root, &gates)?;
    let owned = owned_commands(tasks, milestone, &full, &gates.config, root);
    let mut commands: Vec<JsonValue> = Vec::new();
    let mut dropped: Vec<JsonValue> = Vec::new();
    for mut entry in narrow_unfiltered(plan, tasks, milestone, round, root, Reruns::Runnable)? {
        let fulls: Vec<String> = narrows_of(&entry).into_iter().map(str::to_string).collect();
        let (kept, gone): (Vec<String>, Vec<String>) =
            fulls.into_iter().partition(|full| owned.contains(full));
        for full in &gone {
            dropped.push(json!({
                "command": full,
                "source": entry["source"],
                "reason": DROPPED_UNOWNED,
            }));
        }
        match kept.as_slice() {
            [] => continue,
            [one] if !gone.is_empty() => entry["narrows"] = json!(one),
            _ if !gone.is_empty() => entry["narrows"] = json!(kept),
            _ => {}
        }
        commands.push(entry);
    }
    let milestone_gates: Vec<String> = tasks
        .milestones
        .iter()
        .filter(|spec| spec.id == milestone)
        .flat_map(|spec| spec.gates.iter().cloned())
        .collect();
    let needed: Vec<&str> = commands.iter().flat_map(narrows_of).collect();
    let builds = needed_builds(&needed, &milestone_gates, &gates.config);
    let known: Vec<&JsonValue> = full.commands.iter().chain(&full.held).collect();
    let mut first: Vec<JsonValue> = Vec::new();
    for build in &builds {
        let at = commands.iter().position(|entry| {
            entry["command"].as_str() == Some(build.as_str())
                || narrows_of(entry).contains(&build.as_str())
        });
        if let Some(at) = at {
            first.push(commands.remove(at));
            continue;
        }
        let listed = known
            .iter()
            .find(|entry| entry["command"].as_str() == Some(build.as_str()));
        let mut entry = json!({
            "command": build,
            "source": listed.map_or_else(|| json!("gate"), |entry| entry["source"].clone()),
            "narrows": build,
        });
        if let Some(listed) = listed {
            for key in ["rerun", "locks"] {
                if let Some(value) = listed.get(key) {
                    entry[key] = value.clone();
                }
            }
        }
        first.push(entry);
    }
    first.append(&mut commands);
    Ok(NarrowList {
        commands: first,
        dropped,
    })
}

/// The gates of `gates` that build what any of `commands` runs, by
/// [`build_gates`], once each and in `gates` order.
fn needed_builds(commands: &[&str], gates: &[String], config: &GatesConfig) -> Vec<String> {
    let needed: BTreeSet<String> = commands
        .iter()
        .flat_map(|command| build_gates(command, gates, config))
        .collect();
    gates
        .iter()
        .filter(|gate| needed.contains(*gate))
        .fold(Vec::new(), |mut builds, gate| {
            if !builds.contains(gate) {
                builds.push(gate.clone());
            }
            builds
        })
}

/// Every full command the milestone owns: each its full list names as a
/// command or held, each check a proof proves, and each check `plan
/// task-check` builds for one of its rows.
fn owned_commands(
    tasks: &Store,
    milestone: &str,
    full: &GateSets,
    config: &GatesConfig,
    root: &Path,
) -> BTreeSet<String> {
    let mut owned: BTreeSet<String> = full
        .commands
        .iter()
        .chain(&full.held)
        .filter_map(|entry| entry["command"].as_str().map(str::to_string))
        .collect();
    for proof in &full.proofs {
        let check = proof["task"]
            .as_u64()
            .and_then(|task| tasks.items.iter().find(|row| u64::from(row.id) == task))
            .and_then(|row| spec_of(tasks, row))
            .zip(proof["accept"].as_u64())
            .and_then(|(spec, index)| spec.accept.get(usize::try_from(index).ok()?))
            .map(|accept| accept.check.clone());
        owned.extend(check);
    }
    for row in tasks.items.iter().filter(|row| row.milestone == milestone) {
        owned.extend(
            task_check::build(tasks, row, full, config, root)
                .into_iter()
                .map(|check| check.entry.command),
        );
    }
    owned
}

/// Which reruns [`narrow_unfiltered`] gives as their filled template.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reruns {
    /// Every one that fills, whatever the tree holds now, so a text recorded
    /// before a test was renamed is still found.
    Filled,
    /// Only those whose failed tests' names the tree still holds.
    Runnable,
}

/// Paths whose text quotes the ids of failed tests: the plan store records
/// them and run notes tell of them, so a renamed test would still be found.
const QUOTES_IDS: [&str; 2] = [":(exclude).claude", ":(exclude)docs/flows"];

/// The name a failed id's test has in its source: the id's last segment, less
/// the parameter list that closes it. `None` when that is no plain identifier,
/// as for a sentence-style title or a file path.
fn test_name(id: &str) -> Option<&str> {
    let bare = if id.ends_with([')', ']']) {
        id.split(['(', '[']).next()?
    } else {
        id
    };
    let name = if let Some((_, title)) = bare.rsplit_once(" > ") {
        title
    } else {
        let path = bare.rsplit("::").next()?;
        if path.contains(|c: char| c.is_whitespace() || c == '/') {
            return None;
        }
        path.rsplit('.').next()?
    };
    let plain = name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    plain.then_some(name)
}

/// Those of `names` no file of the working tree holds as a whole word, or
/// none when the search cannot run.
fn names_gone<'a>(root: &Path, names: BTreeSet<&'a str>) -> BTreeSet<&'a str> {
    if names.is_empty() {
        return names;
    }
    let Some(found) = words_in_tree(root, &names) else {
        return BTreeSet::new();
    };
    names
        .into_iter()
        .filter(|name| !found.contains(*name))
        .collect()
}

/// Those of `words` a file under `root` holds, tracked or untracked but not
/// ignored, less [`QUOTES_IDS`]; `None` when git cannot search it. The words
/// go in on stdin, since a long run's would not fit an argument list.
fn words_in_tree(root: &Path, words: &BTreeSet<&str>) -> Option<BTreeSet<String>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .args(["grep", "--untracked", "--no-recurse-submodules"])
        .args(["--no-color", "--no-line-number", "--no-column"])
        .args(["-I", "-h", "-o", "-w", "-F", "-f", "-", "--", "."])
        .args(QUOTES_IDS)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let patterns: String = words.iter().map(|word| format!("{word}\n")).collect();
    // Git reads every pattern before it searches, so writing them all first
    // cannot block on its output.
    let sent = child
        .stdin
        .take()
        .is_some_and(|mut stdin| stdin.write_all(patterns.as_bytes()).is_ok());
    let out = child.wait_with_output().ok()?;
    // Git exits 1 when nothing matches, and higher when it could not search.
    if !sent || !matches!(out.status.code(), Some(0 | 1)) {
        return None;
    }
    Some(
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect(),
    )
}

/// The list a fix round gates after round `round` failed: each command whose
/// latest run of that round failed or timed out, as its stored rerun filled
/// with that run's failed ids or else whole, `reruns` picking which, then the
/// gate-owned accept checks of the round's fix rows. Commands whose filled
/// text is identical share one entry. Each entry's `narrows` names the full
/// command it stands for, or an array of them when it stands for several,
/// which is how a later narrow round maps a narrowed command back.
fn narrow_unfiltered(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
    reruns: Reruns,
) -> Result<Vec<JsonValue>> {
    let run = latest_run(plan, milestone, round).ok_or_else(|| {
        refuse(format!(
            "`--narrow {round}` needs a recorded gate run of milestone {milestone} round \
             {round}, and there is none"
        ))
    })?;
    let full = gate_sets(tasks, &plan.requests, milestone, root)?;
    let stands_for = stands_for(plan, tasks, run, root)?;
    let failed: Vec<&GateCommand> = run
        .commands
        .iter()
        .filter(|c| matches!(c.outcome, CommandOutcome::Fail | CommandOutcome::Timeout))
        .collect();
    let gone = match reruns {
        Reruns::Filled => BTreeSet::new(),
        Reruns::Runnable => names_gone(
            root,
            failed
                .iter()
                .flat_map(|ran| &ran.failed_ids)
                .filter_map(|id| test_name(id))
                .collect(),
        ),
    };
    let mut list: Vec<JsonValue> = Vec::new();
    let mut narrowed: BTreeSet<String> = BTreeSet::new();
    for ran in failed {
        // A runner given a name no test has may fail for finding none, and
        // dropping the id instead would leave its failure unproved.
        let renamed = ran
            .failed_ids
            .iter()
            .any(|id| test_name(id).is_some_and(|name| gone.contains(name)));
        for command in full_commands(&stands_for, &ran.command) {
            if !narrowed.insert(command.to_string()) {
                continue;
            }
            let known = full
                .commands
                .iter()
                .chain(&full.held)
                .find(|entry| entry["command"].as_str() == Some(command));
            let rerun = known.and_then(|entry| entry["rerun"].as_str());
            let text = rerun
                .filter(|_| !renamed)
                .and_then(|template| fill_rerun(template, &ran.failed_ids))
                .unwrap_or_else(|| command.to_string());
            if let Some(shared) = list
                .iter_mut()
                .find(|entry| entry["command"].as_str() == Some(text.as_str()))
            {
                add_narrows(shared, command);
                if let Some(locks) = known.and_then(|entry| entry["locks"].as_array()) {
                    add_locks(shared, locks);
                }
                continue;
            }
            let source = known.map_or_else(
                || JsonValue::String(format!("round:{round}")),
                |entry| entry["source"].clone(),
            );
            let mut entry = json!({
                "command": text,
                "source": source,
                "narrows": command,
            });
            if let Some(known) = known {
                for key in ["rerun", "locks"] {
                    if let Some(value) = known.get(key) {
                        entry[key] = value.clone();
                    }
                }
                if text == command
                    && let Some(expected) = known.get("expected_s")
                {
                    entry["expected_s"] = expected.clone();
                }
            }
            list.push(entry);
        }
    }
    for row in fix_rows(tasks, milestone, round, &run.at) {
        let Some(spec) = spec_of(tasks, row) else {
            continue;
        };
        for (index, accept) in spec.accept.iter().enumerate() {
            let check = accept.check.as_str();
            if accept.owner() != RUN_BY_GATE || check.trim().is_empty() || accept.effect == EXTERNAL
            {
                continue;
            }
            let listed = list.iter().any(|entry| {
                entry["command"].as_str() == Some(check) || narrows_of(entry).contains(&check)
            });
            if !listed {
                let mut entry = json!({
                    "command": check,
                    "source": format!("accept:{}:{index}", row.id),
                    "narrows": check,
                });
                if let Some(expected) = accept.expected_s {
                    entry["expected_s"] = json!(expected);
                }
                list.push(entry);
            }
        }
    }
    Ok(list)
}

/// The full commands a narrow-list entry stands for: its `narrows`, one
/// string or an array of them.
pub(in crate::plan) fn narrows_of(entry: &JsonValue) -> Vec<&str> {
    match &entry["narrows"] {
        JsonValue::String(full) => vec![full.as_str()],
        JsonValue::Array(fulls) => fulls.iter().filter_map(JsonValue::as_str).collect(),
        _ => Vec::new(),
    }
}

/// Adds `command` to the full commands `entry` stands for, turning a one-string
/// `narrows` into an array.
fn add_narrows(entry: &mut JsonValue, command: &str) {
    let mut fulls: Vec<String> = narrows_of(entry).into_iter().map(str::to_string).collect();
    if fulls.iter().any(|full| full == command) {
        return;
    }
    fulls.push(command.to_string());
    entry["narrows"] = json!(fulls);
}

/// Adds each of `locks` the entry does not already take.
fn add_locks(entry: &mut JsonValue, locks: &[JsonValue]) {
    let mut taken: Vec<JsonValue> = entry["locks"].as_array().cloned().unwrap_or_default();
    for lock in locks {
        if !taken.contains(lock) {
            taken.push(lock.clone());
        }
    }
    if !taken.is_empty() {
        entry["locks"] = JsonValue::Array(taken);
    }
}

/// A narrow-list entry as a run-directory entry, taking the tier, build lock
/// and runner of the first full command it `narrows` that `known` lists, with
/// the longest budget and any build lock of all it lists, and otherwise the
/// runner module's tier for its own command.
pub(in crate::plan) fn narrow_run_entry(
    entry: &JsonValue,
    known: &[JsonValue],
    config: &GatesConfig,
) -> RunEntry {
    let mut run = RunEntry::from_list(entry);
    let own = run.command.clone();
    let mut narrows = narrows_of(entry);
    if narrows.is_empty() {
        narrows.push(own.as_str());
    }
    let listed: Vec<(&str, RunEntry)> = narrows
        .iter()
        .filter_map(|narrows| {
            known
                .iter()
                .find(|full| full["command"].as_str() == Some(narrows))
                .map(|full| (*narrows, RunEntry::from_list(full)))
        })
        .collect();
    match listed.first() {
        Some((narrows, facts)) => {
            run.tier = facts.tier.clone();
            run.timeout_s = listed.iter().filter_map(|(_, f)| f.timeout_s).max();
            run.build_lock = listed.iter().any(|(_, f)| f.build_lock);
            run.runner = recognise(narrows, config).and_then(|rec| rec.runner);
        }
        None => {
            let recognised = recognise(&run.command, config);
            run.tier = Some(
                recognised
                    .as_ref()
                    .map_or(Tier::Suite, |rec| rec.tier)
                    .as_str()
                    .to_string(),
            );
            run.build_lock = recognised.is_some_and(|rec| !rec.parallel_safe);
        }
    }
    run
}

/// The base rerun's list for round `round`: one entry per `fail` command of
/// the round's latest run, in that run's order, the i-th answering the i-th
/// as `plan run gate --base` reads them. A command recorded `base = "skip"`,
/// one `held` names, as its full or its listed text, and a forward accept
/// check are `skip` entries naming the command as the run holds it; any
/// other is its narrow-list entry, with no tier, so every one runs. The build
/// gates those entries need go first, in tier `setup`, which writes no block.
/// The milestone's `base_cleanup`, when set, follows as a last `cleanup` entry.
pub(in crate::plan) fn base_list(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
    held: &BTreeSet<String>,
    config: &GatesConfig,
) -> Result<Vec<RunEntry>> {
    let narrow = narrow_list(plan, tasks, milestone, round, root)?;
    let full = gate_sets(tasks, &plan.requests, milestone, root)?;
    let known: Vec<JsonValue> = full.commands.iter().chain(&full.held).cloned().collect();
    let run = latest_run(plan, milestone, round).ok_or_else(|| {
        refuse(format!(
            "`--base` needs a recorded gate run of milestone {milestone} round {round}, and \
             there is none"
        ))
    })?;
    let stands_for = stands_for(plan, tasks, run, root)?;
    let mut list: Vec<RunEntry> = Vec::new();
    for ran in run
        .commands
        .iter()
        .filter(|c| c.outcome == CommandOutcome::Fail)
    {
        let fulls = full_commands(&stands_for, &ran.command);
        let entry = narrow
            .iter()
            .find(|entry| narrows_of(entry).iter().any(|full| fulls.contains(full)));
        let source = entry.and_then(|entry| entry["source"].as_str());
        let skip = ran.base == BASE_SKIP
            || fulls.iter().any(|full| held.contains(*full))
            || held.contains(&ran.command)
            || entry
                .and_then(|entry| entry["command"].as_str())
                .is_some_and(|listed| held.contains(listed))
            || source.is_some_and(|source| forward_check(tasks, source));
        match entry {
            Some(entry) if !skip => {
                let mut run = narrow_run_entry(entry, &known, config);
                run.tier = None;
                list.push(run);
            }
            _ => list.push(RunEntry {
                command: ran.command.clone(),
                source: source.map_or_else(|| format!("round:{round}"), str::to_string),
                skip: true,
                ..RunEntry::default()
            }),
        }
    }
    let milestone_gates: Vec<String> = tasks
        .milestones
        .iter()
        .filter(|spec| spec.id == milestone)
        .flat_map(|spec| spec.gates.iter().cloned())
        .collect();
    let running: Vec<&str> = list
        .iter()
        .filter(|entry| !entry.skip)
        .flat_map(|entry| {
            narrow
                .iter()
                .find(|listed| listed["command"].as_str() == Some(entry.command.as_str()))
                .map_or_else(|| vec![entry.command.as_str()], narrows_of)
        })
        .collect();
    let setup: Vec<RunEntry> = needed_builds(&running, &milestone_gates, config)
        .into_iter()
        .map(|build| {
            let listed = known
                .iter()
                .find(|entry| entry["command"].as_str() == Some(build.as_str()));
            let mut run = match listed {
                Some(listed) => narrow_run_entry(listed, &known, config),
                None => RunEntry {
                    command: build.clone(),
                    source: "gate".to_string(),
                    ..RunEntry::default()
                },
            };
            run.tier = Some(SETUP_TIER.to_string());
            run
        })
        .collect();
    list.splice(0..0, setup);
    if let Some(cleanup) = tasks
        .milestones
        .iter()
        .find(|spec| spec.id == milestone)
        .map(|spec| spec.base_cleanup.as_str())
        .filter(|cleanup| !cleanup.trim().is_empty())
    {
        list.push(RunEntry {
            command: cleanup.to_string(),
            source: BASE_CLEANUP_SOURCE.to_string(),
            tier: Some(TIER_CLEANUP.to_string()),
            ..RunEntry::default()
        });
    }
    Ok(list)
}

/// Whether `source`, `accept:<task>:<index>`, names a forward accept check,
/// which fails at the milestone's base by construction.
fn forward_check(tasks: &Store, source: &str) -> bool {
    let Some((task, index)) = source
        .strip_prefix("accept:")
        .and_then(|rest| rest.split_once(':'))
    else {
        return false;
    };
    let (Ok(task), Ok(index)) = (task.parse::<u32>(), index.parse::<usize>()) else {
        return false;
    };
    tasks
        .items
        .iter()
        .find(|row| row.id == task)
        .and_then(|row| spec_of(tasks, row))
        .and_then(|spec| spec.accept.get(index))
        .is_some_and(|accept| accept.kind == KIND_FORWARD)
}

/// The full commands each command of `run` stands for, keyed by the text the
/// run holds: for a narrow run of round `r`, the `narrows` of each entry of
/// round `r - 1`'s narrow list, before ownership filtered it and with every
/// rerun filled, whatever the tree holds now. Empty for a full run, and for a
/// narrow run with no earlier round recorded; a command it does not key, one
/// recorded whole among them, stands for itself.
pub(in crate::plan) fn stands_for(
    plan: &PlanStore,
    tasks: &Store,
    run: &GateRound,
    root: &Path,
) -> Result<BTreeMap<String, Vec<String>>> {
    if run.scope != GateScope::Narrow || run.round == 0 {
        return Ok(BTreeMap::new());
    }
    let before = run.round - 1;
    if latest_run(plan, &run.milestone, before).is_none() {
        return Ok(BTreeMap::new());
    }
    Ok(
        narrow_unfiltered(plan, tasks, &run.milestone, before, root, Reruns::Filled)?
            .iter()
            .filter_map(|entry| {
                let fulls: Vec<String> =
                    narrows_of(entry).into_iter().map(str::to_string).collect();
                Some((entry["command"].as_str()?.to_string(), fulls)).filter(|(_, f)| !f.is_empty())
            })
            .collect(),
    )
}

/// The full commands `command` of a run stands for, by that run's
/// [`stands_for`], in list order; `command` alone when it keys none.
pub(in crate::plan) fn full_commands<'a>(
    stands_for: &'a BTreeMap<String, Vec<String>>,
    command: &'a str,
) -> Vec<&'a str> {
    match stands_for.get(command) {
        Some(fulls) => fulls.iter().map(String::as_str).collect(),
        None => vec![command],
    }
}

/// The rows minted from round `round`'s failure, by the reason their add entry
/// in the task store's `[[changes]]` opens with, plus base-fix rows added after
/// that round's latest run at `ran_at`; in id order.
fn fix_rows<'a>(
    tasks: &'a Store,
    milestone: &str,
    round: u32,
    ran_at: &Datetime,
) -> Vec<&'a TaskRow> {
    let round_reason = format!("gate {milestone} round {}: ", round.saturating_add(1));
    let base_reason = format!("base {milestone}: ");
    let ran_at = instant(ran_at);
    let refs: BTreeSet<&str> = tasks
        .changes
        .iter()
        .filter(|change| change.field == "*" && change.old.is_empty())
        .filter(|change| {
            change.reason.starts_with(&round_reason)
                || (change.reason.starts_with(&base_reason)
                    && match (change.at.as_ref().and_then(instant), ran_at) {
                        (Some(added), Some(ran)) => added > ran,
                        _ => false,
                    })
        })
        .map(|change| change.r#ref.as_str())
        .collect();
    let mut rows: Vec<&TaskRow> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone && refs.contains(row.r#ref.as_str()))
        .collect();
    rows.sort_unstable_by_key(|row| row.id);
    rows
}

fn instant(at: &Datetime) -> Option<Timestamp> {
    at.to_string().parse().ok()
}

#[cfg(test)]
mod expected_duration_tests {
    use super::*;

    fn plan(text: &str) -> PlanStore {
        let doc: toml::Value =
            toml::from_str(&format!("schema_version = 8\n{text}")).expect("fixture parses");
        crate::plan::schema::from_toml(&doc).expect("fixture is a plan store")
    }

    fn run(seq: u32, at: &str, commands: &[(&str, &str, u64, &str)]) -> String {
        let mut text = format!(
            "\n[[gate_round]]\nmilestone = \"A\"\nround = 0\nseq = {seq}\nat = {at}\n\
             outcome = \"fail\"\n"
        );
        for (command, outcome, duration, source) in commands {
            text.push_str(&format!(
                "\n[[gate_round.commands]]\ncommand = {command:?}\noutcome = \"{outcome}\"\n\
                 duration_s = {duration}\nsource = {source:?}\n"
            ));
        }
        text
    }

    #[test]
    fn expected_duration_is_the_latest_passing_run_of_the_same_text() {
        let store = plan(
            &[
                run(
                    1,
                    "2026-11-06T12:00:00Z",
                    &[
                        ("make ingest", "pass", 700, ""),
                        ("make lint", "pass", 5, ""),
                    ],
                ),
                run(
                    2,
                    "2026-11-07T12:00:00Z",
                    &[
                        ("make ingest", "fail", 30, ""),
                        ("make lint", "pass", 0, "accept:3:0"),
                    ],
                ),
                run(
                    3,
                    "2026-11-05T12:00:00Z",
                    &[("make ingest", "pass", 400, "")],
                ),
            ]
            .concat(),
        );
        assert_eq!(expected_duration(&store, "make ingest"), Some(700));
        assert_eq!(expected_duration(&store, "make lint"), Some(5));
        assert_eq!(expected_duration(&store, "make  ingest"), None);

        let mut entries = vec![
            RunEntry {
                command: "make ingest".into(),
                ..RunEntry::default()
            },
            RunEntry {
                command: "make other".into(),
                expected_s: Some(1800),
                declared_s: Some(1800),
                ..RunEntry::default()
            },
        ];
        size_entries(&mut entries, &store);
        assert_eq!(entries[0].expected_s, Some(700));
        assert_eq!(entries[1].expected_s, Some(1800));
    }

    #[test]
    fn expected_duration_of_a_gate_accept_check_sizes_its_timeout() {
        let text = r#"
schema_version = 8

[[milestones]]
id = "A"
rationale = "first"
gates = []

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]

[[specs]]
ref = "one"

[[specs.accept]]
behaviour = "the ingest finishes"
check = "make ingest"
kind = "forward"
run_by = "gate"
expected_s = 1800
"#;
        let doc: toml::Value = toml::from_str(text).expect("fixture parses");
        let tasks = crate::tasks::schema::from_toml(&doc).expect("fixture is a task store");
        let root = tempfile::tempdir().unwrap();
        let sets = gate_sets(&tasks, &[], "A", root.path()).unwrap();
        let entry = sets
            .commands
            .iter()
            .find(|entry| entry["command"] == "make ingest")
            .expect("the gate runs the check");
        assert_eq!(entry["expected_s"], 1800);

        let dir = tempfile::tempdir().unwrap();
        let entries = [RunEntry::from_list(entry)];
        super::super::run_dir::write(dir.path(), &entries, &GatesConfig::default(), &[], 900)
            .unwrap();
        let list = crate::gate::run_dir::read_list(dir.path()).unwrap();
        assert_eq!(list.entries[0].expected_s, Some(1800));
        assert_eq!(list.entries[0].timeout_s, 3600);

        let short = [RunEntry {
            command: "make lint".into(),
            expected_s: Some(5),
            ..RunEntry::default()
        }];
        let dir = tempfile::tempdir().unwrap();
        super::super::run_dir::write(dir.path(), &short, &GatesConfig::default(), &[], 900)
            .unwrap();
        let list = crate::gate::run_dir::read_list(dir.path()).unwrap();
        assert_eq!(list.entries[0].timeout_s, 900);
    }
}

#[cfg(test)]
mod closing_run_tests {
    use super::*;

    const GATE: &str = "make check";

    /// Milestone A gated by `gates`, its row 1 and the fix row 2 minted from
    /// round 0's failure, then `extra` TOML; milestone B follows with one
    /// pending row when `later`.
    fn tasks(gates: &[&str], later: bool, extra: &str) -> Store {
        let gates: Vec<String> = gates.iter().map(|gate| format!("{gate:?}")).collect();
        let mut text = format!(
            r#"
schema_version = 8

[[milestones]]
id = "A"
rationale = "first"
gates = [{}]

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]

[[items]]
id = 2
ref = "fix"
title = "Fix"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]

[[changes]]
at = 2026-11-06T12:30:00Z
ref = "fix"
field = "*"
old = ""
new = "fix"
actor = "orchestrator"
reason = "gate A round 1: the suite failed"
"#,
            gates.join(", ")
        );
        if later {
            text.push_str(
                r#"
[[milestones]]
id = "B"
rationale = "second"
gates = []

[[items]]
id = 3
ref = "three"
title = "Three"
effort = "S"
status = "pending"
milestone = "B"
files = ["src/three.rs"]
"#,
            );
        }
        text.push_str(extra);
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::tasks::schema::from_toml(&doc).expect("fixture is a task store")
    }

    /// One `[[gate_round]]` of milestone A with `(command, outcome)` rows.
    fn run(round: u32, seq: u32, scope: &str, at: &str, commands: &[(&str, &str)]) -> String {
        let mut text = format!(
            "\n[[gate_round]]\nmilestone = \"A\"\nround = {round}\nseq = {seq}\nat = {at}\n\
             scope = \"{scope}\"\noutcome = \"{}\"\n",
            if commands.iter().all(|(_, outcome)| *outcome == "pass") {
                "pass"
            } else {
                "fail"
            }
        );
        for (command, outcome) in commands {
            text.push_str(&format!(
                "\n[[gate_round.commands]]\ncommand = {command:?}\noutcome = \"{outcome}\"\n"
            ));
        }
        text
    }

    fn plan(runs: &[String]) -> PlanStore {
        let text = format!("schema_version = 8\n{}", runs.concat());
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::plan::schema::from_toml(&doc).expect("fixture is a plan store")
    }

    fn failed_then_narrow_pass() -> PlanStore {
        plan(&[
            run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")]),
            run(1, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "pass")]),
        ])
    }

    fn closing(plan: &PlanStore, tasks: &Store, root: &Path) -> Closing {
        let latest = plan
            .gate_rounds
            .iter()
            .max_by_key(|gate| (gate.round, gate.seq))
            .expect("a run");
        closing_run(plan, tasks, latest, root).expect("the rule reads")
    }

    #[test]
    fn closing_run_all_holding_closes_the_gate() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], true, "");
        let plan = failed_then_narrow_pass();
        let facts = closing(&plan, &tasks, root.path());
        assert_eq!(
            facts,
            Closing {
                order: true,
                outcome: true,
                coverage: true,
                commands: true,
                rows: true,
                external: true,
                later: true,
                close_full: false,
            }
        );
        assert!(facts.closes());
        assert!(gate_passed(&plan, &tasks, "A", root.path()).unwrap());
    }

    #[test]
    fn closing_run_order_failing_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], true, "");
        let skipped = plan(&[
            run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")]),
            run(2, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "pass")]),
        ]);
        let facts = closing(&skipped, &tasks, root.path());
        assert!(!facts.order && !facts.closes(), "{facts:?}");
        assert!(!gate_passed(&skipped, &tasks, "A", root.path()).unwrap());
    }

    #[test]
    fn closing_run_outcome_failing_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], true, "");
        let red = plan(&[
            run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")]),
            run(1, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "fail")]),
        ]);
        let facts = closing(&red, &tasks, root.path());
        assert!(!facts.outcome && !facts.closes(), "{facts:?}");
        assert!(facts.accepts(), "{facts:?}");
    }

    #[test]
    fn closing_run_coverage_failing_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let lint = "make lint";
        let tasks = tasks(&[GATE, lint], true, "");
        let uncovered = plan(&[
            run(
                0,
                1,
                "full",
                "2026-11-06T12:00:00Z",
                &[(GATE, "fail"), (lint, "fail")],
            ),
            run(1, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "pass")]),
        ]);
        let facts = closing(&uncovered, &tasks, root.path());
        assert!(!facts.coverage && !facts.closes(), "{facts:?}");

        let unrun = plan(&[
            run(
                0,
                1,
                "full",
                "2026-11-06T12:00:00Z",
                &[(GATE, "fail"), (lint, "not_run")],
            ),
            run(1, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "pass")]),
        ]);
        let facts = closing(&unrun, &tasks, root.path());
        assert!(!facts.coverage && !facts.closes(), "{facts:?}");
    }

    #[test]
    fn closing_run_new_command_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, "make lint"], true, "");
        let facts = closing(&failed_then_narrow_pass(), &tasks, root.path());
        assert!(!facts.commands && !facts.closes(), "{facts:?}");
    }

    #[test]
    fn closing_run_waits_for_the_latest_run_of_each_external_command_to_pass() {
        let root = tempfile::tempdir().unwrap();
        let install = "make install";
        let mut tasks = tasks(&[GATE, install], true, "");
        tasks
            .milestones
            .iter_mut()
            .find(|spec| spec.id == "A")
            .expect("milestone A")
            .external_gates
            .push(install.to_string());
        let first = "2026-11-06T12:00:00Z";
        let second = "2026-11-06T13:00:00Z";

        let never = failed_then_narrow_pass();
        let facts = closing(&never, &tasks, root.path());
        assert!(!facts.external && !facts.closes(), "{facts:?}");
        assert!(facts.accepts(), "{facts:?}");

        let merged = plan(&[
            run(0, 1, "full", first, &[(GATE, "fail")]),
            run(1, 1, "narrow", second, &[(GATE, "pass"), (install, "pass")]),
        ]);
        let facts = closing(&merged, &tasks, root.path());
        assert!(facts.external && facts.closes(), "{facts:?}");

        let failed_since = plan(&[
            run(0, 1, "full", first, &[(install, "pass")]),
            run(0, 2, "full", first, &[(GATE, "fail"), (install, "fail")]),
            run(1, 1, "narrow", second, &[(GATE, "pass")]),
        ]);
        let facts = closing(&failed_since, &tasks, root.path());
        assert!(!facts.external && !facts.closes(), "{facts:?}");
    }

    #[test]
    fn closing_run_new_row_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let planned = r#"
[[items]]
id = 4
ref = "planned"
title = "Planned"
effort = "S"
status = "done"
milestone = "A"
files = ["src/four.rs"]

[[changes]]
at = 2026-11-06T12:40:00Z
ref = "planned"
field = "*"
old = ""
new = "planned"
actor = "orchestrator"
reason = "replan: a new row"
"#;
        let tasks = tasks(&[GATE], true, planned);
        let facts = closing(&failed_then_narrow_pass(), &tasks, root.path());
        assert!(!facts.rows && !facts.closes(), "{facts:?}");

        let late_fix = planned
            .replace("12:40", "13:30")
            .replace("replan: a new row", "gate A round 1: another");
        let tasks = self::tasks(&[GATE], true, &late_fix);
        let facts = closing(&failed_then_narrow_pass(), &tasks, root.path());
        assert!(!facts.rows && !facts.closes(), "{facts:?}");
    }

    #[test]
    fn closing_run_last_milestone_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], false, "");
        let plan = failed_then_narrow_pass();
        let facts = closing(&plan, &tasks, root.path());
        assert!(!facts.later && !facts.closes(), "{facts:?}");
        assert!(facts.accepts(), "{facts:?}");
        assert!(!gate_passed(&plan, &tasks, "A", root.path()).unwrap());
    }

    #[test]
    fn closing_run_before_only_a_dropped_milestone_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let mut tasks = tasks(&[GATE], true, "");
        tasks.items.retain(|row| row.milestone != "B");
        for spec in tasks.milestones.iter_mut().filter(|spec| spec.id == "B") {
            spec.elaboration = crate::tasks::schema::ELABORATION_DROPPED.to_string();
        }
        let facts = closing(&failed_then_narrow_pass(), &tasks, root.path());
        assert!(!facts.later && !facts.closes(), "{facts:?}");
    }

    #[test]
    fn closing_run_close_full_keeps_the_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(root.path().join(".claude")).unwrap();
        std::fs::write(root.path().join(GATES_CONFIG), "close = \"full\"\n").unwrap();
        let tasks = tasks(&[GATE], true, "");
        let plan = failed_then_narrow_pass();
        let facts = closing(&plan, &tasks, root.path());
        assert!(facts.close_full && !facts.closes(), "{facts:?}");
        assert!(!gate_passed(&plan, &tasks, "A", root.path()).unwrap());
    }

    /// Milestone A's full round 0 holding `gate` as `outcome` with failed ids a
    /// and b, then a narrow round 1 that ran `narrow` and passed.
    fn narrowed(outcome: &str, narrow: &str) -> PlanStore {
        let text = format!(
            "schema_version = 8\n\
             \n[[gate_round]]\nmilestone = \"A\"\nround = 0\nseq = 1\n\
             at = 2026-11-06T12:00:00Z\nscope = \"full\"\noutcome = \"{outcome}\"\n\
             \n[[gate_round.commands]]\ncommand = {GATE:?}\noutcome = \"{outcome}\"\n\
             failed_ids = [\"a\", \"b\"]\n\
             \n[[gate_round]]\nmilestone = \"A\"\nround = 1\nseq = 1\n\
             at = 2026-11-06T13:00:00Z\nscope = \"narrow\"\noutcome = \"pass\"\n\
             \n[[gate_round.commands]]\ncommand = {narrow:?}\noutcome = \"pass\"\n"
        );
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::plan::schema::from_toml(&doc).expect("fixture is a plan store")
    }

    #[test]
    fn closing_run_timeout_is_covered_only_by_a_whole_rerun() {
        let root = tempfile::tempdir().unwrap();
        let mut tasks = tasks(&[GATE], true, "");
        tasks
            .milestones
            .iter_mut()
            .find(|spec| spec.id == "A")
            .expect("milestone A")
            .gate_reruns
            .push(crate::tasks::schema::GateRerun {
                gate: GATE.to_string(),
                rerun: format!("{GATE} {{ids}}"),
            });
        let filled = format!("{GATE} 'a' 'b'");

        let failed = narrowed("fail", &filled);
        let facts = closing(&failed, &tasks, root.path());
        assert!(facts.coverage && facts.closes(), "{facts:?}");

        let timed_out = narrowed("timeout", &filled);
        let facts = closing(&timed_out, &tasks, root.path());
        assert!(!facts.coverage && !facts.closes(), "{facts:?}");
        assert!(!gate_passed(&timed_out, &tasks, "A", root.path()).unwrap());

        let whole = narrowed("timeout", GATE);
        let facts = closing(&whole, &tasks, root.path());
        assert!(facts.coverage && facts.closes(), "{facts:?}");
    }

    /// Milestone A's full round 0: `GATE` failed on id a, which also failed at
    /// base and a `base` acceptance waives, and `suite` recorded as `suite_outcome`.
    fn waived_base(suite: &str, suite_outcome: &str) -> PlanStore {
        let text = format!(
            "schema_version = 8\n\
             \n[[gate_round]]\nmilestone = \"A\"\nround = 0\nseq = 1\n\
             at = 2026-11-06T12:00:00Z\nscope = \"full\"\noutcome = \"fail\"\n\
             \n[[gate_round.commands]]\ncommand = {GATE:?}\noutcome = \"fail\"\n\
             failed_ids = [\"a\"]\nbase_checked = true\nbase_failed_ids = [\"a\"]\n\
             \n[[gate_round.commands]]\ncommand = {suite:?}\noutcome = \"{suite_outcome}\"\n\
             \n[[gate_accept]]\nmilestone = \"A\"\nround = 0\nat = 2026-11-06T12:10:00Z\n\
             kind = \"base\"\nwhy = \"fails at base\"\n\
             \n[[gate_accept.commands]]\ncommand = {GATE:?}\nfailed_ids = [\"a\"]\n"
        );
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::plan::schema::from_toml(&doc).expect("fixture is a plan store")
    }

    #[test]
    fn gate_passed_needs_every_command_run_beside_waived_base_failures() {
        let root = tempfile::tempdir().unwrap();
        let suite = "make test";
        let tasks = tasks(&[GATE, suite], true, "");
        assert!(gate_passed(&waived_base(suite, "pass"), &tasks, "A", root.path()).unwrap());
        assert!(!gate_passed(&waived_base(suite, "not_run"), &tasks, "A", root.path()).unwrap());
    }

    #[test]
    fn closing_run_reads_nothing_for_a_full_run() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], true, "");
        let plan = plan(&[run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")])]);
        assert_eq!(closing(&plan, &tasks, root.path()), Closing::default());
    }
}
