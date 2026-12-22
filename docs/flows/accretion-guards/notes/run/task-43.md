Status: done — the tomlctl skill's description and When to use now name the owner record

```toml run-note
files_touched = ["claude/skills/tomlctl/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 43"
result = "pass"
```

## What changed

`claude/skills/tomlctl/SKILL.md`: added `owners` to the store list in the frontmatter `description`, and added the owner record to the list of stores in "When to use this skill".
