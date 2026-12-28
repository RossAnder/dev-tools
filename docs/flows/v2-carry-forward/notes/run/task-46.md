Status: done — item 1 of the task-check list now names the `dotnet test` run over the task's own test classes

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-task-check.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 46"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan-task-check.md`: added the finding's text at the end of item 1 of
**The list**, inside the item so the later "items 2 and 3" reference stays right. It was checked against
`class_checks` in `tomlctl/src/plan/task_check.rs` and `Recognised::dotnet_class_checks`, and still
holds after task 43's change to `fill`.
