Status: done — the planner's rule gives every place a shared version replaces to a row, and a copy in a file no task holds is asked for

```toml run-note
files_touched = ["claude/skills/plan-engine/references/write-and-prove.md", "claude/skills/implement-engine/references/shared-code.md"]

[[provides]]
symbol = "A shared capability has one owner"
path = "claude/skills/plan-engine/references/write-and-prove.md"
use = "what a planner does so that each place a shared version replaces has a task"
changed = "shared needs are listed before the rows land, every other place is searched for and given to a row, and no constraint may tell a worker to leave a copy unasked"

[[provides]]
symbol = "How far to fold in old copies"
path = "claude/skills/implement-engine/references/shared-code.md"
use = "what happens to an old copy, by who holds its file"
changed = "a copy in a file no task holds is asked for, and named in the note only when the file is not granted"

[[provides]]
symbol = "Choosing the home"
path = "claude/skills/implement-engine/references/shared-code.md"
use = "how to read the owner record when choosing a home"
changed = "names the narrowed and short forms of the owner list"

[[reuse]]
need = "a rule giving each shared capability one owner"
found = "claude/skills/plan-engine/references/write-and-prove.md, section 3"
did = "extended"

[[reuse]]
need = "what happens to an old copy in a file the task does not hold"
found = "claude/skills/implement-engine/references/shared-code.md, How far to fold in old copies"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 14"
result = "pass"
```

## What changed

- `claude/skills/plan-engine/references/write-and-prove.md`: the one-owner rule in section 3 now asks for the list of shared needs before the rows are landed, and has two sub-bullets on the places a shared version replaces and on the forbidden constraint. An uncommitted edit from an earlier task was already in this file and is kept.
- `claude/skills/implement-engine/references/shared-code.md`: the last row of the fold-in table asks for the file; item 1 of "Choosing the home" gives `owners list --touching <path>` and the short `--template` form.
