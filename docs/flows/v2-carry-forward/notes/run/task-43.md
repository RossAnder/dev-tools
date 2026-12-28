Status: done — `fill` searches only the form's own text for placeholders

```toml run-note
files_touched = ["tomlctl/src/plan/task_check.rs"]

[[reuse]]
need = "fill a form's placeholders without reading the filled names"
found = "tomlctl/src/plan/task_check.rs fill"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 43"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(fill_quotes_and_repeats_per_file)'"
result = "pass"
```

## What changed

`tomlctl/src/plan/task_check.rs`: `fill` splits the form on `{files}`, replaces `{file}` within each piece, then joins the pieces with the quoted list, so text inside a substituted file name is never treated as a placeholder. Whether to repeat per file is decided from the original form. `fill_quotes_and_repeats_per_file` gained cases with names holding `{file}` and `{files}`, for a `{files}` form, a `{file}` form and a form with both. The task check's formatter rewrapped one of the new assertions.
