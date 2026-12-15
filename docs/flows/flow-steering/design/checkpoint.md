# Checkpoint

## What tomlctl computes

`tomlctl plan checkpoint --slug <slug>` reads and never writes. It reports facts; whether to offer is the orchestrator's judgement.

| Key | Holds |
|---|---|
| `unreviewed` | Milestones done and committed whose commits no finished code review of the flow covers, in store order |
| `next` | The schedule's pick, or the first deferred milestone with nothing left to wait for when there is no pick |
| `next_builds_on` | The unreviewed milestones upstream of `next` |
| `base_for` | For each unreviewed milestone, the unfinished milestones downstream of it |
| `rough` | Over the unreviewed milestones: failed gate rounds, visual fix rounds, failed rows, parked rows and rows respecified after a launch |
| `raised` | Live backlog items this flow minted since the last finished checkpoint, with each one's kind, need and tags, and the questions still unanswered: the plan's surfaced decisions with no answer, and the inputs store's pending questions that name this flow |
| `remaining` | Each unfinished milestone with its state, goal, `serves` and `support` |
| `answered` | The state of the `checkpoint:<id>` run for the newest committed milestone whose support is not `settle`, `apply` or `cleanup`: `open`, `finished` or `skipped`, or null when there is none or it was abandoned |

A checkpoint is recorded as a run step `checkpoint:<id>`, `<id>` being that same milestone, so fixes committed after an answer never hide it: skipped with the reason when the user declines, started when they accept, finished when it ends. It is scoped to its milestone as an elaboration is: an open one blocks nothing, and `plan next` names it under `checkpoint`, apart from `settle`.

## What a review has covered

`review run start` stores the stamps a flow-bound run covers as `stamps`. `--flow-bounds --unreviewed` measures only stamps no finished run of the same family covers. A finished run that holds no `stamps`, one from before they existed or one bounded by hand, covers the flow's stamps that are ancestors of its recorded `head` and not of its `base`; one with no `head` covers none, and is named under `uncounted_runs`. With nothing left to review the call is refused, saying so.

## Dropping a milestone

`plan milestone drop --id <id> --reason <why>` removes the milestone's pending rows and marks it `dropped` in one audited write. A row may go when it is `pending`, `deferred` or `parked` and no worker has held it. The drop is refused when any other row is in the milestone, and when a row of another milestone needs one of its rows or has a premise at `after:` one of them, naming them. The milestone also keeps the files the removed rows claimed, as `dropped_files`, and `plan check` reads a decision that binds one of those as settled, like one that names a dropped row. The reason goes in the milestone's own `drop_reason`, leaving `defer_reason` as it was. The schedule, `plan close` and the gate treat `dropped` as finished. It prints the backlog items its rows were to close and the decisions, contracts and handovers that still name its rows. The milestone keeps the removed rows' ids as `dropped_rows`, and `plan check` reads a decision, contract or undone handover that names one as settled, not unknown, and skips a dropped milestone wherever it skips a deferred one, so a drop never stops the next milestone's check.

## The offer

The offer is judged once per milestone, after its stamp and reconciles and before the flow-store commit, so a recorded answer lands in that commit. On the flow's last milestone it comes before the close offer. A milestone whose support is `settle`, `apply` or `cleanup` gets no offer of its own.

Offer when the facts give a reason the user would recognise: later work stands on what is unreviewed, the run was rough, or it raised significant side findings or open questions. A small, smooth milestone nothing builds on gets no offer. Say the reason in the user's terms, what the checkpoint would cover, and what follows it.

Stop for the answer only when `next_builds_on` is not empty, or when nothing can run. Otherwise carry on and put the offer in the debrief. A declined offer is recorded and not made again for that milestone. An offer nobody has answered is recorded nowhere, since the facts still show it: before its first pick, an invocation with no open checkpoint reads them, and when the newest milestone's offer has no answer and the rule above would stop for it, it judges the offer again before anything runs. A dismissed question counts as no answer: the invocation ends with the offer in the debrief, on the last milestone too.

On the last milestone, what follows depends on the answer. Accepted: the flow-store commit lands without a close offer, the pass runs, and the close is offered at its end, its writes going in the checkpoint's own commit. Declined or not offered: when the cleanup queue is not empty, the flow-store commit lands without a close offer and the cleanup round runs as one more milestone, whose own finish then offers the close; with an empty queue the close is offered as it is today.

## The pass

1. Review the unreviewed milestones through the review engine, with its own triage.
2. Look up the open backlog items on the ground those milestones touched, by the backlog skill's procedure, and settle them with the new ones.
3. Apply the user's picks through the apply engine, its milestones placed before the next unfinished one, or last when none is left, and run the cleanup round beside them.
4. Reconsider the rest. Read the Intent and criteria against what was built and what was learned, then put each remaining milestone to the user: keep, reshape, drop, or move to the backlog, each with a recommendation and why, and any milestone or direction worth adding. Reshape sends it back to deferred for elaboration. After a drop or a move, reopen each backlog item the drop printed that no remaining row closes, since approval claimed it for this flow; a move reuses such an item rather than adding another for the same work. A change to a criterion goes through the plan's amend path.
5. Record the checkpoint finished. When every milestone is now `done`, `empty` or `dropped`, whichever milestone the checkpoint was offered on, offer the close. Then commit the flow's stores and go on.

While the checkpoint's run is open, a milestone whose support is `settle`, `apply` or `cleanup` belongs to the pass: its finish skips the checkpoint offer, the final cleanup round and the close offer, and returns to the pass. That is read from the stores, so a new session tells it the same way. Any other milestone the user names while a checkpoint is open runs and ends as `--milestone` does today.

The pass can stop at any point and resume in another session, at the first step the stores do not show finished. The review is finished once the checkpoint's own milestone is no longer in `unreviewed`; commits the pass itself makes wait for the next checkpoint and never start a second review in this one. Applying is finished when none of the review's picks is scheduled, none still open is one `review schedule --dry-run` would schedule or settle, no milestone of the pass is unfinished and no cleanup round is owed. A pick it holds or refuses, such as one whose proposed fix the user deferred, stays open, never holds the pass, and is named in the debrief. The backlog look-up is safe to repeat, since a settled item is no longer open. Reconsidering records a reshape, a drop or a move and nothing for a keep, so a resumed pass asks about each milestone still remaining. After the flow's last milestone that session reads stage `done`, so the pre-flight's own close offer in run-milestone.md, section 1, comes after these: it resumes an open checkpoint first, and runs an owed cleanup round first.

## The cleanup round

The queue is the backlog itself: this flow's open items that are `ready` and tagged `cleanup`. The tag is given only to a clear, small fix in code the flow touched that changes no behaviour and settles no direction. The round turns the queue into one milestone with support `cleanup`, a task per item or per group that shares files, each closing its items, with the id `cleanup-<n>`, and its gates, its place in the approval and its commit settled by the rules the apply engine uses for its own milestones. Adding the milestone promotes its items to the flow, since only a plan approval does that otherwise and the reconcile at the milestone's commit resolves promoted items alone; so they leave the queue when the round starts and are resolved when it lands. An item taken out of the round is reopened. It runs at an accepted checkpoint and before the close offer, and is owed only when the queue is not empty and no `cleanup` milestone has been committed since the newest milestone whose support is not `settle`, `apply` or `cleanup`. So a round never calls for another: what it or the fixes beside it raise stays in the backlog and is named at the close offer. An item that turns out bigger than it looked is taken out of the round, loses the tag and is raised with the user.
