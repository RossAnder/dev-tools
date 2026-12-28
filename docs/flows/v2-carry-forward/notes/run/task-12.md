Status: done — an answer now binds each task it bears on, and a granted accept correction writes its command

```toml run-note
files_touched = ["claude/skills/implement-engine/references/questions.md", "claude/skills/implement-engine/references/requests.md"]

[[provides]]
symbol = "questions.md step 3, the binding rule"
path = "claude/skills/implement-engine/references/questions.md"
use = "bind a user's answer to the asker and each other unfinished task it settles"
changed = "`binds` may hold several task ids, and the decision's wording names no single task"

[[provides]]
symbol = "requests.md accept row and Apply the grants"
path = "claude/skills/implement-engine/references/requests.md"
use = "rule on and apply an accept correction that carries `accept` and `check`"
changed = "a granted `check` is written into the entry at position `accept`; one without `check` is applied from its prose"

[[reuse]]
need = "bind a relayed answer to the tasks it settles"
found = "claude/skills/implement-engine/references/questions.md step 3"
did = "extended"

[[reuse]]
need = "rule on the corrected command of an accept change"
found = "claude/skills/implement-engine/references/requests.md change item table"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 12"
result = "pass"
```

## What changed

`questions.md`: step 3 binds the asker and each other unfinished row the answer settles, gives the list command that finds them, says to report a running row that was not told, and words the decision to hold for every bound task. The intro line and the `binds` bullet match.

`requests.md`: the `accept` row of the ruling table says a grant approves the command an item carries; "Apply the grants" writes it into the named entry. The mention of `binds` in step 2 now covers several task ids.
