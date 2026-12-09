Status: done — review engine now uses --flow-bounds and review escalation record --index; escalation cut says 2000

```toml run-note
files_touched = ["claude/skills/review-v2-engine/SKILL.md", "claude/skills/review-v2-engine/references/agent-waves.md", "claude/skills/review-v2-engine/references/compose.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 47"
result = "pass"
```

## What changed
- SKILL.md Stage 1: the flow-bound case now calls `review run start --flow-bounds` and states what the verb computes; the hand Follow-up commits paragraph is folded into it.
- compose.md: escalation cut 2000 characters; recording uses `--index <run-dir>/payloads/index-w<n>.json`.
- agent-waves.md: escalation cut 2000 characters.
- survey.md needed no edit (no escalation cut text or hand bounds rule there).
- SKILL.md and compose.md carried other tasks' uncommitted edits; mine sit beside them.
