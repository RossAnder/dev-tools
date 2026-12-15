Status: done — reference pages now describe serves/support, milestone drop and the dropped state, plan checkpoint, review run --unreviewed and the backlog-row fields

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-milestone.md", "claude/skills/tomlctl/references/plan-engine.md", "claude/skills/tomlctl/references/plan-store.md", "claude/skills/tomlctl/references/review-runs.md", "claude/skills/tomlctl/references/review.md", "claude/skills/tomlctl/references/plan.md", "claude/skills/tomlctl/references/tasks-store.md", "claude/skills/flow-contract-task-store/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 20"
result = "pass"
```

## What changed

- plan-milestone.md: `--serves` and `--support` on add and update, new `plan milestone drop` section.
- plan-engine.md: `plan checkpoint` section, `checkpoint` key of `plan next`; kept at the 600-line ceiling by a terse table.
- plan-store.md: `checkpoint:<id>` run step. review-runs.md: `--unreviewed`.
- review.md: backlog role row names problem, proposal, value instead of `context`. plan.md: `plan open --from` row names problem, proposal, value and what would settle it.
- tasks-store.md and the task-store skill: `serves`, `support`, the `dropped` state and its keys.
- plan-run.md needed no change.

I wrote the edits with a short Python script instead of the Edit tool, preserving line endings.
