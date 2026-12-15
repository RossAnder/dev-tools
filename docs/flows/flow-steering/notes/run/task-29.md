Status: done — old backlog flags, keys and kind mapping removed, version 0.33.0

```toml run-note
files_touched = [
  "tomlctl/src/backlog/add.rs", "tomlctl/src/backlog/edit.rs", "tomlctl/src/backlog/dispatch.rs",
  "tomlctl/src/backlog/convert.rs", "tomlctl/src/backlog/schema.rs", "tomlctl/src/backlog/query.rs",
  "tomlctl/src/backlog/check.rs", "tomlctl/src/backlog/fields.rs", "tomlctl/src/cli/types/backlog.rs",
  "tomlctl/tests/backlog_write.rs", "tomlctl/tests/backlog_edit.rs", "tomlctl/tests/backlog_read.rs",
  "tomlctl/tests/backlog_check_batch.rs", "tomlctl/tests/capabilities.rs", "tomlctl/tests/flow_tracking_e2e.rs",
  "tomlctl/tests/output_options.rs", "tomlctl/tests/list_grep.rs", "tomlctl/README.md",
  "tomlctl/Cargo.toml", "Cargo.lock",
]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 29"
result = "pass"
```

Request Q4: fields.rs and list_grep.rs both granted.

## What changed
- `--context` / `--context-file` removed from add and edit (cli types, dispatch, add, edit). A `context` key in a payload, ndjson row, or `--set` is refused naming `problem` (add.rs, fields.rs).
- `settle_kind` now keeps only current kinds; any other name, old ones included, is stored as `unsorted` tagged with the name, with an "unknown backlog kind" advisory. `list --kind` no longer maps old names; `--grep-field context` no longer reads `problem`. `KINDS` removed from schema.rs; convert.rs `current_kind` is private to the conversion.
- check.rs: the stderr verdict note (`say_what_verdicts_ask`, `asks`) removed.
- Version 0.33.0 in Cargo.toml, Cargo.lock, README, capabilities test. README command lines and the dedup/fingerprint text corrected.
- Tests moved to `--set problem=` / `problem` keys; added `a_context_key_is_refused_naming_problem` and `old_names_are_no_longer_mapped`; `old_kind_names_select_nothing` replaces the old-select test; check stderr test now expects empty stderr.
- add_many.rs needed no edit. Only the task check was run; the nextest accept checks run at the gate.
