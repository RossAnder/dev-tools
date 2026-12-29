Status: done — small debts are fixed before the gate, and the cleanup round takes the user's picks and small findings other than copies

```toml run-note
files_touched = ["claude/skills/implement-engine/references/replan.md", "claude/skills/implement-engine/references/drain.md", "claude/skills/implement-engine/references/finish-reentry.md", "claude/skills/implement-engine/references/cleanup.md", "claude/skills/backlog-capture/references/in-a-flow.md"]

[[provides]]
symbol = "Small debts"
path = "claude/skills/implement-engine/references/replan.md"
use = "when a worker's tangential entry becomes a row of its own milestone, the cap of three and the reason it carries"
changed = "a drain with a small debt now reads replan.md and may mint up to three rows"

[[provides]]
symbol = "The user's picks"
path = "claude/skills/implement-engine/references/cleanup.md"
use = "which backlog items a round takes on the user's word, and what they must pass"
changed = "a pick makes a round owed even after one was committed; tagged items are capped at eight a round"

[[provides]]
symbol = "Its rows"
path = "claude/skills/implement-engine/references/cleanup.md"
use = "the shape of a cleanup row"
changed = "a row for a picked item may change behaviour, and only what the item names"

[[provides]]
symbol = "Cleanup, without asking"
path = "claude/skills/backlog-capture/references/in-a-flow.md"
use = "the four tests of the cleanup tag"
changed = "the tag names stale comments and pages, dead code, unused settings and false messages; the third test lets a message or page be put right"

[[reuse]]
need = "tests for a clear, small fix"
found = "claude/skills/backlog-capture/references/in-a-flow.md, section 3"
did = "extended"

[[reuse]]
need = "the shape of a minted row"
found = "claude/skills/implement-engine/references/replan.md, New tasks"
did = "called"

[[reuse]]
need = "list items promoted to a flow that no task closes"
found = "claude/skills/tomlctl/references/backlog-reconcile.md, unlinked bucket"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 26"
result = "pass"
```

## What changed

- `replan.md`: one line in the input table and a "Small debts" section after "New tasks", with the tests, the reads that count rows already minted across sessions, and the cap.
- `drain.md`: step 2 and step 6 name the small debt as a replan input.
- `finish-reentry.md`: step 8 passes over an entry a `done` debt row fixed. "Address it now" sends a small pick to the cleanup round and a larger one to a milestone of its own.
- `cleanup.md`: the queue is the tagged items, at most eight and oldest first, plus the user's picks of any flow. Picks have their own tests, make a round owed by themselves, and are not promoted twice.
- `in-a-flow.md`, section 3: the tag's examples and its third test.

## Choices the detail left open

- A debt is taken only while the milestone has no finished duplicate check and no recorded gate run. This is how "before the duplicate check" is tested when a fix round's worker reports a debt late.
- An item the user names is promoted to the flow at once, when it is ready and clear. The unlinked list then holds it for a later session, and no other record is needed.
- An unlinked item that an unfinished milestone's goal already takes in is left out of the round, since that milestone's elaboration plans it. Otherwise the round would take work the user sent to a later milestone.
- When a cleanup milestone has been committed since the newest ordinary one, a round owed for a pick takes the picks alone, so one round still never calls for another.
- The round still runs only at a checkpoint and before the close, and a pick made between milestones waits for the next of those. The option says so, and a pick the next milestone needs first gets a milestone of its own.

The documented read commands were run against this flow's stores with real values and parse. No debt row or pick exists yet, so neither path has run for real.
