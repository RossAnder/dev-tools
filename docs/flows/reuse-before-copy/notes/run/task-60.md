Status: done — the three older lines now describe `beside` as plan-next.md does

```toml run-note
files_touched = ["tomlctl/README.md", "claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/implement-engine/SKILL.md"]

[[reuse]]
need = "describe what `beside` of `plan next` lists"
found = "claude/skills/tomlctl/references/plan-next.md, the `beside` row"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 60"
result = "pass"
```

## What changed

Each change stays within its own line. plan-next.md is unchanged.

- `tomlctl/README.md`, the `plan_next_beside` row: a reader now sees that `beside` lists the checks to settle together with `step`, which is then `reproduce` or `settle`.
- `duplicate-check.md`, the paragraph opening "Entered from": a reader now sees that under `beside` the check is settled together with that step, and is pointed to sections 3 and 5.
- `implement-engine/SKILL.md`, the `Duplicate check` row: a reader now sees that a listed check is settled together with the `reproduce` or `settle` step, and still that at `reproduce` it is dispatched in the same turn as that step's first launch.
