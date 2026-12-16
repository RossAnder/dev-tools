Status: done — questions.md now says the queued message arrived in the same turn as the picker's result, after it

```toml run-note
files_touched = ["claude/skills/implement-engine/references/questions.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 45"
result = "pass"
```

## What changed
`claude/skills/implement-engine/references/questions.md` line 40: "in the turn after the picker's result" became "in the same turn as the picker's result, after it".
