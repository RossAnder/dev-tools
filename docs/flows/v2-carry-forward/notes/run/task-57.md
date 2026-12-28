Status: done — the owner-record sentence names the `symbol` and the `plan duplicates` help names the change size

```toml run-note
files_touched = ["claude/skills/tomlctl/references/tasks-write.md", "tomlctl/src/cli/types/plan.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 57"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/tasks-write.md`: the sentence on the owner record a commit stamp writes now says the entry also takes a `symbol`, and links `owners.md#writers-and-readers` for the rule.
- `tomlctl/src/cli/types/plan.rs`: the doc comment of the `Duplicates(PlanDuplicatesArgs)` variant now says the command prints how large each milestone's change is. No behaviour changes.
