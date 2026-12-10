Status: done — log-read wrapper runners kept in list.toml, cut later phases keep the earlier failure, tree digest covers staged content, record.rs module doc corrected

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/run_dir.rs", "tomlctl/src/plan/gate/run_dir.rs", "tomlctl/src/plan/gate/record.rs", "tomlctl/tests/gate_run_list.rs"]

[[deviations]]
what = "A failed command whose retry, rerun or fix phase is cut records the cut as the row's existing `reason` field (outcome stays fail) and blocks.txt gains a `cut: <reason>` line; a cut rerun also records rerun.skipped = budget|stopped"
why = "The finding asks that the cut phase be recorded without naming where; `reason` already carries the NotRunReason vocabulary, every consumer (task_check, record.rs, the setup-tier check) branches on outcome first, and the blocks parser in plan/gate/blocks.rs skips unknown keys. The alternative, a new field, would have meant a new result.json key and reader for the same fact"
means = "record the cut phase, e.g. rerun.skipped = \"budget\" or a retried phase noted"

[[deviations]]
what = "F100 took the `git diff HEAD --name-only` listing (with --no-renames, plus ls-files --others), falling back to `ls-files --cached` before the first commit, rather than hashing `ls-files -s`"
why = "Keeps one listing for both tree_digest and the fix phase's before/after dirty-file comparison; --no-renames keeps a renamed file's old path in the listing, and an unborn HEAD would make `git diff HEAD` fail"
means = "either listing named in the finding's fix"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 64"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^gate::run_list::tests::|^gate::run_dir::tests::|^plan::gate::run_dir::tests::|^plan::gate::record::|^gate_run_list::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/gate/run_dir.rs`: `InnerReport.format` is now `Option<ReportFormat>`; `list.toml` writes a runner's `format` only when it has one and reads a runner without one as log-read (a present format must still be a known non-console one). The round-trip test now carries a log-read runner.
- `tomlctl/src/plan/gate/run_dir.rs`: `inner_report` keeps every declared inner runner, with no format for one that has neither a declared format nor a report-writing adapter (pytest). The wrapper test now expects pytest in the list with no format.
- `tomlctl/src/gate/run_list.rs`:
  - F87: `inner_ids` skips a runner with no format, so `read_facts`' per-runner `parse_log(.., Some(runner))` fallback adds its ids to the union beside a fresh report.
  - F89: `run_entry` keeps the earlier failure when a retry, narrow rerun, fix script or post-fix run is cut by the budget or a stop. The kept log (`.first.log` or `.unfixed.log`) is moved back over the command's log, the id files are written as usual, and the cut goes into `reason`. Only a first run that was itself cut returns `not_run`.
  - F100: `dirty_listing` lists `git diff HEAD --name-only --no-renames -z` plus untracked files, so staged edits change the digest. Docs updated, and a unit test stages two contents on one HEAD and checks that the digests differ.
- `tomlctl/src/plan/gate/record.rs`: the module doc wording on `--narrow` runs is changed as the finding gives it.
- `tomlctl/tests/gate_run_list.rs`: three new tests. The first covers a rerun cut by `--budget-s` (fail, reason budget, ids kept). The second covers a retry cut by the budget (the first failure and its log kept). The third covers a wrapper whose log-read pytest failure stays in failed_ids and `c1.log.ids` beside a fresh vitest report.

The task check passed after it applied rustfmt to run_list.rs and gate_run_list.rs. All 65 tests in the narrow run passed, new and existing.
