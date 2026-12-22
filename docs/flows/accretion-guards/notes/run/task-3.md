Status: done — the worker view prints an Owners list for the entries bearing on a row's files

```toml run-note
files_touched = ["tomlctl/src/plan/view.rs", "tomlctl/tests/plan_view.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 3"
result = "pass"
```

## What changed

- `tomlctl/src/plan/view.rs`: `task_block` prints `Owners` directly after `Generators`, from a new `owner_lines` written to the pattern of `generator_lines`. A malformed owner store prints one line naming the problem and the view still succeeds.
- `tomlctl/tests/plan_view.rs`: two `owner_lines` tests, one for a row an entry bears on and a row none does, one for a malformed store.

Both `after:` premises held before the edit. `concern_owners.rs` carries a crate-level `allow(dead_code)` commented as kept while some function has no caller outside tests; it is outside this task's files and was left as is.
