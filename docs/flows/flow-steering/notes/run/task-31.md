Status: done — version test now expects 0.32.0

```toml run-note
files_touched = ["tomlctl/tests/capabilities.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 31"
result = "pass"
```

## What changed

`tomlctl/tests/capabilities.rs`: `capabilities_version_matches_cargo_toml` now expects `0.32.0`, and its message names the minor bump's contents (new backlog rows, milestone serves and drop, unreviewed review bounds, the plan checkpoint). Nothing else in the file was touched by this task. The task check passed 3 checks, 0 failures.
