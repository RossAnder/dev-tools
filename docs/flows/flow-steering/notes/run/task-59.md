Status: done — added `seen` and `edit` to the forbidden backlog writers list in both agent carriers

```toml run-note
files_touched = ["claude/agents/implement-lite.md", "claude/agents/implement-deep.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 59"
result = "pass"
```

## What changed

In both `claude/agents/implement-lite.md` and `claude/agents/implement-deep.md`, the backlog-candidates shared block now reads: Do not run `tomlctl backlog add`, `seen`, `edit`, `relate`, `triage`, `compact`, or `evidence dir`. The two edits are identical, so the block stays byte-identical across carriers.
