Status: done — removed the apply-constraints and FILE-BUDGET sentence from backlog-capture

```toml run-note
files_touched = ["claude/skills/backlog-capture/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 92"
result = "pass"
```

## What changed
`claude/skills/backlog-capture/SKILL.md`: the "Free" bullet now reads "Free, and the milestone's gate reaches it" and keeps the fix-or-name-the-path advice. The sentence citing `flow-contract-apply-constraints` and its FILE-BUDGET header is gone.
