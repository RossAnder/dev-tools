Status: done — seeding text in write.md now says the schema version is per store

```toml run-note
files_touched = ["claude/skills/tomlctl/references/write.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 62"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/write.md`: the first seeding bullet now reads `schema_version = <n>` (TOML integer, the version below), and the stderr guidance names the store's own current version for `tasks.toml` and `backlog.toml`, 1 for `agents.toml`.
