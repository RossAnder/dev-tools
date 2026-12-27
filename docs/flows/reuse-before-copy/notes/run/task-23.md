Status: done — area-cleanup.md holds the larger cleanup of a folder, from its survey to taking a task out, and every page it passes through links to it

```toml run-note
files_touched = [
  "claude/skills/implement-engine/references/area-cleanup.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/implement-engine/references/replan.md",
  "claude/skills/implement-engine/references/cleanup.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/review-engine/references/triage-and-close.md",
  "claude/skills/plan-engine/SKILL.md",
  "claude/skills/plan-engine/references/open-and-challenge.md",
]

[[deviations]]
what = "a survey another session started counts as gone once it is an hour old and has no note; a younger one is left alone"
why = "the detail abandons a survey whose agent is gone but gives no way to tell; asking the user would hold up work for something that holds up nothing"
means = ""

[[deviations]]
what = "a gate command of a cleanup milestone that times out twice takes out every remaining row"
why = "the general rule ends the invocation there, which would let a cleanup hold up the milestones behind it"
means = ""

[[deviations]]
what = "the limit of four covers all surveys taken up at one pick, not each of them"
why = "two surveys ready together would otherwise start eight tasks nobody asked for"
means = ""

[[deviations]]
what = "a survey's note waits for a later pick while a milestone is started or unstamped, while a checkpoint is open, or when one milestone was named with --milestone"
why = "the restore to the last commit is safe only when no other unfinished work holds edits in the same files, and a named milestone runs alone"
means = ""

[[deviations]]
what = "a row that closes no backlog item, such as one the milestone's own duplicate check added, first gets an item when it is taken out, and the check's record is updated like a survey's"
why = "the detail returns the row's item to the backlog and does not say what happens when there is none"
means = ""

[[deviations]]
what = "at a re-entry with every row already done, the flow stores are committed before the close offer, as a stated exception to the two-commit rule"
why = "the commit of a close there holds only context.toml and the registry, so the record of a survey that found nothing would stay uncommitted"
means = ""

[[deviations]]
what = "in cleanup.md, a cleanup milestone holding only a survey's tasks does not count as the round before the close"
why = "it would otherwise stand in for that round when the ordinary milestone after it is dropped"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/duplicate-check.md"
summary = "The page names area-cleanup.md in backticks and not as a link, since the file did not exist when it was written"
why = "Every other page links to it"
proposal = "Make it a link to area-cleanup.md"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/gate.md"
summary = "Its rule for a second timeout ends the invocation and does not say that a cleanup milestone is the exception"
why = "finish.md states the exception, where gate.md sends the reader next, but a reader of gate.md alone misses it"
proposal = "Add a clause there pointing to area-cleanup.md, section 6"

[[provides]]
symbol = "The larger cleanup of a folder"
path = "claude/skills/implement-engine/references/area-cleanup.md"
use = "when a folder is due, its survey, its tasks and milestone, stopping it, and the end of the flow"
changed = ""

[[provides]]
symbol = "6. Taking a task out"
path = "claude/skills/implement-engine/references/area-cleanup.md"
use = "take a row out of any cleanup milestone with its edits saved as a patch"
changed = "a failed or parked row of an ordinary cleanup round is taken out too, and its edits no longer stay in the tree for the user"

[[reuse]]
need = "the wording that asks an agent for the duplicates block"
found = "claude/skills/implement-engine/references/duplicate-check.md, section 1"
did = "called"

[[reuse]]
need = "adding a cleanup milestone and promoting its items"
found = "claude/skills/implement-engine/references/cleanup.md, section 2"
did = "called"

[[reuse]]
need = "taking an item that proves bigger out of a round"
found = "claude/skills/implement-engine/references/cleanup.md, section 3"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 23"
result = "pass"
```

## What changed

- `area-cleanup.md` (new): seven sections in the order things happen. The survey's prompt takes the passage on the block from the duplicate check's dispatch, so its keys and classes are worded once.
- `run-milestone.md`: surveys are read before the schedule at each pick, a due folder's survey is dispatched once the launch is recorded, and a flow with every row done goes by section 7.
- `drain.md`, `replan.md`, `gate-fix.md`: a failed or parked row of a cleanup milestone, or one a gate failure points at, is taken out. A drained milestone holding a larger cleanup's tasks is stopped, not paused.
- `cleanup.md`: a due folder or an open survey is a round owed at the end of the flow, deferred copies carry the constraint that no present user is left worse off, and the removal steps moved to section 6 of the new page.
- `finish.md`, `finish-reentry.md`, `reentry.md`: the wait at the end of the flow, how an open survey is settled, and no question about a cleanup row.
- `SKILL.md` of the implement engine: a step row, the reference list, the bullet under Out of scope, and the commit exception.
- `triage-and-close.md`, and the two plan engine files: the read after a code review closes, and `survey:<folder>` among the runs `/plan` leaves alone.

## What was tried

The save, check, restore and re-apply sequence was run in a scratch repository with a changed file, a deleted binary, a new text file and a new binary: the check passed, the restore left a clean tree, and the patch brought every edit back. The commands on the page that only read the stores ran against this flow's own store. No survey is recorded yet, so the survey queries printed nothing. The commands that write a store were not run. The gate owns the full test of every command the pages name; the task check ran its declared subset.
