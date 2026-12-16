Status: done — plan_check UI fixtures now carry ui_describe for every state and control

```toml run-note
files_touched = ["tomlctl/tests/plan_check.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 49"
result = "pass"
```

## What changed
`tomlctl/tests/plan_check.rs`: `UI_LISTS`, the states-only fixture, the deferred-milestone fixture and milestone B in `unwanted()` each gained an inline `ui_describe` table naming every state and control. The task check passed (3 checks, including the plan_check accept check).
