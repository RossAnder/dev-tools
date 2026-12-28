Status: done — adding or touching a flow leaves one registry row for it

```toml run-note
files_touched = ["tomlctl/src/flow/active.rs", "tomlctl/tests/flow_active.rs"]

[[provides]]
symbol = "upsert_entry"
path = "tomlctl/src/flow/active.rs"
use = "write a flow's whole registry row"
changed = "other rows of the same flow are dropped, and the new one stands where the first did"

[[reuse]]
need = "drop a flow's other rows"
found = "tomlctl/src/flow/active.rs drop_slug_rows"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 188"
result = "pass"
```

## What changed

- `tomlctl/src/flow/active.rs`: `upsert_entry` and `touch` drop every row of the flow and put one back at the first row's position. `upsert_entry`'s doc comment says so. The `--dry-run` output of both verbs is unchanged.
- `tomlctl/tests/flow_active.rs`: two tests seed a registry holding a flow twice, one for `add` and one for `touch`.
