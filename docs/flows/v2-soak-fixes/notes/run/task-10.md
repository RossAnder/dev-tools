Status: done — backlog list --flow added as an exact match on the row's flow field

```toml run-note
files_touched = ["tomlctl/src/backlog/query.rs", "tomlctl/src/cli/types/backlog.rs", "tomlctl/src/backlog/dispatch.rs", "claude/skills/tomlctl/references/backlog.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 10"
result = "pass"
```

## What changed
- `cli/types/backlog.rs`: `--flow` option on `backlog list`.
- `backlog/dispatch.rs`, `backlog/query.rs`: pass `flow` through; `Filters.flow` exact-match filter; test `list_flow_filter_keeps_only_that_flows_rows`.
- `references/backlog.md`: `--flow` row in the flag table; joined two lines to stay at 600 lines.

An earlier attempt had already made the code edits; I continued from them and fixed the doc line count (601 to 600).
