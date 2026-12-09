Status: done — a narrow rerun whose failed cases' report time exceeds `rerun_max_s` (default 300) is skipped as `long` with `estimate_s`, any other rerun is capped at that budget, and result.json records `rerun.duration_s` and a row `total_s` over every launch

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/run_dir.rs", "tomlctl/src/gate/runner/report.rs", "tomlctl/src/gates_config.rs", "tomlctl/src/plan/gate/run_dir.rs", "claude/skills/tomlctl/references/gates-config.md", "tomlctl/src/gate/runner/mod.rs", "tomlctl/tests/gate_run_list.rs", "claude/skills/tomlctl/references/gate.md"]

[[deviations]]
what = "ReportCase.duration_s is also read from vitest JSON's per-assertion `duration` (milliseconds), not only from TRX `duration` and JUnit `time`"
why = "The bun/vitest repos from the soak write vitest-json reports. Without it their long failures would never be budgeted. It costs one field read and changes no id"
means = "Add duration_s to ReportCase from TRX duration and JUnit time"

[[deviations]]
what = "The estimate sums the durations the failed cases give and ignores the cases that give none. It is a lower bound, and it is none only when no failed case gives a duration. With no estimate the rerun still runs, under the capped timeout"
why = "A lower bound past the budget still means the rerun should be skipped. Below the budget, the timeout cap still bounds the cost. Requiring every case to carry a duration would switch the skip off for partial reports"
means = ""

[[deviations]]
what = "RerunResult.exit became Option<i64> (JSON null for a skipped rerun), and a skipped rerun writes no <id>.rerun.sh. blocks.txt prints `rerun: <cmd> → skipped: long, estimate <n>s` for it and keeps the `→ exit N; summary` form otherwise"
why = "A skipped rerun has no exit. Writing 0 would read as a pass"
means = ""

[[deviations]]
what = "launch_script now takes a timeout in seconds instead of the ListEntry"
why = "The capped rerun needs a timeout other than the entry's. The entry was used only for timeout_s"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/gate/runner/mod.rs"
summary = "read_report_ids and failed_duration_s each parse the same report file after a failed attempt. A failure that reaches the rerun reads its report twice"
why = "This is cheap for small reports, but a large TRX report is parsed twice. If one read returned both the ids and the case durations, the second parse would go"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 20"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gates_config::tests::/) | test(/^gate::run_dir::tests::/) | test(/^gate::runner::report::tests::/) | test(/^plan::gate::run_dir::tests::/) | test(/^gate_run_list::/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < tomlctl/tests/gate_run_list.rs"
result = "pass"
```

## What changed

Request Q6 granted all three paths: `tomlctl/src/gate/runner/mod.rs`, `tomlctl/tests/gate_run_list.rs` and `claude/skills/tomlctl/references/gate.md`.

- `tomlctl/src/gate/runner/report.rs`: `ReportCase` gains `duration_s: Option<f64>`, read from JUnit `time`, from TRX `duration` (a .NET time span, `[d.]hh:mm:ss[.f]`) and from vitest `duration` in ms. The struct now derives `PartialEq` only, not `Eq`. New `failed_duration_s(path, format)` sums the failed cases' durations. The fixture tests compare cases with durations dropped, and a new test checks the durations themselves.
- `tomlctl/src/gate/runner/mod.rs`: re-exports `failed_duration_s` (granted path; `mod report` is private).
- `tomlctl/src/gates_config.rs`: new `[[gate]]` key `rerun_max_s` (positive integer), with a parse test and a refusal test.
- `tomlctl/src/gate/run_dir.rs`: `DEFAULT_RERUN_MAX_S = 300`. `ListEntry.rerun_max_s` is read and written in list.toml, and written only when set. `RerunResult` gains `duration_s`, `skipped` and `estimate_s`, and `exit` is now optional. `CommandResult.total_s` round-trips through result.json.
- `tomlctl/src/gate/run_list.rs`: before a narrow rerun, the entry's report is read for the failed cases' summed time. If it is over `rerun_max_s`, the rerun is skipped as `long`. Otherwise it runs with `timeout = min(timeout_s, rerun_max_s)`. `total_s` adds the first run, a retry, the rerun, the fix and the run after the fix.
- `tomlctl/src/plan/gate/run_dir.rs`: carries the gate entry's `rerun_max_s` into list.toml.
- `tomlctl/tests/gate_run_list.rs`: two new tests. `rerun_budget_a_long_failed_case_skips_the_rerun` checks the skip, the 401 s estimate, that no rerun script is written, and the blocks line. `rerun_budget_a_short_failed_case_reruns_under_a_capped_timeout` uses a 30 s sleep against a 2 s budget and checks exit 124, the rerun's duration, and that `total_s` equals the run plus the rerun.
- `claude/skills/tomlctl/references/gates-config.md`: the new key, a **The rerun budget** section, and the loader rule. `claude/skills/tomlctl/references/gate.md`: the list.toml key, the rerun step, and the result.json `total_s` and `rerun` fields.
