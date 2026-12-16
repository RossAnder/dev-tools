Status: done — inspector barred from declaration, capture source, flows and other notes

```toml run-note
files_touched = ["claude/agents/ui-inspector.md", "claude/skills/ui-capture/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 24"
result = "pass"
```

## What changed
- `claude/agents/ui-inspector.md`: Controls section now bars `.claude/ui-capture.toml`, the capture command's source/script/fixtures, `.claude/flows/` and other visual notes under `notes/run/`, and forbids its note to name planted states.
- `claude/skills/ui-capture/SKILL.md`: reworded the Controls sentence so it names no place controls are listed.
