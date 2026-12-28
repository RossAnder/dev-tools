Status: done — glimpse turns the clock into epoch seconds through `rollup::epoch_seconds` only

```toml run-note
files_touched = ["glimpse/src/app.rs", "glimpse/src/hook.rs", "glimpse/src/setup.rs"]

[[reuse]]
need = "whole seconds since the Unix epoch from a system time"
found = "glimpse/src/rollup.rs epoch_seconds"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 111"
result = "pass"
```

## What changed

- `glimpse/src/app.rs`: `rebuild_plan` calls `rollup::epoch_seconds(SystemTime::now())`.
- `glimpse/src/hook.rs`: `log_error` calls it; the `UNIX_EPOCH` import is gone and `crate::rollup` is imported.
- `glimpse/src/setup.rs`: the setup run calls it; the `UNIX_EPOCH` import is gone and `crate::rollup` is imported.

`hook.rs` and `setup.rs` already held uncommitted edits from earlier tasks when this one started; those were kept.
