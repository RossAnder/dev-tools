Status: done — pytest ERROR lines in the short summary are failed ids; subdir ids pinned; checks only noise from siblings' in-flight edits.

```toml run-note
files_touched = ["tomlctl/src/gate/runner/python.rs", "tomlctl/tests/fixtures/gate_runner/python/pytest-errors.log", "tomlctl/tests/fixtures/gate_runner/python/pytest-subdir.log"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 6"
result = "fail"
```

## What changed
- python.rs: `failed_ids` tracks the short-summary section (from a `=` banner containing "short test summary info" to the next `=` line) and reads `ERROR <id>` there only. Added tests `an_errored_setup_is_a_failed_id` and `ids_are_relative_to_the_start_directory`.
- Two new fixtures: pytest-errors.log and pytest-subdir.log.

The task check returned `noise` for lint and tests: the crate does not compile because of siblings' in-flight edits in tomlctl/src/plan/gate/list.rs (missing `closing_run`, `Closing`, `owned_commands` naming). My tests were therefore not run; the new tests are unverified until the tree compiles.
