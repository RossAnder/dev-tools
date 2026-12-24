# Checkpoints between milestones

A checkpoint is a pause the user is offered once a milestone is committed: review the work not yet reviewed, settle the backlog items it touched, fix what the user picks, and look again at the rest of the flow against its goal. This file holds the offer and the pass that follows a yes. It is entered from [finish.md](finish.md), step 10, from [run-milestone.md](run-milestone.md) before an invocation's first pick, and from [reentry.md](reentry.md) when one is already open.

`<slug>` and `<scratch>` mean what they mean in [run-milestone.md](run-milestone.md). `<id>` is the milestone the checkpoint belongs to: the `milestone` that `plan checkpoint` prints, or, once the checkpoint is open, the one `plan next` names under `checkpoint`. How to ask and how to report are the `dialogue` skill's.

**Never start a checkpoint without the user's yes.** `tomlctl` reports the facts; whether they are worth an offer is your judgement, and whether to run one is the user's.

## 1. Judge the offer

Read the facts once:

```bash
tomlctl plan checkpoint --slug <slug>
```

The keys are in the `tomlctl` skill's [plan-next.md](../../tomlctl/references/plan-next.md#plan-checkpoint). There is nothing to judge when `milestone` is `null` or `answered` holds a value.

**Offer** when the facts give a reason the user would recognise:

- later work stands on what no review has covered: `next_builds_on`, or an entry of `base_for`;
- the run was rough: `rough` shows failed gate rounds, visual fixes, or rows that failed, were parked or were respecified, in a way that makes you trust the result less. Its `failed_gate_rounds` counts only the rounds whose last gate run stands failed: a run that owed only held commands or unjudged proofs, a round a narrow run closed, and one an `accept` settled are not among them, so read it as it stands and never add those back. `surface_rounds`, present on a milestone with surfaces only, sums over them the rounds a critic read. Up to two for each surface is the loop working as it should and no reason by itself; more says that the user asked for changes, or that a screen moved after it was judged;
- it raised side findings or open questions that bear on the goal or on a milestone still to come: `raised`.

**Make no offer** for a small milestone that ran smoothly and that nothing builds on. One fix round, or a few minor items, is not a reason. Record nothing then, and go on.

## 2. Ask now, or hold

**Ask now** when `next_builds_on` is not empty, or when nothing can run: `tomlctl plan emit schedule --slug <slug> --get pick` prints nothing. **Otherwise hold it**: go on with the run and put the offer in the debrief, by [report.md](report.md).

Say first, in the user's terms, why you offer it, what it would cover and what would run after it. Then one question with two options, your recommendation first: run the checkpoint, or not now, whose description says that this milestone's offer is not made again.

| Answer | Record |
|---|---|
| Yes | `plan run start`, below, then the pass once the flow-store commit has landed |
| Not now | `plan run skip`, below, with the picked label or the user's note as the reason |
| Dismissed, or empty | Nothing. Start no further milestone and no cleanup round, offer no close, and end the invocation with the offer in the debrief |

```bash
tomlctl plan run start --slug <slug> --step checkpoint:<id> --session "$CLAUDE_CODE_SESSION_ID"
tomlctl plan run skip --slug <slug> --step checkpoint:<id> --reason '<why>'
```

**An offer answered later.** When the user answers an offer the debrief made, read the facts again first, since later milestones may have landed, and record the answer under the `milestone` they name now. On a yes, read the schedule before the pass begins: when it reports a milestone `started`, go by section 5, which runs that one to its commit first, since no milestone of the pass could run beside it.

**Which commit holds the answer.** An answer given inside finish.md's step 10 lands in that milestone's flow-store commit. One given at any other time is carried by the next flow-store commit; when the invocation would end without one, make the commit of section 4.

## 3. The pass

Work through the steps in order. Each leaves its result in a store, so a pass that stops resumes at the first step the stores do not show finished. A nested milestone that stops on a parked row, a failed gate or an error stops the pass too: leave the checkpoint open, end with the report, and let the next `/implement <slug>` resume it. So does a step waiting on something the user left open, such as a review run that cannot finish while they leave an overdue proposal undecided. Before ending on either, ask the user whether to leave the checkpoint open, the leave-it option, or to end it early, by section 5.

**Milestones of the pass.** While the checkpoint is open, a milestone whose `support` is `settle`, `apply` or `cleanup` belongs to it. Each runs through this engine as `--milestone` would run it, and its finish returns here, by [finish.md](finish.md), "What follows the reconciles".

### Step 1: review

**Finished** when `unreviewed`, from `plan checkpoint`, no longer holds `<id>`. Commits the pass itself makes wait for the next checkpoint, and never start a second review in this one.

First look for a run an earlier session left open, and continue that one at its first incomplete stage rather than start another:

```bash
tomlctl review run list --slug <slug> --open --where family=code --select id,started,scope --lines
```

With none, run the `/review` carrier ([review.md](../../../commands/review.md)) with `--flow <slug>` and no scope, which bounds the run to the milestones no review has covered. Triage is the review's own, with the user. Its close returns here with the picks recorded.

### Step 2: the backlog on that ground

**Safe to repeat**: a settled item is no longer open.

The ground is the `scope` of the code run that covered `<id>`, the newest finished one:

```bash
tomlctl review run list --slug <slug> --finished --where family=code --select id,scope,apply_picks --lines
```

Follow the `backlog-capture` skill's [in-a-flow.md](../../backlog-capture/references/in-a-flow.md): look up the open items on that ground by its section 1, close the settled ones by section 2, and raise by section 3 those the work bears on, together with the items `raised` still lists. Leave out an item already tagged for the cleanup round, and one the user has already answered. The user is here, so ask now instead of holding. Work they want addressed now or in a later milestone goes in by [finish-reentry.md](finish-reentry.md), "Sort what the run raised".

### Step 3: fixes and the cleanup round

The picks are the ids the triage handed back. In a later session they are that same run's `apply_picks`; a pick recorded under an older run and still `open` is confirmed with the user first, since a newer triage may have passed it over. A pick that is neither `open` nor `scheduled` is settled, one the user dismissed or deferred when they dropped its task included, so leave it out of what follows and never apply it again. See where they stand, and what applying them would do:

```bash
tomlctl review show <ids> --slug <slug> --for orchestrator --template '{id} {status}: {summary}'
tomlctl review schedule <ids> --slug <slug> --flow <slug> --dry-run
tomlctl plan checkpoint --slug <slug> --rows remaining --template '{id} {state} {support}'
```

1. **A milestone of the pass left unfinished** in `remaining` comes first: run it.
2. **Apply the picks** through the `apply-engine` skill with `<slug> <ids>`, by its section [Called from a checkpoint](../../apply-engine/SKILL.md#called-from-a-checkpoint), when the preview would schedule or settle any.
3. **Run the cleanup round** when one is owed, by [cleanup.md](cleanup.md).

**Finished** when no pick is `scheduled`, the preview would schedule or settle none of those still `open`, `remaining` holds no milestone of the pass, and no cleanup round is owed. A pick the preview holds or refuses stays open, never holds the pass, and is named in the debrief with its reason.

### Step 4: reconsider the rest

Read the Intent and Success criteria in `docs/flows/<slug>/brief.md` against what was built, what the review found and what the run taught. Then read `remaining` again and put each milestone in it to the user, one question each and at most four to a round, with your recommendation first and why. Leave out one whose `state` is `started`, `unstamped` or `elaborating`: work on it is already under way.

| Answer | What it means | What you do |
|---|---|---|
| Keep | It still serves the goal as planned. The leave-it option | Nothing |
| Reshape | Its goal holds, but its tasks no longer fit what was built | Send it back, below |
| Drop | Nobody needs it any more | Drop it, below |
| Move to the backlog | Worthwhile, but it no longer serves this flow's goal | Record it, then drop it, below |

A keep is recorded nowhere, so a pass that resumes here asks again about each milestone still remaining.

**Reshape** follows the plan engine's [A milestone sent back](../../plan-engine/references/elaborate.md#a-milestone-sent-back), which says when it is allowed. The reason is what the elaboration starts from, so say what changed. The milestone then waits for `/plan <slug> --elaborate <milestone>`, which the debrief names:

```bash
tomlctl plan milestone update --slug <slug> --id <milestone> --defer --reason '<what changed and what to reshape>'
```

**Drop**:

```bash
tomlctl plan milestone drop --slug <slug> --id <milestone> --reason '<the pick and why>'
```

It is refused when a worker has held one of the rows or another milestone's row stands on one. Tell the user what stands in the way and ask again. Correct each record under `plan_refs` that no longer reads true. Then, for each item under `backlog`, see whether a row of the flow still closes it:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array backlog_links --where-contains closes=<item> --select ref --lines
```

When none does, the item is claimed by a flow that will not do it, so reopen it:

```bash
tomlctl backlog triage <item> --reopen --rationale-file <scratch>/reopen-<item>.txt --expect-status promoted
```

**Move to the backlog** takes the three steps of the plan engine's [approve.md](../../plan-engine/references/approve.md), "Deferred milestones first", under "On a move", and then the reopening above. An item the milestone was to close that already holds the work is reused, never minted again.

**Additions.** Propose a milestone or a direction only when something built or learned in this flow argues for it, and say what. With nothing of that kind, propose nothing. A milestone the user takes is added deferred, by the plan engine's [Follow-up milestone](../../plan-engine/references/elaborate.md#follow-up-milestone) up to "Then elaborate", and waits for `/plan <slug> --elaborate <milestone>`. A direction goes by [in-a-flow.md, section 4](../../backlog-capture/references/in-a-flow.md#4-pose-a-direction).

**A changed criterion**, a wider goal included, changes what the user approved. Edit the brief only on their yes, then stamp it by "Amend" in [approve.md](../../plan-engine/references/approve.md), whose commits are its own.

### Step 5: finish

```bash
tomlctl plan run finish --slug <slug> --step checkpoint:<id> --outcome ok
```

Then, in this order:

1. **The close.** When every milestone is `done`, `empty` or `dropped`, whichever one the checkpoint was offered on, go by [finish.md](finish.md), "What follows the reconciles", items 2 and 3.
2. **The report**, when the invocation ends here, recorded under `--milestone <id>` by [report.md](report.md) so that it lands in the commit below.
3. **The commit** of section 4.
4. **Go on** by [finish.md](finish.md), "Remove the base tree" and "Next". `--milestone`, when the user gave it, ends the invocation here only once the milestone it named has been run in it. When the offer was accepted before the first pick, that milestone has not run yet: go on to [run-milestone.md](run-milestone.md), section 2, with the same `--milestone`, which takes it when the schedule still allows and names its state otherwise.

## 4. The checkpoint's commit

One commit of the flow's stores, with its message and its path file made as finish.md's "The flow-store commit" says, and none in local mode. `<id>` is the checkpoint's milestone:

```bash
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for flow
```

Make no commit when it lists no path.

## 5. Resuming

This is the way into the pass from a later session, which finds the open checkpoint under `checkpoint` in `tomlctl plan next --slug <slug>`, and from a yes given in this one while a milestone is `started`. Settle what `settle` lists first. When the schedule reports a milestone `started` that is not one of the pass's, run that one to its commit as `--milestone` would, since no other can run beside it; its finish returns here. If it stops without a commit, the pass stops with it, as section 3 says. Then go to section 3 and take the first step that is not finished. The user's yes still stands, so do not ask again whether to run it.

**Ending it early.** When the user says to stop the checkpoint, at any step, end it rather than leave it to be resumed:

1. A milestone of the pass already `started` runs to its commit first. When it cannot land, leave it and name it in the report; a later `/implement <slug>` picks it up as an ordinary milestone.
2. Tell the user which milestones of the pass have not started. They stay in the flow, and the schedule runs them like any other, unless the user wants one dropped: do that by section 3, step 4, "Drop", then run the reconcile of [apply-rows.md](apply-rows.md), section "Reconcile", on the flow's review store when it held apply rows, which returns their findings to `open`.
3. Close the checkpoint:

   ```bash
   tomlctl plan run finish --slug <slug> --step checkpoint:<id> --outcome stopped
   ```

   It then reads as answered, so the offer for this milestone is not made again.
4. Go on by the list of step 5: the close, the report, the commit of section 4, then "Next". The report names what the pass left undone, a review run still open included.
