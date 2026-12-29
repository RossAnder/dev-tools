Status: done — the two failing-lint tests are now one

```toml run-note
files_touched = ["tomlctl/tests/plan_task_check.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 116"
result = "pass"
```

## What changed

`tomlctl/tests/plan_task_check.rs`: the outcome and `result.json` assertions of `task_result_file_sits_beside_the_runners_result_and_leaves_it_alone` moved to the end of `lint_a_failure_is_reported_and_fails_the_call`, and the former test is deleted.
