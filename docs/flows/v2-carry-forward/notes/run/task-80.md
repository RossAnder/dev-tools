Status: done — deleted two redundant tests from the review reproduce integration tests

```toml run-note
files_touched = ["tomlctl/tests/review_reproduce.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 80"
result = "pass"
```

## What changed

- `tomlctl/tests/review_reproduce.rs`: removed `reproduce_accepts_by_checker` and `a_batch_with_nothing_valid_writes_nothing`. `reproduce_status_selects_by_milestone` still records and reads a checker's row, and needed no change.
