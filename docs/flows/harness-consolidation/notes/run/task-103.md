Status: done — the output, query and library tests seed stamped repos, schema-8 task stores and the plain names, and all 290 of their tests pass

```toml run-note
files_touched = [
  "tomlctl/tests/array_predicates.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/tests/field_flags.rs",
  "tomlctl/tests/id_aliases.rs",
  "tomlctl/tests/in_process.rs",
  "tomlctl/tests/last_updated_stamp.rs",
  "tomlctl/tests/library_facade.rs",
  "tomlctl/tests/list_grep.rs",
  "tomlctl/tests/list_limited.rs",
  "tomlctl/tests/output_nesting.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/output_trim.rs",
  "tomlctl/tests/payload_toml.rs",
  "tomlctl/tests/updated_stamp.rs",
]

[[deviations]]
what = "Seeded tasks stores lose the root keys and row fields the schema dropped (plan_path, last_import_refs, [policy], deps_note, acceptance), not only the version and the checkpoint shape"
why = "This is the same strip xtask migrate applies (STRIPPED_TASKS_KEYS and STRIPPED_ROW_FIELDS in xtask/src/migrate/mod.rs), so each fixture is the store a migration would leave. No test asserted on those keys"
means = "move any seeded tasks store to schema_version 8 with [[milestones]] and the milestone key"

[[deviations]]
what = "In output_options.rs PLAN_TASKS, the [[checkpoints]] row A merges into the existing [[milestones]] row A, whose rationale it takes"
why = "The fixture held both arrays with the same id. Schema 8 has one array, and a milestone row carries the rationale"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 103"
result = "pass"
```

## What changed

Every edit changes a name, a seeded shape or a stamp. No assertion's meaning changed.

- `array_predicates.rs`, `id_aliases.rs`, `list_limited.rs`, `output_nesting.rs`, `output_trim.rs`: the tasks fixture is at `schema_version = 8`, with no `[policy]`, `plan_path`, `last_import_refs`, `deps_note` or `acceptance`.
- `list_grep.rs`, `library_facade.rs`, `payload_toml.rs`, `in_process.rs`: the same strip. `[[checkpoints]]` is now `[[milestones]]`, and each row has `milestone = "A"`. In `in_process.rs`, `EMPTY_TASKS` is at version 8 too.
- `library_facade.rs`: the review store is `.claude/review/facade.toml` at version 3, with `command = "review"`. The fixture doc comment now says "milestone".
- `field_flags.rs`: the scope review store goes through `scope_review_store_path` at version 3, with `command = "review"`.
- `output_options.rs`:
  - The tasks and plan-tasks fixtures are at schema 8.
  - The review stores are at version 3 under the per-flow `review.toml`, with commands `review` and `review-plan`.
  - The Workflow names are `plan-investigate` and `plan-prove`.
  - `review schedule` takes `--milestone`.
- `capabilities.rs`: the FEATURES copy names `tasks_ready_milestone`.
- `updated_stamp.rs`, `last_updated_stamp.rs`: the bare tempdir each one seeds is stamped with `common::stamp_layout`. `updated_stamp.rs` builds its flow directory with `common::flow_dir`.
- `integration.rs`, `items_dry_run.rs`, `items_get_ids.rs`, `json.rs`, `sweep.rs` needed no change: they named no old name, and their tests passed as they were.

Before the edits, 41 of the row's 290 tests failed. All 41 came from the unstamped refusal, the schema 1 refusal, the old review store names or the old feature name. The last task-check call exits 0, with 22 passes: format, workspace clippy, the rg accept check and this row's nextest run.
