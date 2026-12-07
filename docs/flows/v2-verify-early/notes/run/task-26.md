Status: done — .claude/gates.toml declares this repository's gate-stamp steps and hook verifiers, written through a granted write request

```toml run-note
files_touched = [".claude/gates.toml"]

[[deviations]]
what = "The two libtest rerun forms keep the step's cargo command up to its `--` and append `--exact {ids}` after it (dispatch-tests drops its `cli::dispatch::tests` filter; plan-corpus keeps `--ignored`), rather than appending a second `-- --exact {ids}` after the whole raw command."
why = "libtest's option parser ends options at `--`, so a second `--` would turn `--exact` into a name filter. The form matches the cargo adapter's own default rerun (`default_rerun` in tomlctl/src/gate/runner/cargo.rs appends ` -- --exact {ids}` once)."
means = "detail: rerun override is the step's raw cargo command followed by '-- --exact {ids}'"

[[deviations]]
what = "Added a cheap-tier entry matching `bash scripts/verify-shared-blocks.sh` and `bash scripts/verify-plan-story-blocks.sh`, which the detail does not list."
why = "Milestone C's gates include `bash scripts/verify-shared-blocks.sh`, and the task's check requires plan check to report no plan/gate-unrecognised finding for this plan's gates."
means = "detail's list of entries"

[[deviations]]
what = "Set `build_lock = true` on the workspace-clippy entry."
why = "The cargo adapter would already put the clippy files form under the lock; stating it keeps the gate itself serialised too, since `gate-stamp.sh run workspace-clippy` compiles but is not recognisable as cargo from its text. Easy to unwind."
means = ""

[[checks]]
command = "test -f .claude/gates.toml && grep -q 'fmt-tomlctl' .claude/gates.toml && grep -q '^fix = ' .claude/gates.toml && grep -q 'cli::dispatch::tests' .claude/gates.toml && grep -q 'cargo clippy --workspace --locked' .claude/gates.toml"
result = "pass"

[[checks]]
command = "tomlctl plan check --slug v2-verify-early (no plan/gate-unrecognised, config not malformed)"
result = "pass"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 26"
result = "pass"
```

## What changed

`.claude/gates.toml` (new; staged under `.implement-v2-runs/v2-verify-early/gates.toml`, written by request Q8, item w1 `granted`):

- `transient`: the rust-lld permission-denied pattern.
- `fmt-tomlctl` and `fmt-glimpse`: tier cheap, paths `tomlctl/**/*.rs` and `glimpse/**/*.rs`. Each has a per-file `files` form that feeds `{file}` to `rustfmt --edition 2024 --check` on stdin and fails when the output contains `Diff in`. Each `fix` form writes `rustfmt --edition 2024 < {file}` back over the file. Because the input comes from stdin, rustfmt never follows `mod` children.
- `workspace-clippy`: tier cheap, `files = "cargo clippy --workspace --locked"` with no placeholder, paths over both crates plus the root `Cargo.toml` and `Cargo.lock`, and `build_lock = true`.
- `dispatch-tests`: runner libtest, a rerun form, and the narrow check `cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests` on the hook's paths.
- `plan-corpus`: runner libtest, with a rerun form.
- Both hook verifiers: tier cheap.

Every `match` is anchored at both ends, so no two entries overlap.

Checked before posting: plan check ran in a scratch git repo holding copies of the flow stores and the staged file, and reported no `plan/gate-unrecognised` and no malformed config. I also ran the format forms through bash. The check form passes on clean files, including `tomlctl/src/lib.rs`, which has `mod` children, and fails on a misformatted copy. The fix form reformats a copy and then the check passes. Fixing a file that declares `mod child;` left `child.rs` untouched. A file that does not parse fails both forms and is left unchanged. After the grant, the accept check passed, plan check against the repository reported no gate-unrecognised finding, and task-check passed. As the detail expects, this milestone's own task checks read the config committed at HEAD, so the entries take effect from the next milestone.
