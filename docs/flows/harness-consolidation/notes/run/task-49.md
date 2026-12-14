Status: done — ledger and lumina wording removed from the three skill files

```toml run-note
files_touched = ["claude/skills/research-methods/SKILL.md", "claude/skills/research-methods/references/codebase-review.md", "claude/skills/backlog-clear/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 49"
result = "pass"
```

## What changed

- research-methods/SKILL.md: dedupe and plan-reading wording now names the review store or backlog.
- research-methods/references/codebase-review.md: the sweep note, the dedupe heading and the dedupe bullet now name the review store and backlog (`tomlctl review list`, `tomlctl backlog list`).
- backlog-clear/SKILL.md: the lumina worktree analogy is replaced by one sentence on the run record.
