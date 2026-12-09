Status: done — gate-fix.md and run-milestone.md describe the shared build cap

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate-fix.md", "claude/skills/implement-v2-engine/references/run-milestone.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 59"
result = "pass"
```

## What changed
- gate-fix.md: replaced "the pool runs such rows one at a time" with the `builds` mark and the `max_build_parallel` cap (default 2), no exclusive slot.
- run-milestone.md: added a bullet in the args notes on `builds` and `max_build_parallel`, and extended the pool paragraph with the build cap. Cap name, default and range read from implement-v2-milestone.js.
