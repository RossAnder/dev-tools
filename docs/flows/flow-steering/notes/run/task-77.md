Status: done — renamed require_open to require_plan_store across tomlctl/src/plan

```toml run-note
files_touched = ["tomlctl/src/plan/store.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/progress.rs", "tomlctl/src/plan/milestone.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/plan/approve.rs", "tomlctl/src/plan/request.rs", "tomlctl/src/plan/probes.rs", "tomlctl/src/plan/drop.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 77"
result = "pass"
```

## What changed
Renamed the function and every caller and comment in the nine listed files (15 lines). Behaviour is unchanged. The task check passed all 12 checks, including the no-old-name grep.
