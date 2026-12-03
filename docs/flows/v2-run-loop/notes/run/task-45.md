Status: done — the gate verbs print their reports through the lenient write emitter, and the output-options core group passes

```toml run-note
files_touched = ["tomlctl/src/gate/base.rs", "tomlctl/src/gate/reap.rs", "tomlctl/src/gate/run.rs"]

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/gate/base.rs tomlctl/src/gate/reap.rs tomlctl/src/gate/run.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -j 1 -- --exact 'output_options::every_case_honours_the_output_options::core'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/base.rs`: `gate base add` and `gate base remove` print their reports with `print_json_compact` instead of `print_json_line`.
- `tomlctl/src/gate/reap.rs`: `gate reap` prints its report the same way.
- `tomlctl/src/gate/run.rs`: `gate run` prints its report the same way. It writes `<id>.pid` and `<id>.exit` before it prints, so a shaping failure, which is now a stderr warning, leaves the same files as a clean run.

`print_json_compact` hands a shaping failure to `compact_lenient`, which prints the unshaped report, warns on stderr and returns `Ok`. This is the suggested means. The report keys are unchanged. `tomlctl/tests/output_options.rs` needed no edit: the gate cases stay marked as writes, and the job-name mask was already there.

I did not run the accept check before editing. The outcome names no failure for it to reproduce, and the failure follows from `print_json_line` being the strict read emitter (output.rs, `print_json_line` doc comment). Clippy is clean with no warnings, and the core case group passes after the edit.
