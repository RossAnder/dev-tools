Status: done — plan-store.md tangential attempt key now names proposal and the [[tangential]] block source

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-store.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 61"
result = "pass"
```

## What changed
claude/skills/tomlctl/references/plan-store.md line 314: the `tangential` row now lists the optional `proposal` and both sources (block `[[tangential]]` entries, older `TANGENTIAL:` lines with no proposal).
