Status: done — elaborate.md edited for the four findings

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 48"
result = "pass"
```

## What changed

claude/skills/plan-engine/references/elaborate.md: section 1 reads the goal and selects rationale, serves and support; the sent-back section returns kept rows to pending and removes deferred rows with --force; the follow-up section passes --after for unfinished milestones; section 3 adds a backlog items paragraph (closes, promote, reopen); section 6 stages the backlog store when written.
