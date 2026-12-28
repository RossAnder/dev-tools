Status: done — the precedent warnings reach unstarted rows added after approval

```toml run-note
files_touched = [
    "tomlctl/src/plan/check.rs",
    "tomlctl/tests/plan_check.rs",
    "claude/skills/tomlctl/references/plan-check.md",
    "tomlctl/src/review/schedule.rs",
    "tomlctl/tests/review_schedule.rs",
]

[[provides]]
symbol = "plan::check rows_being_authored"
path = "tomlctl/src/plan/check.rs"
use = "the rows whose precedent the plan check warns about"
changed = "on an approved plan it now holds the unstarted pending rows added after approval, outside deferred milestones"

[[reuse]]
need = "whether a row was added after the first approval"
found = "tomlctl/src/plan/check.rs added_after_approval, over plan/origin.rs add_entries"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 5"
result = "pass"
```

## What changed

- `check.rs`: on an approved plan, `rows_being_authored` also holds each `pending` row with an empty
  `agent`, added after approval, in a milestone that is not deferred. `plan/extend-outside-files`
  reads the same rows, so it reaches them too. The stale doc comment on `no_precedent_findings` is
  removed.
- `schedule.rs`: a settle row is minted with the `none found:` precedent.
- `plan_check.rs`, `review_schedule.rs`: one test each for the two accept entries.
- `plan-check.md`: the rows of `plan/spec-no-precedent` and `plan/precedent-no-use` say which rows
  are checked.
