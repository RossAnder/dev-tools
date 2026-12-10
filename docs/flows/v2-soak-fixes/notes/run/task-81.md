Status: done — gates-config.md loader rules now list `close` and its allowed values

```toml run-note
files_touched = ["claude/skills/tomlctl/references/gates-config.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 81"
result = "pass"
```

## What changed
`claude/skills/tomlctl/references/gates-config.md`, "What the loader enforces": the top-level key bullet now names `close`, and the value rules say `close` must be `covered` or `full`.
