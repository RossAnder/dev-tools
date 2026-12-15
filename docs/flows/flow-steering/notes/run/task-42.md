Status: done — added "candidates" to OPTIONAL_FIELDS and extended the unmatched-paths test

```toml run-note
files_touched = ["tomlctl/src/output/template.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 42"
result = "pass"
```

## What changed

tomlctl/src/output/template.rs: `"candidates"` added to `OPTIONAL_FIELDS` in sorted place; `template_unmatched_paths_skip_optional_fields_and_repeats` now checks `{candidates.0.id}` over a row with an empty `candidates`.
