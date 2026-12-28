Status: done — `backlog triage` refuses `--dry-run`, `--external` and `--allow-closed` where it used to drop them, and a batch row's refusal names a remedy that works

```toml run-note
files_touched = ["tomlctl/src/cli/types/backlog.rs", "tomlctl/src/backlog/triage.rs", "tomlctl/tests/backlog_write.rs"]

[[provides]]
symbol = "backlog::triage::promotion_target"
path = "tomlctl/src/backlog/triage.rs"
use = "the `promoted_to` value for a `--to` argument or a batch row's `promote` (private to the module)"
changed = "a batch row naming an unknown flow is told to spell the value `external:<REF>`, and one naming a closed flow to promote that item in a call of its own with `--allow-closed`; the flag form's words are unchanged"

[[provides]]
symbol = "assert_triage_conflict"
path = "tomlctl/tests/backlog_write.rs"
use = "prove a `backlog triage` call is refused by the parser as a conflict and writes nothing"
changed = ""

[[reuse]]
need = "resolve a batch row's promotion target with refusals worded for a batch"
found = "tomlctl/src/backlog/triage.rs promotion_target"
did = "extended"

[[reuse]]
need = "assert a refused batch writes nothing and read its error"
found = "tomlctl/tests/backlog_write.rs refused_triage_batch"
did = "called"

[[reuse]]
need = "assert a triage call is a parser conflict"
found = "tomlctl/tests/backlog_write.rs triage_ndjson_conflicts_with_ids_and_mode_flags, inline"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 237"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^backlog_write::(triage|promote)/) | test(/^backlog::triage::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/backlog.rs`: on `triage`, `--dry-run` conflicts with the ids, and
  `--external` and `--allow-closed` conflict with `--ndjson` and with every mode but `--promote`.
  All three are now refused by the parser with exit code 2. `backlog.md` and `backlog-edit.md`
  already describe this, so neither page needed an edit.
- `tomlctl/src/backlog/triage.rs`: `promotion_target` takes where the target was given (the flags,
  or a batch row) in place of two booleans, and words its two refusals for that place.
- `tomlctl/tests/backlog_write.rs`: three new tests. They cover `--dry-run` in the flag form, both
  promote flags beside `--ndjson` and beside each other mode, and both batch refusals. The last one
  also carries out the remedy each message names. The inline conflict check of
  `triage_ndjson_conflicts_with_ids_and_mode_flags` moved into the helper the new tests share, which
  also checks that the store and sidecar are unchanged.

The test run by hand passed all 51 tests it selected. The accept check is the gate's and was not run
here.
