Status: done — removed seven probe tests that repeat other tests

```toml run-note
files_touched = ["tomlctl/tests/plan_probes.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 77"
result = "pass"
```

## What changed

`tomlctl/tests/plan_probes.rs`: deleted six single-verdict tests whose cases `each_unhealthy_verdict_names_the_control_and_the_rule` covers (vacuous, unsatisfiable, permanently-green, broken on the positive control, broken on a missing undeclared path, guard-alone), and `emit_on_a_missing_store_is_not_found`, which `emit_on_a_flow_with_no_stores_names_plan_open` repeats. `a_guard_that_does_not_hold_is_broken` stays. Nothing was added.
