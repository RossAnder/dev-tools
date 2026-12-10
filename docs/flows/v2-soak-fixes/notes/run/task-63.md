Status: done — /backlog now requires 0.31 and backlog-capture degrades on a binary without `flow tracking`

```toml run-note
files_touched = ["claude/skills/backlog-capture/SKILL.md", "claude/commands/backlog.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 63"
result = "pass"
```

## What changed
- claude/commands/backlog.md: minimum version raised to 0.31, `flow tracking` added to the version list.
- claude/skills/backlog-capture/SKILL.md: added the fallback for a binary lacking the verb (mint without asking, leave mode unset, tell user to run `cargo xtask install tomlctl`).
