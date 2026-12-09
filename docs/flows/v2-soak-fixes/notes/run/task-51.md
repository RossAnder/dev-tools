Status: done — template-after-select unit test now asserts the extend-selection behaviour and keeps a refusal case

```toml run-note
files_touched = ["tomlctl/src/output.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 51"
result = "pass"
```

## What changed

tomlctl/src/output.rs: in `template_renders_after_select_from_selected_paths_only`, replaced the "not under a --select path" refusal loop with a render of `{id} {ref}` beside `--select id` (extends the selection, renders `1 a`, `2 b`, `3 c`), and a refusal loop asserting a leading-`*` template path (`{*.ref}`) beside `--select` is still refused.
