Status: done — a minted row's shape holds a precedent, and the scheduled rows' warning is settled before the launch

```toml run-note
files_touched = ["claude/skills/implement-engine/references/replan.md", "claude/skills/apply-engine/SKILL.md", "claude/skills/implement-engine/references/apply-rows.md"]

[[provides]]
symbol = "New tasks"
path = "claude/skills/implement-engine/references/replan.md"
use = "the shape of a minted row, its precedent included"
changed = "every minted row now carries a precedent"

[[provides]]
symbol = "6. Schedule, Precedent"
path = "claude/skills/apply-engine/SKILL.md"
use = "settle plan/spec-no-precedent on rows review schedule minted"
changed = "after the schedule call, rows naming no precedent are settled before the launch"

[[reuse]]
need = "the rule for what a precedent entry holds"
found = "claude/skills/plan-engine/references/write-and-prove.md, section 3"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 13"
result = "pass"
```

## What changed

- `replan.md`, "New tasks": the example row and the sentence listing what every minted row carries now include `precedent`.
- `apply-engine/SKILL.md`, step 6: a "Precedent" paragraph lists the rows with `plan check --milestone` and settles each with `tasks update`.
- `apply-rows.md`, settle drain step 5: a clause pointing to that step.
- `gate-fix.md` and `cleanup.md` are unchanged: each takes its row shape from "New tasks" by link and has no example or list that leaves the key out.
