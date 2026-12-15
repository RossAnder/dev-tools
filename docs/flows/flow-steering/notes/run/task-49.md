Status: done — Open's "Put forward for this plan" bullet now records the user's pick with backlog triage --take.

```toml run-note
files_touched = ["claude/skills/plan-engine/references/open-and-challenge.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 49"
result = "pass"
```

## What changed

In `claude/skills/plan-engine/references/open-and-challenge.md`, the "Put forward for this plan" bullet now says that on the user's pick the item is recorded at once with `tomlctl backlog triage <id> --take --expect-status <open|parked>`. That returns a parked item to `open`, so approval promotes it, and it settles a `need` of `decision`. The item is then written into the brief.
