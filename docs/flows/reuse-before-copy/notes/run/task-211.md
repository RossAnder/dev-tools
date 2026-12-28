Status: done — `json set` and `unset` dry runs with `--verify-integrity` check and read under the shared lock

```toml run-note
files_touched = ["tomlctl/src/json.rs", "tomlctl/tests/json.rs"]

[[reuse]]
need = "run a sidecar check and read under the shared lock only when verifying"
found = "tomlctl/src/json.rs handle_get"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 211"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^json::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/json.rs`: the lock policy `handle_get` held inline is now `read_consistently`, which `handle_get`, `dry_run_set` and `dry_run_unset` call. `mutate_json` is unchanged.
- `tomlctl/tests/json.rs`: `json_dry_runs_under_verify_integrity_wait_for_a_writers_lock` holds the writer's lock and confirms that both dry runs time out with `--verify-integrity` and succeed without it.

The narrow run passed 23 of 23 `json` tests.
