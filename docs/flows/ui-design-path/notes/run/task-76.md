Status: done — the plan-store.md index entry names every record kind the page documents

```toml run-note
files_touched = ["claude/skills/tomlctl/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 76"
result = "pass"
```

## What changed

`claude/skills/tomlctl/SKILL.md`: the `references/plan-store.md` index entry lists decisions, contracts, approvals, runs, handovers, attempts, gate rounds and acceptances, reports, requests, visual acceptances, looks and duplicates, in place of the six bracketed record names.

The task's one accept check is run by the gate.
