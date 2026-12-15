Status: done — `plan task-check` covers the paths granted on a task's unapplied requests

```toml run-note
files_touched = [
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/tests/plan_task_check.rs",
  "claude/skills/tomlctl/references/plan-task-check.md",
]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 70"
result = "pass"
```

## What changed

- `tomlctl/src/plan/lane.rs`: the rule for what is granted moved out of `lane_paths` into
  `granted_paths(requests, task)`, which yields each path and each writes target granted on the task's
  unapplied requests. `lane_paths` now calls it.
- `tomlctl/src/plan/task_check.rs`: `run` works on a copy of the row whose `files` also hold
  `granted_paths`. The files forms, the fix form, the `dotnet test` class runs, the noise and
  fixed-path filters and the recorded digest all read that copy, so they cover the same set. Denied,
  open and needs-user items add nothing.
- `tomlctl/tests/plan_task_check.rs`: `a_granted_path_is_checked_with_the_tasks_files` uses one request
  with a granted, a denied and an open path. Only the granted one is formatted and linted. It then
  widens the row's `files` and marks the request applied, as the drain does, and `plan emit gate-list`
  owes nothing for the task until the granted file changes.
- `claude/skills/tomlctl/references/plan-task-check.md`: says what the task's files include.

The gate list needed no change: file lists are expanded into sorted sets, so the commands and the digest
match whatever order the drain writes the files in. Read before the drain applies a grant, the gate
list compares a digest over the row's `files` alone, so it lists that task's checks again rather than
crediting them.

A granted writes target is included because the drain adds it to the row's `files` too; leaving it out
would make the recorded digest stale after the drain. A fix form whose `paths` match such a target
would therefore be applied to it.

The existing lane unit tests were not run by hand; the milestone gate runs them.
