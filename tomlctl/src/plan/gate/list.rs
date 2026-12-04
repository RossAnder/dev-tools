//! The commands a milestone's gate list names, and the whitespace-only carry
//! that moves a previous round's passes out of it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use jiff::Timestamp;
use serde_json::{Value as JsonValue, json};
use toml::value::Datetime;

use super::record::whitespace_digest;
use crate::errors::{ErrorKind, tagged_err};
use crate::plan::emit::spec_of;
use crate::plan::schema::{CommandOutcome, GateOutcome, GateRound, GateScope, PlanStore};
use crate::tasks::schema::{RUN_BY_COVERED, RUN_BY_GATE, RUN_BY_LOOK, Store, TaskRow, normal_path};

/// The regex metacharacters `{ids_regex}` escapes, beside the backslash.
const REGEX_META: &str = "[].*^$+?(){}|";
const EXTERNAL: &str = "external";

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
}

pub(in crate::plan) fn gate_sets(tasks: &Store, milestone: &str, root: &Path) -> Result<GateSets> {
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
    Ok(GateSets {
        commands,
        held,
        skipped,
        looks,
    })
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

/// A rerun template with its placeholders filled by `ids`, or `None` when the
/// command must run whole: no ids, or an id holding `'`, which the single
/// quotes around each cannot carry. `{ids}` takes each id single-quoted and
/// space-separated, `{ids_regex}` one single-quoted alternation of the escaped
/// ids, and `{ids_each:<flag>}` each id single-quoted after its own `<flag>`.
pub(in crate::plan) fn fill_rerun(template: &str, ids: &[String]) -> Option<String> {
    if ids.is_empty() || ids.iter().any(|id| id.contains('\'')) {
        return None;
    }
    let quoted: Vec<String> = ids.iter().map(|id| format!("'{id}'")).collect();
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        if let Some(after) = tail.strip_prefix("{ids}") {
            out.push_str(&quoted.join(" "));
            rest = after;
        } else if let Some(after) = tail.strip_prefix("{ids_regex}") {
            let alternation: Vec<String> = ids.iter().map(|id| escape_regex(id)).collect();
            out.push_str(&format!("'{}'", alternation.join("|")));
            rest = after;
        } else if let Some((flag, after)) = tail
            .strip_prefix("{ids_each:")
            .and_then(|after| after.split_once('}'))
        {
            let each: Vec<String> = quoted.iter().map(|id| format!("{flag} {id}")).collect();
            out.push_str(&each.join(" "));
            rest = after;
        } else {
            out.push('{');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    Some(out)
}

/// An id's ` > ` separators turned to single spaces and every regex
/// metacharacter backslash-escaped, the same escape `ids_regex.sh` applies.
fn escape_regex(id: &str) -> String {
    let mut out = String::with_capacity(id.len());
    for c in id.replace(" > ", " ").chars() {
        if c == '\\' || REGEX_META.contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_string()).collect()
    }

    #[test]
    fn fill_rerun_fills_each_placeholder() {
        let two = ids(&["a::b", "c > d.e"]);
        assert_eq!(
            fill_rerun("cargo test {ids} --exact", &two).as_deref(),
            Some("cargo test 'a::b' 'c > d.e' --exact")
        );
        assert_eq!(
            fill_rerun("bun test -t {ids_regex}", &two).as_deref(),
            Some(r"bun test -t 'a::b|c d\.e'")
        );
        assert_eq!(
            fill_rerun("dotnet test {ids_each:--filter-method}", &two).as_deref(),
            Some("dotnet test --filter-method 'a::b' --filter-method 'c > d.e'")
        );
        assert_eq!(
            fill_rerun("x {other} {ids}", &ids(&["a"])).as_deref(),
            Some("x {other} 'a'")
        );
    }

    #[test]
    fn fill_rerun_runs_whole_without_ids_or_with_a_quote() {
        assert_eq!(fill_rerun("cargo test {ids}", &[]), None);
        assert_eq!(fill_rerun("cargo test {ids}", &ids(&["a", "it's"])), None);
    }

    #[test]
    fn escape_regex_escapes_metacharacters_and_backslashes() {
        assert_eq!(escape_regex(r"a(b)[c]*\d"), r"a\(b\)\[c\]\*\\d");
    }
}
