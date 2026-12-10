Status: done — added a snapshot test asserting gate_passed true and an accept expected_s

```toml run-note
files_touched = ["tomlctl/tests/tasks_snapshot.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 85"
result = "pass"

[[checks]]
command = "cargo nextest run -E test(/^tasks_snapshot::/)"
result = "pass"
```

## What changed
tomlctl/tests/tasks_snapshot.rs: new test `a_passed_full_gate_and_an_accept_duration_are_asserted`. It seeds a v2 store with `expected_s = 1800` on accept 0, asserts `gate_passed` is absent with no plan store, then writes a plan.toml with a passing full gate round for milestone A and asserts `gate_passed == true` and `expected_s == 1800`. snapshot.rs unchanged.
