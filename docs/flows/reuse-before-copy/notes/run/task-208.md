Status: done — removing an absent tag from an untagged row leaves it unchanged

```toml run-note
files_touched = ["tomlctl/src/backlog/edit.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 208"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^backlog::edit::/)'"
result = "pass"
```

## What changed

`tomlctl/src/backlog/edit.rs`: `apply_to_row` writes a list field only when the amended entries
differ from the held ones, in place of skipping an empty `Amend`. Added the test
`removing_an_absent_tag_keeps_an_empty_list_and_reports_no_change`.

A stored list that already holds repeats is now deduplicated by an amendment made only of blank
additions, which the earlier skip left alone.

The narrow test run covered the 17 tests of `backlog::edit`, all passing.
