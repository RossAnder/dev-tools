Status: done — the `--ndjson` help says what its rows are, and the two silently dropped flags are now refused

```toml run-note
files_touched = [
  "tomlctl/src/cli/types/plan.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "tomlctl/src/review/runs.rs",
  "tomlctl/tests/review_runs.rs",
  "tomlctl/tests/plan_run_records.rs",
]

[[reuse]]
need = "the help text of a payload source flag"
found = "tomlctl/src/cli/types/shared.rs ndjson_source!"
did = "called"

[[reuse]]
need = "start a review run that is expected to fail, in a test"
found = "tomlctl/tests/review_runs.rs start_fails"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/items/mod.rs"
summary = "The compiler warns that `MutationPlan::new_doc` is never read"
why = "Its readers went in this milestone's uncommitted edits to the file, so each build now prints a dead-code warning"
proposal = "Drop the field and what fills it, in `items/mod.rs`, `backlog/add.rs` and the `output.rs` tests, if no caller is meant to read it"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 221"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(unreviewed_beside_a_given_range_is_refused) or test(an_acceptance_payload_beside_gate_rows_is_refused) or test(nothing_unreviewed_is_refused)'"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/plan.rs`: the `--ndjson` help of `plan run report` and `plan run duplicates`
  now describes the rows up to the point where the shared text on sources follows. `plan run gate --json`
  conflicts with `--ndjson` and `--blocks`; before, clap waived its `requires = "accept"` because
  `--accept` conflicts with those two through their group.
- `claude/skills/tomlctl/references/plan-run.md`: the default of the report's `--ndjson` row is
  "none: only the entries `--include` builds".
- `tomlctl/src/review/runs.rs`: `--unreviewed` conflicts with `--base` and `--head`.
- `tomlctl/tests/review_runs.rs`: `unreviewed_beside_a_given_range_is_refused` tries `--unreviewed`
  with `--base` alone and with `--base` and `--head`, and checks that no store is made.
- `tomlctl/tests/plan_run_records.rs`: `an_acceptance_payload_beside_gate_rows_is_refused` tries `--json`
  with each row source, and checks that the plan store is unchanged.

The new tests were not run against the code before the change.

The dead-code warning on `MutationPlan::new_doc` showed up in the narrow test build. The task check's
clippy run passed with it.
