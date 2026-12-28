Status: done — `interactions` takes a finding's edit target from `edited_paths().first()`

```toml run-note
files_touched = ["tomlctl/src/review/schedule.rs"]

[[reuse]]
need = "a finding's edit target"
found = "tomlctl/src/review/store.rs edited_paths"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 162"
result = "pass"
```

## What changed

`tomlctl/src/review/schedule.rs`: `interactions` reads the edit target from `Finding::edited_paths`, as `split` does, and skips a finding with no edited path. The other uncommitted edits in that file were there before this task and are left as they were.
