## Re-entry

Every invocation is a re-entry: the engine reads where the flow stands from the store, never from memory. After the pre-flight's stage check, start from one verb:

```bash
tomlctl plan next --slug <slug>
```

It prints `{stage, next, settle, checkpoint, milestone, step, round, beside}` (the keys and step rules are in the `tomlctl` skill's [plan-next.md](../../tomlctl/references/plan-next.md), section "`plan next`"). Settle each `settle` entry in the order printed, by the index below and the subsections after it; the scoped `plan check --milestone <id>` then runs after the pick, before the premises. With nothing left to settle, an open `checkpoint` comes next, by its paragraph below, before any milestone. Otherwise `milestone` is the milestone to work and `step` the step inside it, `round` naming the failed gate round for `gate-fix`: go to the reference the index names for that step, and run `plan next` again after any settle write that could change the answer. A `null` `step` with a `milestone` means it is past every rule: pick the next by [run-milestone.md](run-milestone.md), section 2. The verb prints no reference path; this index is the one map from its names to the procedure.

| `settle` kind | Settle it by |
|---|---|
| `open-run` | The open-run rule, below |
| `unstamped` | Unstamped milestones, below, and [finish.md](finish.md), subsection "Stamping on re-entry" |
| `parked` | Parked rows, below, and [finish.md](finish.md), section "Parked rows at the next invocation" |
| `request` | Unapplied requests, below, and [requests.md](requests.md), section "Re-entry" |
| `failed` | Failed rows, below |

| `step` | Reference |
|---|---|
| `premises` | [run-milestone.md](run-milestone.md), section 3; an apply row's anchor premises by [apply-rows.md](apply-rows.md), section "Anchor premises on a started row" |
| `before` | [finished-look.md](finished-look.md), section "Before the first launch", then [run-milestone.md](run-milestone.md), section 4 |
| `launch` | [run-milestone.md](run-milestone.md), section 4, after section 3 when the dispatch set has premises |
| `drain` | [drain.md](drain.md), steps 1 to 6, with step 6's replan in [replan.md](replan.md), for the run the open-run rule settled; rows left `failed` or `parked` with no open run are settled first by their `settle` kind |
| `reproduce` | [apply-rows.md](apply-rows.md), section "Reproduce check"; when `beside` lists `duplicates`, together with [duplicate-check.md](duplicate-check.md), section 3 |
| `settle` | [apply-rows.md](apply-rows.md), "Read the store and act", for the findings the milestone's rows fix; when `beside` lists `duplicates`, together with [duplicate-check.md](duplicate-check.md), section 3. Its section "Settle drain" follows only when a row's link carries `settles` |
| `duplicates` | [duplicate-check.md](duplicate-check.md) |
| `gate` | [gate.md](gate.md), step 7; for a latest run that owes held commands or unjudged proofs, its section "An owing run at re-entry", which merges the held run into it with `--rerun` and runs no list again; after a fix round, the "Gate again" narrow list of [gate-fix.md](gate-fix.md) first, which a cleanup milestone never has |
| `gate-fix` | [gate-fix.md](gate-fix.md), for the round `round` names. A run that owes only held commands or unjudged proofs is never named here: it is no failed round. For a cleanup milestone, [area-cleanup.md](area-cleanup.md), section 6, "At re-entry", first |
| `visual` | [visual.md](visual.md) |
| `look` | [finished-look.md](finished-look.md), section "After the gate", from its first step |
| `change` | [finished-look.md](finished-look.md), section "Act on the answer": the user has answered, so mint the rows from the newest `[[look]]` and ask nothing again |
| `commit` | [finish.md](finish.md), steps 8 to 10; for a milestone with surfaces, [finished-look.md](finished-look.md), section "New patterns, before the commit", first |
| `reconcile` | [apply-rows.md](apply-rows.md), section "Reconcile" |

The subsections below say how each kind is settled. Stale `in-progress` rows are no `settle` kind: the pre-flight resets them, as the subsection of that name says.

**The open-run rule.** `plan stage` lists each run still open in `open_runs`; an `implement:<id>` entry is a launch whose drain never ran `plan run finish`, a `reproduce:<id>` entry is a reproduce check whose store was never read, a `duplicates:<id>` entry is a duplicate check whose note was never fully acted on, a `visual:<id>` entry is a visual pass whose index was never read, and a `before:<id>` entry is a capture of the old screens that was never checked. All five are settled the same way, except a `duplicates:<id>` run whose note is whole, below. An open `elaborate:<id>` or `cold-read:<id>` run belongs to a plan elaboration: leave it alone, neither abandon nor wait on it. An open `checkpoint:<id>` run is no launch either: never abandon it here, and resume it as "An open checkpoint", below, says. An open `survey:<folder>` run holds up nothing either, and "An open survey", below, settles it. Read the open rows with their `session` and `run_id`:

```bash
tomlctl plan view --slug <slug> --for digest --select stage_inputs.runs
```

Settle each before anything else, and never resume one:

- **A run still live in this session**, its notification not yet arrived, is not re-entry. Wait for the notification and drain it, or stop it with `TaskStop` and the launch's `taskId` and drain it as `stopped`, by [drain.md](drain.md), step 1. Never abandon a live run, and never launch over one.
- **A run recorded under another session** may still have workers editing, since a Workflow outlives the conversation that launched it. Ask through `AskUserQuestion` before abandoning it, naming the run's `run_id`, its `session` and the milestone's rows still `in-progress`. When the user says it may still be running, stop the engine and change nothing.
- **Otherwise**, a run this session holds no task for, or one the user confirms has ended, close it:

```bash
tomlctl plan run abandon --slug <slug> --step implement:<id> --reason '<why>'
```

An open `reproduce:<id>` run closes the same way, with `--step reproduce:<id>`. Its verifiers changed no file and no task row, so there is no drift or audit read: relaunch its round, by [apply-rows.md](apply-rows.md), section "Reproduce check", once the milestone's rows are all `done` again. The round number is recomputed from the store, and the fix-round cap counts `reproduce <id> round ` reasons, so the relaunch spends no fix round.

An open `duplicates:<id>` run whose note, `docs/flows/<slug>/notes/run/duplicates-<id>.md`, opens `Verdict:` and holds a readable `toml duplicates` block is not abandoned: the agent finished, so settle the run from that note, by [duplicate-check.md](duplicate-check.md), section 5, before any row of the milestone is launched. Any other closes the same way, with `--step duplicates:<id>`; then run the check again from its start once the milestone's rows are all `done`, since an abandoned run does not count as the check having run.

An open `visual:<id>` run closes the same way, with `--step visual:<id>`; then the visual pass runs again from its step 1 under the same round, by [visual.md](visual.md), section "Re-entry".

An open `before:<id>` run closes the same way, with `--step before:<id>`; then the old screens are captured again from the start, by [finished-look.md](finished-look.md), section "Before the first launch". No worker had been launched, so there is no drift or audit read. `plan next` names `before` until such a run finishes `ok` or is skipped.

An abandoned `implement:<id>` run has no index, so its rows stand in for one. Its workers wrote `done`, `failed` or `parked` on their own rows, and a row still `in-progress` is a `no-return`. Run the drain's lane check from [drain.md](drain.md), steps 3 and 5, before the reset below: it reads the run row the other session recorded, so it answers for an abandoned run as for a finished one.

**An open checkpoint.** `checkpoint` names a checkpoint the user accepted and an earlier session did not finish, as `{milestone, step, session}`. It is no `settle` kind and blocks nothing. Once every `settle` entry is settled, resume it by [checkpoint.md](checkpoint.md), section 5, which finds its place from the stores, a half-run milestone of the pass included. When the user no longer wants it, end it by that section's "Ending it early", never by abandoning its run. An engine started with `--milestone` ignores it: the pass starts its own milestones that way, and so may the user. [finish.md](finish.md), "What follows the reconciles", says whether a milestone's finish returns to the pass: one whose `support` makes it the pass's own does, and so does an ordinary one that was settled or run ahead of the pass by checkpoint.md, section 5.

**An open survey.** A `survey:<folder>` run is one agent reading a folder for copies, by [area-cleanup.md](area-cleanup.md). It is no `settle` kind, and no milestone waits for it:

- **Its note is written**, opening `Verdict:` and holding a readable `toml duplicates` block: leave the run open. The next pick turns it into its milestone, by area-cleanup.md, section 3.
- **No such note, and the agent may still be reading**: leave it. That is so while this session's agent has not returned, and for a run another session started less than an hour ago.
- **No such note, and this session's agent has returned**: leave the run open. The next pick dispatches it once more under the same run, or closes it after a second failure, by area-cleanup.md, section 2.
- **No such note, and another session started it an hour ago or longer**: abandon it, which makes the folder due again:

```bash
tomlctl plan run abandon --slug <slug> --step survey:<folder> --reason '<why>'
```

**A drain request.** A milestone the user paused, by [drain.md](drain.md), "The user asks to pause", leaves its request in `.implement-runs/<slug>/drain.json`, and every worker of the next launch would read it and return `drain: true`. When the drained milestone holds a larger cleanup's tasks, as the head of [area-cleanup.md](area-cleanup.md) tells, the user stopped it for good: once its run is settled, go by that page's section 5, which takes out what is not `done` and only then clears the request. Otherwise, once every run is settled, and before the next launch of any milestone, read it and clear it:

```bash
tomlctl plan drain --slug <slug>
tomlctl plan drain --slug <slug> --clear
```

The first prints `{requested, requested_at, by}`; when `requested` is `true`, name the paused milestone's resumption in one informing line of the report. The rows the drained run held read `pending` and run at that launch like any other.

**Stale `in-progress` rows.** With every run settled, the pre-flight resets each row still `in-progress` to `pending`, its edits left in place for the next worker's own-diff step. With a run still open this reset waits, because a live run's workers own those rows.

**Unstamped milestones.** A milestone whose rows are all `done` with an empty `commit` is one whose invocation ended between the commit and the stamp, or before the gate passed; the schedule reports it `unstamped`, which empties the pick until the milestone is settled. Settle it before picking, by [finish.md](finish.md), subsection "Stamping on re-entry": stamp it from `HEAD` (a milestone holding an apply row also runs the findings reconcile), or otherwise send an apply milestone back through the reproduce check and the settle drain before its gate, and rerun the gate for a milestone with no apply row; either goes by way of the duplicate check when `plan next` names `duplicates`, as its `step` or under `beside`. A milestone whose plan store holds a gate acceptance for its last gate round, a `[[gate_accept]]` row of kind `accept`, is never gated again: the user accepted that round's failures, so it goes on as a gate that passed. A held command the acceptance does not name, or an unjudged proof, still keeps it owing, and `plan next` names `gate` for it: settle that by the held run of [gate.md](gate.md), "An owing run at re-entry", never by the full list. A milestone with `ui_states` then runs its visual pass before the commit, by [visual.md](visual.md), unless the plan store holds a `[[visual_accept]]` row for its current round: the user accepted that round's failure, so the pass is skipped and the milestone goes to the commit. A failed visual round without an acceptance still reaches the report with no commit. A milestone with surfaces that was not committed goes to the step `plan next` names and to no other: with `look`, `change` or `commit` its gate has passed and is not run again. A gate run here still counts the fix rounds already spent from the milestone's recorded `[[gate_round]]` runs, by [gate-fix.md](gate-fix.md), "Two rounds at most", so a milestone stopped after round 2 stops again, unless the plan store holds `[[gate_accept]]` rows of kind `extra-round` for the milestone, each raising its round cap by one.

**Parked and failed rows of a cleanup milestone**, one whose `support` is `cleanup`, are taken out by [area-cleanup.md](area-cleanup.md), section 6. Never ask the user how to unblock one, and never replan one. The next paragraph and "Failed rows" are for every other milestone.

**Parked rows.** For each parked row of every milestone the schedule reports `parked`, not only the one about to run, ask the user through `AskUserQuestion` how it is unblocked, and replan it to `pending` through audited verbs with the answer as the `reason`, before the invocation's first pick. At a later pick they are held while anything else can run, by [run-milestone.md](run-milestone.md), section 2, "Parked milestones". The procedure, the record shape and dropping a task are [finish.md](finish.md), section "Parked rows at the next invocation"; a row parked on an open question is asked that question, by [questions.md](questions.md), section "At the drain". A row the user leaves parked stays parked and holds its own milestone and the milestones downstream of it; when a worker had started it, the schedule holds every milestone on it.

**Unapplied requests.** A request ruled while its run was live but never applied, because the session ended before the drain's Granted requests step, is applied once every open run is settled and before the pick, by [requests.md](requests.md), section "Re-entry". Until then the pre-flight exempts its granted paths from the clean-tree check.

**Failed rows.** A row of the milestone left `failed` by an earlier invocation is not dispatched again as it stands, since the dispatch set keeps only `pending` rows. Read its note and replan it by [replan.md](replan.md), or an apply row by [apply-rows.md](apply-rows.md), section "Failure on an apply row", before the premises run.
