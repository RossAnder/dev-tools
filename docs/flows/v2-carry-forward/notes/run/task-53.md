Status: done — the `accept` position is read by the shared `index_of`, now in `run_look.rs`

```toml run-note
files_touched = ["tomlctl/src/plan/request.rs", "tomlctl/src/plan/run_visual.rs", "tomlctl/src/plan/run_look.rs"]

[[provides]]
symbol = "run_look::index_of"
path = "tomlctl/src/plan/run_look.rs"
use = "read a required non-negative whole number from an object of a plan verb's JSON payload"
changed = "a bad `accept` in a `plan request add` change now reads \"must be a non-negative integer\""
owns = "reading the fields of a plan verb's JSON payload"

[[reuse]]
need = "read a u32 position from a payload object"
found = "tomlctl/src/plan/run_visual.rs index_of"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 53"
result = "pass"
```

## What changed

- `run_look.rs`: holds `index_of`, moved from `run_visual.rs` beside `text` and `text_or_empty`, as
  `pub(super)`. Its message is unchanged.
- `run_visual.rs`: imports `index_of`. Its `Row` alias and `Map` import had no other user, so both are
  gone. Nothing a user sees changes.
- `request.rs`: `parse_payload` calls `index_of` when `accept` is present, in place of its own chain. An
  absent `accept` is still allowed, and a null one is still refused. The refusal still opens
  "`accept` must be", but it no longer says that the number is the entry's position counted from 0;
  `plan-request.md` still says so.

Two other readers in `plan/` were left alone: `records.rs` `row_task` and `run_duplicates.rs` `place_of`
read NDJSON rows, report by line number and have different rules for an absent or out-of-range value.

The task check did not select the `plan_request` integration tests, so they were not run here; the
milestone's gate covers them.
