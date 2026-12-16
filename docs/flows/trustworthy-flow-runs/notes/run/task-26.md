Status: done — added a "No build copies" rule to the forbidden-ops shared block in both workers

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 26"
result = "pass"
```

## What changed
Both worker files gain the same bullet inside the plan-worker-forbidden-ops block, before "No process kills by name": never copy the tree or a crate to build or test; when a sibling's edit breaks the shared tree, note it and return. The shared-block check passes.
