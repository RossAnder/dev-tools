Status: done — the test_support module doc names `items/mod.rs`

```toml run-note
files_touched = ["tomlctl/src/test_support.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 135"
result = "pass"
```

## What changed

`tomlctl/src/test_support.rs`: the module doc names `items/mod.rs` where it named `items.rs`.
