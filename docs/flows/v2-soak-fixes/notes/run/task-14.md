Status: done — plan drift lists stale approval and task stamps with a patch-id replacement and reports ok false

```toml run-note
files_touched = ["tomlctl/src/plan/drift.rs", "tomlctl/tests/plan_drift.rs", "claude/skills/tomlctl/references/plan-engine.md"]

[[deviations]]
what = "One stale_stamps entry per distinct commit, carrying approval (bool) and tasks (row ids), with replacement absent when there is no unique patch-id match"
why = "A milestone commit is stamped on many rows, so one entry per row would repeat the same commit and replacement; an absent key matches the report's existing style (uncommitted_files is absent when not asked for). Alternatives: one entry per stamp (noisier), replacement null (also fine for --get)"
means = "Shape of stale_stamps, unspecified by the spec"

[[deviations]]
what = "A replacement is given only when exactly one commit on HEAD's first-parent history since the stamp's merge-base matches its patch-id; only the newest approval is checked"
why = "Two matches (a revert and re-apply with identical patches) would make the candidate a guess. Older approvals are not the drift baseline, and plan approve --amend would otherwise never clear them"
means = "Candidate replacement: the matching first-parent commit"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 14"
result = "pass"
```

## What changed

- `tomlctl/src/plan/drift.rs`: `plan drift` now reports `stale_stamps`. The newest approval's commit and each row's non-empty `commit` are resolved (`rev-parse --verify <stamp>^{commit}`). A stamp that resolves but is not an ancestor of HEAD (`git merge-base --is-ancestor`) is listed once per commit, with `approval` and the `tasks` ids that name it. For those commits, `git log -p | git patch-id --stable` is taken, then again over HEAD's first-parent history down to each stamp's merge-base, and a unique match becomes `replacement`. `ok` is `false` while any stamp is listed, and the exit code stays 0. An approval that does not resolve keeps its refusal, and a task stamp that does not resolve is skipped as before.
- `tomlctl/tests/plan_drift.rs`: three tests.
  - A real `git rebase --onto` of the approval and a task commit lists both, each with its rebased commit as the replacement.
  - An abandoned commit, stamped in abbreviated form, is listed in full with no replacement. A stamp on HEAD and one that does not resolve are not listed.
  - When every stamp is on HEAD, `stale_stamps` is empty and `ok` is true.
- `claude/skills/tomlctl/references/plan-engine.md`: the `plan drift` section documents `stale_stamps`, its keys and how to re-stamp. The file's other diff hunks come from sibling tasks.

## Checks

This is a restart. The earlier attempt's edits were already in place and complete, so this run reviewed them and made the task check again. It exited 0 with all five checks passing, including the accept check (`plan_drift::.*stale`) and the dispatch tests. The earlier attempt's failure on the `backlog.md` line ceiling no longer occurs.
