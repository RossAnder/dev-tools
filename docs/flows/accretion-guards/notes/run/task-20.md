Status: done — ui-inspector carries the research-delivering block and the manifest lists it

```toml run-note
files_touched = ["claude/agents/ui-inspector.md", "scripts/shared-blocks.toml"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 20"
result = "pass"
```

## What changed

- `claude/agents/ui-inspector.md`: the research-delivering block, marker lines included, copied from `claude/agents/plan-investigator.md` directly before the "Read-only, always" section.
- `scripts/shared-blocks.toml`: `claude/agents/ui-inspector.md` added to the files list of the research-delivering block.

The `bash scripts/verify-shared-blocks.sh` guard is left to the gate.
