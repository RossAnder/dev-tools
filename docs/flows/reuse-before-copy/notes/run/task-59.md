Status: done — `An open survey` now leaves a survey whose agent returned without a whole note open for the next pick

```toml run-note
files_touched = ["claude/skills/implement-engine/references/reentry.md"]

[[provides]]
symbol = "An open survey"
path = "claude/skills/implement-engine/references/reentry.md"
use = "settle an open survey run at re-entry"
changed = "a survey whose agent returned in this session without a whole note stays open for the next pick; only one another session started an hour ago or longer is abandoned"

[[reuse]]
need = "what follows a survey that left no whole note"
found = "claude/skills/implement-engine/references/area-cleanup.md section 2"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 59"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/reentry.md`, `An open survey`: the single "the agent is gone" case is now two. A survey whose agent returned in this session without a whole note is left open, and the next pick dispatches it once more or closes it after a second failure, by area-cleanup.md, section 2. Only a survey another session started an hour ago or longer, with no whole note, is abandoned.

A reader of the page sees that a returned survey is no longer abandoned, so its folder does not become due again with the count of tries started over.

`area-cleanup.md` and `run-milestone.md` already agree with this and were not changed by this task.
