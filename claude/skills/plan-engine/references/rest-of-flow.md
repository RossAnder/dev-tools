# The work left in a flow

Agree with the user where the milestones not yet begun should go, all of them together. Entered from [elaborate.md, section 1](elaborate.md#1-preconditions), before a milestone is detailed, and from step 4 of the implement engine's [checkpoint.md](../../implement-engine/references/checkpoint.md#step-4-reconsider-the-rest).

## 1. Is a stop due

```bash
tomlctl plan checkpoint --slug <slug> --select direction,remaining
```

**The work left** is the milestones `direction.left` names, each with its state and goal in `remaining`; a milestone started, unstamped or being elaborated is left out. With none there is no account, no question and nothing to record, whatever `agreed` says; at a checkpoint, still propose part 4's additions when something built or learned argues for one.

- **`agreed` is `null`**: a stop is due. The user has never been given the account, and approving the plan did not agree its later milestones.
- **Otherwise** judge each entry of `changed` ([its kinds](../../tomlctl/references/plan-next.md#plan-checkpoint)): would it change whether a milestone left is worth doing, what it should build, or how? One that would makes the stop due. A `brief` entry is settled when a recorded decision holds the user's yes to that change.
- **No stop due**: say in one line when the direction was agreed and which entries you passed over, and go on with the work.

## 2. What to read

1. **What the finished milestones built and departed from**, by the reads elaborate.md, section 1, lists under "Read what the runs recorded".
2. **The open backlog on the ground ahead**, by [in-a-flow.md, section 1](../../backlog-capture/references/in-a-flow.md#1-look-up-what-is-already-known), over the `files` of the rows left and the paths their goals name.
3. **The listing**, below, near that same ground.
4. **What was changed by hand**, by elaborate.md, section 1, "Read what was changed by hand". Put each decision or brief line that no longer holds into the account, with the text you propose.

### The listing

What the project already has near the work. Make it fresh, from the code as it is now and never from a note:

- its pages or commands, from where they are registered: the router, the navigation, the command definitions;
- its services, from the modules those call;
- its stored data, from the schema, the migrations or the types that are saved.

Give each its name, its path and what it does for the user, and open those the work comes close to. The [owner record](write-and-prove.md#1-design) says which module holds a concern; it does not replace the listing.

## 3. The account and the question

Give one account in chat of all the work left as one piece, naming every milestone in it:

- what is built, and what the project already has near the work;
- what you would merge, make general, reshape or drop, and why, and what stays as planned;
- each new page, service or table beside what it would sit next to, with why that is not extended instead;
- the backlog items that bear on the work, each with your recommendation.

End with one open question in plain chat, where should this go, and end the turn. Draft nothing and record no elaboration before the user has answered. `as planned` is an answer.

## 4. Carrying it out

Do what the answer asks, and ask again only where it leaves a choice open. Each change to a milestone, row or surface takes a `reason` that says what changed.

**Reshape**: the goal holds, but its tasks no longer fit. Follow [A milestone sent back](elaborate.md#a-milestone-sent-back), which says when it is allowed. The reason is what the elaboration starts from:

```bash
tomlctl plan milestone update --slug <slug> --id <milestone> --defer --reason '<what changed and what to reshape>'
```

**Make general**: a reshape whose goal changes too, with `--goal` and, where it moves, `--serves` on the same call.

**Merge**, in this order, since a drop first would delete the rows:

1. Send the kept milestone back, as above, unless it is deferred: the rows it gains are not proved.
2. Move the rows with `tomlctl tasks update --ndjson`, each with `set.milestone` and a `reason`.
3. Update the kept milestone's goal, `serves`, gates and order. With `--after`, make it wait on each other id the emptied one's `after` names, and make every milestone whose `after` names the emptied one wait on the kept one too. `--after` replaces the whole list, so restate the ids already held. It takes only milestones stored earlier: when that refuses an edge, keep the other of the two, or add a new one in the right place, as in `Run later`.
4. Move what those verbs leave behind: surfaces with `plan surface set` and then `remove`, the `binds` of decisions with `plan decide`, and the section of `design/direction.md` with the Edit tool.
5. Drop the emptied milestone, as below.
6. Run `tomlctl tasks check --slug <slug>`, and settle what it reports.

**Run later**: no verb makes a milestone wait for one stored after it. Add one in the right place, move the rows and the `after` edges as in a merge, except an edge that would undo the new order, and drop the old one.

**Drop**: nobody needs it any more.

```bash
tomlctl plan milestone drop --slug <slug> --id <milestone> --reason '<the answer and why>'
```

It is refused when a worker has held one of the rows or another milestone's row stands on one: tell the user what stands in the way and ask again. Correct each record under `plan_refs` that no longer reads true. The drop has reopened the backlog items under `reopened`; reopen by hand only those under `warnings`, once the backlog is repaired, with [`backlog triage --reopen`](../../tomlctl/references/backlog.md#backlog-triage). Look for an unfinished small review of the milestone, by [elaborate.md, section 7](elaborate.md#7-re-entry-and-open-runs), and close it by [plan-flow-after.md, section 14](../../review-engine/references/plan-flow-after.md#14-a-small-review-of-one-milestone), "When the milestone no longer needs it".

**Move to the backlog**: worthwhile, but it no longer serves this flow's goal.

1. Record the work as a direction, by the "Move to the backlog" answer of [write-and-prove.md, section 1](write-and-prove.md#1-design), carrying over what the goal, rows and defer reason say. An item its rows were to close that already holds the work is that direction, so mint no other: it is `open` on a draft, and `promoted` to this flow after approval, when the drop in step 2 reopens it.
2. Drop the milestone, with the backlog id in the reason.
3. Correct the `plan_refs`, as for any drop.

**A backlog item the user takes** goes in by the table of [in-a-flow.md, section 3](../../backlog-capture/references/in-a-flow.md#3-sort-what-a-run-raised).

**Additions.** Propose a milestone or a direction only when something built or learned in this flow argues for it, and say what. A milestone the user takes is added deferred, by [Follow-up milestone](elaborate.md#follow-up-milestone) up to "Then elaborate". A direction goes by [in-a-flow.md, section 4](../../backlog-capture/references/in-a-flow.md#4-pose-a-direction).

**A changed criterion**, a wider goal included, or a stale decision or brief line amended, changes what the user approved. Edit the brief only on their yes, once part 5's decision holds it, then stamp it by "Amend" in [approve.md](approve.md), whose commits are its own. The stamp moves the baseline of `plan drift`, so first settle everything part 2 found stale, by "Stale decisions" in [elaborate.md, section 2](elaborate.md#2-surface-and-decide), asking about any the answer left open.

## 5. Recording it

Last, so that the edits the answer asked for do not read as changes since. Record a decision holding the user's words, `provenance = "user-stated"`, `surfaced = true` and `class = "structure"`, with `plan decide --new`. Then start and finish the run in one turn, since an open one would hold up a run in another session:

```bash
tomlctl plan run start --slug <slug> --step direction --session "$CLAUDE_CODE_SESSION_ID"
tomlctl plan run finish --slug <slug> --step direction --outcome ok
```

The caller's next commit carries both, with everything part 4 wrote.
