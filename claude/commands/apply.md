---
description: Apply the findings a review's triage selected — scheduled as fix tasks into the reviewed flow, or into a new flow for a flow-less review, then run, gated and committed by the execution engine
argument-hint: '<slug> | --scope <scope> [<finding ids> | --all]'
---

# /apply — apply triaged review findings

> Thin carrier. The `apply-engine` skill owns every step from reading the arguments to the close summary; this file checks the session can run it, binds the arguments, and hands over.

A review store is `.claude/flows/<slug>/review.toml` for a review bound to a flow, or `.claude/review/<scope>.toml` for a flow-less one; `/review` and `/optimise` write it, and their triage names this command with the findings the user picked. The selected defect and cleanup findings become fix tasks in a flow, which `/implement`'s engine runs; a finding blocked on evidence first gets a settle task, whose proposal the engine judges before the fix milestone.
> **Effort**: Best at `xhigh` or `max` — the gate resolution and the execution engine's premise verdicts, drain replan and fix rounds are judgement steps. At a lower level, say so once and continue; never stop or ask for it.

## Bindings

| Binding | Value |
|---|---|
| `<slug>` | The flow whose `review.toml` holds the findings. Excludes `--scope` |
| `--scope <scope>` | The flow-less store `.claude/review/<scope>.toml`. Excludes `<slug>` |
| `<finding ids>` | The findings triage selected, comma- or space-separated. Excludes `--all` |
| `--all` | Every finding the schedule rule takes from the store. Excludes `<finding ids>` |
| Neither ids nor `--all` | The apply picks the user made at the newest finished code- or perf-family run's triage, recorded on that run. The skill names them before it schedules, and stops as it does today, saying triage names the selection, when that run recorded none |
| Anything else | Not an argument; the skill says so and stops |

The selection is triage's decision: this command asks nothing to widen, narrow or confirm it.

## Pre-flight

Run these in order, before anything else. Each failure stops the command with the message given.

1. **The `tomlctl` skill.** Invoke the `tomlctl` skill, before the first `tomlctl` call below.
2. **The `dialogue` skill.** Invoke the `dialogue` skill, before the first question or report to the user. It is the rule for every question this command and the execution engine ask and every report they give; where an engine's text differs on how to ask or report, the skill wins.
3. **The apply and engine surface.** Run `tomlctl capabilities --require plan,review,tasks_finding_links,review_schedule,review_reconcile,review_anchor,review_reproduce,review_stats_apply,review_blocked_on,review_settle,review_triage_answer,task_status_parked,tasks_ready_milestone,premise_probes_scoped,premise_probe_record,plan_drift_uncommitted,plan_view_writes_build,plan_emit,accept_run_by,reproduce_status_milestone,review_fix_files,review_schedule_tasks,plan_run_records,capabilities_require,review_schedule_constraint,review_apply_picks,gate_metadata,gate_narrow,gate_reap,gate_base,plan_request_writes,report_tracked_stores,plan_emit_commit_notes,plan_next,gate_probes,agents_audit,plan_emit_lane_check,plan_emit_commit_paths,effect_mark,plan_run_gate_blocks,plan_run_visual,milestone_schedule,ui_look,inputs_plan_ledger,plan_request,gate_base_rerun,gate_accept,gate_list_after_round,worker_build_check,launch_args_builds,handover_blocks,drift_affected_decisions,run_note_sources,plan_decide_new,lane_check_preflight,gate_blocks_strict,run_report_include,handover_reopen,path_folder_entries,gates_config,gate_runner,gate_run_list,gate_base_overlay,plan_gate_proofs,plan_task_check,plan_view_latest_holder,plan_request_declared_configs,gate_extract,flow_tracking,commit_paths_stage,audit_ref,drift_stale_stamps,milestone_before,gate_resume,gate_progress,transient_scope,rerun_budget,dotnet_proofs,wrapper_runners,narrow_owned,closing_run,task_expected_s,plan_progress,plan_drain,report_kept_transcripts,backlog_rows,backlog_seen,backlog_directions,backlog_touching,milestone_serves,milestone_drop,review_unreviewed,plan_checkpoint,gate_standing,relative_transcripts,audit_read_paths,agents_guard`. Exit 1 or 2 (an older binary rejects `--require` with a clap exit 2) means a stale binary: print the error, name `cargo xtask install tomlctl` and stop when any name is missing: the installed binary predates the verbs this command and the execution engine run: stop, name the missing entries and name `cargo xtask install tomlctl`, so no fix milestone runs against a binary that cannot read the last triage's picks or record a run's attempts, gate rounds and report. The list holds everything `/implement` requires, since this command hands its milestones to that engine.
4. **`AskUserQuestion`.** When the tool is unavailable, stop: the execution engine runs attended only, and its parked re-ask and a gate the user must settle are asked from this conversation.
5. **`Workflow`.** When the tool is absent, stop: the engine's workers run only through the saved `implement-milestone` Workflow, with no Agent-tool fallback.
6. **The worker agent types.** Read the agent types this session lists as available. When `plan-worker-lite` or `plan-worker-deep` is missing, stop before anything is scheduled, name each missing type, and tell the user to run `scripts/link-claude.sh` from the dev-tools checkout and start a new session: the fix milestones launch the same workers as `/implement`. `ui-inspector` and `verification` are checked the same way once the engine has picked a UI milestone, one with capture states or controls, and the absence of either stops the run there with the same message.

## Run

1. Invoke the `apply-engine` skill and follow it from its Arguments section, with `$ARGUMENTS` and the bindings above. It resolves the flow the findings go to, schedules them and invokes the execution engine.
2. At each commit, the skill's own and the execution engine's, invoke the `commit-conventions` skill to draft the message, staging each path by name.
3. At the execution engine's tangential-discoveries step, invoke the `backlog-capture` skill before the first `tomlctl backlog add`, and run its check-then-add gate on every candidate.
