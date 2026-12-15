Status: done — the dead tomlctl helpers are deleted and these files name no cut command or skill

```toml run-note
files_touched = [
  "tomlctl/src/convert.rs",
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/backlog/add.rs",
  "tomlctl/src/plan/probes.rs",
  "tomlctl/src/query.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/src/cli/dispatch/tests/carriers.rs",
]

[[deviations]]
what = "preview_plan in backlog/add.rs still takes (usize, &AddOutcome) pairs and ignores the index"
why = "Only SkippedRow read the index. Dropping it from the signature also edits the caller in backlog/add_many.rs, which this task does not hold and the outcome does not need."
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/add_many.rs"
summary = "backlog add-many still zips line numbers into preview_plan, which no longer reads them"
why = "The index parameter can go from preview_plan and both callers in one small edit; clippy does not report it."

[[tangential]]
kind = "debt"
area = "tomlctl/src/convert.rs"
summary = "DATE_KEYS still lists first_flagged, which appears in tomlctl/src only in DATE_KEYS itself and in test or query code"
why = "It looks like a field of the cut ledgers. Removing it changes coercion and the write reference, so it needs its own decision."

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 114"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- items::tests backlog::add inputs::tests::ack_and_handle_follow_the_lifecycle"
result = "pass"
```

## What changed

- `convert.rs`: deleted `walk_json_path`, `str_field`, `i64_field` and `i64_field_json`. The module
  header and the `str_field_json` comment no longer refer to them, and the `DATE_KEYS` comment no
  longer cites a skill. The `DATE_KEYS` list is unchanged.
- `items/mod.rs`: deleted `SkippedRow`; `MutationPlan.skipped` is a `Vec<String>` of matched ids.
  The context fixture holds `artifacts.tasks`, which `navigate_finds_nested_value` now reads, and
  the rollback-event fixture names `apply`.
- `backlog/add.rs`: pushes the matched id. The dry-run envelope prints only the length of `skipped`,
  so the output of `backlog add` and `backlog add-many` does not change.
- `plan/probes.rs`: collapsed the nested `if` in `refuse_out_of_store`.
- `query.rs`: the `GroupBy` comment keeps the ordering invariant without the routine it cited.
- `inputs.rs`: the lifecycle test handles its record as `apply`.
- `cli/types/backlog.rs`: the `--area-prefix` help uses `tomlctl/src` paths.
- `carriers.rs`: the parser cases use live skill names. Two accepted cases also had their prose
  changed to suit the new name; each case keeps the phrase shape it tests.

The task check's formatter pass rewrapped `carriers.rs` and `inputs.rs`. Its clippy run printed no
warning. That run covers the library and binaries, not test targets; the gate covers the rest. The
hand-run command passed 62 tests.
