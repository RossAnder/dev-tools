Verdict: A checkpoint is one new step in the implement engine, between the flow-store commit and the next pick (`finish.md:121`), that calls the existing review and apply engines; it needs one change to `review run start --flow-bounds`, one `checkpoint:` run step, and a verb to drop a milestone.

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 121
claim = "After the flow-store commit the engine goes straight to the next pick; nothing sits between them"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 73
claim = "The close offer is the existing precedent for a user question at a milestone boundary"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 34
claim = "Rule 8 allows exactly two commits per milestone, with named exceptions"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 42
claim = "With --milestone the engine runs that milestone only and does not continue"

[[source]]
path = "claude/skills/implement-engine/references/reentry.md"
claim = "The settle index and open-run rule know implement, reproduce, visual, elaborate and cold-read runs only"

[[source]]
path = "claude/skills/implement-engine/references/report.md"
line = 53
claim = "A doubted later milestone is only mentioned in the debrief today"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 59
claim = "compute takes the stamps as an argument and measures from the oldest one given"

[[source]]
path = "tomlctl/src/review/bounds.rs"
line = 92
claim = "head is None when a follow-up commit joins the run"

[[source]]
path = "tomlctl/src/review/runs.rs"
line = 248
claim = "run start passes every stamp of the flow to compute; line 363 prints the stamps and nothing stores them"

[[source]]
path = "tomlctl/src/review/fields.rs"
line = 546
claim = "The run record has no field for the stamps or milestones a run covered"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 102
claim = "A flow-bound run takes its bounds from all the flow's commit stamps"

[[source]]
path = "claude/skills/review-engine/references/triage-and-close.md"
line = 205
claim = "The review names /apply and does not start it"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 125
claim = "Apply recommends running the plan's unfinished work before the fixes"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 227
claim = "Apply runs the implement engine with no --milestone"

[[source]]
path = "claude/skills/tomlctl/references/plan-milestone.md"
line = 41
claim = "plan milestone add --before stores the new milestone ahead of the target and adds an after edge to it"

[[source]]
path = "claude/skills/tomlctl/references/plan-milestone.md"
line = 83
claim = "plan milestone update --defer sets elaboration to deferred"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 5
claim = "The elaboration text says no flag moves a milestone back to deferred"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 86
claim = "Elaboration refuses a milestone that is not deferred"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 460
claim = "check_after refuses an after target stored later than the milestone"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 821
claim = "patch_milestone accepts --defer on any milestone and --elaborated only on a deferred one"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 114
claim = "The schedule picks the first runnable milestone in store order and treats done and empty as satisfied"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 226
claim = "A deferred milestone stays deferred even with no rows"

[[source]]
path = "tomlctl/src/tasks/remove.rs"
line = 136
claim = "Rows are removed one at a time, refused past pending or when depended on unless forced"

[[source]]
path = "tomlctl/src/plan/close.rs"
line = 25
claim = "plan close needs every milestone done or empty"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 86
claim = "Only elaborate and cold-read steps are milestone-scoped, so any other open step blocks"
```

## Answer

1. **Where the offer sits.** In `finish.md`, after the flow-store commit and before "Next" (line 121). The tree is clean there, which apply's dirty-files check needs. Pause only when the next pick stands on unreviewed work, or when nothing can run; otherwise put the offer in the debrief.
2. **Bounding the review.** Store the commit stamps each run covered, and let `--flow-bounds` measure only stamps no finished run of that family covered. `compute` needs no change. "Since the last run's head" is not safe: `head` is sometimes not recorded.
3. **Fixes first.** `plan milestone add --before <next unfinished>` already does it. Apply must recommend that order at a checkpoint, and run its milestones with `--milestone`, or the engine starts the next plan milestone before the user has reconsidered it.
4. **Remaining milestones.** Keep: nothing. Reshape: `plan milestone update --defer`, then `/plan --elaborate`; it works today although `elaborate.md:5` says it cannot. Drop: possible only by removing each row and then marking a deferred milestone elaborated, which records something untrue. Move: capture to the backlog, then drop. Add: `/plan --add-milestone`.
5. **Verbs missing.** Needed: the bounds change; `checkpoint:<id>` treated as a milestone-scoped run step. Worth adding: `plan milestone drop`. Absent but avoidable: reordering stored milestones.

## Findings

- **Library/API or file**: `claude/skills/implement-engine/references/finish.md:121`, "Next"
- **Source**: `finish.md:73`, `finish.md:121`, `implement-engine/SKILL.md:34`, `report.md:53`, `tomlctl/src/tasks/milestones.rs:114`
- **Evidence-grade**: high for the gap, medium for the placement
- **Finding**: needs-plan — add a checkpoint step between the flow-store commit and the next pick, modelled on the close offer.
- **Details**: The engine goes from the second commit straight to the next pick, and a doubt about a later milestone is only said in the debrief. The inputs for the offer are already stored: gate rounds, failed or parked rows, deviations and tangential entries on attempts, and backlog rows by flow. Whether the pick builds on unreviewed work needs two reads, `tasks closure --milestone <pick>` and the pick's `after` list, because `plan emit schedule` lists only unmet upstream milestones in `on`. A review that ends with no picks leaves `review.toml` changed with no milestone commit to carry it, so rule 8 needs a checkpoint flow-store commit among its exceptions. The last milestone needs the same offer ahead of the close offer.
- **Counter**: Wrong if running the review inside the implement session costs too much context; then the step should end the invocation and name `/review`, and the order of steps stays the same. Not measured here.
- **Impact on plan / report**: one new reference file for the step, a row in the engine's step table, and edits to `finish.md`, `report.md`, `reentry.md` and rule 8.

- **Library/API or file**: `tomlctl/src/review/runs.rs:248`, `start`; `tomlctl/src/review/bounds.rs:59`, `compute`
- **Source**: `bounds.rs:92`, `runs.rs:363`, `fields.rs:546`; `tomlctl items list <review store> --array runs --where family=code` over this repo's flows
- **Evidence-grade**: high
- **Finding**: Record the covered stamps on the run, and pass `compute` only the stamps no finished run of the same family covers.
- **Details**: `start` hands every stamp of the flow to `compute`, prints the resulting `stamps` and stores none of them. `head` is left out when a follow-up commit joins the run; 2 of the 5 code runs recorded here have no `head`, in v2-run-loop and v2-soak-fixes. Stored stamps also stop a review of a few paths in the same store from counting as a review of the milestones. A run older than the field needs a fallback, such as asking for `--base`. Files: `runs.rs`, `bounds.rs` (`flow_stamps`), `fields.rs`, `cli/types` for a flag if the old behaviour is kept, `tests/review_runs.rs`, `tests/capabilities.rs`, `review-runs.md`, and `review-engine/SKILL.md`, stage 1.
- **Counter**: Hand commits made between the last review and the first new stamp fall outside the range, since `base` is that stamp's parent. If those must be covered, the run has to record where it ended as well.
- **Impact on plan / report**: settles B-53e11e88. The fix milestone of an earlier checkpoint is stamped too, so the next review covers it unless the plan says otherwise.

- **Library/API or file**: `claude/skills/apply-engine/SKILL.md:125` and `:227`
- **Source**: `plan-milestone.md:41`; `implement-engine/SKILL.md:42`; probe in a throwaway repository holding a copy of one flow's stores, tomlctl 0.31.0
- **Evidence-grade**: high
- **Finding**: At a checkpoint, apply must place its milestones before the next unfinished one and stop after them.
- **Details**: `--before X` put `apply-9` ahead of X and gave X an `after` edge to it. Adding `settle-8 --before X` and then `apply-8 --after settle-8 --before X` gave the right order for a settle pair. X may be deferred. Choosing the first unfinished milestone in store order is enough for the pick, because the schedule takes the first runnable one in that order. Only X gains the edge, so a parked fix milestone would let an unrelated later milestone run; `plan milestone update --after` on each of the others closes that, restating its whole list. Line 227 runs the implement engine with no `--milestone`, so it would go on to X before step 4 of the answer; with a settle pair it takes two calls, one per milestone.
- **Counter**: Wrong if the checkpoint reconsiders the remaining milestones before it applies fixes, which the brief's success criteria order the other way.
- **Impact on plan / report**: settles B-1e7c550b with text alone; no verb is missing here. The automatic cleanup round can use the same `--before` placement.

- **Library/API or file**: `tomlctl/src/plan/milestone.rs:821`, `patch_milestone`; `claude/skills/plan-engine/references/elaborate.md:5`
- **Source**: same probe: `plan milestone update --id X --defer --reason reshape` on an upfront milestone
- **Evidence-grade**: high
- **Finding**: An approved milestone can be sent back for reshaping today, and the elaboration text that says otherwise is wrong.
- **Details**: The call succeeded and the schedule moved X from `runnable` to `deferred`, after which `--elaborate` accepts it (`elaborate.md:86` refuses only the other states). `--goal` changes what the milestone delivers, with a reason. `elaborate.md:5` says no flag moves a milestone back to `deferred`; `plan-milestone.md:83` and the code say one does. A change that alters a success criterion also needs `plan approve --amend`.
- **Counter**: The full `--elaborate` procedure was not run on a milestone deferred this way; a cold read or probe that assumes never-elaborated rows would show up there.
- **Impact on plan / report**: reshaping needs text, not a verb. Correct `elaborate.md:5`.

- **Library/API or file**: `tomlctl/src/tasks/milestones.rs:226`, `own_state`; `tomlctl/src/tasks/remove.rs:136`, `retire`
- **Source**: same probe; `tomlctl plan milestone remove` answers `unrecognized subcommand`
- **Evidence-grade**: high
- **Finding**: needs-plan — add `plan milestone drop --id <id> --reason <text>`, which removes the pending rows and marks the milestone dropped in one write.
- **Details**: Removing the only row of deferred Y left Y `deferred` with 0 rows left, still holding Z. Only a further `--elaborated` made Y `empty` and Z `runnable`. `plan close` needs `done` or `empty` (`close.rs:25`), so a half-dropped deferred milestone also keeps the flow open. Removal is one call per row, and a row with dependents needs `--force`, which gives them its own needs. `tasks remove` only reports the decisions, contracts and handovers that still name the row, and a backlog item the row was to close stays promoted until `backlog triage --reopen`; the verb should print both.
- **Counter**: Not needed if drops are rare enough that the manual sequence, with an `elaborated` state that is not true, is acceptable.
- **Impact on plan / report**: the one new verb the checkpoint is better for. Moving a milestone to the backlog is a capture followed by this verb.

- **Library/API or file**: `tomlctl/src/plan/stage.rs:86`, `is_milestone_scoped`
- **Source**: same probe: `plan run start`, `skip` and `finish` with `--step checkpoint:<id>`, then `plan stage` and `plan next`
- **Evidence-grade**: high
- **Finding**: A `checkpoint:<id>` run row can hold the offer's answer and the resume point with no schema change, once it is treated as milestone-scoped.
- **Details**: `plan run` accepted the step name. A skip with a reason recorded a declined offer and blocked nothing, so the offer is not made twice. An open one is reported as a blocker and as an `open-run` to settle, so the implement engine started by apply inside the checkpoint would stop to settle it. Scoping it like `elaborate:` removes that, but also hides it from `plan next`, so `plan next` should name it as its own step. The place inside the checkpoint can be read from the stores: an unfinished code run, picks not yet scheduled, an uncommitted fix milestone, or none of these, which means reconsidering the rest.
- **Counter**: Unneeded if the checkpoint is never resumed across sessions; a review ends the turn at each launch, so that is unlikely.
- **Impact on plan / report**: edits to `stage.rs`, `next.rs`, `reentry.md` and `plan-engine.md`.

- **Library/API or file**: `tomlctl/src/plan/milestone.rs:460`, `check_after`
- **Source**: same probe: `--after Y` on the earlier X answered `names no milestone stored before X`
- **Evidence-grade**: high
- **Finding**: Two stored milestones cannot swap order on any plan.
- **Details**: `after` may name only a milestone stored earlier, and no verb moves a stored one. The way round is to drop the milestone and add it again with `--before`, losing its rows.
- **Counter**: Irrelevant if the checkpoint offers only keep, reshape, drop, move to backlog and add, which is all the brief asks for.
- **Impact on plan / report**: no change; say so if the user asks for a reorder.

Coverage: read in full: the implement engine's SKILL.md, drain.md, finish.md, replan.md and reentry.md, the apply engine's SKILL.md, the review engine's SKILL.md and triage-and-close.md, `plan-milestone.md`, `bounds.rs`, `schedule.rs`, and the non-test code of `milestones.rs` (tasks); read in part: run-milestone.md, finish-reentry.md, report.md, elaborate.md, approve.md, the plan engine's SKILL.md, `review-apply.md`, `review-runs.md`, `runs.rs`, `next.rs`, `close.rs`, `remove.rs`, `plan/milestone.rs`. Checks run: the probes above, in a throwaway repository since deleted, and the recorded code runs of this repo's flows. No end-to-end checkpoint was run. Ruled out: a new review or apply path (the engines already compose), a verb for placing fixes first (`--before` exists), and bounding by the last run's `head` (not always recorded).
