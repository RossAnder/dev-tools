Status: done — the duplicate check is asked for `own`, and the report gives each milestone's size and says its own copies

```toml run-note
files_touched = ["claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/implement-engine/references/report.md"]

[[provides]]
symbol = "What to draw on"
path = "claude/skills/implement-engine/references/report.md"
use = "what the debrief says of each committed milestone's size and duplicate figures"
changed = "the debrief gives each milestone's size in one line, and says the duplicate figures whenever more than two copies in shipped code are its own"

[[provides]]
symbol = "1. Dispatch"
path = "claude/skills/implement-engine/references/duplicate-check.md"
use = "the question the duplicate check is asked"
changed = "each duplicate in the note's block now carries `own`"

[[reuse]]
need = "the debrief line for a milestone's size and copies"
found = "claude/skills/implement-engine/references/report.md What to draw on"
did = "extended"

[[reuse]]
need = "ask the check which copies the milestone wrote"
found = "claude/skills/implement-engine/references/duplicate-check.md section 1"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 16"
result = "pass"
```

## What changed

- `duplicate-check.md`, section 1: the question asks for the key `own`, true when the change wrote at least one of the copies and false when every copy was there before it.
- `report.md`, "What to draw on": the duplicate bullet now also gives the milestone's `size` in one line, and says the duplicate figures when more than two copies in shipped code are the milestone's own.
