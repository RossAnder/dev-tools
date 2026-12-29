Status: done — gate.md and the Commit row now name a finished look that takes the other version

```toml run-note
files_touched = ["claude/skills/implement-engine/references/gate.md", "claude/skills/implement-engine/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 57"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/gate.md`: the bold opening of the paragraph on a finished look that mints rows lists three cases: asks for a change, keeps an old screen, or takes the other version.
- `claude/skills/implement-engine/SKILL.md`: the Commit row of the step table says a look that only landed surfaces, kept old screens or took the other version counts as landed once the gate has passed again.
