Status: done — tomlctl's messages, help, comments and tests call a flow a flow

```toml run-note
files_touched = [
  "tomlctl/src/plan/close.rs",
  "tomlctl/src/plan/open.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/apply.rs",
  "tomlctl/src/review/facade.rs",
  "tomlctl/src/review/fields.rs",
  "tomlctl/src/review/mod.rs",
  "tomlctl/src/review/query.rs",
  "tomlctl/src/review/reconcile.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/review/tier.rs",
  "tomlctl/src/tasks/check.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/tests/plan_records.rs",
  "tomlctl/tests/plan_refusals.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/review_store_v2.rs",
  "tomlctl/tests/review_store.rs",
]

[[deviations]]
what = "Renamed the private helper `v2_plan` in review/add.rs to `flow_plan`, with two test names and a test parameter there"
why = "The detail lists wording only, but the identifiers made the same v1/v2 distinction and every caller is in this task's files; leaving them was the alternative"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/store.rs"
summary = "The function `is_v2_flow` keeps its old name"
why = "It is re-exported from tomlctl/src/tasks/mod.rs, which this task does not hold; a rename such as `has_plan_store` touches that file, tasks/store.rs, tasks/update.rs and review/schedule.rs"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 112"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(an_unmigrated_store_is_refused_naming_the_migration) + test(flow_mode) + test(/^capabilities::/) + test(a_rename_onto_a_removed_rows_ref)'"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"
```

## What changed

- Messages: `require_open` in plan/store.rs says `plan open` is the only verb that gives a flow its
  plan store, and drops the v1 clause. `plan close` refuses a flow with no plan store. `review
  schedule`, `review add` and `review apply` name a flow plainly, or a flow with a plan store. Error
  kinds and exit codes are unchanged.
- Help and comments: the qualifier is gone from the remaining source files. lib.rs, tasks/schema.rs
  and flow/tracking.rs name the current store and run-directory paths. The `closure_findings` comment
  in tasks/check.rs keeps its measurement and drops the document path.
- tasks/schema.rs: the unmigrated-store test loops over an optional version instead of boxed
  closures, which clears the `type_complexity` warning and covers the same two cases.
- Tests: `review_store_v2.rs` moved to `review_store.rs` with its content unchanged, and its `mod`
  line follows. plan_records.rs asserts the new message, plan_refusals.rs uses the slug `open-flow`,
  output_options.rs uses `.claude/rows.toml`, and capabilities.rs loses an unused import.

The task check passed all 32 of its checks, the four named test modules among them. The narrow test
run passed 82 tests. Clippy over all targets exits 0 and no longer warns in this task's files; the
six warnings left are in convert.rs, items/mod.rs and plan/probes.rs, which other tasks hold.
