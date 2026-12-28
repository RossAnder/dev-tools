Status: done — plan-records.md names the plan-executor exception to the ban on reading the flow's notes

```toml run-note
files_touched = ["claude/skills/review-method/references/plan-records.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 226"
result = "pass"
```

## What changed

`claude/skills/review-method/references/plan-records.md`, section "What to read": added the sentence giving a `plan-executor` cell the one exception to the ban on `docs/flows/<slug>/notes/`, pointing to step 1 of the `dry-run` method.
