Status: done — seven repeated or non-discriminating tests removed from the capabilities tests

```toml run-note
files_touched = ["tomlctl/tests/capabilities.rs", "tomlctl/src/query.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 76"
result = "pass"
```

## What changed

- `tomlctl/tests/capabilities.rs`: removed, with their doc comments, `items_list_count_distinct_composes_with_where`, `count_distinct_and_pluck_are_mutex_at_parse_time`, `count_distinct_with_count_errors_at_clap`, `items_list_pluck_raw_strict_read_on_missing_file_wins`, `capabilities_emits_commands_key`, `capabilities_commands_includes_items_list_with_count_flag` and `capabilities_commands_includes_mutex_groups_for_items_list`. The section comment over the `commands` tree tests no longer says they pin `--count` or the shape group.
- `tomlctl/src/query.rs`: the comment in `Query::from_query_input` now names `items_list_shape_flags_are_mutually_exclusive_at_parse_time`.
