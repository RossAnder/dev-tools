Status: done — documentation-conventions no longer names the cut skill or docs/plans

```toml run-note
files_touched = ["claude/skills/documentation-conventions/SKILL.md", "claude/skills/documentation-conventions/templates/documentation-conventions.toml.example"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 51"
result = "pass"
```

## What changed
SKILL.md description now says "plans (use `/plan-v2`)"; the template's opt-out example uses docs/flows/**.
