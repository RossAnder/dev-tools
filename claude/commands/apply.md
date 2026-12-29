---
description: Apply the findings a review's triage selected — scheduled as fix tasks into the reviewed flow, or into a new flow for a flow-less review — or a batch of picked backlog items, in a small flow of its own, then run, gated and committed by the execution engine
argument-hint: '<slug> | --scope <scope> [<finding ids> | --all] | --backlog <ids>'
---

# /apply — apply triaged review findings

> Thin carrier. The `apply-engine` skill owns every step from reading the arguments to the close summary; this file checks the session can run it, binds the arguments, and hands over.

A review store is `.claude/flows/<slug>/review.toml` for a review bound to a flow, or `.claude/review/<scope>.toml` for a flow-less one; `/review` and `/optimise` write it, and their triage names this command with the findings the user picked. The selected defect and cleanup findings become fix tasks in a flow, which `/implement`'s engine runs; a finding blocked on evidence first gets a settle task, whose proposal the engine judges before the fix milestone.

## Bindings

| Binding | Value |
|---|---|
| `<slug>` | The flow whose `review.toml` holds the findings. Excludes `--scope` |
| `--scope <scope>` | The flow-less store `.claude/review/<scope>.toml`. Excludes `<slug>` |
| `<finding ids>` | The findings triage selected, comma- or space-separated. Excludes `--all` |
| `--all` | Every finding the schedule rule takes from the store. Excludes `<finding ids>` |
| Neither ids nor `--all` | The apply picks the user made at the newest finished code- or perf-family run's triage, recorded on that run. The skill names them before it schedules, and stops as it does today, saying triage names the selection, when that run recorded none |
| `--backlog <ids>` | Open backlog items the user picked, comma- or space-separated, fixed as one gated milestone of a small flow opened for them. Excludes every other argument |
| Anything else | Not an argument; the skill says so and stops |

The selection is triage's decision, or for `--backlog` the user's own pick: this command asks nothing to widen, narrow or confirm it.

## Pre-flight

Before anything else, invoke the `flow-preflight` skill and run its `apply` row. Any failure it reports stops the command.

## Run

1. Invoke the `apply-engine` skill and follow it from its Arguments section, with `$ARGUMENTS` and the bindings above. It resolves the flow the fixes go to, schedules them and invokes the execution engine.
2. At each commit, the skill's own and the execution engine's, invoke the `commit-conventions` skill to draft the message, staging each path by name.
3. At the execution engine's tangential-discoveries step, invoke the `backlog-capture` skill before the first `tomlctl backlog add`, and run its check-then-add gate on every candidate.
