Status: done — the plan check class table has its own page, plan-check.md

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan-check.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/plan-probes.md",
  "claude/skills/tomlctl/references/generated.md",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
  "tomlctl/src/cli/dispatch/tests/finding_classes.rs",
  "CLAUDE.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 1"
result = "pass"
```

## What changed

- `plan-check.md` is new and holds the `Check classes` section. A `diff` of that section against the one then in `plan.md` showed no difference.
- `plan.md` no longer holds the section or its contents entry; one line where it stood, and the opening paragraph, name the new page. It now has 523 lines.
- The links and prose naming `plan.md` as the home of the check classes point at `plan-check.md` in `plan-engine.md`, `plan-store.md`, `plan-milestone.md`, `plan-probes.md`, `generated.md`, the task-store skill and `CLAUDE.md`.
- `tomlctl/SKILL.md` has a line for the new page.
- `PLAN_DOCUMENTED` in `finding_classes.rs` names the new page. The messages and comments there do not name a file, so they are unchanged.

The parity test accept check is gate-run and was not run here by hand.
