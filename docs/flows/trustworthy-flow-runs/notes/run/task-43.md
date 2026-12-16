Status: done — added the test driving both ui_describe refusals

```toml run-note
files_touched = ["tomlctl/src/tasks/schema.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 43"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- damaged_ui_description"
result = "pass"
```

## What changed
`tomlctl/src/tasks/schema.rs`: new test `a_damaged_ui_description_is_refused_not_dropped` asserting both error messages (not a table; entry not a string). The formatter fixed layout.
