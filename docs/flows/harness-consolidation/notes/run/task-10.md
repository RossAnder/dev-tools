Status: done — implicit flow resolve now drops registry entries whose flow is complete

```toml run-note
files_touched = ["tomlctl/src/flow/resolve.rs", "tomlctl/tests/flow_resolve.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 10"
result = "pass"
```

## What changed

- `tomlctl/src/flow/resolve.rs`: after the registry loads, entries whose slug names a complete flow are filtered out before the active-binding and active-latest steps score them. Step 1 (`--flow`) is untouched. The formatter applied its fix to this file.
- `tomlctl/tests/flow_resolve.rs`: three tests. A complete flow newest in the registry is skipped for active-latest. The same case for active-binding. `--flow` still resolves a complete flow.
