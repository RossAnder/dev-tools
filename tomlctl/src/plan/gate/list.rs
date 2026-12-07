//! The commands a milestone's gate list names, and the whitespace-only carry
//! that moves a previous round's passes out of it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::Result;
use jiff::Timestamp;
use serde_json::{Value as JsonValue, json};
use toml::value::Datetime;

use super::record::whitespace_digest;
use super::run_dir::{RunEntry, TIER_CLEANUP};
use crate::errors::{ErrorKind, tagged_err};
use crate::gate::runner::{default_rerun, fill_rerun, narrows, recognise};
use crate::gates_config::{self, CONFIG as GATES_CONFIG, GatesConfig, Tier};
use crate::plan::emit::spec_of;
use crate::plan::schema::{CommandOutcome, GateOutcome, GateRound, GateScope, PlanStore};
use crate::plan::schema_request::{Request, Ruling};
use crate::plan::task_check::{self, files_digest};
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
const RUNS_DIR: &str = ".implement-v2-runs";
const TASK_RESULT: &str = "result.json";
/// The task-check outcomes that need no rerun while the row's files are as
/// the check left them.
const TASK_PASSED: [&str; 3] = ["pass", "fixed", "flaky"];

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
        .filter(|row| row.checkpoint == milestone)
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
    let mut commands = gate_sets(tasks, milestone, root)?.commands;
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
        .filter(|row| row.checkpoint == milestone)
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
/// reads with no request granting it.
pub(in crate::plan) fn gate_sets(tasks: &Store, milestone: &str, root: &Path) -> Result<GateSets> {
    let config = milestone_config(tasks, &[], milestone, root)?;
    gate_sets_with(tasks, milestone, root, &config)
}

/// The proof of a gate-owned or covered accept check: the pattern its
/// selection means over the results of one of `suites`, trying the gate a
/// covered check names first. None for a check the runner module cannot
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
        narrows(check, gate, config).map(|pattern| {
            json!({
                "task": task,
                "accept": index,
                "gate": gate,
                "pattern": pattern.to_string(),
            })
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
    for row in tasks.items.iter().filter(|row| row.checkpoint == milestone) {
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
        .filter(|row| row.checkpoint == milestone)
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
                        let entry = json!({
                            "command": accept.check,
                            "source": format!("accept:{}:{index}", row.id),
                        });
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
        .filter(|row| row.checkpoint == milestone)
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
/// `result.json` under the flow's run directory does not hold as passed over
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
        .filter(|row| row.checkpoint == milestone)
        .collect();
    members.sort_unstable_by_key(|row| row.id);
    let mut pending: Vec<JsonValue> = Vec::new();
    for row in members {
        let checks = task_check::build(tasks, row, sets, config, root);
        if checks.is_empty() {
            continue;
        }
        let ran: Vec<JsonValue> = task_result(root, slug, row.id)
            .filter(|result| {
                result["digest"].as_str() == Some(files_digest(root, &row.files).as_str())
            })
            .and_then(|mut result| match result["checks"].take() {
                JsonValue::Array(ran) => Some(ran),
                _ => None,
            })
            .unwrap_or_default();
        for (index, check) in checks.iter().enumerate() {
            let entry = &check.entry;
            let passed = ran.iter().any(|ran| {
                ran["kind"].as_str() == Some(check.kind)
                    && ran["command"].as_str() == Some(entry.command.as_str())
                    && ran["outcome"]
                        .as_str()
                        .is_some_and(|outcome| TASK_PASSED.contains(&outcome))
            });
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
            pending.push(out);
        }
    }
    pending.append(&mut sets.commands);
    sets.commands = pending;
}

/// The `result.json` `plan task-check` left for `task`, or none when it is
/// absent or does not parse, which leaves every check of the row pending.
fn task_result(root: &Path, slug: &str, task: u32) -> Option<JsonValue> {
    let path = root
        .join(RUNS_DIR)
        .join(slug)
        .join("checks")
        .join(format!("task-{task}"))
        .join(TASK_RESULT);
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<JsonValue>(&text)
        .ok()
        .filter(JsonValue::is_object)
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

/// Whether the milestone's gate stands passed: its latest run, by round then
/// `seq`, is a full run that passed. A passing narrow run never passes it.
pub(in crate::plan) fn gate_passed(plan: &PlanStore, milestone: &str) -> bool {
    plan.gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone)
        .max_by_key(|gate| (gate.round, gate.seq))
        .is_some_and(|gate| gate.scope == GateScope::Full && gate.outcome == GateOutcome::Pass)
}

/// The list a fix round gates after round `round` failed: each command whose
/// latest run of that round failed or timed out, as its stored rerun filled
/// with that run's failed ids or else whole, then the gate-owned accept checks
/// of the round's fix rows. Each entry's `narrows` names the full command it
/// stands for, which is how a later narrow round maps a narrowed command back.
pub(in crate::plan) fn narrow_list(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
) -> Result<Vec<JsonValue>> {
    let run = latest_run(plan, milestone, round).ok_or_else(|| {
        refuse(format!(
            "`--narrow {round}` needs a recorded gate run of milestone {milestone} round \
             {round}, and there is none"
        ))
    })?;
    let full = gate_sets(tasks, milestone, root)?;
    let stands_for = stands_for(plan, tasks, run, root)?;
    let mut list: Vec<JsonValue> = Vec::new();
    let mut narrowed: BTreeSet<String> = BTreeSet::new();
    for ran in run
        .commands
        .iter()
        .filter(|c| matches!(c.outcome, CommandOutcome::Fail | CommandOutcome::Timeout))
    {
        let command = stands_for
            .get(&ran.command)
            .cloned()
            .unwrap_or_else(|| ran.command.clone());
        if !narrowed.insert(command.clone()) {
            continue;
        }
        let known = full
            .commands
            .iter()
            .chain(&full.held)
            .find(|entry| entry["command"].as_str() == Some(command.as_str()));
        let rerun = known.and_then(|entry| entry["rerun"].as_str());
        let source = known.map_or_else(
            || JsonValue::String(format!("round:{round}")),
            |entry| entry["source"].clone(),
        );
        let mut entry = json!({
            "command": rerun
                .and_then(|template| fill_rerun(template, &ran.failed_ids))
                .unwrap_or_else(|| command.clone()),
            "source": source,
            "narrows": command,
        });
        if let Some(known) = known {
            for key in ["rerun", "locks"] {
                if let Some(value) = known.get(key) {
                    entry[key] = value.clone();
                }
            }
        }
        list.push(entry);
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
                entry["command"].as_str() == Some(check) || entry["narrows"].as_str() == Some(check)
            });
            if !listed {
                list.push(json!({
                    "command": check,
                    "source": format!("accept:{}:{index}", row.id),
                    "narrows": check,
                }));
            }
        }
    }
    Ok(list)
}

/// A narrow-list entry as a run-directory entry, taking the tier, budget,
/// build lock and runner of the full command it `narrows` when `known` lists
/// it, and otherwise the runner module's tier for its own command.
pub(in crate::plan) fn narrow_run_entry(
    entry: &JsonValue,
    known: &[JsonValue],
    config: &GatesConfig,
) -> RunEntry {
    let mut run = RunEntry::from_list(entry);
    let narrows = entry["narrows"].as_str().unwrap_or(run.command.as_str());
    match known
        .iter()
        .find(|full| full["command"].as_str() == Some(narrows))
    {
        Some(full) => {
            let facts = RunEntry::from_list(full);
            run.tier = facts.tier;
            run.timeout_s = facts.timeout_s;
            run.build_lock = facts.build_lock;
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
/// other is its narrow-list entry, with no tier, so every one runs. The
/// milestone's `base_cleanup`, when set, follows as a last `cleanup` entry.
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
    let full = gate_sets(tasks, milestone, root)?;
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
        let command = full_command(&stands_for, &ran.command);
        let entry = narrow
            .iter()
            .find(|entry| entry["narrows"].as_str() == Some(command));
        let source = entry.and_then(|entry| entry["source"].as_str());
        let skip = ran.base == BASE_SKIP
            || held.contains(command)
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

/// The full command each command of `run` stands for, keyed by the text the
/// run holds: for a narrow run of round `r`, the `narrows` of each entry of
/// round `r - 1`'s narrow list. Empty for a full run, and for a narrow run
/// with no earlier round recorded; a command it does not key stands for itself.
pub(in crate::plan) fn stands_for(
    plan: &PlanStore,
    tasks: &Store,
    run: &GateRound,
    root: &Path,
) -> Result<BTreeMap<String, String>> {
    if run.scope != GateScope::Narrow || run.round == 0 {
        return Ok(BTreeMap::new());
    }
    let before = run.round - 1;
    if latest_run(plan, &run.milestone, before).is_none() {
        return Ok(BTreeMap::new());
    }
    Ok(narrow_list(plan, tasks, &run.milestone, before, root)?
        .iter()
        .filter_map(|entry| {
            Some((
                entry["command"].as_str()?.to_string(),
                entry["narrows"].as_str()?.to_string(),
            ))
        })
        .collect())
}

/// The full command `command` of a run stands for, by that run's [`stands_for`].
pub(in crate::plan) fn full_command<'a>(
    stands_for: &'a BTreeMap<String, String>,
    command: &'a str,
) -> &'a str {
    stands_for.get(command).map_or(command, String::as_str)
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
        .filter(|row| row.checkpoint == milestone && refs.contains(row.r#ref.as_str()))
        .collect();
    rows.sort_unstable_by_key(|row| row.id);
    rows
}

fn instant(at: &Datetime) -> Option<Timestamp> {
    at.to_string().parse().ok()
}
