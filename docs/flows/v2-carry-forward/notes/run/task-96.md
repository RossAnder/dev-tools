Status: done — the pages now agree on when a premise reruns and which picks a cleanup round takes

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/commands/backlog.md",
  "claude/skills/implement-engine/references/checkpoint.md",
]

[[reuse]]
need = "say when a premise verdict stands"
found = "claude/skills/tomlctl/references/plan-probes.md, When a premise verdict stands"
did = "called"

[[reuse]]
need = "say which picked backlog items a cleanup round takes"
found = "claude/skills/implement-engine/references/cleanup.md, section 1"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 96"
result = "pass"
```

## What changed

- `drain.md`, "Committed drift", and `apply-rows.md`, "Anchor premises on a started row": a premise is run again before the next launch once any file outside the flow stores has changed, with a link to the rule.
- `implement-engine/SKILL.md`, Premises row: the skip names a later step for this milestone.
- `reentry.md`, `launch` row: section 3 comes first when its own opening says to run it.
- `backlog.md`: a cleanup round takes the ready and clear items of a promoted group; a larger group is planned instead.
- `checkpoint.md`: the sentence on the lens admission order is removed (12,096 bytes).

The four home pages listed in the task's files (`plan-probes.md`, `run-milestone.md`, `cleanup.md`, `compose.md`) were not edited.
