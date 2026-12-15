Status: done — plan task-check no longer lists or runs a gate-owned `tomlctl review reproduce-status` check

```toml run-note
files_touched = ["tomlctl/src/plan/task_check.rs", "tomlctl/tests/plan_task_check.rs", "claude/skills/tomlctl/references/plan-task-check.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 72"
result = "pass"
```

## What changed

- `task_check.rs`: added `is_reproduce_status` and skipped such commands among the gate-owned proofs and kept commands in `build`. Worker-owned checks (`run_by = "worker"`) are untouched.
- `plan_task_check.rs`: added `the_reproduce_check_is_left_to_the_gate`, asserting no `test` or `accept` check is listed or recorded.
- `plan-task-check.md`: noted under the list's gate-owned accept checks that this check is left out and why.

Note: the test body was edited once through a short Python rewrite rather than the Edit tool; the content is as intended.
