Status: done — the seven skill directories sit under plain names with matching name: lines and the dispatch tests point at them

```toml run-note
files_touched = []

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 78"
result = "pass"
```

## What changed

Nothing new in this run. An earlier attempt had already moved the seven directories, set each SKILL.md `name:` line, and updated lint.rs, catalogue.rs and finding_classes.rs. I verified the state and the task check passed (7 pass).
