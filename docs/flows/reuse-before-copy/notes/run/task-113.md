Status: done — two refusals spaced, triage stray keys refused in the shared words, assignments read before wrappers

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/backlog/triage.rs",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/tests/backlog_write.rs",
]

[[reuse]]
need = "refuse a triage row holding unknown keys"
found = "tomlctl/src/items/ndjson.rs check_row_keys"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 113"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(triage_ndjson_names_an_unknown_row_key)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: the `--narrow {round}` and `--base` refusals hold their space again.
- `tomlctl/src/backlog/triage.rs`: `parse_batch` calls `check_row_keys`, so every stray key is named. Added `a_triage_row_with_two_stray_keys_names_both`. The task check applied a format fix to this file.
- `tomlctl/src/agents/audit.rs`: `without_wrappers` tests for an assignment before it tests for a wrapper's name. Added `an_assignment_naming_a_wrapper_is_an_assignment`.
- `tomlctl/tests/backlog_write.rs`: `triage_ndjson_names_an_unknown_row_key` expects `expected one of` in place of `accepted:`.

Request Q10: path `tomlctl/tests/backlog_write.rs` granted.
