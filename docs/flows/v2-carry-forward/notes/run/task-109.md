Status: done — the eight findings are fixed in the three pages that hold them

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/rest-of-flow.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/review-engine/references/plan-flow-after.md",
]

[[deviations]]
what = "A later drift read leaves out what the account already settled, not everything it covered; and an amended stale decision or brief line is stamped by the same paragraph as a changed criterion."
why = "A stale decision shown in the account and left unanswered would otherwise reach nobody, and one amended there would have no amend, since section 6 of elaborate.md stamps only what its own section 2 amended."
means = "F176's fix: leave out what this session's account already covered"

[[deviations]]
what = "The close of an unneeded small review is worded in Drop alone, which Merge, Run later and Move to the backlog all go through."
why = "Each of the three drops the old milestone by the Drop paragraph, so a second sentence in Merge would repeat it."
means = "F209's fix: have Drop and Merge close the milestone's open small review"

[[deviations]]
what = "A new page, service or table that first shows while the rows are written is put to the user before its row is written."
why = "Section 2 runs before section 3, so one found while writing rows would otherwise miss the round, which is the failure the finding describes."
means = "F189's fix: put to them in section 2's round"

[[provides]]
symbol = "When the milestone no longer needs it"
path = "claude/skills/review-engine/references/plan-flow-after.md"
use = "close an unfinished small review whose milestone was dropped, merged or is no longer risky"
changed = ""

[[provides]]
symbol = "The work left in a flow"
path = "claude/skills/plan-engine/references/rest-of-flow.md"
use = "agree with the user where the milestones not yet begun should go"
changed = "The account also reads what was changed by hand; a merge and Run later carry the after order over; a drop closes an unfinished small review; a promoted backlog item is reused; an amend waits until stale decisions are settled."
owns = "the work left in a flow"

[[reuse]]
need = "what the project has beside a new page, service or table"
found = "claude/skills/plan-engine/references/rest-of-flow.md, The listing"
did = "called"

[[reuse]]
need = "reading what was changed by hand"
found = "claude/skills/plan-engine/references/elaborate.md, section 1"
did = "called"

[[reuse]]
need = "finding a small review already begun"
found = "claude/skills/plan-engine/references/elaborate.md, section 7"
did = "called"

[[reuse]]
need = "closing a small review that is no longer needed"
found = ""
did = "new"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 109"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

`rest-of-flow.md`:

- Merge, step 3, carries the `after` order both ways, says that `--after` replaces the whole list, and says what to do when the store order refuses an edge. Run later moves the `after` edges too, except one that would undo the new order.
- Part 2 reads what was changed by hand. The amend in part 4 comes only once everything found stale is settled.
- Move to the backlog reuses a `promoted` item as well as an `open` one.
- Drop closes the milestone's unfinished small review.

`elaborate.md`:

- Section 2 makes extending what exists the default and names each new page, service or table to the user. The close names them again.
- The growth test counts rows moved in as well as rows added.
- An open small review is looked for whatever the risk, and closed when the milestone is no longer risky. The lookup is skipped when the flow has no review store.
- The amend, and the `plan/brief-changed` exception in 4a, take in a brief edit accepted in the small review.
- The commit list takes the review store when a small review was closed, not only when one ran.

`plan-flow-after.md`:

- Section 13 excepts a small review whose milestone no longer needs it, and section 14 says how to close one.
- Section 14 says that the elaboration's amend stamps an accepted brief edit.

The new growth count and the finding listing were each run against this flow's stores and accepted by the installed binary; both returned 0 rows, so they were checked for form and not for a real match. The triage and finish commands were checked against `--help` only, since running them would write a store.

The accept check on the reproductions is the gate's to run.
