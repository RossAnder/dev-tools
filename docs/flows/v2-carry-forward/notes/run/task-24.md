Status: done — the request is copied first, answers add to it, and the read-back goes through every point

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/open-and-challenge.md",
  "claude/skills/dialogue/SKILL.md",
]

[[provides]]
symbol = "1. Open"
path = "claude/skills/plan-engine/references/open-and-challenge.md"
use = "how the request is kept, the interview run and the spec read back"
changed = "the read-back covers the whole request point by point, and asides are kept under Noted for later"

[[provides]]
symbol = "Answers add"
path = "claude/skills/dialogue/SKILL.md"
use = "the rule that an answer adds to what the user asked for"
changed = ""

[[reuse]]
need = "a rule that an answer never replaces the request"
found = ""
did = "new"

[[reuse]]
need = "the interview and read-back text"
found = "claude/skills/plan-engine/references/open-and-challenge.md, section 1"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 24"
result = "pass"
```

## What changed

- `open-and-challenge.md`, section 1: a new paragraph right after `plan open` copies the opening message under `## Request`, with what the seeding backlog items ask for below it. It comes before the flow tracking question too, since that is the first question a user may meet. A brief with content is added to, and copied to the scratch folder first when git does not hold it as it stands; the `git status` form used also reports an ignored brief, as in a clone that keeps its flows local.
- The interview starts from the request's points and returns to them before it ends. The sentence that skipped what was already said is gone. Asides go in Background under `### Noted for later`.
- The read-back gives the whole spec, each point as kept, changed, added or dropped and why. Its question is unchanged. The page also says that a dropped point then stands in Non-goals, which the task did not spell out: Request is never reworded, so the drop needs a place on record.
- `dialogue/SKILL.md`: rule 9 under Questions.

The first of the two files already held another task's uncommitted edit to the read-back, which is kept apart from its opening clause, "a short account, from its Intent and Success criteria", now the whole spec.
