Status: done — the fold-in table covers every file, both worker bodies ask by it and point at Looking first for a reuse item not granted

```toml run-note
files_touched = ["claude/skills/implement-engine/references/shared-code.md", "claude/agents/plan-worker-deep.md", "claude/agents/plan-worker-lite.md"]

[[provides]]
symbol = "How far to fold in old copies"
path = "claude/skills/implement-engine/references/shared-code.md"
use = "which old copies are folded in, left and named, or asked for"
changed = "the rows cover every file: the middle row is an unfinished task of the same milestone, the last is any other file"
owns = "the rules on copies and shared code"

[[reuse]]
need = "a rule for which old copy's file a worker asks for"
found = "claude/skills/implement-engine/references/shared-code.md How far to fold in old copies"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 38"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/shared-code.md`: reworded the second and third rows of the fold-in table.
- `claude/agents/plan-worker-deep.md`: under Asking the orchestrator, item 1, the table now decides which other old copies' files are asked for; the last Judgement bullet points at Looking first for a reuse item not granted.
- `claude/agents/plan-worker-lite.md`: the same item 1 sentence; the reuse item clause under When to return failed points at Looking first.

Against HEAD, the deep body is 1006 bytes larger and the lite body 1005.

The three edits were made with a short Python script doing exact, single-match byte replacements, not with the Edit tool.
