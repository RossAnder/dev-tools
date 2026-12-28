Status: done — backlog check trims a call's kind, tags and evidence as the stores do

```toml run-note
files_touched = ["tomlctl/src/backlog/check.rs"]

[[reuse]]
need = "trim list entries and drop blank ones"
found = "tomlctl/src/backlog/fields.rs settled_entries"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 160"
result = "pass"
```

## What changed

`tomlctl/src/backlog/check.rs`: `Probe::new` passes the evidence and tags through `settled_entries` and compares the trimmed kind. Both the flag and batch paths build probes there. Added the unit test `outer_spaces_and_blank_entries_change_no_answer`.
