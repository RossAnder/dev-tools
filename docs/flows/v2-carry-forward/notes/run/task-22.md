Status: done — one page holds the work left in a flow, and elaboration and the checkpoint both go by it

```toml run-note
files_touched = [
    "claude/skills/plan-engine/references/rest-of-flow.md",
    "claude/skills/plan-engine/references/elaborate.md",
    "claude/skills/plan-engine/SKILL.md",
    "claude/skills/implement-engine/references/checkpoint.md",
]

[[deviations]]
what = "at a checkpoint, what the reading of the goal against the built code and the review shows counts beside the entries of `changed` when judging whether a stop is due"
why = "`changed` holds no review findings, so the reading the checkpoint makes first would otherwise lead nowhere when the direction was agreed before. The alternative, judging `changed` alone, stops less often but passes over what the review just found"
means = ""

[[deviations]]
what = "a merge first sends the kept milestone back when it is not deferred"
why = "the rows it gains were not proved with it, and an upfront or elaborated milestone is runnable at once"
means = ""

[[deviations]]
what = "for a changed criterion the decision of part 5 is recorded before the brief is edited, while the run of step direction stays last"
why = "elaborate.md already asks for the decision before the brief edit, and a changed brief counts as settled only when a decision holds the yes"
means = ""

[[deviations]]
what = "the checkpoint's commit adds the design files step 4 changed to its path file by hand"
why = "a merge edits design/direction.md, and `plan emit commit-paths --for flow` lists only the run notes under docs/flows"
means = ""

[[provides]]
symbol = "The work left in a flow"
path = "claude/skills/plan-engine/references/rest-of-flow.md"
use = "whether the user is due an account of the work left, what it holds, how the answer is carried out and how it is recorded"
changed = ""
owns = "the work left in a flow"

[[provides]]
symbol = "The listing"
path = "claude/skills/plan-engine/references/rest-of-flow.md"
use = "how to list the pages, commands, services and stored data a project already has near some work"
changed = ""

[[provides]]
symbol = "4. Carrying it out"
path = "claude/skills/plan-engine/references/rest-of-flow.md"
use = "how a milestone is reshaped, made general, merged, run later, dropped, moved to the backlog or added"
changed = ""

[[provides]]
symbol = "Step 4: reconsider the rest"
path = "claude/skills/implement-engine/references/checkpoint.md"
use = "the checkpoint's last look at the rest of the flow"
changed = "one account and one open question by rest-of-flow.md, in place of a question per milestone"

[[reuse]]
need = "the procedures to reshape, drop, move to the backlog and add a milestone"
found = "claude/skills/implement-engine/references/checkpoint.md step 4"
did = "extended"

[[reuse]]
need = "the three steps of a move to the backlog"
found = "claude/skills/plan-engine/references/approve.md, Deferred milestones first"
did = "copied"
why = "the file is not this task's; task 23 removes the block there"

[[reuse]]
need = "the backlog lookup over the ground ahead"
found = "claude/skills/backlog-capture/references/in-a-flow.md section 1"
did = "called"

[[reuse]]
need = "the reads of what the runs recorded"
found = "claude/skills/plan-engine/references/elaborate.md section 1"
did = "called"

[[reuse]]
need = "a run step started and finished together"
found = "claude/skills/plan-engine/references/open-and-challenge.md section 5"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 22"
result = "pass"
```

## What changed

- `rest-of-flow.md`, new: whether a stop is due, what to read with the fresh listing under its own heading, the account and its one question, how the answer is carried out, and the record made last.
- `elaborate.md`: section 1 goes by the page after the checks on the milestone's state and before the run is recorded, and says what happens when the answer merges or drops the milestone asked for. The sentence on the order of the steps names the page, the backlog lookup leaves out what this session's account covered, and "A milestone sent back" points at the page for a drop.
- `checkpoint.md`: step 4 is a few lines that go by the page. Its table and procedures are gone, and section 5 points at the page for a drop. The heading of step 4 is kept.
- `SKILL.md`: the page is listed among the references.

## For the task that edits approve.md

The three steps of a move to the backlog now stand in `rest-of-flow.md`, part 4, and still stand in `approve.md` under "Deferred milestones first" until that block is removed.
