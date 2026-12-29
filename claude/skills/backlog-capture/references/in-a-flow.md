# Working the backlog inside a flow

How an orchestrator running a flow looks up the backlog items its work touches, closes the ones it
can prove settled, sorts what the work raised, puts a direction to the user, and gives back what a
task row was to close when the row, or its work, is taken out. The engine that sends you here says when; this file says how. Capture itself, the `check` gate and the field
meanings are in [SKILL.md](../SKILL.md). How to ask, when to ask and how to report are the
[`dialogue`](../../dialogue/SKILL.md) skill's.

One line runs through all of it: **you settle facts, the user settles worth and fit.** Whether a
fault is still there is a fact you can prove. Whether something is worth doing, or belongs in this
flow, is always theirs.

Only the orchestrator does any of this. Wording goes into a file staged with the Write tool and is
passed by a `-file` flag, never typed into the command, and every `triage` names the status you
read with `--expect-status`. A `skipped_stale` id was moved by someone else since: leave it alone.

## 1. Look up what is already known

Run the lookup over the paths in hand: the files and directories the plan will touch, or the ones
the finished work did. Repeat `--touching` for each.

```bash
tomlctl backlog list --touching <path> --touching <path> --where-in status=open,promoted,parked --template '{id} [{status}/{need}] {kind} {area}: {summary}'
```

It keeps an item whose area is the path, contains it or lies under it, or whose evidence names a
file that does, so a broad area brings in items that have nothing to do with the work. Read the
summaries, then read in full only those that bear on it:

```bash
tomlctl backlog get <ids> --text-view
```

Give each of those one place:

- **The code has settled it**: close it by section 2.
- **`promoted`**: a flow has claimed it. Leave it to that flow and its reconcile.
- **`open`, and the work in hand covers it**: name it in the `closes` of the task that does the
  work. Widening the work to take it in is a question of fit, so that one is the user's.
- **`open`, and the work bears on it without covering it**: offer it, with your recommendation,
  when there is a real case for taking it up now.
- **`parked`**: the user set it aside. Raise it only when its `park_reason` no longer holds, and
  say what changed.
- **Anything else** stays as it is, without a mention.

## 2. Close on proof

You may close an item unasked in two cases, and no others:

| Case | Proof the text must cite | Transition |
|---|---|---|
| It is fixed | the commit that fixed it, or the `file:line` that now does what it asked for | `--resolve` |
| Its subject is gone | the commit that removed or replaced the code, file or feature it is about | `--dismiss` |

```bash
tomlctl backlog triage <id> --resolve --resolution-file <file> --expect-status open
tomlctl backlog triage <id> --dismiss --reason-file <file> --expect-status open
```

Open the cited commit or line in this session and check it against the whole item. These are not
proof:

- a path that does not exist, until you know the item is not newer than your tree
  ([the base commit](../SKILL.md#always-record-the-base-commit)) and the code has not simply moved;
- a fix for part of what the item says;
- a fault that did not show up when you looked once, such as a flaky test that passed;
- your view that it is minor, old or not worth doing. That is the user's to say.

Name each item you closed in the debrief, with its proof in a few words, so the user can disagree.
`tomlctl backlog triage <id> --reopen --rationale-file <file>` undoes either.

## 3. Sort what a run raised

Put every candidate through the [`check` gate](../SKILL.md#the-backlog-check-gate) first. A repeat
of a known item is recorded with `backlog seen` and goes no further here. Mint each new one before
you ask about it, with `flow` set to this flow and an honest `need`, so that a question held for
later, or a session that ends, loses nothing.

**Cleanup, without asking.** The tag is as much for a stale comment or page, dead code, an unused
setting or a message that says something false as it is for a copy. Tag an item `cleanup`, with
`need` at `ready`, only when all four hold:

1. the fix is clear and small: you could say now exactly what to change, and nothing is left to
   find out;
2. it is in code this flow touched;
3. it changes no behaviour, beyond putting right what a message or a page says, or it folds copies
   of one thing into the better one and leaves no user of them worse off, by
   [shared-code.md](../../implement-engine/references/shared-code.md);
4. it settles no direction: nobody would want a say in how it is done.

An item that passes tests 1 and 4 is **clear**, whether or not the other two hold.

This flow's open `cleanup` items are what its cleanup round takes without a pick, so the tag is
what schedules the fix. When in doubt, leave it off and raise the item. One that turns out bigger
than it looked loses the tag and is raised like any other:

```bash
tomlctl backlog edit <id> --remove-tag cleanup
```

**Everything else is raised**, one pick per item, with a recommendation and what each option would
cost or delay. Leave out an option the flow cannot offer, such as a later milestone when none is
left:

| Option | What you do on the pick |
|---|---|
| Address it now | Add the work to the flow now, by the calling engine's rules for new tasks and milestones |
| A later milestone | Add it to that milestone the same way; when its tasks are not written yet, add the work to its goal so that its elaboration plans it |
| A later flow | Leave the item open. This is the leave-it option |
| Reject | `--dismiss`, with the pick as its reason |

For either of the first two, the task that does the work names the item in its `closes`, and the
item is promoted to the flow, because only a promoted item is resolved when the work lands. The
approval of a draft plan promotes what its tasks close; in a plan already approved, do it yourself:

```bash
tomlctl backlog triage <id> --promote --to <slug> --expect-status open
```

When the pick also settles what the item was waiting to have decided, record that with `--take`
(section 4), before any promotion.

**Ask now or hold** by the dialogue skill's [When to ask](../../dialogue/SKILL.md#when-to-ask).
Most raised items change nothing the run does next, so they wait for the debrief with your
recommendation while the run goes on. Ask at once only when one changes what should run next.

## 4. Pose a direction

A direction is a proposal the user can take, park or reject in one pick. Do the reading first, so
that they never turn the same thing down twice.

**Read what was decided on the same ground.** Probe with the direction's kind, area and evidence:

```bash
tomlctl backlog check --summary - --kind direction --area <area> --evidence <path> < <file>
```

Beside the verdict, `directions` lists every open, parked and rejected direction on that ground,
with its reason, however differently it was worded. When one of them is the same proposal:

- **open**: use that item, not a second one. Where its text already records the user's decision,
  carry the decision out rather than asking again.
- **parked**: leave it, unless the reason it was parked no longer holds.
- **rejected** (`dismissed`): do not raise it again, unless you hold evidence the rejection did not
  have. Arguing the same case better is not evidence. When you do raise it, say that it was
  rejected, give the reason recorded then, and say what is new.

**Write it so it can be picked on.** `problem`, `proposal` and `value` are each filled, in words
that stand without this session, and `settled_by` too when something could be checked first.
`need` is `decision`.

**Pose it** with your recommendation and why. What each pick does:

```bash
tomlctl backlog triage <id> --take --expect-status open
tomlctl backlog triage <id> --park --reason-file <file> --expect-status open
tomlctl backlog triage <id> --dismiss --reason-file <file> --expect-status open
```

`--take` accepts it: the item stays open, is marked `ready` and dated, and waits for a plan to pick
it up. A direction this run raised is put with section 3's options instead, since the user is also
choosing where it goes: the first three accept it, so run `--take` before the rest, unless
the user's words set it aside, which is a park.

**After a pick on an item decided before:**

- `--take` also works on a parked item, with `--expect-status parked`. A rejected one is first
  reopened, with the new evidence as its rationale, and then taken.
- A compacted item cannot be reopened. Mint the proposal under a summary that says what is new,
  with the old id in `related`, then record the pick on that row.
- Still rejected: leave the status alone, and add the evidence that was weighed with
  `tomlctl backlog seen <id> --evidence <ref>`, so the next reader knows it was considered.

## 5. Give back the items of a removed row

`tasks remove` reopens nothing and deletes the row's own link, so an item only that row was to
close would stay claimed by a flow that no longer does it. Do this before the removal, while the
row can still say what it closes. `plan milestone drop` reopens the items of its rows itself and
needs none of this.

The same goes for a `done` row whose work was taken out of the tree again, as when the user keeps
the old screen: the row stays, and the reconcile after the commit would resolve what it closes. Do
this before that commit, reading "going" below as "its work is gone". Leave out an item that the
part of its work still in the tree settles.

Read what the row closes, `<ref>` being its `ref`. No output, or an empty list, means there is
nothing to give back:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array backlog_links --where ref=<ref> --select closes --lines
```

For each item, see which rows of the flow close it:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array backlog_links --where-contains closes=<id> --select ref --lines
```

For a row that stays without its work, first take the item out of its `closes`, re-issued whole
through "The audited update" of [replan.md](../../implement-engine/references/replan.md), `[]` when
none is left.

When the rows named include one that is staying with its work, leave the item claimed. When they
are all going, reopen the item if it is `promoted` to this flow, with a file that says why the row went:

```bash
tomlctl backlog triage <id> --reopen --rationale-file <file> --expect-status promoted
```

Then remove the row, unless only its work went. When the removal is refused and the row stays after all, promote the item
again, as section 3 does.
