Status: done — a small review's dismissals count as vetoes only on `user` rows

```toml run-note
files_touched = ["tomlctl/src/review/stats.rs", "claude/skills/tomlctl/references/review.md", "claude/skills/review-engine/references/measurement.md"]

[[provides]]
symbol = "plan_outcomes"
path = "tomlctl/src/review/stats.rs"
use = "per plan run tier by disposition and user-veto rate, in `review stats --plan-outcomes`"
changed = "in a run with `recheck_milestone`, a dismissed non-`user` row reads as `dismissed`, not `user-vetoed`"

[[reuse]]
need = "read a dismissed row of a small review as on a draft"
found = "tomlctl/src/review/stats.rs plan_outcomes and disposition"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 98"
result = "pass"
```

## What changed

- `tomlctl/src/review/stats.rs`: `plan_outcomes` holds `after_approval` only for a run with no `recheck_milestone`; the `disposition` doc comment says so; new test `a_small_review_counts_only_user_tier_dismissals_as_vetoes`.
- `claude/skills/tomlctl/references/review.md` and `claude/skills/review-engine/references/measurement.md`: the veto wording names the small review.

The first task check failed on `preflight_table_names_are_reported` (capability `checkpoint_work_left`, which another task's in-flight edit was adding). A second call, after that edit landed in the tree, passed all six checks.
