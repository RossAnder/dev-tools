Status: done — holders and request matching now treat a held folder entry as owning paths beneath it

```toml run-note
files_touched = ["tomlctl/src/plan/holders.rs", "tomlctl/src/plan/request.rs"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/plan/holders.rs"
result = "pass"
```

## What changed
- holders.rs: `holder` uses `claims::owns_folded` for row files and granted items; `forbidden` uses `owns_folded` with `FlowPaths::docs_dir`; the `under` helper is removed. Added two `folder_entry_` tests.
- request.rs: the task's own held files are matched by `already_held` (`owns_folded`); added the `folder_entry_` test.
- The accept check (nextest) is the gate's and was not run.
