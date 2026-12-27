Status: done — a run note's provides and reuse lists are read, stored on the attempt and counted

```toml run-note
files_touched = [
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 4"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_run_records::a_block_note_records_every_field/)'"
result = "pass"
```

## What changed

- `run_note.rs`: parses `[[provides]]` and `[[reuse]]`. A bad entry is dropped and named in `reason`; the sources loop now shares that one dropping helper (`kept`).
- `schema.rs`: `Provides`, `Reuse` and the `ReuseDid` vocabulary, stored on `Attempt` and omitted while empty. New stamp 12 (`BUILT_SCHEMA_VERSION`), written only when an attempt holds either list. The `use` key is the field `usage` in Rust.
- `run_notes.rs`: copies both lists onto the attempt, prints their counts per row, and makes `NoteRead` and `read_note` `pub(super)`.
- `plan_run_records.rs`: two new tests and the two new row keys in the existing row assertion.
- `plan-run.md`, `plan-store.md`: the dropping rules, printed counts, attempt keys and stamp.
