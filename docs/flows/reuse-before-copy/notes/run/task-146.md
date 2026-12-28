Status: done — `json set`, `json unset` and both rehearsals get their starting document from one helper

```toml run-note
files_touched = ["tomlctl/src/json.rs"]

[[provides]]
symbol = "json::verify_and_read_json_or_empty"
path = "tomlctl/src/json.rs"
use = "the document a JSON write starts from: sidecar check, then read, a missing file as an empty object unless --no-create"
changed = ""

[[reuse]]
need = "check the sidecar and read the JSON document a write starts from"
found = "tomlctl/src/json.rs read_json_or_empty"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 146"
result = "pass"
```

## What changed

- `tomlctl/src/json.rs`: `read_json_or_empty` became `verify_and_read_json_or_empty`, which takes `&WriteIntegrityArgs`, calls `verify_before_write` and then reads. `mutate_json`, `dry_run_set` and `dry_run_unset` call it. The live write still calls it inside its exclusive lock, after `guard_write_path`. The task check's format step reformatted the file.
