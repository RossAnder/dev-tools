Status: done — the planner, the investigators and the challenger are given the owner record in its short form

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/agents/plan-investigator.md",
  "claude/agents/plan-challenger.md",
]

[[provides]]
symbol = "owners: signal of the challenger prompt"
path = "claude/skills/plan-engine/references/open-and-challenge.md"
use = "give a planning agent the owner record as concern and owner lines, without its source field"
changed = "the challenger prompt now ends with an owners: signal"

[[provides]]
symbol = "Owner record (section 1, Design)"
path = "claude/skills/plan-engine/references/write-and-prove.md"
use = "the one reading of the owner record that Design and the precedent rule of section 3 use"
changed = "the record is read before the directions are drafted, in its short form, not at Write"

[[reuse]]
need = "a short listing of the project's owners"
found = "tomlctl owners list --template"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 10"
result = "pass"
```

## What changed

- `write-and-prove.md`: section 1 reads the owner record in its short form before the directions; the precedent rule of section 3 points at that reading.
- `open-and-challenge.md`: section 4 adds the `owners:` signal to the challenger's prompt and says the record is passed in no other form.
- `plan-investigator.md`: one line naming the command for a lens about existing code.
- `plan-challenger.md`: one bullet saying the `owners:` lines are facts about the code and no argument for keeping its present structure.

The two agent bodies take effect from the next session.
