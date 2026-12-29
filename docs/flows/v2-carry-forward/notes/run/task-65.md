Status: done — the lifecycle test expects the empty `Request` section in the stage blocker

```toml run-note
files_touched = ["tomlctl/tests/plan_lifecycle.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 65"
result = "pass"
```

## What changed

`tomlctl/tests/plan_lifecycle.rs`, `a_plan_runs_from_open_to_drift`: the assertion on the stage `open` report looks for `Request` in the blockers instead of `Non-goals`.

The file already held an uncommitted line when this task started, a `replace` that fills `## Request` before the `design` stage. It was left as found.

Before the edit the task check failed at that assertion, with the blocker naming `Request`. After it, the call passed.
