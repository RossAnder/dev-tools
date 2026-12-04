Status: done — plan run gate reads gate logs and .ids under the repo's .implement-v2-runs/ as well as the OS temp dir; plan-run.md's audit rule restated; four route/scope tests added

```toml run-note
files_touched = ["tomlctl/src/plan/gate/record.rs", "claude/skills/tomlctl/references/plan-run.md", "tomlctl/tests/plan_run_records.rs"]

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/src/plan/gate/record.rs"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/tests/plan_run_records.rs"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_run_records::/)'"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "tomlctl review reproduce-status --flow v2-run-loop --milestone apply-1 --slug v2-run-loop --expect gone"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/gate/record.rs`: `read_temp_log` became `read_gate_log(source, root)`, accepting a file whose canonical path lies under the canonical OS temp dir or under the canonical `<root>/.implement-v2-runs` (new const `GATE_RUNS_DIR`), still requiring `is_file`. `run` now resolves `root` (`repo_or_cwd_root`) before parsing, so the same rule feeds both the `read_ids` closure given to `gate_blocks::parse` and `keep_tail`, which takes `root` too. Doc comments on both updated.
- `claude/skills/tomlctl/references/plan-run.md`: the `log` paragraph and **Failed ids** name both roots; the `audit` rule now states what `Allowed::command` in `run_report.rs` does (heredoc bodies dropped unless a shell reads them, split, `VAR=value` and `timeout` wrapper dropped, lone `cd` dropped, only default-pattern or gate-holding parts judged, worker check / narrow test / non-gate accept-check segment allowed, verbatim gate only as a worker check).
- `tomlctl/tests/plan_run_records.rs`: added
  - `a_rerun_into_a_run_of_the_other_scope_is_refused` (full `--rerun` into a narrow run, and `--narrow --rerun` into a full round 2, both refused with `pass \`--narrow\` exactly when`, store unchanged);
  - `a_log_under_the_runs_directory_is_kept_and_one_outside_both_roots_is_not` and `failed_ids_come_from_an_ids_file_under_the_runs_directory`, which move `TMP`/`TEMP`/`TMPDIR` inside the sandbox so the sandbox root is no longer under the temp dir (the sandbox otherwise sits in it, which would make the case pass without the fix); setting those variables sends the command to a child process, per `tests/common`;
  - `an_accepted_red_round_goes_on_to_the_commit` (asserts `gate-fix` before the accept record, `commit` after) and `an_id_less_base_waiver_of_a_whole_failure_goes_on_to_the_commit`.

The first nextest attempt failed to compile on `names_a_test` missing in a sibling's in-flight file (not one of mine); the rerun built and all 82 tests in the file passed. The reproduce-status accept check is the gate's.
