Status: done — section 5 of the plan-review procedure no longer falls back on errors that only name lost work

```toml run-note
files_touched = ["claude/skills/review-engine/references/plan-flow.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 105"
result = "pass"
```

## What changed

`claude/skills/review-engine/references/plan-flow.md`, section 5: errors naming a lost cell return, a lost verdict or a missing baseline log are stated to be no fallback. The condition for going to section 6 is now every wave settled and `audit` set, unless an error names a follow-up that was not launched. The fallback paragraph after it is unchanged.
