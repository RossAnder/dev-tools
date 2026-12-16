Status: done — handover edits described as the user's in the three docs

```toml run-note
files_touched = ["claude/skills/review-engine/references/plan-flow.md", "claude/skills/review-lenses/lenses/plan-risk.md", "claude/skills/review-method/references/plan-records.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 22"
result = "pass"
```

## What changed
- plan-flow.md: handover joins the user-owned targets; question-tier paragraph says a handover finding with a new value is user tier (asked, applied once accepted), without one question tier.
- plan-records.md: handover row applied once accepted; user and question tier lists name handovers.
- plan-risk.md: a missing or malformed handover is a defect with a `new` value, the user's edit.
