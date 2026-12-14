Status: done — attribution now matches only the review-v2 store line

```toml run-note
files_touched = ["tomlctl/src/agents/correlate.rs", "claude/skills/tomlctl/references/agents.md", "tomlctl/tests/agents_record.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 62"
result = "pass"
```

## What changed
- correlate.rs: ledger regex matches only the review store; the items: suffix and its parsing are gone, so item_ids from ledger lines is always empty. Unit tests updated.
- agents.md: ledger attribution section and related prose name only review-v2; the items-verb wording is gone.
- agents_record.rs: ledger tests use the review-v2 line and expect no item ids.

The one lint noise outcome is glimpse/tomlctl compile errors in sibling files in flight.
