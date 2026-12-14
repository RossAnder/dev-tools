Status: done — both refetch tests now write plan.toml

```toml run-note
files_touched = ["glimpse/src/source.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 95"
result = "pass"
```

## What changed
glimpse/src/source.rs: the two refetch tests write plan.toml instead of context.toml; assertions unchanged. The file also held earlier tasks' edits, left as found.
