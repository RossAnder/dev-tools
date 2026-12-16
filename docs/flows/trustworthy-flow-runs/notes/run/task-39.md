Status: done — read bar and audit cover args file and slug reads; failed bullet says control not void

```toml run-note
files_touched = ["claude/agents/ui-inspector.md", "claude/skills/implement-engine/references/visual.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 39"
result = "pass"
```

## What changed
- ui-inspector.md: read bar adds the scratchpad args file and tomlctl/store-reading commands.
- visual.md: audit command gains two `--read-path` flags with explanation; failed bullet now "a control not void that passed".
