Status: done — review list/show --count and --count-by now apply --where filters before counting

```toml run-note
files_touched = ["tomlctl/src/review/query.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 68"
result = "pass"
```

## What changed

tomlctl/src/review/query.rs: when `--count` or `--count-by` is given, `list` and `show` filter the rows with the global `--where*` predicates (`filter_rows`), aggregate them, and print the aggregate through `output::print_query`, which does not re-apply the filters. Added no new test case (the task check passed with existing checks).
