Status: done — test-author made standalone and fact-ownership names the task and plan stores

```toml run-note
files_touched = ["claude/skills/test-author/SKILL.md", "claude/skills/documentation-conventions/references/fact-ownership.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 50"
result = "pass"
```

## What changed
- test-author/SKILL.md: dropped the /tdd mention, removed the plan-file Verification Commands step and renumbered to 4 steps (halt, fallback and override references updated), pointed the /implement verification mentions at the milestone gate.
- fact-ownership.md: the task and run state row names the flow's task store and plan store.
