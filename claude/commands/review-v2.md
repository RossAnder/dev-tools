---
description: Review code with composed coverage — a coverage map built per change from the shared lens catalogue, findings classified as defect, cleanup or advisory and verified refute-first, then handed to /apply-v2 for the findings the user picks
argument-hint: '[--depth quick|standard|deep] [--flow <slug>] [--probe "<question>"]... [--lens +id|-id]... [file paths, globs, feature name, or empty for recent changes]'
---

# /review-v2 — composed code review

> Thin carrier. The `review-v2-engine` skill owns the pipeline; this file binds the code family and states only its deltas.

Reviews code by composing coverage for the change at hand rather than broadcasting a fixed lens set: `tomlctl` detects the stack, the diff's shape and the project's health, proposes a map of cells (a slice of the scope × up to three concerns), and the orchestrator edits that map, adds probes and waives what it leaves out. Agents write their own findings to the v2 store, each finding is verified by its route, and the user triages. Defects and cleanup the user picks are handed to `/apply-v2`, which fixes them through a v2 flow; advisory stays in the v2 store unless the user picks it for the backlog.

`/review` is unchanged and stays available beside this command. This carrier skips the user-inputs sweep and writes no v1 ledger.

> **Effort**: Best at `xhigh` or `max` — composition, audit and triage are judgement steps. At a lower level, say so once and continue; never stop or ask for it.

## Bindings

| Binding | Value |
|---|---|
| Family | `code` |
| `review run start --command` | `review-v2` |
| Envelope `--command` | `review` (the envelope builder knows only the v1 names) |
| Baseline check | `lint-baseline` → `LINT BASELINE` |
| Floor lenses | `correctness`, `ripple` |
| Apply hand-off | `/apply-v2 <slug> <finding ids>` with a flow bound; `/apply-v2 --scope <scope> <finding ids>` without one |

`$ARGUMENTS` carries the steering flags (`--depth`, `--flow`, `--probe`, `--lens`) and the scope, parsed as the engine's Steering flags section says. The scope may be a range, a commit list or paths; the engine's stage 1 owns how `--base`, `--head` (the run's upper bound) and the scope list are chosen, and scope lists are staged outside the repository.

## Run

1. Invoke the `tomlctl` skill before the first `tomlctl` call.
2. Invoke the `v2-dialogue` skill before the first question or report to the user. It is the rule for every question and report of the run, triage and the close included; where the engine's text differs on how to ask or report, the skill wins.
3. Invoke the `flow-contract-flow-context` skill at stage 0 and build the envelope with `--command review`, as the engine's stage 0 describes.
4. Invoke the `review-v2-engine` skill and run its stages 0 to 8 with the bindings above. The engine is the contract for every stage; apply the deltas below at the stage each names, and nothing else.

## Deltas

### Stage 2 — `LINT BASELINE`

The surveyor resolves `lint-baseline` through its discovery ladder, one command per stack root that meets the scope, keyed `lint-baseline`, `lint-baseline-2`, … in ladder order. Every project check whose `families` include `code` and whose `paths` meet the scope resolves too (in this repo, `harness-gates` for a scope under `claude/`). Dispatch the baselines as the engine's survey reference, section 6, says, and record each under its own key. A red baseline is information for the finders, not a halt.

### Stage 3 — the code floor

`correctness` and `ripple` are the code family's floor: keep every cell the proposal gives them. Re-slice or re-bundle them, but never drop either to make room under the ceiling; cut a candidate-tier cell or a repeat pass instead.

### Stage 3 — the context-free correctness cell

At `standard` and `deep`, pass `--context-free` and `--reserve <n>` (the depth's follow-up allowance: standard 1, deep 2) to `review plan --propose`: the proposal emits the context-free correctness cells itself, so append no row of your own. Each is a cell that runs the `correctness` lens over the diff alone, with no pack, no prior findings and no CLAUDE.md. It is an independent read: a finder that has absorbed the project's conventions and the store's history tends to accept what they accept, and this cell is the check on that. Its agent is `review-finder-cf`, the same finder run with `omitClaudeMd`; the store accepts that agent only on a cell whose concerns are exactly `["correctness"]`.

- **When**: the run has a diff, meaning its `base` is not `HEAD`. Not at `quick`. For a path review of unchanged code there are no hunks to read, so leave it out and say so in the close summary.
- **Rows**: the proposal carries them, one per code-kind correctness slice, merged down to at most max(1, ceil(ceiling/6)) cells; keep them in the wave-1 cell file with the composed rows.
- **Ceiling**: the proposal reserves room for them and for the follow-up wave the depth allows, and admits them right after the floor lenses, so they outrank candidate-tier cells and repeat passes.
- **Store record**: the cell's `agent` marks it as context-free; its `question` and `reason` record why it exists. `review stats --yield` reports the findings context-free cells add.
- **Dispatch**: it runs at stage 4 like any other cell, on either substrate. `review show --for finder` gives a `review-finder-cf` cell no pack and adds the run's `base`, and the cell prompt omits the `pack:` line for it, so the finder reads the slice as `git diff <base>` (`git diff <base> <head>` for a bounded run) and skips the prior findings. Its findings route like any finder cell's.

### Stage 8 — backlog and hand-off

- **Backlog**: at stage 8, and only for ids the user named under `backlog`, invoke the `backlog-capture` skill and run its check-then-add gate on the rows `review show --for backlog` emits, as the engine's triage-and-close reference says. It is loaded nowhere earlier in the run.
- **Hand-off**: name `/apply-v2` from the bindings above with the ids the user picked under `apply`, or `--all` for `apply all`, as the engine's triage-and-close reference says, and let the user run it.
