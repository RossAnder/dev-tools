Status: done — a base list runs a shared narrow command once, both rows taking its result, and a failed proof's narrow row names its accept entry

```toml run-note
files_touched = ["tomlctl/src/plan/gate/list.rs", "tomlctl/src/gate/run_list.rs"]

[[deviations]]
what = "The command text is still emitted once per failing command in list.toml; the runner, not the list, makes the second identical entry take the first one's result"
why = "plan run gate --base needs one row per failing command in blocks.txt and result.json, and a skip placeholder would leave the second command without a base answer"
means = "detail: emit the command text once and map both rows to its result"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 10"
result = "pass"
```

## What changed

This run continues the earlier attempt. That attempt failed only because `tomlctl/src/gate/run_list.rs` was not among the task's files. The replan has since added it.

`tomlctl/src/plan/gate/list.rs` (from the earlier attempt, kept as it was):

- B-9e7154f5: `unlisted_source` gives a run row that no full-list entry names the `accept:<task>:<n>` source it was recorded with, and `round:<n>` otherwise. `narrow_unfiltered` uses it, and so do the skip rows of `base_list`.
- Tests `narrow_source_tests::a_failed_proof_row_names_its_accept_entry` and `a_shared_narrow_entry_runs_once_in_the_base_list`.

`tomlctl/src/gate/run_list.rs`:

- B-5621b3ec: in `run_list_resumed`'s main loop, an entry that `same_run` matches against an earlier entry is not run again. To match, the earlier entry must have run or been credited, and the two must share the same command, runner, runners, report and rerun, with neither carrying a fix. The new `reused` gives the entry the earlier row's outcome under its own id, source and tier, and copies the log, id files and rerun log. When an entry's outcome is `fixed`, the tree has changed, so the set of reusable entries is cleared.
- The copying of log, id, qualified-name and assembly files that `Prior::credits` did is now `copy_run_files`, which both paths share.

The task check passed, and both accept tests ran in it. The formatter fixed `run_list.rs`'s layout.
