Status: done — `plan run duplicates` stores every duplicate of a check or a survey with what became of it

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema_duplicates.rs",
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_duplicates.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/plan-duplicates.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[deviations]]
what = "A block entry without `shipped` or `older`, or with no `copies`, is refused instead of read as false or empty"
why = "The spec does not say what an absent key means. Reading it as false would store a fact the check never gave, and later figures count on these two flags; the cost is a refusal the note's author must answer"
means = "The block's shape in the design section"

[[deviations]]
what = "An outcome row with an unknown key is refused, and unknown task ids are refused with any outcome, not only `fixed`"
why = "The other payload verbs refuse unknown keys, and a stored id the task store lacks is wrong whatever the outcome"
means = "The list of refusals in the detail"

[[deviations]]
what = "`plan/store.rs` is listed in the task's files but is unchanged"
why = "The rule for reading a note is `run_notes::read_note`, already callable from the new module"
means = "The task's file list"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
summary = "The scan of plan sources takes any line starting `class:` that holds a string literal for a finding class, so a record with a `class` key fails it"
why = "`schema.rs` and `schema_duplicates.rs` both bind `class` to a local first to stay clear of it, which nothing in the failure message suggests"
proposal = "Read a `class:` field only inside a `Finding {` literal"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/schema_look.rs"
summary = "Small helpers that put a text into a TOML table are written three times: `put` here, and `put_text` in `tasks/surfaces.rs` and `review/store.rs`"
why = "Each new stored record is tempted to add a fourth; this task inserts through a loop instead"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 5"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_duplicates::/) | test(plan::schema) | test(/^output_options::/) | test(every_test_file_is_a_module)'"
result = "pass"
```

## What changed

- `plan/schema_duplicates.rs` (new): the `[[duplicates]]` row, its `[[duplicates.found]]` rows and the
  three vocabularies.
- `plan/run_duplicates.rs` (new): the verb. It calls `run_note::find_block`, `run_notes::read_note`,
  `run_look::check_keys` and the shared `--ndjson` row readers. All faults of the block's entries and of
  the outcomes come in one refusal. A folder is stored without a leading `./` or trailing `/`, so two
  spellings share a row.
- `plan/schema.rs`: the array, and stamp 13 (`DUPLICATES_SCHEMA_VERSION`). `id_array_value` is now
  visible to the sibling modules.
- `cli/types/plan.rs`, `plan/dispatch.rs`, `plan/mod.rs`: the leaf and its flags.
- `tests/plan_duplicates.rs` (new), `tests/it.rs`, `tests/output_options.rs`: the tests, and the new
  leaf's output case.
- `plan-duplicates.md` (new): the block and the verb. The read verb goes on the same page.
- `plan-store.md`: the stored keys and the stamp.

A duplicate's place `n` is not stored: the rows keep the note's order.

The tomlctl `SKILL.md`, `plan.md` and `plan-run.md` do not name the new leaf or page yet. None of them is
in this task's files.
