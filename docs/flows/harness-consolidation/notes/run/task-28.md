Status: done — merge offer, v1-flow refusal and markdown plan line removed

```toml run-note
files_touched = ["claude/skills/review-v2-engine/references/triage-and-close.md", "claude/skills/review-v2-engine/references/agent-waves.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 28"
result = "pass"
```

## What changed
- agent-waves.md: deleted the `plan: <plan path>` line and reworded the `flow:` paragraph.
- triage-and-close.md: the plan family's close is plan-flow's tiered apply only; removed the v1-flow sentence from step 4.
