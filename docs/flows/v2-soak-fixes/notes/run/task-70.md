Status: done — flow_record now exempts the backlog and inputs stores with their sidecars

```toml run-note
files_touched = ["tomlctl/src/review/bounds.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 70"
result = "pass"
```

## What changed

`tomlctl/src/review/bounds.rs`: `flow_record` matches `.claude/backlog.toml` and `.claude/inputs.toml` by prefix, so their `.sha256` sidecars count as flow records. A records-only commit no longer becomes a follow-up that carries the head to HEAD. The per-slug flow and docs prefixes are unchanged, so no other behaviour moves.
