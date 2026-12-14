Status: done — apply engine, flow-contract skills, backlog-capture and documentation-conventions name only the plain harness; the task-store skill describes the version 8 store

```toml run-note
files_touched = [
  "claude/skills/apply-engine/SKILL.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
  "claude/skills/flow-contract-user-inputs/SKILL.md",
  "claude/skills/backlog-capture/SKILL.md",
  "claude/skills/documentation-conventions/SKILL.md",
]

[[deviations]]
what = "The inputs question example and the apply close row use the plain names `implement` (as the `author`) and `apply close` (the dialogue skill's row label)"
why = "survey-1 section 0 maps command names only; `author` is free text that no code filters on (rg over tomlctl/src and glimpse/src finds no `implement-v2` author check), and the dialogue skill already labels the row `apply close`"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 107"
result = "pass"
```

## What changed

This is a restart. The earlier attempt's edits were already in the tree, and this run kept them. It re-checked them against both accept checks and made no new edit. That attempt's task check failed only on sibling files. Re-run now, it passes: 3 checks pass, none fails.

- `claude/skills/apply-engine/SKILL.md`: the description, the title and the prose use the plain names: `/apply`, `/plan`, `/implement`, `implement-engine`, `plan-engine`, `dialogue`, `review.toml` and `.claude/review/<scope>.toml`. The relative links point at `../plan-engine/...` and `../implement-engine/...`. Under D32, `checkpoint` became `milestone` everywhere:
  - `--milestone` and `--settle-milestone` on `review schedule`
  - `--array milestones`
  - `--select id,status,milestone` and `--where milestone=<id>`

  No step changed.
- `claude/skills/flow-contract-task-store/SKILL.md` now describes the version 8 store:
  - The store is at `schema_version = 8`, with no `[policy]` and no `[[checkpoints]]`.
  - `rationale` sits on the `[[milestones]]` row.
  - A row carries `milestone`, with no `deps_note` and no `acceptance`.
  - The finding-link store path is `.claude/review/`.
  - The `schema_version` row says one version is required, a newer one is refused, and any other is refused with `cargo xtask migrate` named.
  - The `--set` and plan-field lists match `tasks/update.rs` and `tasks/add.rs`.
  - `add` and `closure` use `--milestone`.
  - The class table has `milestone/orphan-task` and `milestone/invalid-cut`, and no `policy/*` or `plan/orphan-row` rows.
- `claude/skills/flow-contract-user-inputs/SKILL.md`: `/implement` in the writers table and in the question example's author.
- `claude/skills/backlog-capture/SKILL.md`: "an engine skill", `claude/skills/implement-engine`, `plan-engine` and `/plan --from <ids>`.
- `claude/skills/documentation-conventions/SKILL.md`: the description points plans at `/plan`.
- `claude/skills/flow-contract-showcase-bundle` and `claude/skills/commit-conventions` needed no edit. Neither has a v2 token. commit-conventions' one "checkpoint" (`references/examples.md:103`) means a WIP save, not a task-store milestone.

## Checks

The task check exited 0 and covered both accept checks and the dispatch-tests narrow run. The finding-class test failure that the earlier attempt recorded no longer reproduces, so it is not raised again.
