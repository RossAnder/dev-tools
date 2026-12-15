Status: done — planning now numbers its criteria, looks up the backlog, ties each milestone to what it serves and puts deferred milestones to the user

```toml run-note
files_touched = ["claude/skills/plan-engine/SKILL.md", "claude/skills/plan-engine/references/open-and-challenge.md", "claude/skills/plan-engine/references/write-and-prove.md", "claude/skills/plan-engine/references/approve.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/plan-engine/references/prove.md"]

[[deviations]]
what = "approve.md's commit steps now count the backlog store as a shared file when planning wrote to it, and let a store holding only this planning's own writes pass"
why = "the old text counted the store only when a task has `closes`, and stopped on any modified store; closing an item at Open or moving a milestone to the backlog would have hit that stop or been left uncommitted"
means = ""

[[deviations]]
what = "elaborate.md reads the flow's status to tell a closed flow at stage `done`, rather than relying on a refusal"
why = "the design says a closed flow is refused, but `require_open` in tomlctl/src/plan/store.rs tests only that plan.toml exists, so no verb refuses the writes"
means = ""

[[deviations]]
what = "a milestone is sent back only while every row is `pending` or `deferred`"
why = "`plan milestone update --defer` checks neither row statuses nor the schedule, so the text has to hold the line; the alternative, allowing parked rows, could defer work a worker has started"
means = ""

[[deviations]]
what = "on an approved plan whose brief numbers no criterion, a follow-up milestone uses --support to say in words which criterion it works towards, and a widened goal is added unnumbered"
why = "numbering one bullet there would switch on the new findings for every stored milestone, which the plan's decision on running flows rules out"
means = ""

[[deviations]]
what = "work the user moves to the backlog while planning keeps `need` at `decision` and is not taken"
why = "the pick says only that the work is not this flow's; the alternative, taking it as in-a-flow.md does for a direction a run raised and put to a later flow, would record an acceptance the user did not give"
means = ""

[[deviations]]
what = "deferred milestones are asked about on a first approval only, not under --amend"
why = "an earlier approval already settled them, and each amend would ask the same question again"
means = ""

[[tangential]]
kind = "debt"
area = "claude/commands/plan.md"
summary = "the --add-milestone row says the plan must be approved or running, while the engine now also accepts one with every task done"
why = "a reader of the argument table would think a finished but unclosed flow cannot take a milestone"

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/store.rs"
summary = "`require_open` checks only that plan.toml exists, so plan verbs still write to a closed flow"
why = "its name and the planning design both suggest a closed flow is refused; only prose stops a write there"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 23"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

- `SKILL.md`: a role rule that the plan keeps to its goal and the user decides what belongs; `checkpoint:<id>` runs join the runs that belong to `/implement`, and stay open through an elaboration; the argument text covers a milestone sent back and a follow-up after every task is done.
- `references/open-and-challenge.md`: the interview draws out what the flow says no to, success criteria are numbered, and after the read-back the open backlog items on the ground are looked up by the in-a-flow procedure and closed on proof, put forward for this plan, or left.
- `references/write-and-prove.md`: both `milestone add` forms carry `--serves` or `--support`, and "What belongs", beside "How many", gives the test and its three answers.
- `references/prove.md`: how to settle the three new findings.
- `references/approve.md`: the gate shows what each milestone serves; each deferred milestone is a pick, kept or moved to the backlog, with the steps of a move; the commits carry what planning wrote to the backlog.
- `references/elaborate.md`: the claim that no flag returns a milestone to deferred is gone, replaced by a section on sending one back for reshaping; a follow-up milestone says what it serves, and a criterion added for it is said as a wider goal and stamped by the amend; stage `done` no longer stops an unclosed flow.

No backlog write, milestone drop or deferral was run to test the text: the flags and refusals were read from the installed binary's help, the reference tables and the source.
