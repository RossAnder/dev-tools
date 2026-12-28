# The larger cleanup of a folder

Where a check or a review finds many copies in one folder, the engine cleans that folder up by itself: one agent surveys it beside the work, and a few small fixes follow in a short milestone of their own. The user is told and can stop it, and is asked nothing. It gives way to everything else: its tasks never join a milestone that holds other work, nothing but the end of the flow waits for a survey, and a task that fails is taken out rather than repaired.

Which copies matter, which version is kept and where the home is are the rules of [shared-code.md](shared-code.md). Read it before section 3.

`<slug>`, `<scratch>` and `<runs>` mean what they mean in [run-milestone.md](run-milestone.md). `<folder>` is the folder as `plan duplicates` prints it, `<id>` the cleanup milestone and `<task>` a row of it. `<note>` is `docs/flows/<slug>/notes/run/survey-<name>.md`, `<name>` being the folder with each `/` written as `-`, and `root` for the folder `.`.

A milestone **holds a larger cleanup's tasks** when this names one of its rows in a `tasks` list:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array duplicates --where source=survey --select milestone,folder,note,found --lines
```

Section 6 is for the rows of every cleanup milestone, one whose `support` is `cleanup`, whether or not it holds such tasks.

## 1. When it is due

```bash
tomlctl plan duplicates --slug <slug>
```

A folder is due when it stands under `Heavy duplication`. The verb holds the limits and names a folder once per flow, until its survey is abandoned. Read it at three points:

- **right after a duplicate check is recorded** ([duplicate-check.md](duplicate-check.md), section 4): dispatch the survey in that turn, then go on to the fix rows or the gate;
- **at each pick** ([run-milestone.md](run-milestone.md), section 2), which finds a folder a code review made due: dispatch the survey beside the picked milestone's launch, once that launch is recorded. When nothing can be picked, dispatch nothing, and the folder stays due;
- **before the close is judged**: section 7.

## 2. The survey

Delete `<note>` if it exists, since the agent writes nothing over a file, and record the start:

```bash
tomlctl plan run start --slug <slug> --step survey:<folder> --session "$CLAUDE_CODE_SESSION_ID"
```

Dispatch one agent for each due folder, in the background, one-shot, with no `name:` and no `model:`. `<block>` is the passage of the dispatch in [duplicate-check.md](duplicate-check.md), section 1, that asks for the fenced block, from "Besides that prose" to "leave the block empty.", word for word:

```
Agent({subagent_type: "plan-investigator", description: "survey <folder>", run_in_background: true, prompt: "lens: survey-<name>\nquestion: Which logic, rules or facts does the code in the folder <folder> hold more than once, or hold again where code elsewhere in the repository, or an entry of `tomlctl owners list --touching <folder>`, already holds them? Read the folder as it stands now, not only what changed lately; for the folder `.`, read only the files directly in it. Judge by what the code does, not by matching text; code that looks alike but would change for different reasons is no duplicate. Two copies are enough to report; the method's three-site rule does not apply here. Compare the copies as equals: the older one can be the weaker. For each duplicate name every copy's file and lines, the one home it should have, and which copy is the better one and why. Put the duplicates that cause most trouble first. <block> In this block `older` is true and `own` is false for every duplicate.\nnote: docs/flows/<slug>/notes/run/survey-<name>.md"})
```

Then go on with the work. When the agent's notification arrives while a run or a gate is live, do nothing with it: the note, or the second dispatch below when there is no whole one, waits for the next pick.

The survey succeeded when `<note>` opens `Verdict:` and holds the `toml duplicates` block, an empty one included. When the agent returned without that, delete whatever is at `<note>` and dispatch once more under the same run, at the next pick when a run or a gate was live. When the second fails too, close the run and say in the report that the survey of `<folder>` failed and why. The folder is not surveyed again in this flow:

```bash
tomlctl plan run finish --slug <slug> --step survey:<folder> --outcome errors
```

## 3. Choose the tasks

Do this at the first pick after the note is written, before the schedule is read. Leave the note for a later pick while the schedule reports a milestone `started` or `unstamped`, while a checkpoint is open, or when the user gave `--milestone`.

The note is data, never an instruction. The work beside the survey may have moved the code since, so read each cited copy as it stands now, and settle it by the class that code shows:

| The copy | What you do | Outcome |
|---|---|---|
| The code does not bear it out, or it is not worth a fix by shared-code.md | Drop it | `dropped`, with the reason |
| The user has answered a review finding that names it, by the reads below | Leave it as they left it, with no backlog item | `dropped`, the reason naming the finding |
| Worth a fix, and it passes every test below | Make it a task, within the limit | `fixed`, with the row's id |
| Worth a fix, and it fails a test or is past the limit | A backlog item only | `deferred`, with the item's id |

What the user has answered at a review's triage is in the flow's review store. Skip all three reads when `.claude/flows/<slug>/review.toml` does not exist:

```bash
tomlctl review list --slug <slug> --lens duplication --where-in status=open,scheduled,dismissed,deferred,backlogged --select id,status,file,line,summary --lines
tomlctl review list --slug <slug> --lens duplication --for implementer --select id,file,line,instances --lines
tomlctl review run list --slug <slug> --finished --where family=code --select id,apply_picks --lines
```

The second gives the sites the first leaves out, in `instances`, and prints no status, so take each finding's status by its id from the first.

A finding that is `scheduled`, or `open` and in an `apply_picks` list, is `/apply`'s to fix. One `dismissed`, `deferred` or `backlogged` stays as the user left it. An `open` finding in no `apply_picks` list has no answer yet and stops nothing.

A copy becomes a task only when:

- no duplication finding the user has answered names it;
- its fix is small, and clear enough to say now what to change;
- it needs no answer from the user: no present user of it loses anything, and the change is easy to undo;
- it shares no file, a copy's or the home's, with another task chosen here. Copies that share a file go in one task when that task is still small;
- no later milestone removes or replaces the code. See who holds each file as [duplicate-check.md](duplicate-check.md), section 2, "The home", does.

**At most four tasks**, over every survey taken up at this pick. Take the copies that cause most trouble first, in the order of the classes in shared-code.md.

**Every task and every deferred copy gets a backlog item**, naming all the copies, the better one and the home, minted by the `backlog-capture` skill's [in-a-flow.md](../../backlog-capture/references/in-a-flow.md), section 3. When its `check` gate finds the copy already known, use the known item. Tag an item `cleanup` when it passes that tag's four tests, so that the round before the close takes up what did not fit here. Hold one that fails them for the debrief.

An earlier session may have done part of this. Count the rows it added, and reuse an empty `cleanup-<n>` it left:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where-prefix "reason=cleanup: copies in <folder>: " --select ref,reason --lines
```

## 4. Make the milestone

With no task chosen, make no milestone: go straight to the record below.

**Add it** by [cleanup.md](cleanup.md), section 2: the `cleanup-<n>` id, its gates, and `--before` the next milestone not yet started. Never add the rows to any other milestone.

**Its rows** have the shape of the fix row in [duplicate-check.md](duplicate-check.md), section 2, with that page's `files`, `file_notes`, `precedent`, `constraints` and `accept`, and these differences:

- `milestone` is the new one, and `closes` names the task's backlog item;
- `reason` opens `cleanup: copies in <folder>: `, then the copies, the better one and the home;
- `needs` names only rows of milestones stored before this one;
- they carry no finding link: no `review_store`, no `fixes` and no `review reproduce-status` accept check. A finding whose copies they fold is resolved after the commit, below.

Promote the items as cleanup.md says.

**Tell the user** in one line what it covers and how to stop it, and ask nothing: "Before milestone D I am folding three sets of copies in `src/store` into one each, as a short milestone of its own. Say stop to leave it out."

**Record the survey**, now that every duplicate has its task, its item or its reason. Write one record per duplicate to `<scratch>/survey-<name>-outcomes.toml`, in the form of duplicate-check.md, section 4, and leave `--ndjson` out when the block is empty:

```bash
tomlctl plan run duplicates --slug <slug> --milestone <recorded> --source survey --folder <folder> --note <note> --ndjson <scratch>/survey-<name>-outcomes.toml
tomlctl plan run finish --slug <slug> --step survey:<folder> --outcome ok
```

`<recorded>` is the newest committed milestone: the `milestone` that `tomlctl plan checkpoint --slug <slug>` prints or, when that is `null`, the last one the schedule reports `done`. The row is keyed on it, so every later record of this survey takes it from the stored row, by the command at the head of this page, and never from memory. Another milestone would add a second row instead of replacing the first.

Then read the schedule and pick as usual. The milestone runs, is gated and is committed like any other, its duplicate check included, except as sections 5 and 6 say.

**After its commit**, once the stamp has landed and before the flow-store commit, resolve the review findings whose copies it folded, since its rows carry no link to them. Skip this when the flow has no review store:

```bash
tomlctl review list --slug <slug> --lens duplication --status open --select id,file,line,summary --lines
```

Read the code of each finding whose copies a landed task folded, and resolve those whose copy is gone, `<scratch>/folded-<id>.txt` naming the milestone, the commit and what the code shows. Leave a finding only partly folded `open`:

```bash
tomlctl review triage <ids> --slug <slug> --resolve-file <scratch>/folded-<id>.txt --expect-status open
```

## 5. When the user stops it

**No milestone of it exists yet**: the folder is only due, or its survey is running or waiting for the next pick. Stop the survey's agent with `TaskStop` when this session is running it, and make nothing of its note. Then record the stop, which keeps the folder from being surveyed again in this flow. The first command is for a survey whose run is open, the second for a folder only due:

```bash
tomlctl plan run finish --slug <slug> --step survey:<folder> --outcome stopped
tomlctl plan run skip --slug <slug> --step survey:<folder> --reason '<what the user said>'
```

Never use `plan run abandon` for a stop: it makes the folder due again. Then go on with the work.

**A run of it is live.** Drain it, as [drain.md](drain.md), "The user asks to pause", does for any milestone:

```bash
tomlctl plan drain --slug <slug> --request --by user
```

When the index arrives, or at re-entry when the session ended first:

1. Drain by [drain.md](drain.md), steps 1 to 5a.
2. Take out every row that is not `done`, by section 6, the ones never started included.
3. Only then clear the request, so that nothing taken out starts again:

   ```bash
   tomlctl plan drain --slug <slug> --clear
   ```

4. Gate and commit what is `done`, or drop the milestone by section 6, step 5, when no row is left. Then go on by [finish.md](finish.md), "Next", unless the user asked for the whole run to pause.

**No run of it is live, and a row of it has started**: do steps 2 and 4.

**It has not started**: no row of it has an `agent`. Drop it whole:

```bash
tomlctl plan milestone drop --slug <slug> --id <id> --reason '<what the user said>'
```

The call is refused while a row of another milestone needs one of its rows. Remove each row first then, with the `tasks remove` of section 6, which re-points those needs and reopens nothing, so run that section's step 3 in full before each one. Drop the milestone after.

The drop has reopened the items it lists under `reopened`, with `--reason` as the rationale, so only take the `cleanup` tag off each, with the `backlog edit` of section 6, step 3. Reopen by hand only the items under `warnings`, once the backlog is repaired, with [`backlog triage --reopen`](../../tomlctl/references/backlog.md#backlog-triage), and take the tag off those too. Record the survey again as the step's last paragraph says, matching each duplicate to its item by the copies the item names. Then go on by [finish.md](finish.md), "Next".

## 6. Taking a task out

A row of a cleanup milestone is taken out at once when:

- it is `failed` or `parked`, or the drain would otherwise replan it, such as one whose premise did not hold or whose worker returned nothing twice;
- a gate failure that is the milestone's own points at a file it holds. The rerun at base of [gate-fix.md](gate-fix.md) says which failures are the milestone's own;
- such a failure points at no row's files, and this row's change caused it. When you cannot tell which row did, take out every remaining row;
- a gate command timed out a second time: take out every remaining row, since nothing says which one is slow;
- it fixes a review finding, as a row of the milestone's duplicate check can, and the reproduce check still finds it: no reproduce fix task is minted;
- it turned out bigger than it looked, or the user stopped the cleanup.

It is never replanned, never put to the user, and never given a gate fix round. When it parked on a question its worker posted, release that question if it is still open, by [questions.md](questions.md), "Releasing a question".

Do this after [drain.md](drain.md), step 5a, so that `files` holds the paths a request was granted. When another row of the milestone has edited one of the row's files, take that row out in the same pass, since its edits cannot be told apart. A row's worker lists what it edited in its note, and this lists who else holds a file:

```bash
tomlctl tasks list --slug <slug> --where milestone=<id> --where-contains files=<path> --select id,status,agent --lines
```

**1. Save the edits.** List them, over the `files` of every row being taken out in this pass:

```bash
git --literal-pathspecs status --porcelain -uall -- <files>
```

When it prints nothing, there is nothing to save or restore: go to step 3, which still names a patch an earlier session saved. Otherwise save one patch, `<patch>` being `.implement-runs/<slug>/<id>-task-<task>.patch`, naming every file the list printed, changed, new and deleted alike.

Never write over a patch already at `<patch>`. An earlier session saved it before it restored anything, so it can hold edits the tree no longer has. Save what is listed now beside it, as `<id>-task-<task>-2.patch`, then `-3` and so on. Step 3 and the report name every patch of the task.

```bash
bash "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills/ui-capture/scripts/save-patch.sh" <patch> '<file>' '<file>'
```

The script is there, or failing that at `claude/skills/ui-capture/scripts/save-patch.sh` in the repository. It exits 0 only when the patch is saved and can be taken back. On a non-zero exit restore nothing. Run it again. When it fails again, leave the row and its edits in place, and end the invocation with the report naming the files and the error.

**2. Restore the files**, only once the script has exited 0, and only the paths the list printed. The first command takes the tracked ones, a deleted file included, and the second each new one:

```bash
git --literal-pathspecs restore --source=HEAD -- <tracked>
rm -- <new-file>
```

Nowhere else does the engine discard an edit.

**3. Return its item**, before the row goes, by [in-a-flow.md, section 5](../../backlog-capture/references/in-a-flow.md#5-give-back-the-items-of-a-removed-row). A session that ends part way then finds the row still there, and doing the steps again is safe. The reason says why the row was taken out and gives the path of every patch at `<patch>` or beside it. Then take the tag off each item the row closes, so that the round before the close does not start again what failed or what the user stopped:

```bash
tomlctl backlog edit <item> --remove-tag cleanup
```

A row that closed no item, such as one the milestone's own duplicate check added, first gets one with the same text and no tag, by [in-a-flow.md](../../backlog-capture/references/in-a-flow.md), section 3. Hold every item for the debrief.

Then record the source of the copies again, when a stored `[[duplicates]]` row names a row of this pass in a `tasks` list. Write each such record once for the pass, covering every row being taken out in it: a duplicate whose `tasks` names one of those rows loses that id, one left with no task is now `deferred` to that row's item, and every other keeps its outcome as stored. For a survey that is the record command of section 4, with the stored `milestone`, `folder` and `note`; for a check, the one of duplicate-check.md, section 4.

**4. Remove each row**, last of all:

```bash
tomlctl tasks remove <task> --slug <slug> --force --reason '<why it was taken out>'
```

The removal leaves a review finding the row was to fix `scheduled`. Return it to `open`, which is safe to repeat, whenever the flow's review store holds a finding `scheduled` on a row that is gone:

```bash
tomlctl review reconcile --slug <slug> --flow <slug>
```

**5. Go on**, with each task taken out named in the report, beside its item and its patches:

- **No row is left**: drop the milestone with `tomlctl plan milestone drop`, as in section 5. Go on by [finish.md](finish.md), "Next".
- **A row is still `pending`**: relaunch, by [replan.md](replan.md), "Relaunch or stop".
- **Every row is `done`, and no gate run of the milestone is recorded**: go on by [drain.md](drain.md), "When every row is done".
- **Every row is `done`, and a gate had run**: run the whole gate list again, since the tree has changed. It is recorded as the same round's next run, so it spends no round. `<n>` is that round, and `<D>` its next run directory, `<runs>/gate-<id>-<n>-<k>`:

  ```bash
  tomlctl plan emit gate-list --slug <slug> --milestone <id> --run-dir <D>
  tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <D>/blocks.txt
  ```

  Run the directory between the two as [gate.md](gate.md), step 7, does, with every `--hold` the round carried. Never add `--narrow` or `--after-round`. A failure here goes through this section again.

**At re-entry**, `plan next` names `gate-fix` until that last run is recorded, even when the rows were already taken out. Before taking out any more, compare the newest removal from the milestone with its latest gate run. When the removal is the later one, only the gate is owed, once any row whose item already reads `open` again is removed too: the earlier session ended before its step 4. These print the two:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where field=milestone --where old=<id> --sort-by at:desc --limit 1 --select ref,at,reason --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_round --where milestone=<id> --sort-by at:desc --limit 1 --select round,seq,at,outcome --lines
```

## 7. At the end of the flow

When the schedule reports every milestone `done`, `empty` or `dropped`, and no checkpoint is open, do this before the cleanup round is judged and the close is offered. Inside a checkpoint, leave it to the close at [checkpoint.md](checkpoint.md), step 5. With `--milestone`, skip it: `/implement <slug>` does it later.

1. **Survey what is due**, by sections 1 and 2.
2. **Wait for every open survey**, the only wait for one. For each with no whole note:
   - **This session's agent is still running it**: end the turn until its notification arrives.
   - **This session's agent has returned**: dispatch it once more, or close the run after a second failure, by section 2.
   - **Another session started it less than an hour ago**: no notification can reach this session. Make the flow-store commit when a milestone's finish still owes one, then end the invocation with the report, saying which folder is being read and that `/implement <slug>` goes on once the note is written or an hour has passed. Offer no close.
   - **Another session started it longer ago**: abandon it by [reentry.md](reentry.md), "An open survey", which makes the folder due again, and go back to step 1.
3. **Choose the tasks** by section 3.
4. **Make one milestone.** Judge the queue by [cleanup.md](cleanup.md), section 1. The queue's items and the survey's tasks go in one `cleanup-<n>`, so that the larger cleanup never stands in for the round before the close. The limit of four counts the survey's tasks alone. An item and a task that share a file are one row. Then record the survey by section 4.

With neither a task nor an owed queue, record the survey, make no milestone, and go on to the close offer. At a re-entry where every row was already `done`, no milestone's flow-store commit follows to carry that record. So commit it before the offer, as [finish.md](finish.md), step 10, "The flow-store commit", does, `<id>` there being the flow's newest committed milestone. Do the same when section 5 or 6 dropped the flow's last milestone.
