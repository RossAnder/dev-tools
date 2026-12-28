Status: done — `classify` recognises a source pointer with `convert::site_path`

```toml run-note
files_touched = ["tomlctl/src/backlog/evidence.rs"]

[[reuse]]
need = "cut a position off a path"
found = "tomlctl/src/convert.rs site_path"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 108"
result = "pass"
```

## What changed

`tomlctl/src/backlog/evidence.rs`: `classify` calls `site_path` on the trimmed name and rejects it as a source pointer when the result is shorter, replacing its own digits-after-colon test. Added the test `a_range_after_a_name_is_a_source_pointer`, covering a range, a comma list, a column and a single line.

The file already held uncommitted edits to `resolve_id` and its imports from an earlier task; they are unchanged.
