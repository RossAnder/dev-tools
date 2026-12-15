Status: done — added the null-milestone case to the one-round rule in cleanup.md

```toml run-note
files_touched = ["claude/skills/implement-engine/references/cleanup.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 47"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/cleanup.md`, section 1: after the sentence naming the newest ordinary milestone, added that when `plan checkpoint` prints `null` the flow has no ordinary milestone, any committed cleanup milestone counts as since, nothing is owed, and the stamp comparison is skipped.
