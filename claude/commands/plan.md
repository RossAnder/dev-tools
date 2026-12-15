---
description: Author a plan in an attended session — a brief, investigator notes, a structure challenge, decisions, contracts and task rows written through `tomlctl plan`, proved by store checks, probes and cold readers, then approved and committed
argument-hint: '[<slug>] [--from <id>[,<id>...]] [--depth quick|standard|deep] [--milestones few|default] [--no-review] [--review] [--elaborate <id>] [--add-milestone] [the work to plan]'
---

# /plan — author a plan

> Thin carrier. The `plan-engine` skill owns every step from reading the arguments to the approved commit; this file checks the session can run it, binds the flags, and hands over.

A plan has no plan document: it lives in `docs/flows/<slug>/` and in `.claude/flows/<slug>/`, written through `tomlctl plan` verbs.

> **Effort**: Best at `xhigh` or `max` — surfacing, design and the gate are judgement steps. At a lower level, say so once and continue; never stop or ask for it.

## Bindings

| Binding | Value |
|---|---|
| `<slug>` | Resumes that plan; which plan to work on is the engine's Re-entry section |
| `--from <id>[,<id>...]` | Backlog ids seeding a new plan's brief |
| `--depth quick\|standard\|deep` | Default `standard`; what each value runs is the engine's Depth section |
| `--milestones few\|default` | Default `default`; how each value cuts the plan is the engine's Arguments section |
| `--no-review` | A bare flag recording the fixed review skip reason `the user passed --no-review`; text after it is part of the discussion, not a reason |
| `--review` | A bare flag forcing the Review step to run, overriding a low-risk judgement, as the engine's Arguments section says |
| `--elaborate <id>` | Elaborates that deferred milestone of an approved plan; the engine's Arguments section |
| `--add-milestone` | A bare flag that adds a follow-up milestone to an approved or running plan, or to a plan with every task done whose flow is not closed, and elaborates it; the engine asks for its goal; the engine's Arguments section |
| Anything else | The discussion being planned |

This carrier builds no flow envelope: a bare `flow resolve` returns no draft flow, so the envelope would name an unrelated flow, and `tomlctl plan stage` with `tomlctl flow doctor --slug <slug>` answer everything the engine needs.

## Pre-flight

Run these in order, before anything else. Each failure stops the command with the message given.

1. **The `tomlctl` skill.** Invoke the `tomlctl` skill, before the first `tomlctl` call below.
2. **The `dialogue` skill.** Invoke the `dialogue` skill, before the first question or report to the user. It is the rule for every question the engine asks and every report it gives; where the engine's text differs on how to ask or report, the skill wins.
3. **The `plan` group and `review apply`.** Run `tomlctl capabilities --require plan,review_apply,milestone_schedule,decision_class,ui_look,baseline_gates,handover_blocks,drift_affected_decisions,review_plan_digest,plan_decide_new,capabilities_require,plan_records_new,gate_metadata,review_apply_digest_refresh,gates_config,plan_gate_proofs,flow_tracking,milestone_before,audit_ref,transient_scope,dotnet_proofs,wrapper_runners,backlog_rows,backlog_directions,backlog_touching,milestone_serves,milestone_drop`. Exit 1 or 2 (an older binary rejects `--require` with a clap exit 2) means a stale binary: print the error, name `cargo xtask install tomlctl` and stop when any name is missing: the installed binary predates the verbs the plan and its Review step run: stop and name `cargo xtask install tomlctl`, so no Workflow launches against a binary that cannot apply its findings.
4. **`AskUserQuestion`.** When the tool is unavailable, stop: this command runs attended only, and every question to the user comes from this conversation.
5. **`Workflow`.** When the tool is absent, stop: Investigate and the cold read are saved Workflows with no Agent-tool fallback.

Launch failures surface later, at the step that launches, and are handled by the engine's fan-out rule and its open-run rule.

## Run

1. Invoke the `plan-engine` skill and follow it from its Arguments section, with `$ARGUMENTS` and the bindings above. Its Re-entry section decides which plan to work on, `tomlctl flow doctor --slug <slug>` included.
2. At the engine's Approve step, invoke the `commit-conventions` skill to draft both commits, staging each path by name.
