Status: done — heredoc-less `<<` no longer hides later lines, and libtest option values no longer count as test filters

```toml run-note
files_touched = ["tomlctl/src/plan/run_report.rs"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --lib"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/run_report.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::run_report"
result = "pass"
```

## What changed

`tomlctl/src/plan/run_report.rs`:
- `without_heredoc_bodies` buffers the lines it drops and puts them back when the command ends with a heredoc still unclosed, so they are judged. Quote and `$(( ))` skipping was not added.
- `narrow_test` now uses a new `names_a_test`, which skips the value of `--test-threads`, `--skip`, `--format`, `--color`, `--logfile`, `--report-time`, `--shuffle-seed` and `-Z`.
- New breach cases in the two tests: `rg -n '1 << 20'` and `$((1<<3))` each followed by a build, and `--lib -- --test-threads 1` and `--lib -- --skip x`.
