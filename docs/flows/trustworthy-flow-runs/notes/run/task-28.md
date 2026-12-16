Status: done — questions.md and requests.md now state the live check's observation.

```toml run-note
files_touched = ["claude/skills/implement-engine/references/questions.md", "claude/skills/implement-engine/references/requests.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 28"
result = "pass"
```

## What changed
Both files now cite notes/live-check.md: a message sent while a picker is open is queued and reaches the orchestrator after the picker's result, neither interrupting nor lost; the sender's SendMessage returns at once. questions.md keeps the rule to rule requests first and says a polling worker's wait was not tested, so the timeout reading stays an assumption. No rule changed.
