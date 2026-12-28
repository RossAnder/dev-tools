Status: done — the parked-row sentence now binds other rows without an inputs answer call

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finish-reentry.md"]

[[reuse]]
need = "how an answer is bound to other rows as a decision"
found = "claude/skills/implement-engine/references/questions.md, step 3"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 47"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/finish-reentry.md`: the sentence on an answer that settles other unfinished rows now points at `questions.md` step 3 from "Then bind the answer" on, says to make no `inputs answer` call, has `why` and `evidence` name the parked task and its note, and binds the other rows only. The existing link is kept, and `questions.md` is unchanged.
