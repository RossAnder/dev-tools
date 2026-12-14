---
description: Review a v2 flow's plan with composed, verified coverage — the v2 plan family, findings in the flow's v2 store, and tiered edits to the flow's records
argument-hint: '[<flow slug>] [--depth quick|standard|deep] [--probe "<question>"]... [--lens +id|-id]...'
---

# /review-plan-v2 — plan review, v2

Reviews a v2 flow's plan against the codebase with coverage composed for this plan: floor plan lenses, a dry run per task, the whole-plan `plan-checks` cell, and whatever lenses and probes the plan's signals call for. The plan is the flow's records: `.claude/flows/<slug>/plan.toml`, its task store, and `docs/flows/<slug>/brief.md` with its `design/*.md`. Every defect and cleanup finding is verified before it is offered back, and accepted findings are applied to those records by tier.

Invoke the `review-v2-engine` skill before anything else and run its stages in order. It owns the pipeline: pre-flight, run start, survey, compose, waves, resolve and digest, audit, triage and close, the steering flags and the depth envelopes. The procedure for the plan family is the engine's `references/plan-flow.md`; this file adds only the stage 0 bind, the fallback compose rules, the stage 7 presentation and the stage 8 close below. Where it says nothing, the engine's text stands.

> **Effort**: Best at `xhigh` or `max` — composition, audit and triage are judgement steps. At a lower level, say so once and continue; never stop or ask for it.

## Bindings

| Binding | Value |
|---|---|
| family | `plan` |
| `review run start --command` | `review-plan-v2` |
| base | `HEAD` |
| scope | `docs/flows/<slug>/brief.md` plus every `docs/flows/<slug>/design/*.md` |
| depth | `--depth`, default `standard` |

## Stage 0 — pre-flight

Invoke the `tomlctl` skill before the first `tomlctl` call. Invoke the `v2-dialogue` skill before the first question or report to the user: it is the rule for every question and report of the run, triage and the close included, and where the engine's text differs on how to ask or report, it wins.

**Bind the flow.** The argument is a flow slug; `--flow <slug>` is the same argument. In place of the engine's stage 0 resolve call, make one of these:

```bash
tomlctl flow resolve --flow <slug>
tomlctl flow resolve --branch "$(git branch --show-current)"
```

The first when a slug was given, the second otherwise. When the output's `resolved` is `true` and `.claude/flows/<slug>/plan.toml` exists for its top-level `slug`, bind `<slug>` to it and use `--slug <slug>` on every `tomlctl review` call. Otherwise stop:

- a slug was given and the call exits non-zero, resolves nothing, or resolves a flow without `plan.toml`: print `no plan flow <slug>`, with the error the call printed when it exited non-zero;
- no slug was given and no flow with `plan.toml` resolved: print `no plan flow`, and name the argument the user can pass.

This command never runs flow-less: a run with no plan flow bound has nothing to review.

**Then run `plan-flow.md` section 1** for the capability check, the `plan stage` read and the settling of any unfinished plan-family review run by section 13. On `approved`, `running` or `done`, section 12 governs every edit this run makes. The engine's stage 0 listing of parked advisory and open blocked findings still runs.

## Stages 1 to 6

Run `plan-flow.md` sections 2 to 6 in place of the engine's stages 1 to 6:

- **Run start**, section 2, with `--command review-plan-v2` and `<depth>` from `--depth`, default `standard`.
- **Survey signals and schemas**, section 3. Add a `--lens +<id>` for an `unknown` signal there, or name it at close.
- **Launch**, section 4. `signals.steering` carries this command's `--lens` and `--probe` flags. Write no `plan.toml` run row: those record `/plan-v2`'s steps, and this command's run is tracked in the review store alone.
- **The return and the fallback**, section 5. A fallback resumes the engine's own stages: the surveyor prompt carries `flow: <slug>` in place of a `plan:` line, and a fallback compose follows the rules below.
- **Mop-up**, section 6.

### Fallback compose

When section 5 falls back to the engine's stage 3 or later, the compose you write keeps these rules, which the `plan-review-lead` otherwise applies:

- **The floor.** `plan-grounding`, `plan-dependencies`, `ripple` and `plan-executor` are proposed on every plan run. Keep them; a floor lens is never dropped or waived.
- **The `plan-checks` cell.** The proposal emits one `review-finder` cell whose concerns are the three cell-run checks, `check:two-control-probe`, `check:falsifiability` and `check:acceptance-contradiction`. Write it to the cell file exactly as proposed: same concerns, slice, agent and reason. You run no acceptance probe, no falsifiability scan and no cross-task contradiction scan yourself, and its defects are verified like any other.
- **`plan-executor` cells.** Each holds up to four task refs, outside the cell ceiling. Edit only which tasks they cover, within the depth envelope's plan-executor row.

## Stage 7 — triage

Triage is `plan-flow.md` section 7, by tier; the grammar's `export` does not apply. Open with the flow, its `plan stage` and an overall assessment (`Ready to execute`, `Needs revision` or `Major gaps`), then present in tier order:

- **Mechanical and cited.** Applied without asking through `review apply`, previewed with `--dry-run` first. List them as applied, with the refused, stale and `already` ids the verb reported; cited edits are disclosed rather than asked.
- **User tier.** Asked in `AskUserQuestion` batches, applied with `--user-accepted` on Accept and dismissed on Veto. A headless session leaves them `open` and says `user tier pending`.
- **Question tier.** Asked in the same batches with Revise and Keep: the user revises the record through the `plan` verbs or keeps it, and the row is resolved with `review triage --resolve`, never applied, parked or dismissed.
- **Advisory and leftovers.** The engine's stage 7 presentation, over the advisory rows, the defect and cleanup rows whose tier is `advisory`, and the refused ids.

On an approved flow, `plan-flow.md` section 12 replaces the first two groups: every edit is asked whatever its tier, the question naming the tier, because `review apply` refuses any call without `--user-accepted` once `plan.toml` holds an `[[approval]]`.

## Stage 8 — close

Edits land only through tiered apply: no `.revised.md` or `.premerge.md` is written, and `brief.md` is never rewritten whole. There is no apply hand-off. Close by `plan-flow.md`:

1. **Re-probe**, section 8, whenever an applied or `already` target is a `spec.accept` entry.
2. **Close the first run**, section 9: park the untriaged advisory, write the report, finish. When the user picked an item for the backlog, invoke the `backlog-capture` skill there, as the engine's close says.
3. **Re-check**, section 10, when any edit was applied. Its findings are never applied automatically: a user-tier one is asked, and the rest stay `open` for the approval gate.
4. **Close summary**, section 11. Skip its `plan run finish`, since this command opened no `plan.toml` step row.

On an approved flow, an applied `brief.md` edit leaves `plan stage` asking for `plan approve --amend --review ran`. Tell the user that amend is theirs to run; this command never approves.
