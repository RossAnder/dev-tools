Status: done — v1_category removed from 26 lens files; edit forms and intent-fidelity wording updated

```toml run-note
files_touched = ["claude/skills/review-v2-lenses/lenses/"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 26"
result = "pass"
```

## What changed
Deleted the `v1_category` line from every lens file. ripple.md and test-gaps.md plan-family edit forms now use `target`, `expect` and `new`. intent-fidelity.md says "bound to a flow with `plan.toml`" and names plan-grounding's goal-coverage. No version bump: `version` is display only and not hashed.
