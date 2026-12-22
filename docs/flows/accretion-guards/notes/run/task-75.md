Status: done — the duplicate check points at replan.md for a minted row's needs

```toml run-note
files_touched = ["claude/skills/implement-engine/references/duplicate-check.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 75"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/duplicate-check.md`, "The fix row": the `files` bullet now says `files` span every copy and the home, and `needs` follows the files, by replan.md, "New tasks".

`claude/skills/implement-engine/references/replan.md` is unchanged by this task. Its "New tasks" section already holds every part of the removed bullet: holders counted only in this milestone or `done`, why a later-milestone holder is excluded, the re-issue of unfinished later holders' `needs` through the audited update, and the exception for an existing path.
