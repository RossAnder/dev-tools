Status: done — added --array backlog to both items get examples

```toml run-note
files_touched = ["claude/skills/tomlctl/references/query.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 58"
result = "pass"
```

## What changed
claude/skills/tomlctl/references/query.md: both `items get .claude/backlog.toml ...` example lines now end with `--array backlog`.
