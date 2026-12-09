Status: done — review list and review show accept --count and --count-by

```toml run-note
files_touched = ["tomlctl/src/review/query.rs", "claude/skills/tomlctl/references/review.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 12"
result = "pass"
```

## What changed

- `tomlctl/src/review/query.rs`: `ReviewListArgs` and `ReviewShowArgs` take `--count` and `--count-by <field>` (mutually exclusive); a shared `aggregate` helper reuses `query::apply_aggregation_count` / `_count_by` and replaces the report. Unit test `review_list_count_and_buckets` added.
- `claude/skills/tomlctl/references/review.md`: both flag rows added to the `review list` and `review show` tables.

The edits were already present from an earlier attempt; I verified them and ran the task check (4 pass).
