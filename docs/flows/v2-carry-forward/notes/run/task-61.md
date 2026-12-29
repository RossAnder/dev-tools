Status: done — `review run start` refuses `rechecks` naming a run on one milestone

```toml run-note
files_touched = ["tomlctl/src/review/runs.rs", "tomlctl/tests/review_runs.rs", "claude/skills/tomlctl/references/review-runs.md", "tomlctl/src/cli/types/plan.rs"]

[[provides]]
symbol = "review run start"
path = "tomlctl/src/review/runs.rs"
use = "start a review run"
changed = "a `rechecks` naming a run that carries `recheck_milestone` is refused as a validation error"

[[reuse]]
need = "tell whether a stored run reviewed one milestone alone"
found = "tomlctl/src/review/store.rs Run::plan_cover"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 61"
result = "pass"
```

## What changed

- `tomlctl/src/review/runs.rs`: the refusal sits in the minting write, ahead of the digest, so it reads the locked store and writes nothing.
- `tomlctl/tests/review_runs.rs`: `rechecks_is_refused_for_a_run_on_one_milestone` covers the refusal, the unchanged store and a re-check of a whole-plan review.
- `claude/skills/tomlctl/references/review-runs.md`: the small-review paragraph states the refusal.
- `tomlctl/src/cli/types/plan.rs`: the `--milestone` help of `plan emit reproduce-units` says defects.
