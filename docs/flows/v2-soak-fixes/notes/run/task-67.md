Status: done — git-index audit patterns now allow any global option and cover commit and stash

```toml run-note
files_touched = ["tomlctl/src/agents/audit.rs", "claude/skills/tomlctl/references/agents.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 67"
result = "pass"
```

## What changed
- audit.rs: both git default patterns accept any global option before the verb; the verb set gains commit and stash; the test flags `git commit -am x`, `git --no-pager add .` and `git stash`.
- agents.md: the `--pattern` default list names the new verbs and global options.
