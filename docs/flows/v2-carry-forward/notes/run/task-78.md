Status: done — three repeated tests in plan_view.rs removed or folded

```toml run-note
files_touched = ["tomlctl/tests/plan_view.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 78"
result = "pass"
```

## What changed

`tomlctl/tests/plan_view.rs`:

- Removed the view-time store read test and the task-bind fix-row test.
- Cut the writes-build view test down to its empty-check case and renamed it `an_accept_with_no_check_prints_none_yet_and_no_writes_build_line`.
- In `worker_view_prints_run_by`, the first two expected strings now open with the `Check:` line.

The task check applied the formatter's fix to the file and exited 0.
