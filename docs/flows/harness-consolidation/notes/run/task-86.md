Status: done — three finished idea docs deleted, four kept docs renamed without v2, and the pipeline doc brought up to date

```toml run-note
files_touched = [
  "docs/ideas/claude-doctor-findings-2026-10-21.md",
  "docs/ideas/plan-flow-mechanical-verification.md",
  "docs/ideas/plan-v2-probes.md",
  "docs/design/v2-planning.md",
  "docs/design/planning.md",
  "docs/design/review-system-v2.md",
  "docs/design/review-system.md",
  "docs/ideas/v2-pipeline.md",
  "docs/ideas/pipeline.md",
  "docs/ideas/v2-usage-audit-2026-12.md",
  "docs/ideas/usage-audit-2026-12.md",
  "docs/ideas/dev-tools- Amp port plan.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
]

[[deviations]]
what = "Topic 8 of the pipeline doc reads as part settled (naming) and part open (gates, carrier shape), and 'coexistence' left its title"
why = "The detail asks for open topics to stay open, but one harness under plain names settles naming and leaves nothing to coexist with"
means = ""

[[deviations]]
what = "Four stale statements in the pipeline doc's body were corrected beyond the Status line, 'Where things stand' and the topic table"
why = "They contradicted the new state: the engine 'has never run', the review lead 'has not been tried', the apply names were 'open for the plan', and a 2026-10-12 measurement of markdown plan review was credited to /review-plan, which now names a different command"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 86"
result = "pass"
```

## What changed

- Deleted `claude-doctor-findings-2026-10-21.md`, `plan-flow-mechanical-verification.md` and `plan-v2-probes.md` from `docs/ideas/`.
- `docs/design/planning.md` and `docs/design/review-system.md`: moved. Each gained one line under the title saying the design has landed and its commands and paths are those of its time, and a corrected "Plan path". A diff against the old files shows nothing else changed.
- `docs/ideas/usage-audit-2026-12.md`: moved, byte-identical.
- `docs/ideas/pipeline.md`: moved. The Status line, "Where things stand" and the topic table describe one harness under the plain names. Names are plain throughout, the lines that only said what happens to the old commands are gone, and it points at `docs/design/planning.md`. The decision that apply has no freshness gate and no stash-and-restore rollback is kept, reworded without the contrast. The `plan-update` usage measurement is kept, without the leading slash the check refuses.
- `docs/ideas/dev-tools- Amp port plan.md`: current command, engine, skill and Workflow names. The `flow-contract-*` glob became the three contract skills that exist.
- `claude/skills/plan-engine/references/open-and-challenge.md`: the Budget paragraph cites `docs/design/planning.md`.

## State claims checked

- `/optimise` has no run in any `.claude/flows/*/review.toml`; `/review` and `/review-plan` do.
- No `conformance` or `deviation-judgement` lens exists, and the implement engine lists a `tool` or `clerk` row under `no worker`, so vetting and those executors stay open.
- glimpse's `Surface` enum holds Tasks, Backlog, Inbox and Plan, so the doc says it has no view of review findings.

## Left for others

`closure_findings` in `tomlctl/src/tasks/check.rs` still cites the deleted `docs/ideas/plan-flow-mechanical-verification.md` in a comment. The plan already gives that file to another task.
