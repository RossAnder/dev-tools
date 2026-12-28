Status: done — the commit templates, the two gate clauses and the minted-row order each follow one rule

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/replan.md",
]

[[provides]]
symbol = "New tasks"
path = "claude/skills/implement-engine/references/replan.md"
use = "order a minted row against a later milestone's unfinished holder, by the widening list"
changed = "a started later-milestone holder now parks the minted row"

[[reuse]]
need = "how to quote a commit message"
found = "claude/skills/commit-conventions/SKILL.md Step 5"
did = "called"

[[reuse]]
need = "order a row against another holder of its file"
found = "claude/skills/implement-engine/references/replan.md Widening a row from needs_files"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 192"
result = "pass"
```

## What changed

- `finish.md` (two templates), `run-milestone.md` and `elaborate.md`: `<message>` is single-quoted.
- `implement-engine/SKILL.md`: the gate clause of the Visual pass and Finished look rows uses the Commit row's test.
- `replan.md`: New tasks points to the list under "A holder" for a later milestone's unfinished holder. The list itself is unchanged.

`commit-conventions/SKILL.md` and `gate-fix.md` were not edited, as the constraints say.
