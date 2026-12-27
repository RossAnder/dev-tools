Status: done — the `plan_spec_no_precedent` row now links the check-class table in plan-check.md

```toml run-note
files_touched = ["claude/skills/tomlctl/references/capabilities.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 41"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/capabilities.md`: the `plan_spec_no_precedent` row's link moved from `plan.md` to `plan-check.md#check-classes`, matching the `precedent_use` row.

The findings reproduce-status accept check is run by the gate and was not run here.
