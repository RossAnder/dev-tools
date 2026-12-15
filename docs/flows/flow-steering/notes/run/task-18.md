Status: done — the in-a-flow procedure is written and the capture skill teaches the new fields, verdicts and `backlog seen`

```toml run-note
files_touched = ["claude/skills/backlog-capture/SKILL.md", "claude/skills/backlog-capture/references/in-a-flow.md"]

[[deviations]]
what = "a direction a run raised is put with the four raised-item options, and any of the three accepting picks also runs --take; take, park or reject is used for directions posed outside a run"
why = "the task's detail gives both option sets for a direction and does not say which wins; a picker holds at most four options. The alternative, asking take/park/reject and then where, makes two picks of one item"
means = ""

[[deviations]]
what = "an item picked for a later milestone whose tasks are not written yet is recorded by adding the work to that milestone's goal and promoting the item"
why = "such a milestone has no row that could close the item, so the pick would otherwise be held nowhere in the plan. Leaving the item only open would lose the pick"
means = ""

[[deviations]]
what = "an identical wording on a resolved row tells the reader to find out whether the fix did not hold, and to put reopening to the user"
why = "check answers duplicate for both open and resolved rows, and nothing in the spec says who may reopen"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 18"
result = "pass"
```

## What changed

- `claude/skills/backlog-capture/references/in-a-flow.md` (new): four sections, lookup, closing on proof, sorting what a run raised, and posing a direction. It links to the capture skill for the gate and fields and to the `dialogue` skill for asking, holding and reporting.
- `claude/skills/backlog-capture/SKILL.md`: the new verdict table, a section on recording a repeat, the fingerprint note without `kind`, the `kind`, `need` and `status` vocabularies, the four prose fields, and updated examples. The `TANGENTIAL:` heading gains the optional last field the agent files now carry.

The verb behaviour the text states was tried with the installed 0.32.0 binary in a throwaway repository: the check verdicts and `directions`, `seen` with a learned wording, `--take` and `--park` with their status guards, park dropping `focus`, `taken` surviving a promotion, and the row payload example's keys.

A wording `seen` learns is matched together with its area, so a later `check` under another area does not find it; the skill says so.

In an approved plan, an item picked for now or for a later milestone must be promoted by hand, since only an approval promotes otherwise and the reconcile resolves promoted items alone. The engine files that send readers here should not repeat that step.
