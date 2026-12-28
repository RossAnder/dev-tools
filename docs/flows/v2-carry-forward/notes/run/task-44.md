Status: done — the example store is now stamped 16

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-store.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 44"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan-store.md`: in the example `plan.toml`, `schema_version = 7` is now `schema_version = 16`. No other text changed.
