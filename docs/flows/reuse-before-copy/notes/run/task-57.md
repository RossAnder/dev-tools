Status: done — a --copies run now reports prose copies only when the two tell a reader different things

```toml run-note
files_touched = ["claude/skills/review-engine/references/compose.md"]

[[provides]]
symbol = "Copies-only runs"
path = "claude/skills/review-engine/references/compose.md"
use = "how a copies-only review run is composed"
changed = "prose copies that agree are no longer asked for, in the first wave or in a follow-up cell"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 57"
result = "pass"
```

## What changed

`claude/skills/review-engine/references/compose.md`, section `Copies-only runs`:

- The `doc-consolidation` row's question ends `Report a copy only when the two tell a reader different things, and no obsolete docs.`
- A follow-up `doc-consolidation` lens cell keeps that limit as well as its lens and the opening words of its question.

The finding's accept check runs at the gate.
