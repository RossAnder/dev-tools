Status: done — registered the eleven features and bumped tomlctl to 0.29.0

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md", "tomlctl/Cargo.toml", "Cargo.lock", "claude/skills/tomlctl/SKILL.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/tests/capabilities.rs"
result = "pass"
```

## What changed

- `mod.rs`: eleven features appended to `FEATURES`.
- `capabilities.rs`: the expected list gains them and the version pin is 0.29.0.
- `README.md`: version in the sample, the sample's features array, and one table row per feature (the parity test needs one name per row).
- `SKILL.md`: three grouped rows in the feature table. `Cargo.toml` and `Cargo.lock` are at 0.29.0, edited by hand because the lock carried one entry.
- The capabilities nextest and the `--require` run are the gate's, so they were not run here.
- The inserted README table rows and SKILL rows have LF endings in CRLF files. A line-ending normalisation may be wanted.
