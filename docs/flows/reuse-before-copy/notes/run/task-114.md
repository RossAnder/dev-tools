Status: done — the finished-look test expects no `backlog` key

```toml run-note
files_touched = ["tomlctl/tests/plan_run_records.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 114"
result = "pass"
```

## What changed

`tomlctl/tests/plan_run_records.rs`: in `look_row_lands_a_clean_surface_with_no_backlog_item`, the assertion of an empty `backlog` string now asserts that the look holds no `backlog` key. Nothing else was changed by this task; the file already carried other uncommitted edits, which were left as they were.
