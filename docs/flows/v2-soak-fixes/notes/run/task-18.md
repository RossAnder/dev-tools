Status: done — gate run-list --resume <prior dir> credits each prior pass with the same command, runner and fix on an equal tree, and reruns the rest

```toml run-note
files_touched = ["tomlctl/src/gate/run_list.rs", "tomlctl/src/gate/run_dir.rs", "tomlctl/src/cli/types/cmd.rs", "tomlctl/tests/gate_run_list.rs", "claude/skills/tomlctl/references/gate.md"]

[[deviations]]
what = "runner and fix are matched through the prior directory's list.toml, joined to the result.json row by id. result.json rows do not record either field"
why = "result.json has never carried runner or fix, so a run written before this change could not be resumed if the match read them from result.json. The list.toml in the same directory always holds both"
means = "design/gate-rules.md#resume: the prior result.json holds a row with the same command, runner and fix"

[[deviations]]
what = "tree_digest now takes a list of run directories to leave out. A resumed run leaves out both its own directory and the prior one, for the digest it compares and for every row digest it takes"
why = "a prior directory that sits inside the work tree and is not ignored would otherwise appear as untracked files in the current digest, so its own passes could never be credited. Under .implement-v2-runs/ the flow-store exclusion already covers it"
means = ""

[[deviations]]
what = "gate/mod.rs is unchanged. The verb calls a private run_list_resumed, and run_list(dir, opts) keeps its signature and delegates with no resume"
why = "plan/task_check.rs, which this task does not hold, builds RunListOpts with every field written out. A new resume field there would have broken its build"
means = "files: tomlctl/src/gate/mod.rs edit"

[[deviations]]
what = "cleanup and skip entries are never credited. Each prior row credits at most one command. A row that was itself credited can be credited again, so resumes chain"
why = "a cleanup must run every time, and a skip runs nothing. The spec did not settle these cases"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 18"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- gate::run_list::tests gate::run_dir::tests"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/cmd.rs`: new `--resume <DIR>` flag on `gate run-list`.
- `tomlctl/src/gate/run_dir.rs`: `CommandResult` gains `credited_from`. It is written to and read from `result.json`, and appears in the compact printed row when set. The round-trip test covers it.
- `tomlctl/src/gate/run_list.rs`:
  - `resume_dir` resolves and reads the prior directory's `list.toml` and `result.json`. It refuses the run's own directory and a missing or unreadable result.
  - `Prior::credits` computes the tree once, before the first command. It credits each non-skip, non-cleanup entry whose prior row passed (`pass`, `fixed` or `flaky`) with the same command, the same runner and fix in the prior list entry, and a `tree` equal to the current one. A tree mismatch, or no tree at all, credits nothing.
  - A credited row copies `<id>.log`, `.log.ids` and `.log.passed` under the new id. It keeps the prior outcome, `duration_s`, summary, ids and tree, and adds `credited_from`. It is used in the main loop before the stop, tier and budget checks, so it spends no budget.
  - The progress feed's `credited_from` is now filled in.
  - `tree_digest` and `excluded` take a list of run directories, and the unit test covers a second directory.
- `tomlctl/tests/gate_run_list.rs`: two new `resume_` tests, run against a git work tree.
  - The first credits `first`. It reruns `second`, whose runner changed, `failing` and a new command, and checks the copied log and id files and the `credited_from` progress entry.
  - The second changes one file, and nothing is credited. It also checks that resuming from the run's own directory is refused.
- `claude/skills/tomlctl/references/gate.md`: documents the `--resume` flag row, a **Resume** paragraph, and `credited_from` in `result.json`, the printed object and `progress.json`.

The task check ran 8 checks: 6 passed outright and 2 format checks were `fixed`, applied by the check itself. Both `resume` accept tests passed, in about 17 s each, so git was present and they were not skipped. The `paths` of the two fixed format checks also listed `claude/skills/tomlctl/references/review-runs.md` and `review.md`. Those are sibling workers' edits that the fix's before-and-after dirty listing picked up, not files this task touched.
