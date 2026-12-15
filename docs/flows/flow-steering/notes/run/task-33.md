Status: done — Sources command filters by milestone; plan table row names a plan with every task done

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finish-reentry.md", "claude/commands/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 33"
result = "pass"
```

## What changed
- finish-reentry.md: Sources command now uses `--where milestone=<id>`, with words saying it reads every run of the milestone.
- plan.md: the `--add-milestone` row also covers a plan with every task done whose flow is not closed.
