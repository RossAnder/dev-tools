Status: done — absent extensionless paths are recorded as file and folder globs, and the TOML-error, store-seed and one-line helpers each have one copy

```toml run-note
files_touched = [
  "tomlctl/src/concern_owners.rs",
  "tomlctl/src/generated.rs",
  "tomlctl/src/gates_config.rs",
  "tomlctl/src/ui_capture.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/review/digest.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/plan/open.rs",
  "tomlctl/src/backlog/evidence.rs",
  "tomlctl/src/plan/run_note.rs",
  "tomlctl/src/convert.rs",
]

[[deviations]]
what = "parse_toml_reason returns toml::Table rather than being generic over serde::de::DeserializeOwned; read_toml_reason wraps the table in a Value"
why = "tomlctl has no direct serde dependency, as the finding's verdict notes, and every caller wants a table. Adding the dependency for one bound was the alternative."
means = "the generic signature in the F131 edit"

[[deviations]]
what = "path_globs gives both globs only when the guess is a folder; an absent path with an extension keeps its single plain glob"
why = "the finding is about extensionless paths, and owner_note_records_the_files_its_owner_is_seen_from in tomlctl/tests/tasks_write.rs pins one glob for an absent page.rs. Giving both for every absent path would change behaviour the finding does not name."
means = "the F114 fix read literally, as covering every absent path without a trailing slash"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 58"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(path_globs_of_an_absent_extensionless_path) | test(folder_entry_above_a_braced_input)'"
result = "pass"
```

## What changed

- `concern_owners.rs`: `path_globs` records an absent path with no extension and no trailing slash as both `bin/tool` and `bin/tool/**`. A trailing slash or the disk still gives one glob. A new unit test creates the path as a file, then as a folder, and checks the entry is touched both times. `load` uses `parse_toml_reason`, `mutate` starts from `schema_seed`, and the private `one_line` is gone.
- `generated.rs`: the braced-input test also drives a nested group and a class holding a comma and a brace. `parse` uses `parse_toml_reason`.
- `io.rs`: new `parse_toml_reason`, which `read_toml_reason` calls. `parse_reason` uses `one_line`.
- `gates_config.rs`, `ui_capture.rs`: parse through `parse_toml_reason`. A malformed config is now reported with its line and reason instead of its line and column.
- `inputs.rs`: `write` seeds a missing store from `schema_seed`.
- `convert.rs`: holds the one `one_line`.
- `plan/view.rs`, `review/digest.rs`, `plan/run_report.rs`, `agents/audit.rs`, `plan/open.rs`, `backlog/evidence.rs`, `plan/run_note.rs`: call it in place of their own copies.

Owner entries already recorded with only the folder glob are not rewritten. One gains the plain glob when its owner is next recorded with that path.

I did not remove the `expand_braces` branches to watch the new test cases fail. The full suite was not run; the milestone gate runs it.
