Status: done — `/apply --backlog <ids>` opens a small flow for a batch of picked backlog items and runs it as one gated milestone, and `/backlog` names it

```toml run-note
files_touched = ["claude/skills/apply-engine/SKILL.md", "claude/commands/apply.md", "claude/commands/backlog.md", "CLAUDE.md"]

[[deviations]]
what = "The brief's Intent lines come from `plan open --from <ids>`, not from pasting the output of `backlog get`"
why = "`plan open --from` already writes one `<id>: <summary>` line an item, with each item's problem and proposal under Background, so nothing is pasted or typed"
means = "Intent printed by `backlog get`, from the task's detail"

[[deviations]]
what = "The preview also stops on edits to `.claude/backlog.toml` that the batch did not make, and `/backlog` says its changes have to be committed first"
why = "`/backlog` commits nothing, and approve.md section 4 refuses to sweep such edits into the approval's commit, so without this the batch would stop after its flow was opened"
means = "the uncommitted-edits check over the files the fixes will edit alone, from the task's detail"

[[provides]]
symbol = "A batch of backlog items"
path = "claude/skills/apply-engine/SKILL.md"
use = "how picked backlog items run as one gated milestone of a flow opened for them"
changed = "`--backlog <ids>` is a new argument; an apply of review findings is unchanged"

[[reuse]]
need = "open, gate, approve and hand over a small flow"
found = "claude/skills/apply-engine/SKILL.md, steps 3 to 9"
did = "extended"

[[reuse]]
need = "the shape of the rows"
found = "claude/skills/implement-engine/references/cleanup.md, section 2, Its rows"
did = "called"

[[reuse]]
need = "the tests an item has to pass and closing on proof"
found = "claude/skills/backlog-capture/references/in-a-flow.md, sections 2 and 3"
did = "called"

[[reuse]]
need = "a brief seeded from backlog items"
found = "tomlctl plan open --from"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 95"
result = "pass"
```

## What changed

- `claude/skills/apply-engine/SKILL.md`: the `--backlog <ids>` argument, the description, and the section "A batch of backlog items", which holds only what differs at each step. It is 2,574 bytes against the cap of 3,200.
- `claude/commands/apply.md`: the hint, the binding, the description and the sentence on whose decision the selection is.
- `claude/commands/backlog.md`: step 2 offers a group of small, clear ready items as one batch and gives the line to run, and says a promoted group goes through the open flow's cleanup round. The summary names ids to fix this way.
- `CLAUDE.md`: one clause under Apply.

The path has not been run for real: no batch was opened, since that would write a flow.
