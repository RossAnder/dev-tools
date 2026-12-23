Status: done — the output naming and the `[[shapes]]` declaration stand in the ui-capture skill alone, and `--against` is named

```toml run-note
files_touched = [
  "claude/skills/ui-capture/SKILL.md",
  "claude/skills/ui-capture/references/report.md",
  "claude/skills/tomlctl/references/capture.md",
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "tomlctl/README.md",
]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 40"
result = "pass"
```

## What changed

- `claude/skills/ui-capture/SKILL.md`: the naming paragraph holds the example `library-02+dark@800x600` and says which outputs take the name; the references row for `report.md` no longer mentions naming.
- `claude/skills/ui-capture/references/report.md`: the naming sentence is a pointer to the skill.
- `claude/skills/tomlctl/references/capture.md`: the `[[shapes]]` example is replaced by a pointer to the skill's declaration; what the comparison reports stays.
- `claude/skills/tomlctl/SKILL.md`, `claude/skills/tomlctl/references/capabilities.md`, `tomlctl/README.md`: the `capture check` entries name `--against`.
