# Finish a milestone: tangential discoveries to the parked re-ask

The drain's steps 8 to 11 and the parked re-ask: the backlog lookup and what the run raised, handovers, the two commits with stamping, the checkpoint offer, the cleanup round and the close offer between them, the next milestone, the closing report, and the parked rows at the next invocation. The procedures of steps 8 and 9, stamping on re-entry and the parked re-ask are in [finish-reentry.md](finish-reentry.md): the lookup of step 8 runs at every close, and each other part is read only when the trigger its stub below names fires. It follows [gate.md](gate.md), or [drain.md](drain.md), step 6, and [replan.md](replan.md), "Relaunch or stop", when the milestone cannot gate.

`<slug>`, `<id>`, `<scratch>` and `<round>` mean what they mean in [run-milestone.md](run-milestone.md): the flow, the milestone, the session scratchpad, and the launch count of this milestone in the session; `<run_id>` is the run the drain's lane check printed. Payloads for `tomlctl` are `.toml` record files staged in `<scratch>` with the Write tool, a `[[record]]` table per row; no heredocs, no pipes out of `tomlctl`.

## 8. Tangential discoveries

**Look up the ground first, every time.** At every milestone going on to its commit, whether or not the run raised anything, look up the open backlog items on the paths it changed and settle them, by [finish-reentry.md](finish-reentry.md), section 8, "Look up the ground the milestone touched".

Then read the attempts of every run of the milestone for what they carry beyond the work:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,run_id,tangential,sources --lines
```

**Trigger:** read the rest of [finish-reentry.md](finish-reentry.md), section "8. Tangential discoveries", when an attempt it prints holds a tangential entry or a source, when a gate run of this milestone recorded a command `flaky`, or when another step named a backlog candidate for here: an escalation, a visual note, a base failure, or a handover proposal that is follow-on work. That section checks each candidate against the backlog before minting, and promotes each source into `docs/references/`. A tangential entry reporting breakage this milestone's own work caused in a file no row holds is a replan input ([replan.md](replan.md)), not a candidate. With none of these, there is nothing to capture beyond the lookup.

## 9. Handovers

**Trigger:** read [finish-reentry.md](finish-reentry.md), section "9. Handovers", when an index entry's `handover` is not `''` or an attempt records a handover proposal. Only you write a handover, and only for a step no agent can perform; that section judges each proposal and records the real ones. With no proposal, there is nothing to write.

## 10. Commit

Run this only when the gate's record prints `gate_passed` `true`, or `tomlctl plan next --slug <slug>` names a step past the gate, as it does for a milestone with no gate; an acceptance alone is not enough, by [gate-fix.md](gate-fix.md), "Past the last round". A milestone with `ui_states` also waits until its visual pass has passed or the user accepted the failure of its last pass, pass 3, by [visual.md](visual.md), section "Accepting a failed last round". An accepted round is a `[[visual_accept]]` row of the plan store for the milestone and that round; the commit proceeds on the record, and the report records it as a `gate` entry ([report.md](report.md)). A visual round that failed without an acceptance reaches the report with no commit.

A milestone with surfaces commits when `tomlctl plan next --slug <slug>` names `commit` for it, which it does once the user's finished look has landed, a blocker they landed with included. Before you stage anything, write the patterns they accepted into the design document, by [finished-look.md](finished-look.md), "New patterns, before the commit".

A survey of a folder still running beside the milestone, an open `survey:<folder>` run, does not hold the commit.

**Stage exactly the milestone's work.** The list holds every changed path, deletions included, that an entry in the `files` of a row of the milestone owns, wherever it lives, under the flow's own directories too; a folder entry owns every file beneath it, and a store brings its changed `.sha256` sidecar. Read the whole result once before staging:

```bash
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for work
```

- `untracked_by_folder`: untracked paths that reached the list only through a folder entry, such as a stray `.env` or a scratch file. Look at each: one that is the work's own output is staged with the rest; any other stays out of the commit, its line removed from the path file below, and the report says so with one `reconcile` line per path, `needs_person` left out.
- `unmatched`: row files that match no changed path and no ignore rule. Nothing to stage: the row named a file it left unchanged, or one an earlier commit already holds.
- `ignored`: `{path, rule}` for each row file the repository's ignore rules hide. Stage none of them and never `git add -f`: the ignore rules are the repository's. The report's record call builds one `reconcile` line per path itself ([report.md](report.md)), as the clone's tracking mode allows, so the user can add an exception or accept that the file stays local.
- `stage` and `paths`: what `git add` takes and what the commit takes as its pathspec. They differ on a rename staged in an earlier session, which reads as a staged deletion of the old path that `git add` refuses and the commit needs, and on a file added and deleted again within the milestone, which `git add` must drop from the index and the commit cannot name.
- `gone`: paths on neither disk nor `HEAD`, such as a file made and deleted again in the milestone. Nothing to commit.

Then write the two lists to path files, one unquoted path per line, stage exactly the stage list and commit with the paths list as pathspec, so nothing else already in the index rides along and a folder's thousand files never meet the command-line limit:

```bash
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for work --get stage > <scratch>/implement-<id>-work-stage.txt
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for work --get paths > <scratch>/implement-<id>-work-paths.txt
git --literal-pathspecs add --pathspec-from-file=- < <scratch>/implement-<id>-work-stage.txt
git --literal-pathspecs commit -m '<message>' --pathspec-from-file=- < <scratch>/implement-<id>-work-paths.txt
```

Remove an `untracked_by_folder` path you leave out from both files with the Edit tool before the `git add`. When an accepted pattern was written, add to both files, one line each, the paths the `design-language` skill said it changed, the design document among them: no row owns them, so the verb never lists them, and the pattern belongs in the same commit as the screen that brought it. Leave out one the repository ignores, and say so in the report. Never `git add -A`, `git add .` or `commit -a`. A deleted file in the stage list is staged as a deletion by the same `git add`, and `--literal-pathspecs` keeps a path holding `[`, `*` or `?` from matching as a glob.

**The message** comes from the `commit-conventions` skill, applied to the staged tree. Draft it there; never write one directly. Every time this engine invokes that skill for a commit, this one and each other the engine makes, state the line `ENGINE-AUTOCOMMIT: implement` in the context you hand it, never in the message: the skill reads it there as an engine commit and offers no split. Its body is drafted from what the milestone's attempts record, never from the staged diff and memory alone. Read it once before drafting:

```bash
tomlctl plan emit commit-notes --slug <slug> --milestone <id>
```

It prints each row of the milestone with its newest attempt's `summary` and `not_run`, the commands of the checks that attempt records as not run. Build the body from the summaries, and claim no proof the attempts do not record: a check in `not_run` is never written as run, passed or proven. Where the body would name such a check, say it was not run, and that its reason is in the task's run note. A row with an empty `summary` has no recorded attempt, so the body says nothing of it beyond what the staged tree shows. A check the project requires that an attempt records as not run is the drain's to turn into a fix task before the gate ([drain.md](drain.md)), never something this body papers over.

**A failed commit**, a pre-commit hook rejecting it among them, stops the engine: report the hook's output, stamp nothing, and leave the tree as it is.

**Stamp** the sha on every row of the milestone:

```bash
git rev-parse HEAD
tomlctl tasks update <N1,N2> --slug <slug> --commit <sha>
```

A backlog row a milestone task closes may now be complete; reconcile it before the second commit, so its resolution lands there:

```bash
tomlctl backlog reconcile --flow <slug> --apply
```

When the milestone holds an apply row, reconcile its findings here too, by [apply-rows.md](apply-rows.md), section "Reconcile". When it holds a larger cleanup's tasks, as the head of [area-cleanup.md](area-cleanup.md) tells, resolve the review findings whose copies it folded, by that page's section 4, "After its commit".

**What follows the reconciles.** Up to three things come before the flow-store commit, always in this order: the checkpoint offer, the final cleanup round, the close offer. Read first whether a checkpoint is open, which prints nothing when none is, and what this milestone's `support` is:

```bash
tomlctl plan next --slug <slug> --get checkpoint
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where id=<id> --select support --lines
```

**A checkpoint is open**: skip all three, since the checkpoint offers what is left at its own end. Make the flow-store commit. A milestone whose `support` is `settle`, `apply` or `cleanup` belongs to the checkpoint, so return to its pass, [checkpoint.md](checkpoint.md), section 3, with no report of its own. So does an ordinary milestone that [checkpoint.md](checkpoint.md), section 5, settled or ran ahead of the pass, even one the user had named with `--milestone`. Any other ordinary milestone, one the user named with `--milestone` while the checkpoint stayed open, ends the invocation with the report.

**None is open**:

1. **The checkpoint offer**, unless this milestone's `support` is one of those three words: judge it by [checkpoint.md](checkpoint.md), sections 1 and 2. On a yes, skip 2 and 3, make the flow-store commit, and run the pass. On an offer put and left unanswered, skip 2 and 3, make the flow-store commit, and end the invocation with the offer in the debrief.
2. **The final cleanup round**, when the schedule now reports every milestone `done`, `empty` or `dropped`: first survey a folder that is due and wait for an open survey, by [area-cleanup.md](area-cleanup.md), section 7. Then see whether a round is owed, by [cleanup.md](cleanup.md), section 1. When it is, skip 3, make the flow-store commit, then make and run the round, whose own finish offers the close. When the user gave `--milestone`, the engine runs no other milestone: make no round, and say in the debrief that `/implement <slug>` runs it and then offers the close.
3. **The close offer**, next.

**Offer to close the flow.** When the schedule reports every milestone `done`, `empty` or `dropped` now that the stamp has landed (the same test that removes the base tree, below), and nothing above skipped this, ask the user whether to close the flow. Never close it unasked: the user may still want more from it. Name the open backlog items tagged `cleanup` that the flow leaves behind, when there are any. A deferred, parked or unfinished milestone keeps the flow open, and asks nothing. Read the warnings a close would print first, after the reconciles above:

```bash
tomlctl plan emit schedule --slug <slug> --rows milestones --select id,state
tomlctl review list --slug <slug> --count-by status
tomlctl backlog reconcile --flow <slug> --select counts
```

The warnings are the flow's review findings `unverified`, `open` or `scheduled` (a flow with no review store has none) and its backlog claims `unlinked`, `stalled` or `in-progress`. Ask by the `dialogue` rule, the counts that are not zero stated before the question: "Close the flow", which marks it `complete` and drops it from the registry, so `flow resolve` binds it only by an explicit slug, and "Leave it open", the leave-it option, first and recommended when a warning exists; "Close the flow" is first and recommended when none does. A dismissed or empty answer leaves the flow open and is reported as pending. On "Close the flow":

```bash
tomlctl plan close --slug <slug>
```

It writes `context.toml` and the registry `.claude/active-flow.toml`, each with its sidecar, so the close lands in the flow-store commit, or in the checkpoint's own commit when the offer came at the end of a checkpoint. The flow list below holds all of them once the flow is closed. Keep its `warnings`, each `{kind, status, ids}` for findings or `{kind, bucket, ids}` for backlog claims, and `deregistered` for the report ([report.md](report.md), "What comes next"). A refusal, such as a milestone the schedule no longer reports finished, closes nothing: quote it in the report and leave the flow open. The invocation ends at this milestone either way, by the Next rule below.

**The flow-store commit.** The stores, the run's notes, the gate logs, the backlog, the close's writes and the reference files of step 8 go in a second, small commit of their own, with its message from the `commit-conventions` skill too, `ENGINE-AUTOCOMMIT: implement` stated in the context you hand it. When the Next rule below ends the invocation at this milestone, with no checkpoint pass to run first, gather and record the report first, by "Record the report" in [report.md](report.md), so the report lands in this commit; when it goes on to the next milestone, the report waits for step 11. Then read the flow list once, made now and not before the milestone commit, since the stamp, the reconciles and the report have written stores since:

```bash
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for flow
```

**Local mode.** When it prints `"mode": "local"`, this clone keeps its flow stores out of git (`tomlctl flow tracking` reads `local`): there is no flow-store commit. Skip the rest of this step, including the reference files of step 8, which stay uncommitted for the user, and say so in the debrief when [report.md](report.md), "What comes next", asks for it. The stamp written above still names the milestone commit, which is in git. Otherwise list its paths and commit them:

```bash
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for flow --get paths > <scratch>/implement-<id>-flow-paths.txt
git --literal-pathspecs add --pathspec-from-file=- < <scratch>/implement-<id>-flow-paths.txt
git --literal-pathspecs commit -m '<message>' --pathspec-from-file=- < <scratch>/implement-<id>-flow-paths.txt
```

The verb never prints `docs/references/`, so add each reference file step 8 promoted into to the path file, one line each, with the Edit tool before the `git add`. The list holds every changed path under `.claude/flows/<slug>/` and `docs/flows/<slug>/notes/run/`, the backlog store, the inputs store the question loop writes, the owner record `.claude/owners.toml`, each review store a `[[finding_links]]` entry of the milestone names outside the flow's directory, and, once the flow is closed, the registry, each with its `.sha256` sidecar, which the pre-commit hook compares with its store. A path a row's `files` hold is left out, except a store and its sidecar written again after the milestone commit, which are both listed once every row is stamped. The call without `--get` above printed `ignored` too: `{path, rule}` for each such path the ignore rules hide, such as a gate log under a `*.log` rule or the backlog under a `.claude/*` rule. Stage none of them and never `git add -f`; the report's record call builds one `reconcile` line per path, quoting `rule`, unless `tomlctl flow tracking` reads `tracked`, so the user can add an exception or accept that the record stays local. When the report is recorded here, take `paths` from a call made after it, since the report wrote the plan store. This commit may stage another session's elaboration writes, which stay non-runnable because that milestone stays deferred until its elaboration's last write.

### Stamping on re-entry

**Trigger:** read [finish-reentry.md](finish-reentry.md), section "Stamping on re-entry", when a later invocation finds a milestone whose rows are all `done` with an empty `commit`: its run ended between the commit and the stamp, or before the gate. That section stamps it from `HEAD` when `HEAD` holds its work, and otherwise sends it back through the gate. After a stamp from `HEAD`, a milestone holding a larger cleanup's tasks also has its folded findings resolved, as step 10 says, before the flow-store commit.

### Remove the base tree

Once the flow-store commit of the flow's last milestone has landed, or its milestone commit in local mode, `plan emit schedule` reporting every milestone `done`, `empty` or `dropped`, and no checkpoint pass or cleanup round follows, remove the repository's one base tree that the base reruns of [gate-fix.md](gate-fix.md) kept between milestones:

```bash
tomlctl gate base remove
```

With no `--at` it removes the default tree, unlinking every link inside it before removing it and never touching what a link points at; it succeeds when there is no tree, so it is never skipped.

### Next

Once this milestone is committed, or dropped by [area-cleanup.md](area-cleanup.md), section 5 or 6, take the first that applies:

1. **It belongs to an open checkpoint, or checkpoint.md's section 5 settled or ran it ahead of the pass**: return to the pass, [checkpoint.md](checkpoint.md), section 3.
2. **The user accepted a checkpoint above**: run the pass. It comes back here when it finishes, for the cases below.
3. **An offer above was put and not answered**: end the invocation.
4. **`--milestone` was given**: end the invocation once the milestone it named has been run in it, or dropped. When it has not, because a checkpoint accepted before the first pick ran first, go to run-milestone step 2 with the same `--milestone`.
5. **A final cleanup round is owed**: make it by [cleanup.md](cleanup.md), section 2, with a survey's tasks in the same milestone by [area-cleanup.md](area-cleanup.md), section 7, then go to run-milestone step 2, which picks it.
6. **The schedule reports every milestone `done`, `empty` or `dropped`**: the flow's last has landed and the close offer ran, so end the invocation. After a drop neither the last round nor the close has been judged yet: first take items 3 and 4 of [run-milestone.md](run-milestone.md), section 1, "The stage", with the commit of the close it gives.
7. **Otherwise** go to run-milestone step 2. Its schedule decides whether anything runs, so a parked row does not stop the engine by itself, and a question it raises is held for the debrief while another milestone can run ([run-milestone.md](run-milestone.md), "Parked milestones").

Every end is with the report below. A milestone that was not committed ends the invocation the same way: the stop rule of [replan.md](replan.md), "Relaunch or stop", a gate the user left uncommitted after its last round, or one that timed out twice, and a visual pass that was unsound, failed its last pass, pass 3, without the user's acceptance, or could not run ([visual.md](visual.md)), and a finished look the user put off or that had no capture to show ([finished-look.md](finished-look.md)), reach here without a commit. A cleanup milestone never ends the invocation for a failed row, a failed gate or a gate that timed out twice: what stands in its way is taken out, by [area-cleanup.md](area-cleanup.md), section 6. A visual pass whose last pass, pass 3, the user accepted committed, and goes on like any committed milestone.

## 11. The `needs_human` report

The report, with how it is recorded in the plan store, is in [report.md](report.md).

## Parked rows at the next invocation

**Trigger:** read [finish-reentry.md](finish-reentry.md), section "Parked rows at the next invocation", when the skill's Re-entry finds a milestone the schedule reports `parked` before the pick, or the milestone about to run holds a `parked` row. That section settles a row parked on a question from the question, asks the user about each other one, and records the answer on the row it unparks. A milestone with no parked row reads none of it.
