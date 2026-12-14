Status: done — /review-plan-v2 is flow-only: a flow slug argument, one `flow resolve` bind, no markdown mode or v1 piece

```toml run-note
files_touched = [
  "claude/commands/review-plan-v2.md",
  "tomlctl/src/cli/dispatch/tests/carriers.rs",
  "tomlctl/src/cli/dispatch/tests/finding_classes.rs",
]

[[deviations]]
what = "Kept `--flow <slug>` as an accepted spelling of the positional flow-slug argument, and dropped it from the argument-hint"
why = "The engine lists `--flow` as a steering flag on all three carriers; accepting it costs nothing and keeps the engine's text true for this carrier"
means = "detail: the argument is a flow slug"

[[deviations]]
what = "The floor lens list, the plan-checks cell and the plan-executor rules now sit under a 'Fallback compose' subsection of stages 1 to 6, framed as the rules a fallback compose keeps"
why = "On the normal path the plan-review-lead composes; plan-flow.md section 5's fallback is the only point where the orchestrator writes the cell file, which is what the old flow-mode bullet pointed at"
means = "action: move the floor lenses, plan-checks cell and plan-executor rules into the flow-mode body"

[[deviations]]
what = "Edited tomlctl/src/cli/dispatch/tests/finding_classes.rs to drop review-plan-v2.md from its PROSE list"
why = "The removed import step was the carrier's only mention of finding classes (dag/cycle and others), so prose_class_names_exist_in_the_source failed with 'names no class at all'; granted by request Q3"
means = "files"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 16"
result = "pass"
```

## What changed

- `claude/commands/review-plan-v2.md`: rewritten as a flow-only carrier. The description and argument-hint name a flow slug. Stage 0 invokes the `tomlctl` and `v2-dialogue` skills, then makes one `tomlctl flow resolve --flow <slug>` call when a slug is given, or `tomlctl flow resolve --branch "$(git branch --show-current)"` otherwise. It binds the top-level `slug` when `resolved` is true and that flow has `plan.toml`. Otherwise it stops with `no plan flow <slug>` or `no plan flow`. After that, plan-flow.md section 1 runs. Stages 1 to 6 hand off to plan-flow.md sections 2 to 6, and a new fallback-compose subsection keeps the floor (`plan-grounding`, `plan-dependencies`, `ripple`, `plan-executor`, with plan-structure dropped per D17), the `plan-checks` cell and the plan-executor rules. Stage 7 triages by tier and stage 8 closes through plan-flow.md. Removed: markdown mode, the envelope binding, the plans-directory prompt, plan resolution, the task-store import, the stage 2 and 3 markdown additions, the merge offer and its v1 `/review-plan` Step 4 reference.
- `tomlctl/src/cli/dispatch/tests/carriers.rs`: the review-plan-v2.md row of `carrier_invokes_required_skills` drops `flow-contract-flow-context`, `flow-contract-plansdirectory-prompt`, `flow-contract-task-store` and `flow-contract-plan-output-format`. The test still requires `backlog-capture`, so the close says "invoke the `backlog-capture` skill there" explicitly.
- `tomlctl/src/cli/dispatch/tests/finding_classes.rs` (granted under request Q3, item p1 `granted`): review-plan-v2.md is removed from `PROSE`.

The accept check (`! rg -qi '...' claude/commands/review-plan-v2.md`) passes, and C4's `plan-structure` check passes on this file.
