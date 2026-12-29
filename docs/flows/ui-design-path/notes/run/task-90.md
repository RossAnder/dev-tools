Status: done — the four config pages link to the owners.md row for when a bracket needs an escape

```toml run-note
files_touched = ["claude/skills/tomlctl/references/generated.md", "claude/skills/tomlctl/references/gates-config.md", "claude/skills/tomlctl/references/design.md", "claude/skills/ui-capture/SKILL.md"]

[[reuse]]
need = "tell when a bracket in a path glob needs an escape"
found = "claude/skills/tomlctl/references/owners.md paths row"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 90"
result = "pass"
```

## What changed

On each of generated.md, gates-config.md, design.md and the ui-capture SKILL.md, the half sentence about an escape now links to `owners.md#owners-add`, the heading above the table that holds the `paths` row. The words that say a path may be written as it is are unchanged. owners.md was not edited.
