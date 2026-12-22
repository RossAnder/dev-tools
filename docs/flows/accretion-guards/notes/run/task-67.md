Status: done — a duplicate fix row no longer needs a later milestone's row, and the check's prompt reports two-copy duplicates

```toml run-note
files_touched = ["claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/implement-engine/references/replan.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 67"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/references/duplicate-check.md`: the fix row's `needs` bullet now names only the latest holder in this milestone or one already `done`, and gives each unfinished later holder the new row in its own `needs` after the mint. The dispatch prompt, still one line, says two copies are enough to report and that the method's three-site rule does not apply.
- `claude/skills/implement-engine/references/replan.md`: "`needs` follows the files" states the same exception. Its holder listing also selects `milestone`, which the exception needs in order to be applied.
