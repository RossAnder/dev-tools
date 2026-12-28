Status: done — plan-run.md now lists the leading words the report's audit drops

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-run.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 127"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan-run.md`, the `audit` bullet: the words a command part drops are now given as the leading `time`, `timeout [options] <duration>`, `nice [options]`, `env [options]` and `VAR=value` words that `agents audit` drops, with a link to that section, as the finding's edit states.
