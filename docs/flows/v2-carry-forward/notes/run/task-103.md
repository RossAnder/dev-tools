Status: done — "clear" is defined once and used by name, and the backlog batch's store check, empty stop, re-entry and preview are put right

```toml run-note
files_touched = [
  "claude/skills/backlog-capture/references/in-a-flow.md",
  "claude/skills/implement-engine/references/cleanup.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/references/replan.md",
  "claude/skills/apply-engine/SKILL.md",
  "claude/commands/backlog.md",
]

[[deviations]]
what = "The re-entry condition reads 'it holds a row with no commit' instead of 'a milestone of it is unfinished'"
why = "When every row was taken out, the milestone is empty and could be read as unfinished, which would send the rerun to step 9 again"
means = "F211's fix wording"

[[deviations]]
what = "The flow that is done with the items is closed with `/implement <flow>`, or with `tomlctl plan close --slug <flow>` when it holds no row"
why = "With no row the stage reads `approved`, so `/implement` ends on an empty pick without offering the close (run-milestone.md, sections 1 and 2); `plan close` accepts an empty milestone"
means = "F211's fix wording"

[[provides]]
symbol = "3. Sort what a run raised: clear"
path = "claude/skills/backlog-capture/references/in-a-flow.md"
use = "the word for a backlog item that passes tests 1 and 4 of the cleanup tag"
changed = "the four tests and their order are unchanged; other pages now say `clear` and link here"
owns = ""

[[reuse]]
need = "a name for an item that is small, settled and needs no say"
found = "claude/skills/backlog-capture/references/in-a-flow.md, section 3, the tests of the cleanup tag"
did = "extended"

[[reuse]]
need = "how the batch commits the backlog store after a close on proof"
found = "claude/skills/apply-engine/SKILL.md, rule 5"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 103"
result = "pass"
```

## What changed

- `in-a-flow.md`, section 3: one paragraph after test 4 defines **clear**.
- `cleanup.md` section 1, `finish-reentry.md` "Address it now", `replan.md` "Small debts" and `apply-engine` step 2 of a batch: the positions are gone, and each uses "clear" by that section. "Small" went with them, since test 1 already asks for it.
- `apply-engine`, A batch of backlog items:
  - Step 1 has the preview say that another flow is open and that its cleanup round could take the items.
  - Step 2 checks the backlog store first, always. A stop with nothing left after a close on proof names each closed item with its proof and commits the store and its sidecar by rule 5, which holds the `ENGINE-AUTOCOMMIT: apply` line; a `local` clone commits nothing.
  - Re-entry goes to step 9 only while the flow still has work for the items. Otherwise it names the flow as open, says how to close it, and starts a new flow for the open items.
- `backlog.md`, step 2: while a flow is open, promoting the group to it is offered first and the batch second.

Users of `in-a-flow.md` see one added definition and no changed rule.

These are instruction pages, so the two failure scenarios were checked by reading the steps through, not by a run. The milestone's `reproduce-status` check is the gate's.
