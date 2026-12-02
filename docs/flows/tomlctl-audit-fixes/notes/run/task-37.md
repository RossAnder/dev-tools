Status: done — unheld detail now names folder entries via generated::touching_entries

```toml run-note
files_touched = ["tomlctl/src/generated.rs", "tomlctl/src/plan/check/generated_outputs.rs"]

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/generated::tests::touching_entries_/)'"
result = "pass"
```

## What changed
- generated.rs: added `touching_entries(generator, files)` using the same input-match and `folder_holds` rule as `touched`, plus unit test `touching_entries_names_folder_and_file_entries_only`.
- generated_outputs.rs: the detail's input list comes from the helper; the unused `held` set and imports were removed.
