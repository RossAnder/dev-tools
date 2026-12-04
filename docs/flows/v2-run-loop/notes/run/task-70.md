Status: done — three gate_reap tests added and passing

```toml run-note
files_touched = ["tomlctl/tests/gate_reap.rs"]

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/tests/gate_reap.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --test it"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gate_reap::/)'"
result = "pass"
```

## What changed

`tomlctl/tests/gate_reap.rs` gained three tests. One pins that a rerun removes a stale exit file and reaped mark. One covers a command that cannot start, which must leave EXIT=127. One checks that reap skips pid files with foreign or unsafe tags (the unix own-session case is cfg-gated). All 8 gate_reap tests pass on Windows.
