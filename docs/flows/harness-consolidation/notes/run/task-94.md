Status: done — dropped the stale context.toml tasks/artifacts assertions and the stale-verb message

```toml run-note
files_touched = ["tomlctl/tests/plan_approve.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 94"
result = "pass"
```

## What changed

In `tomlctl/tests/plan_approve.rs`, `approve_stamps_the_plan_and_activates_the_flow` no longer asserts on the context `tasks` and `artifacts` tables, and the `updated` assertion lost its message naming the cut stale verb. The `plan_path`, approval stamp and registry assertions are unchanged. The task check passed 3 of 3.
