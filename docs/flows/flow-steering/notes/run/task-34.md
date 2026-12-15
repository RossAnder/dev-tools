Status: done — both tests moved to current spellings

```toml run-note
files_touched = ["tomlctl/src/backlog/add_many.rs", "tomlctl/tests/backlog_edit.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 34"
result = "pass"
```

## What changed
- add_many.rs: FIRST, SECOND and the repeat row use kind defect instead of bug.
- backlog_edit.rs: the record file in a_toml_record_file_is_read sets problem instead of context.

The task check passed (format fixed one file).
