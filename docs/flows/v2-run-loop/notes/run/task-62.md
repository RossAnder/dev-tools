Status: done — rule batch now reads and guards every granted write first, then writes with rollback on failure

```toml run-note
files_touched = ["tomlctl/src/plan/request.rs"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/plan/request.rs"
result = "pass"
```

## What changed

`tomlctl/src/plan/request.rs`: `copy_write` is replaced by `stage_write`, which reads the staged bytes, runs `guard_write_path` and saves the target's prior bytes. `apply_staged` then writes each target. If one write fails, it restores the targets already written from their prior bytes, or removes ones that did not exist. Rulings stay unstored on failure, as before. The gate-run accept check was not run by me.
