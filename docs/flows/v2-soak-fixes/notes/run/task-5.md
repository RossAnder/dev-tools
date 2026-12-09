Status: done — runs-root literals already routed through flow::tracking; task check passes

```toml run-note
files_touched = []

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 5"
result = "pass"
```

## What changed

On arrival the task's files already carried the routing from an earlier attempt: no non-test `.implement-v2-runs` literal remains outside tracking.rs, the build lock path and run-dir preparation (`run_dir.rs`, `run.rs`) call `flow::tracking::runs_root`, and the `runs_root_ignores_itself` test exists in `plan/gate/run_dir.rs`. I made no further edits; the task check passed (12 pass).
