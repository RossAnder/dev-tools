Status: done — fourteen features registered, `capabilities --require` added, tomlctl bumped to 0.28.0

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/src/cli/types/cmd.rs", "tomlctl/src/cli/dispatch.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md", "tomlctl/Cargo.toml", "Cargo.lock", "claude/skills/tomlctl/SKILL.md"]

[[deviations]]
what = "A missing --require name is reported as a tagged kind=validation error on arg `require`, and blank names in the list (`a,,b`) are ignored rather than reported missing"
why = "The spec fixes exit 1 and the message content but not the error kind; validation matches how other refused invocations are tagged, and an empty segment names nothing a carrier could install"
means = ""

[[checks]]
command = "grep -q '^version = \"0.28.0\"' tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (cmd.rs, tests/capabilities.rs; stdin form for types/mod.rs and dispatch.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^capabilities::require_/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/cli/types/cmd.rs`: `Cmd::Capabilities` is a struct variant with a comma-delimited `--require <NAME,...>`.
- `tomlctl/src/cli/dispatch.rs`: with `--require`, each name is checked against `FEATURES` and `SUBCOMMANDS`; all present prints `{"ok":true}`, any missing fails (exit 1) with one error naming the binary's version, every missing name and `cargo install --path tomlctl`. Without it the document prints as before.
- `tomlctl/src/cli/types/mod.rs`: appended the fourteen features (`path_folder_entries` through `capabilities_require`); no existing name changed.
- `tomlctl/tests/capabilities.rs`: the expected feature list gains the fourteen names, the version pin moves to 0.28.0, and three new cases: `require_lists_every_new_feature`, `require_of_present_names_prints_ok`, `require_of_missing_names_fails_naming_each`.
- `tomlctl/README.md`: sample block version 0.28.0 and the fourteen names in its features array; a row for each in the Feature meanings table, worded from each feature task's outcome and its clap flag names.
- `tomlctl/Cargo.toml` and `Cargo.lock`: 0.28.0, the lock refreshed with `cargo update -p tomlctl --offline` (one-line change).
- `claude/skills/tomlctl/SKILL.md`: a `--require` paragraph and example under the feature-gate section, including that an older binary's clap exit 2 reads as stale, and rows for the new features. The file already held another task's uncommitted edit (the `--omit` example and the header paragraph), left as found.

The `capabilities::require_` accept check builds and is the gate's, so it was not run here; clippy over all targets compiled the new tests clean.
