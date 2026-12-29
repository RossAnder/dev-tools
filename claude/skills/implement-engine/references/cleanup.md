# The cleanup round

The small, clear fixes a flow's own work turned up, and the backlog items the user picked, done together in one gated milestone that the user is not asked about. It runs in two places: inside an accepted checkpoint ([checkpoint.md](checkpoint.md), step 3), and before the flow is offered for closing ([finish.md](finish.md), step 10). It never runs after every milestone.

`<slug>` and `<scratch>` mean what they mean in [run-milestone.md](run-milestone.md).

## 1. Is a round owed

The queue is the backlog itself: this flow's open items that are ready and tagged for it, at most eight a round, oldest first, and the user's picks, of any flow and outside that number.

```bash
tomlctl backlog list --flow <slug> --status open --need ready --tag cleanup --sort-by created --template '{id} {area}: {summary}'
tomlctl backlog reconcile --flow <slug> --select buckets.unlinked
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where support=cleanup --select id --lines
tomlctl plan emit schedule --slug <slug> --rows milestones --select id,state
```

**The user's picks** are the items the second command prints: promoted to this flow, with no task that closes them, as `/backlog` leaves a group it hands to an open flow. An item the user names at a checkpoint, before the close or between milestones becomes one when you promote it, by the command of section 2, so that a later session finds it. Leave out an item whose work an unfinished milestone's goal already takes in, since that milestone's elaboration plans it.

A pick has to be ready, with `need` at `ready`, and [clear](../../backlog-capture/references/in-a-flow.md#3-sort-what-a-run-raised). Read it against the code before you promote it, and again here. One that falls short is named to the user with what it lacks and stays where it is, neither promoted nor reopened. One the code has settled is closed on proof, with `--expect-status promoted` once it is promoted.

- **A cleanup milestone is unfinished**: that is the round. Start no other; promote any item its rows close that is still `open` (section 2), and run it by section 3.
- **At the end of the flow, with no checkpoint open, a folder is due for a larger cleanup, or its survey is open**: a round is owed, whatever the bullets below say. Inside a checkpoint, pass over this bullet: the folder or survey waits for the close that [checkpoint.md](checkpoint.md), step 5, comes to once the checkpoint's run is finished. Go by [area-cleanup.md](area-cleanup.md), section 7, which puts the survey's tasks and this queue in one milestone. When the survey yields no task, judge the queue by the bullets below.
- **The queue is empty**: nothing is owed.
- **A pick is ready and clear**: a round is owed whenever it comes. When the next bullet holds, the round takes the picks alone; otherwise it takes the tagged items too, judged by the last bullet.
- **A cleanup milestone has been committed since the newest ordinary one**, other than one whose rows, leaving out any its own duplicate check or a base failure added (a `reason` opening `duplicates <id>: ` or `base <id>: `, `<id>` being that cleanup milestone), are a larger cleanup's tasks alone, as the head of area-cleanup.md tells: nothing is owed for the tagged items. One round never calls for another, so what it or the fixes beside it raised stays in the backlog and is named at the close offer.
- **Otherwise** a round is owed for the tagged items that still fit, the first eight of them. Read each with `tomlctl backlog get <ids> --text-view`, against the code as it is now. One the code has settled is closed on proof, and one that no longer passes all four tests for the tag loses it and is raised with the user, both by the `backlog-capture` skill's [in-a-flow.md](../../backlog-capture/references/in-a-flow.md), sections 2 and 3. When none is left, nothing is owed for them.

The newest ordinary milestone is the `milestone` that `plan checkpoint` prints. When it prints `null`, the flow has no ordinary milestone, so any committed cleanup milestone counts as since; skip the stamp comparison. Store order does not say which commit came first, so compare the stamps: the cleanup milestone came since when the second command exits 0.

```bash
tomlctl tasks list --slug <slug> --where milestone=<milestone> --select commit --lines
git merge-base --is-ancestor <ordinary-stamp> <cleanup-stamp>
```

## 2. Make the milestone

**Add it.** Its id is `cleanup-<n>`, with the smallest `n` from 1 up that no milestone of the flow uses. The `apply-engine` skill's rules for a fix milestone on an approved flow settle the rest: its gates by [step 3](../../apply-engine/SKILL.md#3-resolve-the-gates), over the paths the fixes edit; how it is added to an approved plan by [step 5](../../apply-engine/SKILL.md#5-add-the-fix-milestone); and its place by [Called from a checkpoint](../../apply-engine/SKILL.md#called-from-a-checkpoint), with `--before` left out when no unfinished milestone is left:

```bash
tomlctl plan milestone add --slug <slug> --id cleanup-<n> --goal '<what the fixes tidy>' --support cleanup --gate '<command>' --before <next> --reason 'cleanup: <item ids>'
```

A `cleanup-<n>` that reads `empty` because an earlier session stopped before writing its rows is reused.

**Its rows.** One row per item, or one for a group of items that share files, each naming its items in `closes`. They take the shape of [replan.md](replan.md), "New tasks", with this milestone's id and a `reason` opening `cleanup: `. Carry the item's problem and proposal into the row, since a worker does not read the backlog, and state as a constraint that behaviour does not change. A row for a pick may change it, so its constraint says instead that nothing but what the item names may change. The queue also holds the copies that duplicate checks and surveys deferred: a row for one says instead that no present user is left worse off, and names the better copy and the home, by [shared-code.md](shared-code.md). A row's `needs` names only rows of milestones stored before this one; later milestones already wait for it.

**Promote the items** still `open` as soon as the rows are written; a pick already promoted to this flow is not promoted again. The plan is already approved, so nothing else does it, and only a promoted item is resolved when the work lands:

```bash
tomlctl backlog triage <ids> --promote --to <slug> --expect-status open
```

## 3. Run it

- **Inside a checkpoint**: run it as `--milestone cleanup-<n>` would, from [run-milestone.md](run-milestone.md), section 1. Its finish returns to the pass.
- **Before the close**: go to [run-milestone.md](run-milestone.md), section 2, whose schedule now picks it. Its own finish then offers the close.

It is drained, gated and committed like any other milestone, and the reconcile at its commit resolves its items.

**An item that turns out bigger than it looked**, once a worker or the drain shows it, is taken out of the round rather than grown. So is a row that fails or parks, or that a gate failure points at. All of them go by [area-cleanup.md](area-cleanup.md), section 6, which saves the row's edits as a patch, restores its files, removes the row and returns its items to the backlog without the tag.
