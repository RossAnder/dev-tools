Status: done — the wide-check rule is on the planner's page and in the cold reader, and the look examples and UI judging have one home each

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/plan-engine/references/ui-layout.md",
  "claude/skills/implement-engine/references/visual.md",
  "claude/skills/ui-capture/SKILL.md",
  "claude/agents/plan-cold-reader.md",
]

[[provides]]
symbol = "The spec rules"
path = "claude/skills/plan-engine/references/write-and-prove.md"
use = "where an accept check that searches more than its own task's files goes"
changed = "a wide search check goes on the last task that clears it, which needs the others"

[[provides]]
symbol = "What counts"
path = "claude/agents/plan-cold-reader.md"
use = "the kinds of finding a cold reader reports"
changed = "it also reports an accept check placed before the last task that clears it"

[[reuse]]
need = "a look entry example with numbered states"
found = "claude/skills/plan-engine/references/ui-layout.md, section 5, Look entries"
did = "called"

[[reuse]]
need = "which milestones are UI"
found = "claude/skills/plan-engine/references/ui-directions.md, section 1"
did = "called"

[[reuse]]
need = "the placeholders of a rerun template"
found = "claude/skills/tomlctl/references/gate.md, gate rerun"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 176"
result = "pass"
```

## What changed

- `write-and-prove.md`: the bullet on a task that replaces existing behaviour now says a check that searches more than its own task's files goes on the last task that clears it, that this task needs the others, and that an earlier task checks its own files only. The look-entry example is gone, replaced by a link to `ui-layout.md`, section 5. Gate metadata links to `gate rerun` for the placeholders instead of listing three of the five.
- `ui-layout.md`: the opening says the step is only for a milestone whose store row already holds `ui_states`. Section 1 keeps its heading and is one line pointing at `ui-directions.md`, section 1. Section 5 reads the capture decision from the plan's records.
- `visual.md`: the example fix entry names its state `settings-03`.
- `ui-capture/SKILL.md`: the geometry example names its states `settings-03` and `settings-01`.
- `plan-cold-reader.md`: one new bullet under "What counts", "check placed too early". The shared blocks are untouched, and no class was added to `plan check`.
