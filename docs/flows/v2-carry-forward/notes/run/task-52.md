Status: done — the two empty-list task-check tests are merged into one

```toml run-note
files_touched = ["tomlctl/tests/plan_task_check.rs"]

[[reuse]]
need = "assert that --list of a task with no checks exits zero with an empty list"
found = "tomlctl/tests/plan_task_check.rs no_checks_outcome_an_empty_list_records_no_checks_and_exits_zero"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 52"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(=plan_task_check::no_checks_outcome_an_empty_list_records_no_checks_and_exits_zero)'"
result = "pass"
```

## What changed

`tomlctl/tests/plan_task_check.rs`: `no_checks_outcome_an_empty_list_records_no_checks_and_exits_zero`
now begins with the `--list` call and its two assertions. The test
`empty_a_task_with_no_check_exits_zero_with_an_empty_list`, which held nothing else of its own, is deleted.
