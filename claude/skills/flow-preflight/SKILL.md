---
name: flow-preflight
description: "The one pre-flight of the flow engines — the checks that a session and its installed `tomlctl` can run an engine, and one table row per engine naming the checks it runs and the capabilities it requires. Loaded by a flow carrier before its engine, and before its first `tomlctl` call; not for direct use."
---

# Flow pre-flight

Whoever sent you here named an engine. Find its row under **Rows**, run the checks the row lists, in the order below, and go back to the caller once they all pass.

**A failed check stops the command.** Print what the check says to print, launch and write nothing, and do not go on to the next check or to the engine. No failure is worked around: the user fixes it and runs the command again.

## Checks

### 1. The `tomlctl` skill

Invoke the `tomlctl` skill, before the first `tomlctl` call. It holds how every flow store is read and written.

### 2. The `dialogue` skill

Invoke the `dialogue` skill, before the first question or report to the user. It is the rule for every question the command asks and every report it gives, a question relayed from a worker included. Where an engine's text differs on how to ask or report, the skill wins.

### 3. The installed binary

Run this with the row's own names in place of `<names>`, copied whole from its last cell:

```bash
tomlctl capabilities --require <names>
```

When the row's **Names of** cell names another row, run the command with that row's names first, then a second time with the row's own. A row whose last cell is `—` has none of its own, so the first call is the only one. Take only the names from the other row; the checks to run stay your row's.

Exit 0 passes. Exit 1 names each missing capability, and exit 2 is a binary too old to know `--require`. Either means the installed binary is stale and predates verbs the engine runs: print the error, tell the user to run `cargo xtask install tomlctl` in the dev-tools checkout, and stop.

### 4. `AskUserQuestion`

When the tool is unavailable, say that the command runs attended only, since the engine puts its questions to the user from this conversation, and stop.

### 5. `Workflow`

When the tool is absent, say that the engine's agents run only through saved Workflows, with no Agent-tool fallback, and stop.

### 6. The agent types

Read the agent types this session lists as available. When `plan-worker-lite` or `plan-worker-deep` is missing, name each missing type, tell the user to run `scripts/link-claude.sh` from the dev-tools checkout and start a new session, and stop before anything is scheduled or launched. Agent types load at session start, and a Workflow launched without them fails every task it starts.

The agents that judge a screen are checked later, and only for a milestone that needs them: once the engine has picked it and before its Launch step. A milestone with surfaces needs `ui-critic`, `verification` and the `ui-critique` skill; one with capture states or controls needs `ui-inspector` and `verification`. The absence of any stops the run there with the same message.

The planner checks `direction-builder`, `ui-critic` and `verification`, all of which the `ui-directions` Workflow starts, before it makes a tree for a surface's directions. The absence of any stops it there with the same message. The `plan` row does not list this check, since most plans draw none.

### 7. The commit hooks

Read the repository root's `CLAUDE.md`, or its `AGENTS.md` when the root has no `CLAUDE.md`. When that file tells a clone to set `core.hooksPath`, run:

```bash
git config core.hooksPath
```

When it prints nothing, name the setup command from that file and stop: every commit the engine makes would otherwise skip the hook. The user sets it, never this command.

## Rows

**Checks** lists the numbers above. **Names of** is the row whose capability names check 3 requires first, and the last cell holds the row's own. A capability an engine comes to need is added here, to the one row that needs it, and nowhere else.

| Engine | Checks | Names of | Own capability names |
|---|---|---|---|
| `plan` | 1, 2, 3, 4, 5 | — | `plan,review_apply,milestone_schedule,decision_class,ui_look,baseline_gates,handover_blocks,drift_affected_decisions,review_plan_digest,plan_decide_new,capabilities_require,plan_records_new,gate_metadata,review_apply_digest_refresh,gates_config,plan_gate_proofs,flow_tracking,milestone_before,audit_ref,transient_scope,dotnet_proofs,wrapper_runners,backlog_rows,backlog_directions,backlog_touching,milestone_serves,milestone_drop,ui_describe,handover_review_edits,owners,plan_spec_no_precedent,design_home,plan_surfaces,plan_critique,plan_page,capture_check,precedent_use,owner_symbol,checkpoint_direction,checkpoint_work_left,recheck_milestone,brief_request,directions_run,critique_not_blind` |
| `implement` | 1, 2, 3, 4, 5, 6, 7 | — | `gate_metadata,gate_narrow,gate_reap,gate_base,plan_request_writes,report_tracked_stores,plan_emit_commit_notes,plan_next,plan,task_status_parked,tasks_ready_milestone,premise_probes_scoped,premise_probe_record,plan_drift_uncommitted,plan_view_writes_build,tasks_finding_links,review_schedule,review_reconcile,review_anchor,review_reproduce,review_stats_apply,review_blocked_on,review_settle,review_triage_answer,plan_emit,accept_run_by,gate_probes,agents_audit,plan_emit_lane_check,plan_emit_commit_paths,effect_mark,plan_run_gate_blocks,plan_run_visual,milestone_schedule,plan_run_records,ui_look,inputs_plan_ledger,plan_request,gate_base_rerun,gate_accept,gate_list_after_round,worker_build_check,launch_args_builds,handover_blocks,drift_affected_decisions,run_note_sources,plan_decide_new,capabilities_require,lane_check_preflight,gate_blocks_strict,run_report_include,handover_reopen,path_folder_entries,gates_config,gate_runner,gate_run_list,gate_base_overlay,plan_gate_proofs,plan_task_check,plan_view_latest_holder,plan_request_declared_configs,gate_extract,flow_tracking,commit_paths_stage,audit_ref,drift_stale_stamps,milestone_before,gate_resume,gate_progress,transient_scope,rerun_budget,dotnet_proofs,wrapper_runners,narrow_owned,closing_run,task_expected_s,plan_progress,plan_drain,report_kept_transcripts,backlog_rows,backlog_seen,backlog_directions,backlog_touching,milestone_serves,milestone_drop,review_unreviewed,plan_checkpoint,gate_standing,relative_transcripts,audit_read_paths,agents_guard,owners,launch_conflicts,plan_next_duplicates,tasks_owner_notes,capture_check,plan_surfaces,plan_critique,plan_run_look,other_version,plan_page,plan_duplicates,run_note_reuse,plan_view_usable,plan_next_beside,owner_symbol,run_note_owns,plan_view_planned,request_accept_check,minted_precedent,duplicates_own,milestone_size,checkpoint_direction,checkpoint_work_left,premises_standing,reproduce_defects_only,directions_run,critique_not_blind` |
| `apply` | 1, 2, 3, 4, 5, 6, 7 | `implement` | `review,reproduce_status_milestone,review_fix_files,review_schedule_tasks,review_schedule_constraint,review_apply_picks,brief_request` |
| `review` | 1, 2, 3 | — | `review_add,review_survey,review_catalogue,review_run_head,review_run_show,review_ruled_out,review_same_as_link,review_blocked_on,review_settle,review_triage_answer,review_schedule,review_reconcile,review_anchor,review_reproduce,review_stats_apply,review_digest_with,review_propose_kinds,review_plan_ceiling,review_escalations,tasks_show_ref,review_same_as_advisory,capabilities_require,review_converted_from,review_apply_picks,review_flow_bounds,review_unreviewed,backlog_check_batch,finding_owner,review_flow_at,review_flow_base,survey_test_lines,plan_duplicates` |
| `optimise` | 1, 2, 3 | `review` | — |
| `review-plan` | 1, 2, 3 | `review` | `review_apply,review_addressed,review_apply_digest_refresh,handover_review_edits` |
| `backlog` | 1, 2, 3 | — | `backlog_rows,backlog_seen,backlog_directions,backlog_touching` |
| `backlog-clear` | 3 | — | `backlog_rows` |
| `design` | 1, 2, 3, 4 | — | `design_home,capture_check` |

A row without check 4 or 5 does not need that tool: the review engine falls back to Agent waves when `Workflow` is absent, `/backlog` puts its choices in plain chat when `AskUserQuestion` is, and `backlog-clear` runs unattended. In a harness with no skill tool, read a named skill at `claude/skills/<name>/SKILL.md` in the dev-tools checkout instead of invoking it.
