Status: done — deleted the repeated older-holder test from the plan view tests

```toml run-note
files_touched = ["tomlctl/tests/plan_view.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 115"
result = "pass"
```

## What changed

`tomlctl/tests/plan_view.rs`: removed `bind_latest_holder_older_holders_decision_is_listed_not_printed`. `holders_flow` stays, since other tests use it.
