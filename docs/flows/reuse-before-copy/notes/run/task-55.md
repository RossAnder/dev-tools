Status: done — the ten gaps in the larger cleanup and the cleanup round are closed in the four engine pages

```toml run-note
files_touched = ["claude/skills/implement-engine/references/area-cleanup.md", "claude/skills/implement-engine/references/cleanup.md", "claude/skills/implement-engine/references/finish.md", "claude/skills/implement-engine/references/run-milestone.md"]

[[deviations]]
what = "finish.md, Next, case 6 also says what follows a drop at the end of the flow: the last round and the close offer, by run-milestone.md section 1; case 4 counts a named milestone that was dropped as run"
why = "a dropped milestone never passes finish.md's step 10, so with the finding's edit alone the flow's last milestone would end the invocation with no round judged and no close offered"
means = "change only the opening sentence of Next"

[[deviations]]
what = "the re-entry paragraph of section 6 also removes a row whose item already reads open before it runs the gate"
why = "with the row removed last, a session can end between two removals of one pass, and the newest removal alone would then say only the gate is owed"
means = "swap steps 3 and 4 only"

[[deviations]]
what = "the stub Stamping on re-entry in finish.md also sends a larger cleanup's milestone to resolve its folded findings"
why = "a milestone stamped by a later session passes by step 10's sentence, and its findings would stay open"
means = "add the pointer in step 10 only"

[[deviations]]
what = "section 7 makes an owed flow-store commit before it ends the invocation for another session's survey"
why = "section 7 is also entered from finish.md step 10, before that commit, which ending there would skip"
means = "end the invocation with the report"

[[provides]]
symbol = "After its commit"
path = "claude/skills/implement-engine/references/area-cleanup.md"
use = "resolve the open duplication findings whose copies a larger cleanup folded"
changed = "a larger cleanup's commit now resolves those findings before the flow-store commit"

[[provides]]
symbol = "6. Taking a task out"
path = "claude/skills/implement-engine/references/area-cleanup.md"
use = "take a row out of a cleanup milestone"
changed = "the item is returned and the source recorded in step 3, and the row is removed in step 4; a saved patch is never written over"

[[reuse]]
need = "what follows once a cleanup milestone is dropped"
found = "claude/skills/implement-engine/references/finish.md Next"
did = "extended"

[[reuse]]
need = "the last round and the close offer when no milestone commit follows"
found = "claude/skills/implement-engine/references/run-milestone.md section 1, The stage, items 3 and 4"
did = "called"

[[tangential]]
kind = "defect"
area = "claude/skills/implement-engine/references/area-cleanup.md"
summary = "section 5 drops an unstarted cleanup milestone before its items are returned, so a session that ends between the two leaves them promoted with no task"
why = "the items are claimed by a flow that will not do them; returning them first would risk the next session starting the cleanup the user stopped"
proposal = "have `plan milestone drop` print the items its rows closed, or reopen them itself"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 55"
result = "pass"
```

## What changed

`cleanup.md`, section 1: the end-of-flow bullet holds only with no checkpoint open, and a cleanup milestone's own duplicate-check and base-failure rows no longer make a larger cleanup count as the round.

`area-cleanup.md`:

- Section 2: an agent that returned without a whole note during a run or gate is dispatched again at the next pick.
- Section 3: copies the user answered at a review's triage are dropped, naming the finding, with the two reads that show it.
- Section 4: "After its commit" resolves the findings whose copies were folded.
- Section 5: a stop before a milestone exists is recorded on the survey step, never by abandoning it. A stopped or dropped cleanup goes on by finish.md, "Next".
- Section 6: a patch is never overwritten; items and the source record come before the row's removal; the record is written once per pass, by task.
- Section 7: nothing here runs inside a checkpoint, and the wait for a survey ends the turn only when a notification can come.

`finish.md`: step 10 and the re-entry stub point to "After its commit"; "Next" covers a dropped milestone.

`run-milestone.md`, section 2: the second dispatch of a survey stands beside the other survey cases.

The survey rules were checked against `surveyed` in `tomlctl/src/plan/duplicates.rs` as it stands after the task this one needed: every run that was not abandoned counts, a skipped one included, so both stop commands keep the folder from coming due again. The read-only review commands were run on this flow's store and are accepted. The task check ran one check and passed. The reproduce check belongs to the gate and was not run.
