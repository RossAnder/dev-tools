Status: done — measurement index line and plan-executor envelope row aligned

```toml run-note
files_touched = ["claude/skills/review-v2-engine/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 90"
result = "pass"
```

## What changed
In claude/skills/review-v2-engine/SKILL.md the plan-executor envelope row now reads "L and M first" (no checkpoint-marker ordering), and the measurement.md index line names the signals, thresholds and seeded recall and precision checks instead of v1 baselines. No other line was touched; the file's other uncommitted edits came from earlier tasks.
