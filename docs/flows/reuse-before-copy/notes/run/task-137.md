Status: done — json set and unset rehearsals refuse a sidecar mismatch as the live write does

```toml run-note
files_touched = ["tomlctl/src/json.rs", "tomlctl/tests/json.rs"]

[[reuse]]
need = "the integrity check a write runs before its read"
found = "tomlctl/src/io.rs verify_before_write"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 137"
result = "pass"
```

## What changed

- `tomlctl/src/json.rs`: `dry_run_set` and `dry_run_unset` call `verify_before_write` before they read. The means' `let _ = integrity` lines were already gone from the working tree.
- `tomlctl/tests/json.rs`: one test compares the error kind and message of each rehearsal with the live write's over a stale sidecar, and asserts the store and sidecar keep their bytes.
