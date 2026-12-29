Status: done — each of the four config pages says a path may be written as it is and that an escape still works

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/generated.md",
  "claude/skills/tomlctl/references/gates-config.md",
  "claude/skills/tomlctl/references/design.md",
  "claude/skills/ui-capture/SKILL.md",
]

[[reuse]]
need = "wording that a config path may be written as it is"
found = "claude/skills/tomlctl/references/owners.md, the paths row"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 87"
result = "pass"
```

## What changed

- `generated.md`: the `inputs` row.
- `gates-config.md`: the `paths` row. The `report` row is unchanged.
- `design.md`: the paragraph that opens `Paths and globs are repo-relative`.
- `ui-capture/SKILL.md`: the `paths` row, which names the `shapes` `fixture` glob too.

The sentence is the one in the `paths` row of `owners.md`, shortened to drop the list of cases where an escape is needed.
