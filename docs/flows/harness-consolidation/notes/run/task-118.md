Status: done — renamed is_v2_flow to has_plan_store and dropped the v1/v2 test names and the unread v1_category fixture key

```toml run-note
files_touched = ["tomlctl/src/tasks/mod.rs", "tomlctl/src/tasks/store.rs", "tomlctl/src/tasks/update.rs", "tomlctl/src/review/schedule.rs", "tomlctl/tests/flow_doctor.rs", "tomlctl/tests/review_schedule.rs", "tomlctl/tests/output_options.rs", "tomlctl/tests/review_query.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 118"
result = "pass"
```

## What changed
- tasks/store.rs, mod.rs, update.rs and review/schedule.rs: `is_v2_flow` is now `has_plan_store`.
- tests/flow_doctor.rs and tests/review_schedule.rs: the two tests are renamed as the spec says.
- tests/output_options.rs: the two `v1_category` lines are deleted.
- tests/review_query.rs: the `v1_category` key is removed from the bound table.

The task check passed with 12 checks. Several of the source files already carried other in-flight edits from earlier tasks, and I left those alone.
