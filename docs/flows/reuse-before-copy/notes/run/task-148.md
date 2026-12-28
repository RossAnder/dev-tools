Status: done — the seeded-store list and version choice take the backlog's file name from layout.rs

```toml run-note
files_touched = ["tomlctl/src/io.rs"]

[[reuse]]
need = "the backlog's file name"
found = "tomlctl/src/layout.rs store_name and BACKLOG_STORE"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 148"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: the const `SCHEMA_SEEDED_FLOW_FILES` is now `schema_seeded_flow_files()`, returning the same four names, with the backlog's taken from `store_name(BACKLOG_STORE)`. `seeded_schema_version` compares against the same value. The one test that iterated the const calls the function; its literal names are unchanged.

`tomlctl/src/layout.rs` needed no edit.
