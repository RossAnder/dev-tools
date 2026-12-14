Status: done — verification agent now names its real users and no v1 caller

```toml run-note
files_touched = ["claude/agents/verification.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 47"
result = "pass"
```

## What changed

`claude/agents/verification.md`: description now lists review baselines, the plan review's baseline step, implement's visual capture and ad hoc budgeted command runs; the body line now says a milestone gate runs through `tomlctl gate run-list` and does not dispatch this agent; the implement-agents cross-reference was dropped.
