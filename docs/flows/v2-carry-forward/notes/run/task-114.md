Status: done — shortened the `--require` name list and removed the redundant JSON-parse test

```toml run-note
files_touched = ["tomlctl/tests/capabilities.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 114"
result = "pass"
```

## What changed

`tomlctl/tests/capabilities.rs`: `require_of_present_names_prints_ok` now requires `plan_store,tasks_show,plan`. `capabilities_output_parses_as_json` and its doc comment are deleted; no other reference to it exists in tracked files.

The task check reapplied the formatter to this file (the shortened `args` array) and exited 0.
