Status: done — the plan check, milestone verbs, views and record targets use the shared lookups, and `--base-link` ignores a hook's git variables

```toml run-note
files_touched = [
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/check/surfaces.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/tests/plan_milestone.rs",
]

[[deviations]]
what = "`tracked_under` calls `git_stdin::git_quiet`, not `git_at` directly"
why = "`git_quiet` starts git through `git_at` and already gives none when git cannot run or fails, which is what the function needs; calling `git_at` would write that handling again"
means = "check.rs's `tracked_under` starts git through `git_at`"

[[provides]]
symbol = "plan::check::tracked_under"
path = "tomlctl/src/plan/check.rs"
use = "whether a path has tracked files under it in the repository at a root"
changed = ""

[[reuse]]
need = "whether a base link has tracked files under it"
found = "tomlctl/src/plan/check.rs tracked_under"
did = "called"

[[reuse]]
need = "run git without a hook's variables, none on failure"
found = "tomlctl/src/git_stdin.rs git_quiet"
did = "called"

[[reuse]]
need = "whether a row or a milestone is committed"
found = "tomlctl/src/tasks/schema.rs TaskRow::is_committed, Store::milestone_committed"
did = "called"

[[reuse]]
need = "find a milestone by id"
found = "tomlctl/src/tasks/schema.rs Store::milestone"
did = "called"

[[reuse]]
need = "the id a premise waits on, and the word for a base premise"
found = "tomlctl/src/tasks/schema.rs premise_target, PREMISE_AT_BASE"
did = "called"

[[reuse]]
need = "a one-line validation refusal"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "refuse an unknown task id"
found = "tomlctl/src/tasks/schema.rs unknown_task"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 74"
result = "pass"
```

## What changed

- `check.rs`: `tracked_under` is `pub(super)` and runs through `git_quiet`, so its list of cleared variables is gone. `milestone_committed` and the private `PREMISE_AT_BASE` are deleted. `premise_finding` reads its id with `premise_target`, and still reports a non-canonical id such as `after:007`. Milestone lookups by id use `Store::milestone`. Users of the check see no change.
- `check/surfaces.rs`: uses `Store::milestone` and `Store::milestone_committed`.
- `milestone.rs`: `check_links_untracked` calls `tracked_under` for each link and keeps its refusal text. `plan milestone add` and `update` now refuse a base link over tracked files even while a hook's variables name another repository or index. `before_slot`, the duplicate-id test, the `--before` update and `milestone_value` use the store's lookups. Lookups that need a position keep `position`.
- `target.rs`, `view.rs`: the private refusals are gone. `plan view --for worker` answers an unknown task through `unknown_task`, with the same kind and message as before.
- `plan_milestone.rs`: a new test exports `GIT_INDEX_FILE` naming an absent file and expects the refusal. It passes with the change; it was not run against the old code.

`check.rs` declared neither `VERDICT_HOLDS` nor `VERDICT_FAILS`, so only `PREMISE_AT_BASE` moved there.

The task check ran its 10 checks and all passed. The rest of the suite is left to the milestone's gate.
