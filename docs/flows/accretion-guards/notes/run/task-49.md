Status: done — the five open-run sentences now name the duplicates run

```toml run-note
files_touched = [
    "claude/skills/implement-engine/references/run-milestone.md",
    "claude/skills/plan-engine/SKILL.md",
    "claude/skills/plan-engine/references/open-and-challenge.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 49"
result = "pass"
```

## What changed

- `run-milestone.md`: `duplicates:<id>` or `duplicates:` added to the two sentences in the stage section and to the stale `in-progress` rows sentence.
- `plan-engine/SKILL.md`: `duplicates:` added to the re-entry list item.
- `open-and-challenge.md`: `duplicates:` added to the open-runs sentence.
