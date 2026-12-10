Status: done — is_noise now compares the Outcome enum instead of the "fail" literal

```toml run-note
files_touched = ["tomlctl/src/plan/task_check.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 77"
result = "pass"
```

## What changed

`tomlctl/src/plan/task_check.rs`: `is_noise` tests `result.outcome != Outcome::Fail` in place of `result.outcome.as_str() != "fail"`. The condition now fits on one line. Outcome was already imported. The task check passed with 3 passes and no failures.
