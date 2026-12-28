Status: done — the two precedent tests are renamed to match the rule they check

```toml run-note
files_touched = ["tomlctl/tests/plan_check.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 50"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_check::(spec_no_precedent_is_not_raised|precedent_use_of_a_row)/)'"
result = "pass"
```

## What changed
`tomlctl/tests/plan_check.rs`: two tests renamed, bodies unchanged.

- `spec_no_precedent_is_not_raised_for_a_deferred_milestone_or_a_row_approved_with_the_plan`
- `precedent_use_of_a_row_approved_with_the_plan_is_checked_only_while_it_is_elaborated`

Both new tests names were run by hand and passed. The accept check is run by the gate.
