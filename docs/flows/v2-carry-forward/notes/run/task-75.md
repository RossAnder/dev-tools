Status: done — Open now names the brief's seven sections, Request first, and says what Request holds

```toml run-note
files_touched = ["claude/skills/plan-engine/references/open-and-challenge.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 75"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/open-and-challenge.md`, section 1: "six sections" became "seven sections" with Request listed first, and one sentence says Request holds the user's own words, copied from the message that opened the plan before the interview starts, and is never reworded.
