Status: done — the checkpoint's review is started with the architecture lens

```toml run-note
files_touched = ["claude/skills/implement-engine/references/checkpoint.md"]

[[reuse]]
need = "how a forced lens is admitted under the ceiling"
found = "claude/skills/review-engine/references/compose.md, the proposal's admission order"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 27"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/checkpoint.md`, section 3, step 1: the `/review` carrier is now run with `--flow <slug> --lens +architecture` and no scope, and one sentence says a forced lens is admitted right after the floor lenses and under the same ceiling, so a candidate lens is the one that goes. The file already held an earlier task's uncommitted edits to step 4 and after; they are unchanged.
