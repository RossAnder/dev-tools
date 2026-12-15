Status: done — the quiet template test now names problem, an optional field no row holds

```toml run-note
files_touched = ["tomlctl/tests/output_trim.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 32"
result = "pass"
```

## What changed

`tomlctl/tests/output_trim.rs`: in `template_optional_path_is_quiet`, the template changed from `{id} {context}` to `{id} {problem}`. The three assertions are untouched. The task check passed with 3 passes and no failures.
