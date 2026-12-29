Status: done — apply-rows.md now says the reproduce check covers defects alone in the three named places

```toml run-note
files_touched = ["claude/skills/implement-engine/references/apply-rows.md"]

[[reuse]]
need = "wording for a reproduce check that covers defects alone"
found = "claude/skills/implement-engine/references/drain.md step 6 and SKILL.md step table"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 82"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/apply-rows.md`:

- The opening of "Reproduce check" runs the check when a row of the milestone fixes a defect, skips it where none does, and asks of each fixed defect whether its failure can still occur.
- Under "Read the store and act", `reproduce-status` prints one entry per defect.
- The closing paragraph of "Reproduce fix tasks" says the milestone-wide accept check covers every defect.

The uncommitted change to the accept example's `behaviour` line in this file was there before this task, from task 66.
