Status: done — the output-options snapshot masks the all-digit lines of a gate run's pid file, and the core group passes on Linux

```toml run-note
files_touched = ["tomlctl/tests/output_options.rs"]

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -- --exact 'output_options::every_case_honours_the_output_options::core' (before the edit)"
result = "fail"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -- --exact 'output_options::every_case_honours_the_output_options::core'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/tests/output_options.rs"
result = "pass"
```

## What changed

Cause confirmed before the fix. The reproducer failed as the task described. A temporary
diagnostic, since removed, listed every snapshot key whose bytes differed between the plain run and
the `--get` run. Only one key differed: `gate-run/c1.pid`, with `2147490\n2147762\n` in one run and
`2147490\n2147730\n` in the other. The second line is the new session's id, which is the
command's pid. No file was present in only one root and nothing else differed.

`tomlctl/tests/output_options.rs`, `snapshot()`: after the walk, each file under `GATE_RUN_DIR`
with the `.pid` extension has its all-digit lines replaced by `<pid>`, with any trailing CR kept.
The line count and every other byte still take part in the comparison, and a file present in
only one root still fails it. The existing masks for datetimes, the copy's root and the Windows
job name are unchanged. On Windows the job-name line is not all digits, so the new mask leaves it
alone and the job mask still covers it. No case of the table and nothing under `tomlctl/src` was
touched.

The file already carried the uncommitted `gate extract` and `gate rerun` cases from an earlier
task in this milestone. I left them as they were.

The clippy compile check was not run separately. The accept check's nextest run compiled the test
target that holds the edit, and the edit is a few lines of regex code.
