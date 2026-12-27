Status: done — elaboration now names all three precedent warnings to settle

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 38"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/elaborate.md`: the sentence that says which warnings to settle on the milestone's rows now names `plan/spec-no-precedent`, `plan/precedent-no-use` and `plan/extend-outside-files`, and keeps its link to section 4a of `prove.md`.
