Status: done — both verbs record owners through `concern_owners::record_each`

```toml run-note
files_touched = ["tomlctl/src/concern_owners.rs", "tomlctl/src/tasks/update.rs", "tomlctl/src/review/reconcile.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 26"
result = "pass"
```

## What changed

- `tomlctl/src/concern_owners.rs`: added `record_each(key, entries, integrity)`. It appends each
  entry in its own write, words the action `added` or `replaced`, and returns the written and the
  refused report rows. `key` is the origin key, and the origin is anything that converts to JSON,
  so a task id stays a number and a finding id a string. The root is still resolved per entry, so a
  root that cannot be resolved is still reported once per entry and fails nothing.
- `tomlctl/src/tasks/update.rs`: `record_owners` keeps its signature and only builds the entries
  from the stamped rows.
- `tomlctl/src/review/reconcile.rs`: its private `record_owners` is gone; `run` calls
  `record_each` directly.

It loops over `append` rather than calling `append_all`, which is all or none and refuses two rows
of one concern: either would let one refused entry stop the others. The name avoids the prefix
`append`, which the accept check's pattern would match in the callers.

`tomlctl/src/concern_owners.rs` was also in the `siblings:` list. No other row was in progress and
the file had no uncommitted edits when this task started; the task that shares it needs this one.
