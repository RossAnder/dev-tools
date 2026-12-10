Status: done — added the `held` status row and the `drained: true` index clause to run-milestone.md

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/run-milestone.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 82"
result = "pass"
```

## What changed
run-milestone.md: added the `held` row after `mismatch` in the Workflow status table, and `drained: true` wording after the index shape.
