Status: done — removed the stale doc line above `TAIL_LINES`

```toml run-note
files_touched = ["tomlctl/src/plan/gate/record.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 223"
result = "pass"
```

## What changed

`tomlctl/src/plan/gate/record.rs`: deleted the doc comment on `TAIL_LINES` that described a run directory. The doc on `tail` already names both `TAIL_LINES` and `TAIL_BYTES`. No behaviour changed.
