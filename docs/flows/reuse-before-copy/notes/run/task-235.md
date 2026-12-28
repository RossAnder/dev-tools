Status: done — the env lock module doc no longer lists its users

```toml run-note
files_touched = ["tomlctl/src/test_support.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 235"
result = "pass"
```

## What changed
`tomlctl/src/test_support.rs`: the module doc says tests in any library module share the env lock, without naming which ones. Comment-only edit.
