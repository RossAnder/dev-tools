Status: done — the comment heading the removed `items apply` entries is deleted

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 236"
result = "pass"
```

## What changed

`tomlctl/src/cli/types/mod.rs`: removed the one comment line in `FEATURES` that described
`--on-stale` on `items apply`, which sat above the comment of the `sweep` entry.
