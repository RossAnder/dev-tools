Status: done — the Project constraints paragraph no longer forbids the Precedent paragraph's second write

```toml run-note
files_touched = ["claude/skills/apply-engine/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 48"
result = "pass"
```

## What changed

`claude/skills/apply-engine/SKILL.md`, the Project constraints paragraph: "No second write or script follows the call." now reads "No second write or script adds a constraint after the call." No other text changed.
