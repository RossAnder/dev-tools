Status: done — three engine pages now point at, or say in full, the rule they repeat

```toml run-note
files_touched = ["claude/skills/apply-engine/SKILL.md", "claude/skills/implement-engine/references/finish-reentry.md", "claude/skills/implement-engine/references/area-cleanup.md"]

[[reuse]]
need = "what a precedent entry may say and how its warnings are settled"
found = "claude/skills/plan-engine/references/prove.md, section 4a"
did = "called"

[[reuse]]
need = "binding a user's answer to the other rows it settles"
found = "claude/skills/implement-engine/references/questions.md, step 3"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 37"
result = "pass"
```

## What changed

- `claude/skills/apply-engine/SKILL.md`, step 6, "Precedent": the wording of what a `precedent` entry may say is replaced by a link to prove.md section 4a, which also covers the `plan/precedent-no-use` and `plan/extend-outside-files` warnings. The timing, both commands and the record file's contents are unchanged.
- `claude/skills/implement-engine/references/finish-reentry.md`, "Parked rows at the next invocation": an answer that settles other unfinished rows is also bound to them, by questions.md step 3.
- `claude/skills/implement-engine/references/area-cleanup.md`, section 2: the survey's question now says `own` is false for every duplicate.
