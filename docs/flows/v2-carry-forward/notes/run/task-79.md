Status: done — removed the repeated empty-expect and removal round-trip test

```toml run-note
files_touched = ["tomlctl/tests/review_plan_records.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 79"
result = "pass"
```

## What changed

`tomlctl/tests/review_plan_records.rs`: deleted `an_empty_expect_and_a_removal_survive_the_store_round_trip`.
`every_target_kind_is_accepted_and_stored_as_json_text` keeps both rows and asserts `expect` and `new`
are stored as their JSON text, so no coverage is lost.
