Status: done — plan next names gate for a full run red only on routed base failures that left a command not run

```toml run-note
files_touched = ["tomlctl/src/plan/next.rs", "tomlctl/tests/plan_run_records.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 90"
result = "pass"
```

## What changed

- `tomlctl/src/plan/next.rs`: the `gate` disjunction now reads `((narrow && Pass) || only_routed) && !stands`, so a full run that only_routed_base settles but gate_passed does not (a non-proof command not_run) gets the gate step instead of commit.
- `tomlctl/tests/plan_run_records.rs`: new test `a_full_run_red_only_on_waived_base_with_a_command_not_run_owes_the_gate`. It records a full run with a waived base failure, rewrites the lint row to `not_run` with no source, and asserts `plan next` prints step `gate`.
