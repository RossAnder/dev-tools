Status: done — plan store reference lists the new gate keys and stamp 9; stale allow and io.rs clippy item cleared

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-store.md", "tomlctl/src/gate/mod.rs", "tomlctl/src/io.rs"]

[[checks]]
command = "grep accept check for pre_gate, not_run, `9`, no allow(unused_imports)"
result = "pass"

[[checks]]
command = "cargo clippy --workspace --locked (no output for io.rs or gate/mod.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on io.rs and gate/mod.rs (stdin)"
result = "pass"
```

## What changed

- plan-store.md: added `pre_gate` round row, `source`/`tier`/`base` command rows, `not_run` outcome (proof only), and stamp `9` ahead of the `8` case. Now 400 lines.
- gate/mod.rs: removed the `allow(unused_imports)`; clippy then flagged `RunListResult` unused, so it was dropped from the re-export.
- io.rs: `is_transient_rename_error` is now a single boolean expression using `cfg!(windows)` for the raw-code check instead of a `#[cfg(windows)]` statement (same result for every input on every platform; a cfg attribute on a tail form would not compile cleanly without a clippy let_and_return hit).
