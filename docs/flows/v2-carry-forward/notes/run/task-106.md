Status: done — both measurement page sentences corrected

```toml run-note
files_touched = ["claude/skills/review-engine/references/measurement.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 106"
result = "pass"
```

## What changed

- `claude/skills/review-engine/references/measurement.md`: the plan-outcomes signal row now lists the dispositions `disposition` returns, `author-addressed` and the row's status fallback included. The opening of the plan seeded recall section now says run flows hold plan findings and post-approval changes, with no join built and no `plan-defect` cause recorded.
