---
description: Author a plan in an attended session — a brief, investigator notes, a structure challenge, decisions, contracts and task rows written through `tomlctl plan`, proved by store checks, probes and cold readers, then approved and committed
argument-hint: '[<slug>] [--from <id>[,<id>...]] [--depth quick|standard|deep] [--milestones few|default] [--no-review] [--review] [--elaborate <id>] [--add-milestone] [the work to plan]'
---

# /plan — author a plan

> Thin carrier. The `plan-engine` skill owns every step from reading the arguments to the approved commit; this file checks the session can run it, binds the flags, and hands over.

A plan has no plan document: it lives in `docs/flows/<slug>/` and in `.claude/flows/<slug>/`, written through `tomlctl plan` verbs.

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

Before anything else, invoke the `flow-preflight` skill and run its `plan` row. Any failure it reports stops the command.

Launch failures surface later, at the step that launches, and are handled by the engine's fan-out rule and its open-run rule.

## Run

1. Invoke the `plan-engine` skill and follow it from its Arguments section, with `$ARGUMENTS` and the bindings above. Its Re-entry section decides which plan to work on, `tomlctl flow doctor --slug <slug>` included.
2. At the engine's Approve step, invoke the `commit-conventions` skill to draft both commits, staging each path by name.
