//! The gate verdict: what a round owes, the outcome a recorded run takes from
//! its commands, and the [`Standing`] of a milestone's gate. A command held out
//! of a full run, by the plan or by judgement, never counts against the run's
//! outcome; the standing owes it until a passing row or an `accept` settles
//! it. A proof whose covering gate passed but could not judge it is owed the
//! same way, until a passing row for its check, merged into the run that
//! holds it, replaces it. `plan run gate`, `plan next`, `plan checkpoint` and
//! the snapshot read
//! the gate through these rules; the list they judge is built in `list`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use serde_json::Value as JsonValue;

use super::list::{
    fix_rows, full_commands, gate_sets, gate_sets_with, instant, latest_run, milestone_config,
    split_carried, stands_for, whitespace_round,
};
use crate::plan::schema::{
    CommandOutcome, GateAcceptKind, GateCommand, GateOutcome, GateRound, GateScope, HELD_JUDGEMENT,
    PlanStore,
};
use crate::tasks::schema::Store;

const TIER_TASK: &str = "task";
const TIER_CHEAP: &str = "cheap";

/// Who held a command out of a milestone's full runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::plan) enum HeldBy {
    /// The plan marks the command external, so no full list names it.
    Plan,
    /// A full run was listed without it, and its row is marked `held`.
    Judgement,
}

impl HeldBy {
    pub(in crate::plan) fn as_str(self) -> &'static str {
        match self {
            HeldBy::Plan => "plan",
            HeldBy::Judgement => HELD_JUDGEMENT,
        }
    }
}

/// A command held out of a milestone's full runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::plan) struct Held {
    pub(in crate::plan) command: String,
    pub(in crate::plan) by: HeldBy,
}

/// A proof row marked `unjudged`: its covering gate passed or was flaky but
/// could not judge it, so its check is owed a run of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::plan) struct OwedProof {
    /// The accept check as the spec stores it, the row's `command`.
    pub(in crate::plan) command: String,
    /// The row's `accept:<task>:<n>`.
    pub(in crate::plan) source: String,
}

/// What a round of a milestone's gate owes. A full record of the round must
/// hold each of `commands`. Each of `held` and of `proofs` is owed by the
/// standing, never by a run's outcome.
pub(in crate::plan) struct Owed {
    pub(in crate::plan) commands: Vec<String>,
    pub(in crate::plan) held: Vec<Held>,
    /// The unjudged proofs of the milestone's latest run up to the round.
    pub(in crate::plan) proofs: Vec<OwedProof>,
}

/// The proofs `run` holds marked `unjudged`.
pub(in crate::plan) fn unjudged(run: &GateRound) -> Vec<OwedProof> {
    run.commands
        .iter()
        .filter(|command| command.unjudged)
        .map(|command| OwedProof {
            command: command.command.clone(),
            source: command.source.clone(),
        })
        .collect()
}

/// What `round` owes: the commands its gate list names after the previous
/// round's whitespace-only carry, and the commands held out of the
/// milestone's runs up to it. Rounds count from 0, so round 1 reads its carry
/// from round 0.
pub(in crate::plan) fn owed(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    round: u32,
    root: &Path,
) -> Result<Owed> {
    let sets = gate_sets(tasks, &plan.requests, milestone, root)?;
    let held = held_of(plan, &sets.held, milestone, round);
    let proofs = plan
        .gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone && gate.round <= round)
        .max_by_key(|gate| (gate.round, gate.seq))
        .map(unjudged)
        .unwrap_or_default();
    let mut commands = sets.commands;
    if round > 0
        && let Some(run) = whitespace_round(plan, tasks, milestone, round - 1, root)
    {
        commands = split_carried(commands, run).1;
    }
    Ok(Owed {
        commands: commands
            .iter()
            .filter_map(|entry| entry["command"].as_str().map(str::to_string))
            .collect(),
        held,
        proofs,
    })
}

/// The commands held out of `milestone`'s gate as of `round`: each
/// plan-marked external of `marked`, then each command a row of the latest
/// full run up to `round`, or of a later run up to it, marks held by
/// judgement.
fn held_of(plan: &PlanStore, marked: &[JsonValue], milestone: &str, round: u32) -> Vec<Held> {
    let mut held: Vec<Held> = marked
        .iter()
        .filter_map(|entry| entry["command"].as_str())
        .map(|command| Held {
            command: command.to_string(),
            by: HeldBy::Plan,
        })
        .collect();
    let mut runs: Vec<&GateRound> = plan
        .gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone && gate.round <= round)
        .collect();
    runs.sort_unstable_by_key(|gate| (gate.round, gate.seq));
    let from = runs
        .iter()
        .rposition(|gate| gate.scope == GateScope::Full)
        .unwrap_or(0);
    for ran in runs[from..].iter().flat_map(|gate| &gate.commands) {
        if ran.held == HELD_JUDGEMENT && !held.iter().any(|h| h.command == ran.command) {
            held.push(Held {
                command: ran.command.clone(),
                by: HeldBy::Judgement,
            });
        }
    }
    held
}

/// A row left `not_run` that keeps its run from passing: neither a proof,
/// whose gate's own row decides it, nor a command held by judgement, which
/// the standing owes. A `held` mark the standing does not owe is unrun.
pub(in crate::plan) fn unrun(command: &GateCommand) -> bool {
    command.outcome == CommandOutcome::NotRun
        && command.source.is_empty()
        && command.held != HELD_JUDGEMENT
}

/// Pass when every command passed, was flaky, is a proof left `not_run`,
/// whether its gate did not run or could not judge it, or was held out of
/// the run; timeout when every other command timed
/// out or was left `not_run` after one did; fail otherwise. Any other command
/// left `not_run` keeps the round from passing.
pub(in crate::plan) fn round_outcome(commands: &[GateCommand]) -> GateOutcome {
    let rest: Vec<&GateCommand> = commands
        .iter()
        .filter(|c| match c.outcome {
            CommandOutcome::Pass | CommandOutcome::Flaky => false,
            CommandOutcome::NotRun => unrun(c),
            CommandOutcome::Fail | CommandOutcome::Timeout => true,
        })
        .collect();
    if rest.is_empty() {
        GateOutcome::Pass
    } else if rest.iter().any(|c| c.outcome == CommandOutcome::Timeout)
        && rest
            .iter()
            .all(|c| matches!(c.outcome, CommandOutcome::Timeout | CommandOutcome::NotRun))
    {
        GateOutcome::Timeout
    } else {
        GateOutcome::Fail
    }
}

/// At least one command failed or timed out, and every such command carries
/// tier `task` or `cheap`; a proof's row carries no tier, so never qualifies.
pub(in crate::plan) fn pre_gate(commands: &[GateCommand]) -> bool {
    let mut failing = commands
        .iter()
        .filter(|c| matches!(c.outcome, CommandOutcome::Fail | CommandOutcome::Timeout))
        .peekable();
    failing.peek().is_some() && failing.all(|c| c.tier == TIER_TASK || c.tier == TIER_CHEAP)
}

/// Where a milestone's gate stands after a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::plan) enum Standing {
    /// The run passed, or a narrow run closed the round, and nothing held is
    /// owed.
    Passed,
    /// An `accept` of the run's round settled its failures, its unrun rows
    /// and every held command a pass had not settled.
    Accepted,
    /// Nothing failed or timed out, but these held commands or unjudged
    /// proofs are unsettled.
    Owes {
        held: Vec<Held>,
        unjudged: Vec<OwedProof>,
    },
    /// A narrow run passed but does not close the round, so a full run is owed.
    Unclosed,
    /// The run failed. `routed_base_only` when every failure is a base
    /// failure a `base` acceptance waives, so the full list runs again rather
    /// than a fix round.
    Failed { round: u32, routed_base_only: bool },
    /// The milestone has no gate run.
    NotGated,
}

impl Standing {
    /// The gate stands passed.
    pub(in crate::plan) fn stands(&self) -> bool {
        matches!(self, Standing::Passed | Standing::Accepted)
    }

    /// A gate run, not a fix round, comes next.
    pub(in crate::plan) fn owes_a_run(&self) -> bool {
        matches!(
            self,
            Standing::Owes { .. }
                | Standing::Unclosed
                | Standing::Failed {
                    routed_base_only: true,
                    ..
                }
        )
    }
}

/// The [`Standing`] of the milestone's gate, by its latest run by round then
/// `seq`.
pub(in crate::plan) fn standing(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<Standing> {
    match plan
        .gate_rounds
        .iter()
        .filter(|gate| gate.milestone == milestone)
        .max_by_key(|gate| (gate.round, gate.seq))
    {
        Some(latest) => run_standing(plan, tasks, latest, root),
        None => Ok(Standing::NotGated),
    }
}

/// The [`Standing`] the gate takes from `run`, read as its milestone's latest
/// run. A full run stands when it passed, or failed only on routed base
/// failures with nothing unrun, and a narrow run when [`Closing::closes`]
/// lets it; either then owes each held command a pass has not settled and
/// each proof the run holds unjudged. An `accept` of the run's round settles
/// each failure, each unrun row and each held command it names; only a
/// passing row settles an unjudged proof. An `accept` of a narrow run that
/// names none of its failed, timed-out or unrun rows, only held commands,
/// stands only when [`Closing::closes`] lets the run, its holds settled, and
/// leaves it [`Standing::Unclosed`] otherwise. A failed, timed-out or unrun row
/// the accept does not name, such as one a later `--rerun` merged into the
/// run, keeps the round failed unless it is a base failure a `base`
/// acceptance waives.
pub(in crate::plan) fn run_standing(
    plan: &PlanStore,
    tasks: &Store,
    run: &GateRound,
    root: &Path,
) -> Result<Standing> {
    let milestone = run.milestone.as_str();
    let sets = gate_sets(tasks, &plan.requests, milestone, root)?;
    let owing = unpassed(
        plan,
        tasks,
        held_of(plan, &sets.held, milestone, run.round),
        run,
        root,
    )?;
    let proofs = unjudged(run);
    let stands = stands_for(plan, tasks, run, root)?;
    let routed = only_routed_base(plan, milestone, run, &stands);
    let failed = Standing::Failed {
        round: run.round,
        routed_base_only: routed,
    };
    if let Some(accept) = plan.gate_accepts.iter().find(|accept| {
        accept.milestone == milestone
            && accept.round == run.round
            && accept.kind == GateAcceptKind::Accept
    }) {
        let named = |ran: &GateCommand| {
            accept.commands.iter().any(|entry| {
                entry.command == ran.command
                    || full_commands(&stands, &ran.command).contains(&entry.command.as_str())
            })
        };
        let unsettled = |ran: &&GateCommand| {
            matches!(ran.outcome, CommandOutcome::Fail | CommandOutcome::Timeout) || unrun(ran)
        };
        let unnamed = run
            .commands
            .iter()
            .filter(unsettled)
            .any(|ran| !named(ran) && !routed_base(plan, milestone, ran, &stands));
        if unnamed {
            return Ok(failed);
        }
        // An accept of a narrow run that names none of its failures settles
        // only held commands, so the closing full run stays owed as it would
        // for the same run with no accept.
        if run.scope == GateScope::Narrow && !run.commands.iter().filter(unsettled).any(named) {
            let closing = closing_run(plan, tasks, run, root)?;
            if !closing.outcome {
                return Ok(failed);
            }
            let settled = Closing {
                external: true,
                ..closing
            };
            if !settled.closes() {
                return Ok(Standing::Unclosed);
            }
        }
        let left: Vec<Held> = owing
            .into_iter()
            .filter(|held| !accept.commands.iter().any(|c| c.command == held.command))
            .collect();
        return Ok(if left.is_empty() && proofs.is_empty() {
            Standing::Accepted
        } else {
            Standing::Owes {
                held: left,
                unjudged: proofs,
            }
        });
    }
    match run.scope {
        GateScope::Full => {
            if !(run.outcome == GateOutcome::Pass || (none_unrun(run) && routed)) {
                return Ok(failed);
            }
        }
        GateScope::Narrow => {
            let closing = closing_run(plan, tasks, run, root)?;
            if !closing.outcome {
                return Ok(failed);
            }
            let settled = Closing {
                external: true,
                ..closing
            };
            if !settled.closes() {
                return Ok(Standing::Unclosed);
            }
        }
    }
    Ok(if owing.is_empty() && proofs.is_empty() {
        Standing::Passed
    } else {
        Standing::Owes {
            held: owing,
            unjudged: proofs,
        }
    })
}

/// Whether the milestone's gate stands passed, by [`standing`]. `plan run
/// gate`, `plan next` and the snapshot all read the gate through this rule.
pub(crate) fn gate_passed(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<bool> {
    Ok(standing(plan, tasks, milestone, root)?.stands())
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
    /// F left nothing `not_run` but held commands, and R ran a narrowing of
    /// each command F failed and each command F timed out whole.
    pub(crate) coverage: bool,
    /// Every command the milestone's gate list names now was among F's.
    pub(crate) commands: bool,
    /// Every row added after F is one of F's fix rows, and none came after R.
    pub(crate) rows: bool,
    /// Every held command of the milestone, plan-marked or held by judgement,
    /// passed in its latest recorded run, up to R. A full list never owes an
    /// external one, so F may lack its row.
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
        .any(|ran| ran.outcome == CommandOutcome::NotRun && ran.held.is_empty())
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
    let held = held_of(plan, &sets.held, milestone, run.round);
    closing.external = unpassed(plan, tasks, held, run, root)?.is_empty();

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

/// The commands of `held` a pass has not settled: each did not pass the last
/// time a gate run of `run`'s milestone, `run` or an earlier one, ran it whole
/// or narrowed, or was held by judgement again after it passed. A row settles
/// both its own text and each full command it stands for, since a narrow
/// run's hold keys its own text.
fn unpassed(
    plan: &PlanStore,
    tasks: &Store,
    held: Vec<Held>,
    run: &GateRound,
    root: &Path,
) -> Result<Vec<Held>> {
    if held.is_empty() {
        return Ok(held);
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
            let mut keys = full_commands(&stands, &ran.command);
            if !keys.contains(&ran.command.as_str()) {
                keys.push(ran.command.as_str());
            }
            for command in keys {
                match ran.outcome {
                    CommandOutcome::Pass | CommandOutcome::Flaky => {
                        passed.insert(command.to_string());
                    }
                    CommandOutcome::Fail | CommandOutcome::Timeout => {
                        passed.remove(command);
                    }
                    CommandOutcome::NotRun if ran.held == HELD_JUDGEMENT => {
                        passed.remove(command);
                    }
                    CommandOutcome::NotRun => {}
                }
            }
        }
    }
    Ok(held
        .into_iter()
        .filter(|held| !passed.contains(&held.command))
        .collect())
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
        && failing.all(|command| routed_base(plan, milestone, command, stands_for))
}

/// `command` is a base failure the milestone's `base` acceptances cover, by
/// the rule [`only_routed_base`] applies to each failing command.
fn routed_base(
    plan: &PlanStore,
    milestone: &str,
    command: &GateCommand,
    stands_for: &BTreeMap<String, Vec<String>>,
) -> bool {
    if !is_base_failure(command) {
        return false;
    }
    let fulls = full_commands(stands_for, &command.command);
    let waivers: Vec<&Vec<String>> = plan
        .gate_accepts
        .iter()
        .filter(|accept| accept.milestone == milestone && accept.kind == GateAcceptKind::Base)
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
}

/// `run` left no command `not_run` other than a proof or a held command, the
/// rule a recorded round's outcome applies, so a tier its failure stopped
/// keeps it from passing.
fn none_unrun(run: &GateRound) -> bool {
    !run.commands.iter().any(unrun)
}

/// The rule `plan run gate --base` records against, as `plan run gate` reads
/// it. `base_whole_failed` is written only for one of the milestone's gates.
pub(in crate::plan) fn is_base_failure(command: &GateCommand) -> bool {
    if command.outcome != CommandOutcome::Fail || !command.base_checked {
        return false;
    }
    let ids: BTreeSet<&String> = command.failed_ids.iter().collect();
    let base: BTreeSet<&String> = command.base_failed_ids.iter().collect();
    (!ids.is_empty() && ids == base) || command.base_whole_failed
}

#[cfg(test)]
mod round_outcome_tests {
    use super::*;

    fn command(outcome: CommandOutcome) -> GateCommand {
        GateCommand {
            command: "c".to_string(),
            outcome,
            exit: None,
            duration_s: 0,
            summary: String::new(),
            failed_ids: Vec::new(),
            log: String::new(),
            base_checked: false,
            base_failed_ids: Vec::new(),
            base_whole_failed: false,
            source: String::new(),
            tier: String::new(),
            base: String::new(),
            held: String::new(),
            unjudged: false,
        }
    }

    #[test]
    fn the_round_outcome_follows_its_commands() {
        use CommandOutcome::*;
        let outcome = |list: &[CommandOutcome]| {
            round_outcome(&list.iter().map(|o| command(*o)).collect::<Vec<_>>())
        };
        assert_eq!(outcome(&[Pass, Flaky]), GateOutcome::Pass);
        assert_eq!(outcome(&[Pass, Timeout]), GateOutcome::Timeout);
        assert_eq!(outcome(&[Timeout, Fail]), GateOutcome::Fail);
        assert_eq!(outcome(&[Pass, NotRun]), GateOutcome::Fail);
        assert_eq!(outcome(&[Timeout, NotRun]), GateOutcome::Timeout);
        let mut proof = command(NotRun);
        proof.source = "accept:1:0".to_string();
        assert_eq!(round_outcome(&[command(Pass), proof]), GateOutcome::Pass);
        let mut held = command(NotRun);
        held.held = HELD_JUDGEMENT.to_string();
        assert_eq!(
            round_outcome(&[command(Pass), held.clone()]),
            GateOutcome::Pass
        );
        assert_eq!(round_outcome(&[command(Fail), held]), GateOutcome::Fail);
        let mut unjudged = command(NotRun);
        unjudged.source = "accept:1:0".to_string();
        unjudged.unjudged = true;
        assert_eq!(
            round_outcome(&[command(Pass), unjudged.clone()]),
            GateOutcome::Pass
        );
        assert_eq!(round_outcome(&[command(Fail), unjudged]), GateOutcome::Fail);
    }

    #[test]
    fn a_held_mark_the_standing_does_not_owe_is_unrun() {
        let mut held = command(CommandOutcome::NotRun);
        held.held = "later".to_string();
        assert!(unrun(&held));
        assert_eq!(
            round_outcome(&[command(CommandOutcome::Pass), held]),
            GateOutcome::Fail
        );
    }
}

#[cfg(test)]
mod closing_run_tests {
    use super::*;
    use crate::gates_config::CONFIG as GATES_CONFIG;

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

    const INSTALL: &str = "make install";
    const SMOKE: &str = "make smoke";

    /// [`run`] with each of `held` appended as a `not_run` row held by
    /// judgement, its outcome taken from the rows that ran.
    fn held_run(
        round: u32,
        seq: u32,
        scope: &str,
        at: &str,
        commands: &[(&str, &str)],
        held: &[&str],
    ) -> String {
        let mut text = run(round, seq, scope, at, commands);
        for command in held {
            text.push_str(&format!(
                "\n[[gate_round.commands]]\ncommand = {command:?}\noutcome = \"not_run\"\n\
                 held = \"{HELD_JUDGEMENT}\"\n"
            ));
        }
        text
    }

    /// An `accept` of milestone A's `round` naming `commands`.
    fn accept(round: u32, commands: &[&str]) -> String {
        let mut text = format!(
            "\n[[gate_accept]]\nmilestone = \"A\"\nround = {round}\n\
             at = 2026-11-06T14:00:00Z\nkind = \"accept\"\nwhy = \"later\"\n\
             backlog = \"B-1\"\n"
        );
        for command in commands {
            text.push_str(&format!(
                "\n[[gate_accept.commands]]\ncommand = {command:?}\n"
            ));
        }
        text
    }

    /// Milestone A gated by `GATE` and the external [`INSTALL`].
    fn with_external() -> Store {
        let mut tasks = tasks(&[GATE, INSTALL], true, "");
        tasks
            .milestones
            .iter_mut()
            .find(|spec| spec.id == "A")
            .expect("milestone A")
            .external_gates
            .push(INSTALL.to_string());
        tasks
    }

    fn owes(held: &[(&str, HeldBy)]) -> Standing {
        Standing::Owes {
            held: held
                .iter()
                .map(|(command, by)| Held {
                    command: command.to_string(),
                    by: *by,
                })
                .collect(),
            unjudged: Vec::new(),
        }
    }

    #[test]
    fn a_held_row_does_not_fail_the_round() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, SMOKE], true, "");
        let full = plan(&[held_run(
            0,
            1,
            "full",
            "2026-11-06T12:00:00Z",
            &[(GATE, "pass")],
            &[SMOKE],
        )]);
        let latest = &full.gate_rounds[0];
        assert_eq!(round_outcome(&latest.commands), GateOutcome::Pass);
        assert!(none_unrun(latest));
        assert_eq!(
            standing(&full, &tasks, "A", root.path()).unwrap(),
            owes(&[(SMOKE, HeldBy::Judgement)])
        );
        assert!(!gate_passed(&full, &tasks, "A", root.path()).unwrap());

        let unmarked = plan(&[run(
            0,
            1,
            "full",
            "2026-11-06T12:00:00Z",
            &[(GATE, "pass"), (SMOKE, "not_run")],
        )]);
        assert_eq!(
            round_outcome(&unmarked.gate_rounds[0].commands),
            GateOutcome::Fail,
            "a row with no held mark is unrun, as an older store holds it"
        );
    }

    #[test]
    fn an_external_left_unrun_keeps_the_gate_from_standing() {
        let root = tempfile::tempdir().unwrap();
        let tasks = with_external();
        let full = plan(&[run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "pass")])]);
        assert_eq!(
            standing(&full, &tasks, "A", root.path()).unwrap(),
            owes(&[(INSTALL, HeldBy::Plan)])
        );
        assert!(!gate_passed(&full, &tasks, "A", root.path()).unwrap());

        let failed_since = plan(&[
            run(0, 1, "full", "2026-11-06T12:00:00Z", &[(INSTALL, "pass")]),
            run(0, 2, "full", "2026-11-06T13:00:00Z", &[(INSTALL, "fail")]),
            run(0, 3, "full", "2026-11-06T14:00:00Z", &[(GATE, "pass")]),
        ]);
        assert!(!gate_passed(&failed_since, &tasks, "A", root.path()).unwrap());
    }

    #[test]
    fn an_accept_settles_a_held_command() {
        let root = tempfile::tempdir().unwrap();
        let tasks = with_external();
        let full = held_run(
            0,
            1,
            "full",
            "2026-11-06T12:00:00Z",
            &[(GATE, "pass")],
            &[SMOKE],
        );
        let both = plan(&[full.clone(), accept(0, &[INSTALL, SMOKE])]);
        assert_eq!(
            standing(&both, &tasks, "A", root.path()).unwrap(),
            Standing::Accepted
        );
        assert!(gate_passed(&both, &tasks, "A", root.path()).unwrap());

        let one = plan(&[full, accept(0, &[INSTALL])]);
        assert_eq!(
            standing(&one, &tasks, "A", root.path()).unwrap(),
            owes(&[(SMOKE, HeldBy::Judgement)])
        );
    }

    #[test]
    fn an_accept_of_only_held_commands_keeps_the_closing_full_run_owed() {
        let root = tempfile::tempdir().unwrap();
        let held_only = plan(&[
            run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")]),
            run(1, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "pass")]),
            accept(1, &[INSTALL]),
        ]);
        let standing_with = |tasks: &Store| standing(&held_only, tasks, "A", root.path()).unwrap();

        assert_eq!(standing_with(&with_external()), Standing::Accepted);

        let mut last = tasks(&[GATE, INSTALL], false, "");
        last.milestones[0].external_gates.push(INSTALL.to_string());
        assert_eq!(standing_with(&last), Standing::Unclosed);
        assert!(!gate_passed(&held_only, &last, "A", root.path()).unwrap());

        std::fs::create_dir_all(root.path().join(".claude")).unwrap();
        std::fs::write(root.path().join(GATES_CONFIG), "close = \"full\"\n").unwrap();
        assert_eq!(standing_with(&with_external()), Standing::Unclosed);
    }

    #[test]
    fn an_accept_not_naming_a_held_command_leaves_it_owed() {
        let root = tempfile::tempdir().unwrap();
        let tasks = with_external();
        let failed = plan(&[
            held_run(
                0,
                1,
                "full",
                "2026-11-06T12:00:00Z",
                &[(GATE, "fail")],
                &[SMOKE],
            ),
            accept(0, &[GATE]),
        ]);
        assert_eq!(
            standing(&failed, &tasks, "A", root.path()).unwrap(),
            owes(&[(INSTALL, HeldBy::Plan), (SMOKE, HeldBy::Judgement)])
        );
        assert!(!gate_passed(&failed, &tasks, "A", root.path()).unwrap());
    }

    #[test]
    fn an_accept_does_not_hide_a_failure_merged_after_it() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, SMOKE], true, "");
        let at = "2026-11-06T12:00:00Z";
        let accepted = plan(&[run(0, 1, "full", at, &[(GATE, "fail")]), accept(0, &[GATE])]);
        assert_eq!(
            standing(&accepted, &tasks, "A", root.path()).unwrap(),
            Standing::Accepted
        );

        let merged = run(0, 1, "full", at, &[(GATE, "fail"), (SMOKE, "fail")]);
        let failed = Standing::Failed {
            round: 0,
            routed_base_only: false,
        };
        let hidden = plan(&[merged.clone(), accept(0, &[GATE])]);
        assert_eq!(standing(&hidden, &tasks, "A", root.path()).unwrap(), failed);
        assert!(!gate_passed(&hidden, &tasks, "A", root.path()).unwrap());

        let timed_out = plan(&[
            run(0, 1, "full", at, &[(GATE, "fail"), (SMOKE, "timeout")]),
            accept(0, &[GATE]),
        ]);
        assert_eq!(
            standing(&timed_out, &tasks, "A", root.path()).unwrap(),
            failed
        );

        let named = plan(&[merged, accept(0, &[GATE, SMOKE])]);
        assert_eq!(
            standing(&named, &tasks, "A", root.path()).unwrap(),
            Standing::Accepted
        );
    }

    #[test]
    fn a_judgement_hold_left_in_a_failed_full_run_is_owed_by_the_narrow_close() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, SMOKE], true, "");
        let narrow = run(1, 1, "narrow", "2026-11-06T13:00:00Z", &[(GATE, "pass")]);
        let full = held_run(
            0,
            1,
            "full",
            "2026-11-06T12:00:00Z",
            &[(GATE, "fail")],
            &[SMOKE],
        );
        let closed = plan(&[full.clone(), narrow.clone()]);
        let facts = closing(&closed, &tasks, root.path());
        assert!(facts.coverage && !facts.external, "{facts:?}");
        assert_eq!(
            standing(&closed, &tasks, "A", root.path()).unwrap(),
            owes(&[(SMOKE, HeldBy::Judgement)])
        );

        let merged = narrow.replace(
            "outcome = \"pass\"\n\n[[gate_round.commands]]",
            &format!(
                "outcome = \"pass\"\n\n[[gate_round.commands]]\ncommand = {SMOKE:?}\n\
                 outcome = \"pass\"\n\n[[gate_round.commands]]"
            ),
        );
        let settled = plan(&[full, merged]);
        assert_eq!(
            standing(&settled, &tasks, "A", root.path()).unwrap(),
            Standing::Passed
        );
    }

    #[test]
    fn a_failed_or_unclosed_run_names_what_comes_next() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], false, "");
        let failed = plan(&[run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")])]);
        let standing_of = |plan: &PlanStore| standing(plan, &tasks, "A", root.path()).unwrap();
        assert_eq!(
            standing_of(&failed),
            Standing::Failed {
                round: 0,
                routed_base_only: false
            }
        );
        assert!(!standing_of(&failed).owes_a_run());
        assert_eq!(standing_of(&failed_then_narrow_pass()), Standing::Unclosed);
        assert!(standing_of(&failed_then_narrow_pass()).owes_a_run());
        assert_eq!(standing_of(&plan(&[])), Standing::NotGated);
    }

    /// Milestone A gated by `GATE`, whose failing ids rerun as `make check {ids}`.
    fn with_rerun() -> Store {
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
        tasks
    }

    /// Milestone A's full round 0 failing `GATE` on id a, as TOML.
    fn full_failing_on_a() -> String {
        format!(
            "\n[[gate_round]]\nmilestone = \"A\"\nround = 0\nseq = 1\n\
             at = 2026-11-06T12:00:00Z\nscope = \"full\"\noutcome = \"fail\"\n\
             \n[[gate_round.commands]]\ncommand = {GATE:?}\noutcome = \"fail\"\n\
             failed_ids = [\"a\"]\n"
        )
    }

    #[test]
    fn an_accept_settles_a_narrowed_row_named_by_its_full_command_and_a_waived_base_failure() {
        let root = tempfile::tempdir().unwrap();
        let narrowed = format!("{GATE} 'a'");
        let by_full = plan(&[
            full_failing_on_a(),
            run(
                1,
                1,
                "narrow",
                "2026-11-06T13:00:00Z",
                &[(narrowed.as_str(), "fail")],
            ),
            accept(1, &[GATE]),
        ]);
        assert_eq!(
            standing(&by_full, &with_rerun(), "A", root.path()).unwrap(),
            Standing::Accepted
        );

        let tasks = tasks(&[GATE, SMOKE], true, "");
        let base_failure = format!(
            "\n[[gate_round]]\nmilestone = \"A\"\nround = 0\nseq = 1\n\
             at = 2026-11-06T12:00:00Z\nscope = \"full\"\noutcome = \"fail\"\n\
             \n[[gate_round.commands]]\ncommand = {GATE:?}\noutcome = \"fail\"\n\
             \n[[gate_round.commands]]\ncommand = {SMOKE:?}\noutcome = \"fail\"\n\
             failed_ids = [\"a\"]\nbase_checked = true\nbase_failed_ids = [\"a\"]\n"
        );
        let waiver = format!(
            "\n[[gate_accept]]\nmilestone = \"A\"\nround = 0\nat = 2026-11-06T12:10:00Z\n\
             kind = \"base\"\nwhy = \"fails at base\"\nbacklog = \"B-2\"\n\
             \n[[gate_accept.commands]]\ncommand = {SMOKE:?}\nfailed_ids = [\"a\"]\n"
        );
        let waived = plan(&[base_failure.clone(), accept(0, &[GATE]), waiver]);
        assert_eq!(
            standing(&waived, &tasks, "A", root.path()).unwrap(),
            Standing::Accepted
        );
        let unwaived = plan(&[base_failure, accept(0, &[GATE])]);
        assert_eq!(
            standing(&unwaived, &tasks, "A", root.path()).unwrap(),
            Standing::Failed {
                round: 0,
                routed_base_only: false
            }
        );
    }

    #[test]
    fn an_accept_must_name_each_row_a_failed_tier_left_unrun() {
        let root = tempfile::tempdir().unwrap();
        let suite = "make test";
        let tasks = tasks(&[GATE, suite], true, "");
        let stopped = run(
            0,
            1,
            "full",
            "2026-11-06T12:00:00Z",
            &[(GATE, "fail"), (suite, "not_run")],
        );
        let unnamed = plan(&[stopped.clone(), accept(0, &[GATE])]);
        assert_eq!(
            standing(&unnamed, &tasks, "A", root.path()).unwrap(),
            Standing::Failed {
                round: 0,
                routed_base_only: false
            }
        );
        let named = plan(&[stopped, accept(0, &[GATE, suite])]);
        assert_eq!(
            standing(&named, &tasks, "A", root.path()).unwrap(),
            Standing::Accepted
        );
    }

    #[test]
    fn a_narrow_hold_is_settled_by_a_later_pass_of_its_own_text() {
        let root = tempfile::tempdir().unwrap();
        let narrowed = format!("{GATE} 'a'");
        let settled = plan(&[
            full_failing_on_a(),
            held_run(
                1,
                1,
                "narrow",
                "2026-11-06T13:00:00Z",
                &[],
                &[narrowed.as_str()],
            ),
            run(
                1,
                2,
                "narrow",
                "2026-11-06T13:10:00Z",
                &[(narrowed.as_str(), "pass")],
            ),
        ]);
        assert_eq!(
            standing(&settled, &with_rerun(), "A", root.path()).unwrap(),
            Standing::Passed
        );
    }

    #[test]
    fn a_hold_recorded_again_is_owed_though_an_earlier_run_passed_it() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE, SMOKE], true, "");
        let passed = run(
            0,
            1,
            "full",
            "2026-11-06T12:00:00Z",
            &[(GATE, "pass"), (SMOKE, "pass")],
        );
        assert_eq!(
            standing(
                &plan(std::slice::from_ref(&passed)),
                &tasks,
                "A",
                root.path()
            )
            .unwrap(),
            Standing::Passed
        );
        let regated = plan(&[
            passed,
            held_run(
                0,
                2,
                "full",
                "2026-11-06T14:00:00Z",
                &[(GATE, "pass")],
                &[SMOKE],
            ),
        ]);
        assert_eq!(
            standing(&regated, &tasks, "A", root.path()).unwrap(),
            owes(&[(SMOKE, HeldBy::Judgement)])
        );
    }

    #[test]
    fn closing_run_reads_nothing_for_a_full_run() {
        let root = tempfile::tempdir().unwrap();
        let tasks = tasks(&[GATE], true, "");
        let plan = plan(&[run(0, 1, "full", "2026-11-06T12:00:00Z", &[(GATE, "fail")])]);
        assert_eq!(closing(&plan, &tasks, root.path()), Closing::default());
    }
}
