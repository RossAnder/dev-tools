Status: done — agents use the new kinds; workers and implementers can give a proposal

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md","claude/agents/plan-worker-deep.md","claude/agents/implement-lite.md","claude/agents/implement-deep.md","claude/agents/verification.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 22"
result = "pass"
```

## What changed
Plan workers: kind list is defect, debt, direction, question; optional `proposal` key in the tangential entry and example. Implementers: same kinds, optional fifth TANGENTIAL field for the fix, example updated. Verification: flaky line uses `defect`. Shared blocks verified identical.
