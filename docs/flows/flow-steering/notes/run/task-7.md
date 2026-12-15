Status: done — backlog list gains --touching, --need and --unsorted

```toml run-note
files_touched = ["tomlctl/src/backlog/query.rs", "tomlctl/src/backlog/dispatch.rs", "tomlctl/src/cli/types/backlog.rs", "tomlctl/tests/backlog_read.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 7"
result = "pass"
```

## What changed
- `cli/types/backlog.rs`: `--touching` (repeatable), `--need` (four values), `--unsorted` (conflicts with `--need`).
- `dispatch.rs`, `query.rs`: threaded through; matching compares whole path components in both directions over area and evidence (line suffix stripped); empty area matches nothing. "Unsorted" is read as no `need` set.
- `tests/backlog_read.rs`: the two named tests.

The only non-pass was a lint `noise` from sibling glimpse edits.
