Status: done — carriers require the eight new capabilities; CLAUDE.md describes them

```toml run-note
files_touched = ["claude/commands/implement.md", "claude/commands/apply.md", "claude/commands/plan.md", "CLAUDE.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 28"
result = "pass"
```

## What changed
- implement.md and apply.md: appended all eight features to the step 3 list.
- plan.md: appended backlog_rows, backlog_directions, backlog_touching, milestone_serves, milestone_drop.
- CLAUDE.md: one bullet each in Planning, Implement, Apply and Backlog capture.
