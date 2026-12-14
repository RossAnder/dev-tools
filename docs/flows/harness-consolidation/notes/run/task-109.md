Status: done — layout_stamp tests now build on unstamped_sandbox

```toml run-note
files_touched = ["tomlctl/tests/layout_stamp.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 109"
result = "pass"
```

## What changed
tomlctl/tests/layout_stamp.rs: imports `unstamped_sandbox` in place of `sandbox`, and `unmigrated()` and `a_repo_with_no_flow_data_is_stamped_at_its_first_store` call it. Assertions are unchanged. The task check ran the formatter, which fixed formatting, and the accept check passed.
