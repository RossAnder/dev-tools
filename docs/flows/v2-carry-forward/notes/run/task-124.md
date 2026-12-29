Status: done — apply-rows.md now gives the same condition as plan-engine.md for the store's name in `run_dir`

```toml run-note
files_touched = ["claude/skills/implement-engine/references/apply-rows.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 124"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/apply-rows.md`, under "The units": the clause "when the milestone links more than one store" now reads "when more than one store has units".

What a reader sees differently: the store appears in `run_dir` only when more than one store has units. A milestone that links two stores, only one of which holds a defect its rows fix, is no longer described as naming the store.

`claude/skills/tomlctl/references/plan-engine.md` already said this and was not edited. The other uncommitted changes in apply-rows.md predate this task.
