Status: done — the run note path comes from one function, and an attempt's record arrays go through insert_records

```toml run-note
files_touched = [
    "tomlctl/src/plan/run_notes.rs",
    "tomlctl/src/plan/view/usable.rs",
    "tomlctl/src/plan/schema.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 30"
result = "pass"
```

## What changed

- `tomlctl/src/plan/run_notes.rs`: added `note_path(task)`, the note's path inside the flow's docs folder; `read_attempt` uses it.
- `tomlctl/src/plan/view/usable.rs`: takes the path from `note_path` and puts `FlowPaths::new(slug).docs_dir` before it for the repo-relative form.
- `tomlctl/src/plan/schema.rs`: `attempt_to_toml` writes `sources`, `provides` and `reuse` through `insert_records`, which still omits an empty array and keeps the key order.
