Status: done — the apply-rows accept example now carries the behaviour text `review schedule` writes

```toml run-note
files_touched = ["claude/skills/implement-engine/references/apply-rows.md"]

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/apply-rows.md"
summary = "The prose under 'Read the store and act' (line 132) and the closing paragraph of 'Reproduce fix tasks' (line 183) still say reproduce-status covers every finding the milestone's rows fix, while the verb selects defects alone."
why = "An orchestrator reading these expects cleanup findings in the listing and in the gate's accept check."
proposal = "Say defect where the sentence describes what reproduce-status --flow selects."

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 66"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/apply-rows.md`: in the TOML example of the milestone-wide accept entry, `every finding` became `every defect`, matching the string in `tomlctl/src/review/schedule.rs`.
