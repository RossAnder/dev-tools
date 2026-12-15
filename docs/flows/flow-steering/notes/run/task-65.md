Status: done — dropped milestones now refuse new and moved tasks

```toml run-note
files_touched = ["tomlctl/src/tasks/add.rs", "tomlctl/tests/tasks_write.rs", "claude/skills/tomlctl/references/tasks-write.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 65"
result = "pass"
```

## What changed
- add.rs: `reject_undeclared_milestone` now refuses a declared but dropped milestone (kind validation, names it, says a dropped milestone takes no more tasks). Deferred or empty milestones still pass.
- tasks_write.rs: added `a_dropped_milestone_takes_no_task` covering add, add-many, update --milestone, an unchanged store, and a deferred milestone still accepting rows.
- tasks-write.md: the `--milestone` row now names the dropped refusal beside the unknown-milestone one.
