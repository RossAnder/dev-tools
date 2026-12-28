Status: done — removed `Claims::by_row` and the module's dead-code allowances

```toml run-note
files_touched = ["tomlctl/src/plan/claims.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 222"
result = "pass"
```

## What changed

`tomlctl/src/plan/claims.rs`: deleted `Claims::by_row` with its doc comment and `#[allow(dead_code)]`, deleted the module-level `#![allow(dead_code)]` and the blank line after it, and dropped `BTreeMap` from the `std::collections` import.
