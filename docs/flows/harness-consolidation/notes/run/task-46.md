Status: done — shared blocks made platform-neutral and v1-free; parity holds

```toml run-note
files_touched = ["claude/agents/implement-deep.md", "claude/agents/implement-lite.md", "claude/agents/research-deep.md", "claude/agents/research-lite.md", "claude/agents/plan-investigator.md", "claude/agents/plan-worker-deep.md", "claude/agents/plan-worker-lite.md", "scripts/shared-blocks.toml"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 46"
result = "pass"
```

## What changed
- tomlctl-for-agents block (7 agents): `items get <file> <ids>` became `tomlctl review show <ids> --for implementer --slug <slug>`, and the `items list <file>` mention was dropped from the grep sentence.
- file-edits block (4 agents): the Windows/MSYS claim became "Tracked files may be CRLF, ...".
- plan-worker-forbidden-ops (2 workers): removed `import-plan`.
- scripts/shared-blocks.toml: deleted the migration-policy header; reworded "v2 worker" to "plan worker".
