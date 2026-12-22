---
description: Run an approved plan one milestone at a time — premise checks, lite and deep workers dispatched by a saved Workflow, a drain replan, a gate and one commit per milestone, with handovers and parked tasks reported for the user
argument-hint: '<slug> [--milestone <id>]'
---

# /implement — run an approved plan

> Thin carrier. The `implement-engine` skill owns every step from reading the arguments to the closing report; this file checks the session can run it, binds the arguments, and hands over.

A plan lives in `docs/flows/<slug>/` and in `.claude/flows/<slug>/`, written through `tomlctl plan` and `tomlctl tasks` verbs; `/plan` authors and approves it.

## Bindings

| Binding | Value |
|---|---|
| `<slug>` | Required; the flow whose approved plan runs. The engine's Arguments section refuses a missing slug and a flow whose stage is not `approved`, `running` or `done` |
| `--milestone <id>` | Runs that milestone only, in place of the schedule's pick; the engine's Arguments section says when it is refused |
| Anything else | Not an argument; the engine says so and stops |

## Pre-flight

Before anything else, invoke the `flow-preflight` skill and run its `implement` row. Any failure it reports stops the command.

Launch failures surface later, at the engine's Launch step, which stops on a launch result carrying `error`.

## Run

1. Invoke the `implement-engine` skill and follow it from its Arguments section, with `$ARGUMENTS` and the bindings above. Its Re-entry section settles open runs, stale rows, unstamped milestones and parked rows before anything launches.
2. At the drain's tangential-discoveries step, invoke the `backlog-capture` skill before the first `tomlctl backlog add`, and run its check-then-add gate on every candidate.
3. At the engine's Commit step, invoke the `commit-conventions` skill to draft both commits of the milestone, staging each path by name.
