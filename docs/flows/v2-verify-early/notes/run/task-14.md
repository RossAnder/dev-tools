Status: done — tomlctl gate run-list runs a run directory's list in tier order with retries, narrow reruns, fixes, the build lock, lock wait and budget

```toml run-note
files_touched = [
  "tomlctl/src/gate/run_list.rs",
  "tomlctl/src/gate/run.rs",
  "tomlctl/src/gate/mod.rs",
  "tomlctl/src/gate/reap.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/tests/gate_run_list.rs",
  "tomlctl/tests/it.rs",
  "tomlctl/tests/output_options.rs",
  "claude/skills/tomlctl/references/gate.md",
]

[[deviations]]
what = "The build lock is an OS file lock (std File::try_lock) on <root>/.implement-v2-runs/build.lock, polled every 100 ms"
why = "The spec names a repo-scoped file lock but no path; the git-ignored runs directory under the main root is shared by every runner of the repository, including one run with --cwd in the base tree, and the OS lock is released when its holder dies"
means = ""

[[deviations]]
what = "Attempts of one command reuse its launch id: the first log moves to <id>.first.log before a transient retry and to <id>.unfixed.log before the re-run after a fix; the fix runs as launch id <id>-fix (log <id>.fix.log) and the narrow rerun as <id>-rerun (script <id>.rerun.sh, log <id>.rerun.log)"
why = "So <id>.log, <id>.exit, <id>.log.ids and <id>.log.passed always describe the last full attempt, which is what the gate record reads proofs from and what a block's log line points at"
means = ""

[[deviations]]
what = "list.toml is read as a toml::Table with each key's type checked, not through serde; unknown keys such as keep_going are left unread, and a missing tier reads as suite"
why = "The crate has no serde derive dependency, and gates_config.rs reads its file the same way"
means = ""

[[deviations]]
what = "The verb exits 1 when any command other than a cleanup entry is neither passed (pass, fixed, flaky) nor a skip placeholder; the printed object lists every command whose outcome is not pass, flaky and fixed included, without a tail for those"
why = "The spec fixes the printed object but not the exit code; fixed rows carry the paths the fix changed, and flaky rows feed the backlog step"
means = ""

[[deviations]]
what = "On POSIX the runner installs SIGTERM, SIGINT and SIGHUP handlers that set a flag; the launch poll then ends the running command, the rest are not_run with reason stopped, and the files are written"
why = "The detail asks that a stopped runner leave nothing running on POSIX; a SIGKILL still leaves the session to gate reap, as the reference says"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/extract.rs"
summary = "tail() and write_ids() are duplicated between gate extract and the list runner"
why = "Both write <log>.ids/.passed and a 20-line tail; one helper in the gate module would keep the two forms from drifting"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (each edited file; stdin form for files with mod children)"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^gate_run_list::/) | test(/^gate_reap::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^output_options::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run.rs`: the launch is split out as `launch(dir, id, cmd, timeout, stop) -> Launched {code, duration_s, ended}`, which both `gate run` and the list runner call. `gate run` behaves as before: same files, same report and exit codes.
- `tomlctl/src/gate/run_list.rs` (new): `pub(crate) fn run_list(dir, &RunListOpts) -> Result<RunListResult>` plus the verb wrapper. It reads `<D>/list.toml`. It runs `<D>/<id>.sh` under the shell (`--shell`, or `bash` from PATH, skipping the WSL launcher on Windows) through `launch`. Tiers stop with reason `tier`, and cleanup entries run last and write no block. Skip entries are written as `skip: <command>`. It takes the build lock (`build_lock`), applies the lock wait and the budget, does one transient retry, a narrow rerun for 1 to 10 ids via `fill_rerun`, and a fix then re-run to `fixed`, with `paths` taken from git's modified and untracked files before and after the fix. After a timeout it clears dead-holder locks. It writes `<id>.log.ids` and `<id>.log.passed` with the final ids, taking them from `read_report_ids` for a non-console report. It writes `blocks.txt` in the form `plan run gate --blocks` reads (a fixed outcome is written as a pass line) and `result.json`, and prints one compact object.
- `tomlctl/src/gate/mod.rs`: `run-list` dispatch, and `run_list`, `RunListOpts`, `RunListResult` and `CommandResult` re-exported for the plan group.
- `tomlctl/src/gate/reap.rs` (granted by request Q6): `clear_lock` is now `pub(super)`. Nothing else changed.
- `tomlctl/src/cli/types/cmd.rs`: `GateOp::RunList(GateRunListArgs)` with `--run-dir`, `--shell`, `--cwd`, `--lock-wait-s` and `--budget-s`.
- `tomlctl/tests/gate_run_list.rs` (new, `mod` line in `it.rs`): 14 tests, covering `tier_*`, `timeout_*` (child reaped on POSIX, dead lock removed), `transient_*`, `flaky_*`, `fix_*`, `blocks_*` (read back by `plan run gate`), `lock_*` (two processes never overlap), `lock_wait_*`, `budget_*`, `cwd_*`, `cleanup_*` and `skip_*` (two tests).
- `tomlctl/tests/output_options.rs`: a `gate run-list` write case over a `gate-list-run` fixture directory, with its pid files masked. The name `gate-list` was tried first and rewrote the `plan emit gate-list` verb word as a path, so it was renamed.
- `claude/skills/tomlctl/references/gate.md`: a `gate run-list` section covering flags, list.toml keys, order, per-command steps, files, output and exit.

Request Q6: path `tomlctl/src/gate/reap.rs`, granted.

Windows: the code paths are portable (launcher, job close, shell lookup), but only Linux was run here.
