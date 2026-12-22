Status: done — both plan workers now say what to do with an `Owners` line in their view

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 19"
result = "pass"
```

## What changed

`claude/agents/plan-worker-lite.md` and `claude/agents/plan-worker-deep.md`: the same sentence about the view's `Owners` line was appended to step 2 of the procedure, inside the shared `plan-worker-procedure` block.
