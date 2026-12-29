Status: done — the directions start from what the project has, and two repeated questions are gone

```toml run-note
files_touched = [
    "claude/skills/plan-engine/references/write-and-prove.md",
    "claude/skills/plan-engine/references/open-and-challenge.md",
    "claude/skills/plan-engine/references/approve.md",
    "claude/skills/plan-engine/SKILL.md",
]

[[deviations]]
what = "the line of SKILL.md that lists rest-of-flow.md now also names the directions step and approval as its readers, beside the one row the detail names"
why = "it listed only elaboration and the checkpoint, which this change made incomplete"
means = ""

[[deviations]]
what = "the gate says the account of the work left will come only on a first approval"
why = "under an amend the direction may already be agreed, and the sentence could then be untrue"
means = ""

[[provides]]
symbol = "Directions"
path = "claude/skills/plan-engine/references/write-and-prove.md"
use = "how the directions of a new plan are drafted and put to the user"
changed = "one direction extends what is there or the account says why none can, and each names its new pages, services and tables beside what they would sit next to"

[[provides]]
symbol = "Read-back"
path = "claude/skills/plan-engine/references/write-and-prove.md"
use = "the second read-back"
changed = "given only when a point changed, was added or fell away, and holds those points alone"

[[provides]]
symbol = "3. Show the gate"
path = "claude/skills/plan-engine/references/approve.md"
use = "what the user sees and is asked at approval"
changed = "no question per deferred milestone; one the user wants moved or dropped is named through Other"

[[reuse]]
need = "the listing of what the project already has"
found = "claude/skills/plan-engine/references/rest-of-flow.md, The listing"
did = "called"

[[reuse]]
need = "moving or dropping a deferred milestone at approval"
found = "claude/skills/plan-engine/references/rest-of-flow.md, part 4"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 23"
result = "pass"
```

## What changed

- `write-and-prove.md`: Directions first makes the listing, by a link to `rest-of-flow.md`, and drafts from it. Read-back compares with the account given at Open, and one line is enough when nothing changed.
- `open-and-challenge.md`: Open's read-back speaks of outcomes, and names a screen, command or service only when it was looked for and found. Its last sentence says when a second read-back follows.
- `approve.md`: the block that asked about each deferred milestone is gone, and with it the second copy of the three steps of a move to the backlog. The gate says the user is given the account before the first deferred milestone is detailed. The Other answer points at part 4 of `rest-of-flow.md` and says that no run of step `direction` is recorded at approval.
- `SKILL.md`: the Directions row, and the readers of `rest-of-flow.md`.

The opening line of `rest-of-flow.md` still names only elaboration and the checkpoint as the places that enter it. That stays true of the page as a whole, so it was left.
