Status: done — removed the two milestone tests whose assertions other tests already make

```toml run-note
files_touched = ["tomlctl/tests/plan_milestone.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 117"
result = "pass"
```

## What changed

`tomlctl/tests/plan_milestone.rs`: deleted `gate_meta_an_old_row_without_the_fields_round_trips_with_its_old_stamp` and `milestone_ui_absent_leaves_the_store_as_it_was`. The helpers they used all keep other callers.

The task check's lint runs without `--all-targets`, so this test file is first compiled by the milestone gate.
