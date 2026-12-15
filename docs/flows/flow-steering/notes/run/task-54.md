Status: done — queue semantics now say a parked row is refused focus and parking drops it

```toml run-note
files_touched = ["claude/skills/tomlctl/references/backlog-queue.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 54"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/backlog-queue.md` line 29: `focus` is refused on a `parked`, `dismissed` or `resolved` row, and parking, resolving or dismissing drops it; promoting keeps it.
