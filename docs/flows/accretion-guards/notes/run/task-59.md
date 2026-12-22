Status: done — the pre-flight table test now pins the Names of references and fails on an unreadable cell

```toml run-note
files_touched = ["tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 59"
result = "pass"
```

## What changed

`tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs`: `table_names` is replaced by `table_rows`, which reads each row's engine, Names of cell and last cell, and panics on a row without four cells or on a cell that is neither a dash nor one closed code span. The test asserts that `apply` names `implement`, that `optimise` and `review-plan` name `review`, and that every Names of target has a row with names of its own. The check that every name is one tomlctl reports is unchanged.
