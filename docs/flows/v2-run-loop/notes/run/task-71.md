Status: done — added three guard tests to gate_base.rs

```toml run-note
files_touched = ["tomlctl/tests/gate_base.rs"]

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gate_base::/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/tests/gate_base.rs"
result = "pass"
```

## What changed

`tomlctl/tests/gate_base.rs`: added `remove_refuses_a_directory_holding_another_repository`, `add_refuses_copy_and_link_paths_outside_the_repo` and `add_refuses_a_non_empty_target`. All 10 tests in the module pass.
