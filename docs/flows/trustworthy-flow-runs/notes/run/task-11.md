Status: done — two TRX entries whose reruns differ only by their own report directory now share one rerun

```toml run-note
files_touched = ["tomlctl/src/plan/gate/run_dir.rs", "tomlctl/src/gate/run_list.rs"]

[[deviations]]
what = "The TRX `{report_name}` is now a fixed `report` for every entry instead of the entry id, so a VSTest rerun's only entry-specific text is its report directory (`LogFilePrefix=report` where it was `LogFilePrefix=cN`)."
why = "The runner's key replaces the entry's own report directory with a token. With the id as the prefix, a bare `cN` would also have to be replaced, and a blind replace of `cN` could also change a test filter. Each entry already has its own directory, so the prefix no longer needs to tell entries apart. The alternative was a key that also blanks `=cN` after the directory, which is fragile."
means = "detail: replace the entry's own report path (cN.reports/cN) by a fixed token"

[[deviations]]
what = "The accept test sits in the unit tests of tomlctl/src/plan/gate/run_dir.rs. It writes the list with the real writer, then runs it through `crate::gate::run_list`."
why = "The list writer is pub(in crate::plan), so a test in run_list.rs cannot call it. tomlctl/tests/gate_run_list.rs is not among this task's files. A test in run_dir.rs covers the writer's per-entry paths and the runner's key in one place, following the base-list test in plan/gate/list.rs."
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 11"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/run_dir_gives_a_trx_per_project_report_a_directory_its_rerun_writes_to$/) | test(/rerun_dedup_two_entries_with_identical_filled_reruns_launch_one_rerun$/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_list.rs`:
  - `Runner.reruns` is now keyed by `rerun_key(entry, filled)`. For an entry with a TRX report, the key is the filled rerun with the entry's own report directory replaced by `{own_report}`. The directory is matched with either separator, as written raw and as escaped inside single quotes, which are the forms `fill_report_args` writes.
  - `RanRerun` now records the report path of the entry that ran the rerun.
  - When a later entry reuses that rerun, its own first-run report is moved aside to `<report>.first`, the same as for a rerun it runs itself, through the new helper `set_report_aside`. The new helper `copy_report` then copies the rerun's report into the entry's own report directory.
  - Passed ids reach the later entry's `.log.passed` as before, from the shared facts.
- `tomlctl/src/plan/gate/run_dir.rs`:
  - The TRX report is now `cN.reports/report`, using the `TRX_REPORT_NAME` const, so the directory is the only per-entry text in the rerun. The comment explains this.
  - The existing TRX test now expects `LogFilePrefix=report`.
  - New test `two_dotnet_entries_failing_one_test_rerun_it_once`: two `dotnet test` entries, a gate and an accept, both fail `Ns.Calc.Adds`. The written reruns differ by their report directories, yet the rerun launches once. Both rows end flaky, `c2` writes no `rerun.sh`, `c2.reports` holds the rerun's report, `c2.reports.first` holds c2's first report, and `c2.log.passed` names the test.

A limitation: a later entry copies the report from the first entry's report path. If the first entry then ran a `fix` form and rewrote that report before the later entry ran, the copy would be the fixed attempt's report. A TRX test entry has no `fix` form in practice, and the shared facts and log stay the rerun's either way.

The design note docs/flows/v2-soak-fixes/design/gate-rules.md:125 still describes VSTest's prefix as `<id>`. It belongs to another flow's record, so I left it unchanged.
