Status: done — handover key refusal no longer lists `done`

```toml run-note
files_touched = ["tomlctl/src/plan/records.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 48"
result = "pass"
```

## What changed
tomlctl/src/plan/records.rs: record_edit's key refusal filters `done` out of the printed list for handovers.
