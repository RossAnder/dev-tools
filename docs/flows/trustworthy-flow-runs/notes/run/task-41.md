Status: done — extended the no-build-copies bullet in both worker files

```toml run-note
files_touched = ["claude/agents/plan-worker-deep.md", "claude/agents/plan-worker-lite.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 41"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed
The "No build copies" bullet in the plan-worker-forbidden-ops block now also forbids pointing a build at a target directory outside the repository (`--target-dir`, `CARGO_TARGET_DIR`). Both files carry the same text, and shared-block parity passes.
