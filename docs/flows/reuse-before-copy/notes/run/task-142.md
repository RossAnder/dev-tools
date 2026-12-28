Status: done — in-a-flow.md, section 5, says how the backlog items of a removed task row are given back, and the three pages link to it

```toml run-note
files_touched = ["claude/skills/backlog-capture/references/in-a-flow.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/implement-engine/references/area-cleanup.md", "claude/skills/implement-engine/references/finish-reentry.md"]

[[deviations]]
what = "The whole procedure runs before the removal, where elaborate.md reopened after it"
why = "area-cleanup.md must do it before, so that a session that ends part way still finds the row. The other rows are then found by leaving out the rows that are going. The alternative, letting each page choose its side, needs two versions of the check. The cost is that a refused removal leaves the item open, so the section says to promote it again"
means = "none named"

[[deviations]]
what = "The items a milestone drop lists under `warnings` are reopened by a link to backlog.md, `backlog triage`, and lose the `cleanup` tag too"
why = "Their rows are already gone, so the new section does not fit them, and a dropped milestone is not to be sent there. checkpoint.md already links this way"
means = "none named"

[[provides]]
symbol = "Give back the items of a removed row"
path = "claude/skills/backlog-capture/references/in-a-flow.md"
use = "reopen the backlog items a task row closes before `tasks remove` deletes it"
changed = "a cleanup row taken out no longer reopens an item that another staying row of the flow closes; a parked task the user drops now gives its items back"

[[reuse]]
need = "how to give back the backlog items of a removed row"
found = "claude/skills/plan-engine/references/elaborate.md section 3, and claude/skills/implement-engine/references/area-cleanup.md section 6"
did = "extended"

[[reuse]]
need = "how to reopen the items a milestone drop could not"
found = "claude/skills/tomlctl/references/backlog.md, backlog triage"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 142"
result = "pass"
```

## What changed

- `in-a-flow.md`: new section 5. It reads what the row closes, looks for a staying row that closes the same item, reopens the item only when there is none and it is `promoted` to this flow, and gives the reason. It says that `plan milestone drop` does this itself. The opening paragraph names the new part.
- `elaborate.md`: the three commands gave way to one sentence with the link, which also covers a row removed from a milestone sent back.
- `area-cleanup.md`, section 6, step 3: links to the section. It keeps its own parts: before the row goes, the patches named in the reason, the `cleanup` tag taken off, and an item minted for a row that closed none. Section 5 reopens the items under `warnings` by the `backlog triage` reference.
- `finish-reentry.md`: a parked task the user drops gives its backlog items back first, with the answer as the reason. Dropping an apply row goes through the same passage, so it is covered.
