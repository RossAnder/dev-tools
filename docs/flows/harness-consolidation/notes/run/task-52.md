Status: done — removed the flow-bootstrap agent row and entrypoint paragraph from the tomlctl skill

```toml run-note
files_touched = ["claude/skills/tomlctl/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 52"
result = "pass"
```

## What changed
`claude/skills/tomlctl/SKILL.md`: deleted the quick-reference row dispatching the flow-bootstrap agent and the entrypoint paragraph. The envelope build row and other verb rows are kept.
