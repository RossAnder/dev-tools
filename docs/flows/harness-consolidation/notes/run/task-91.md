Status: done — carriers.rs is rustfmt-clean

```toml run-note
files_touched = ["tomlctl/src/cli/dispatch/tests/carriers.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 91"
result = "pass"
```

## What changed

In `tomlctl/src/cli/dispatch/tests/carriers.rs`, the `test-bootstrap.md` table entry is collapsed to one line, as rustfmt asked. No test content changed. The task check exited 0.
