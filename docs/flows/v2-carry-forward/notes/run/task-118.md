Status: done — removed the redundant no-dropped-key test

```toml run-note
files_touched = ["tomlctl/tests/plan_emit.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 118"
result = "pass"
```

## What changed

`tomlctl/tests/plan_emit.rs`: deleted `narrow_owned_prints_no_dropped_key_when_every_command_is_owned`. The absent `dropped` key is still asserted by `narrow_maps_a_recorded_command_back_after_its_test_is_renamed`, and a gate with no rerun template running whole by `narrow_runs_a_command_whole_without_a_template_ids_or_with_a_quote`. No helper was left unused (the task check passed).
