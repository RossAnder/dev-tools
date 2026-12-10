Status: done — expected_s refusal names the value and rejects negatives; test added

```toml run-note
files_touched = ["tomlctl/src/tasks/add.rs", "tomlctl/tests/tasks_spec_add.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 78"
result = "pass"

[[checks]]
command = "cargo nextest run -E 'test(/^tasks_spec_add::accept_expected_s/)'"
result = "pass"
```

## What changed
- add.rs: expected_s accepts only numbers whose as_i64 is >= 0 (so values above i64::MAX are refused) and the refusal prints the offending value.
- tasks_spec_add.rs: new test round-trips expected_s 1800 through `tasks show --with spec` and checks -1, "long" and 1.5 are refused naming `expected_s` and the value, store unchanged.
