Status: done — follow-up example row now satisfies the spec rules; budget-dropped backlog items are named to the user

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 49"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/elaborate.md`:

- Follow-up milestone example record: `files` now includes `tests/import.rs`, and `precedent` lists `extend` entries for both files.
- Section 2: after the four-question budget sentence, a backlog item the budget leaves out is named before the question, by id and what it asks for.
