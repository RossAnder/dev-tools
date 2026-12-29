# Run a milestone: pre-flight to launch

The four steps from an invocation to a running milestone: pre-flight, picking the milestone, checking its premises, and launching its dispatchable tasks through the `implement-milestone` Workflow. What happens when the run's notification arrives, from `plan run finish` to the milestone commit, is the engine's `references/drain.md`.

`<slug>` is the flow, `<id>` the milestone being run and `<scratch>` the session scratchpad. `<runs>` is the flow's run directory, `.implement-runs/<slug>` under the repository root, written as an absolute path: the root `git rev-parse --show-toplevel` prints, joined with it. It is git-ignored and kept until the flow completes, so a `/clear` or a scratchpad wipe loses none of it. What a later drain needs, the transcript-path file and the self-edit snapshot, goes in `<runs>`; every other scratch file below — the premise script and its capture, the launch output, the args file and any record file — goes in `<scratch>`, never under `.claude/`, where a Write is a protected-path write, and never under `docs/flows/<slug>/`, which is committed. Payloads for `tomlctl` are `.toml` record files staged there with the Write tool; no heredocs, no pipes out of `tomlctl`.

## 1. Pre-flight

Each check below stops the engine on failure, with the reason reported; none is waived.

**The stage.**

```bash
tomlctl plan stage --slug <slug>
```

`stage` must read `approved` (every row still `pending`) or `running`. `done` means every row is `done`, which the stage tests by row status alone, so it does not mean every milestone is gated and stamped. Read the schedule first (`tomlctl plan emit schedule --slug <slug> --rows milestones --select id,state,on,left`). When a milestone reads `unstamped`, or `open_runs` names a `before:<id>`, `implement:<id>`, `reproduce:<id>`, `duplicates:<id>` or `visual:<id>` run, skip the rest of this `done` procedure (the handovers, the checkpoint, the cleanup round and the close offer) and go on to the working-tree check and the skill's Re-entry, which stamps the milestone or runs its gate; its finish then makes the offers. Only a schedule with no unstamped milestone and no such open run means there is nothing to run. Then, before reporting, settle the flow's undone handovers, since no milestone drain is left to commit a done-mark:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array handover --where done=false --select id,reason,action,done_when,ready_check --lines
```

Offer each one to the user through `AskUserQuestion`, quoting its `action` and `done_when`: performed, or not yet. Each one the user reports performed is settled by the skill's rule 7, in this turn: its `ready_check` run, the mark, the `note`, and the commit of `plan.toml` and its sidecar staged by path. One left undone, or whose `ready_check` exits non-zero, stays in the report. Then, unless `tomlctl get .claude/flows/<slug>/context.toml status` already reads `"complete"`, take these in order, each before the next:

1. **An open checkpoint**, which `tomlctl plan next --slug <slug> --get checkpoint` names: resume it by [checkpoint.md](checkpoint.md), section 5, which offers the close at its own end.
2. **A checkpoint offer with no answer**: judge it by [checkpoint.md](checkpoint.md), sections 1 and 2. Nothing can run, so it is asked now. A yes starts the pass. A dismissed question ends the invocation with the offer in the debrief.
3. **What the larger cleanup and the cleanup round still owe**, when every milestone is `done`, `empty` or `dropped`: a due folder or an open survey first, by [area-cleanup.md](area-cleanup.md), section 7, then an owed round, made and run by [cleanup.md](cleanup.md), whose milestone's finish offers the close.
4. **The close offer**, exactly as [finish.md](finish.md), step 10, "Offer to close the flow", makes it: the same schedule test, warnings, question and `tomlctl plan close --slug <slug>`.

A flow left open, or whose schedule still reports a milestone not `done`, `empty` or `dropped`, is not closed here; an `unstamped` one is settled by Re-entry, as above, never by this procedure. On a close, commit it as its own commit through the `commit-conventions` skill, `ENGINE-AUTOCOMMIT: implement` stated in the context you hand it and never in the message, staged and committed by these paths only:

```bash
git --literal-pathspecs add -- .claude/flows/<slug>/context.toml .claude/flows/<slug>/context.toml.sha256 .claude/active-flow.toml .claude/active-flow.toml.sha256
git --literal-pathspecs commit -m '<message>' -- .claude/flows/<slug>/context.toml .claude/flows/<slug>/context.toml.sha256 .claude/active-flow.toml .claude/active-flow.toml.sha256
```

Leave out a path `git status --porcelain` shows unchanged or that does not exist, and make no commit when `tomlctl flow tracking` reads `local`. Then end with the report, carrying the close result and its warnings, and stop. Any other stage means the plan is not approved: stop and name `/plan <slug>`, which owns everything before approval. `open_runs` naming a `before:<id>`, `implement:<id>`, `reproduce:<id>`, `duplicates:<id>` or `visual:<id>` step is an open run, settled by the skill's Re-entry section before anything here continues. An `open_runs` entry `elaborate:<id>` or `cold-read:<id>` is a plan elaboration in progress in another session: leave it alone and never settle it here. It owns no task rows, so it is not an open run for the stale `in-progress` reset below either. Nor is a `survey:<folder>` entry, which holds up nothing and is settled by [reentry.md](reentry.md), "An open survey". A `blockers` entry other than an open run, such as a brief changed since approval, stops the engine with that entry quoted.

The store checks run in step 2, scoped to the picked milestone, never flow-wide: a milestone being elaborated holds half-written rows that would otherwise refuse every milestone.

**The working tree.**

```bash
tomlctl plan emit lane-check --slug <slug> --milestone <any> --preflight
```

The lane `--preflight` measures is flow-wide, so `<any>` is any milestone the store declares: the invocation's `--milestone` when given, otherwise the first `id` the schedule's milestone rows list (step 2's second command). The stage check above has already confirmed the approval the tree is measured from. Its keys and the paths it never reads are in the `tomlctl` skill's `references/plan-engine.md`, section "`plan emit lane-check`".

A row is **started** when its `agent` is `plan-worker-lite` or `plan-worker-deep` and its `commit` is empty, whatever its `status`: a worker writes `agent` before its first edit and no status change clears it, so a row reset or replanned back to `pending` stays started. A started row's files, a folder entry owning every path beneath it, hold the flow's own unfinished work, and so do the paths granted on its requests not yet applied, which a session that ended before its drain's Granted requests step left in the tree ([requests.md](requests.md), section "Re-entry"). A row never started, `pending` or parked by the orchestrator before any worker ran it, has no edits of its own, so dirt in its files is someone else's. A row whose `agent` holds any other value is not started either: its files are not exempt.

The verb counts those lanes in, with the backlog store, the inputs store the question loop and the user's captures write ([questions.md](questions.md), section "The writes during a live run"), the owner record `.claude/owners.toml`, the flow registry `.claude/active-flow.toml`, the review stores the flow's `[[finding_links]]` name ([apply-rows.md](apply-rows.md), section "Linked review stores in the clean-tree and lane checks") and their sidecars. It never lists `.claude/flows/<slug>/` or `docs/flows/<slug>/notes/run/`. Read its three lists:

- **`out_of_lane`**, each entry `{path, rows}`. Drop a path under the capture `out` that `.claude/ui-capture.toml` declares, when a milestone has `ui_states`, by [visual.md](visual.md), section "The capture directory in the tree checks": the verb does not know that directory. Drop a path under `.implement-runs/` too, which holds only what runs wrote and is never committed, listed here when the project does not ignore it. And drop the design document and `.claude/design.toml` when a milestone with surfaces has a landed look and no commit, and `git diff` shows in them nothing but patterns that look accepted: they were written for a commit that did not land ([finished-look.md](finished-look.md), "New patterns, before the commit"). Every other entry is someone else's edit, and a worker would build on it or a milestone commit, which stages its rows' `files`, would sweep it in. That includes an edit under `docs/flows/<slug>/` outside `notes/run/`, such as the brief, the design or a planning note, made with no plan session open. When any entry is left, stop and name each path with its `rows`, the rows whose `files` own it though no worker started them, and for such a row its `agent` when that holds a value; the user commits, moves or discards each one, never the engine. `clean` reads `false` exactly when this list is non-empty, before the capture paths are dropped.
- **`other_flows`**: paths under another flow's `.claude/flows/<other>/` or `docs/flows/<other>/` that no row's `files` names. No worker builds on another flow's records, and both commits stage only what the two `plan emit commit-paths` calls of [finish.md](finish.md), step 10, list, so neither can sweep them in. Leave them out of the report unless the user would not expect them there.
- **`elaborating`**: paths under `docs/flows/<slug>/` outside `notes/run/`, owned by no row, while a plan session of this flow (an elaboration or a plan review) is open in another session, which writes the brief, design and notes beside the run. They do not stop the engine: leave them to that session, and out of the report unless the user would not expect them there.

**Stale `in-progress` rows.** With no open `before:`, `implement:`, `reproduce:`, `duplicates:` or `visual:` run, a row still `in-progress` is left over from a run that ended without its worker's final status. Reset every one to `pending`, leaving its edits in place for the next worker's own-diff step:

```bash
tomlctl tasks list --slug <slug> --where status=in-progress --select id --lines
tomlctl tasks update <N1,N2> --slug <slug> --status pending
```

`status` is not a plan field, so this needs no `reason` on an audited store. With an open run this reset waits until the run is settled, because a live run's workers own those rows.

## 2. Pick the milestone

**Surveys first.** Once "A checkpoint first", below, leaves nothing to resume or ask, see whether a survey of a folder is open, and whether another folder is due for one:

```bash
tomlctl plan view --slug <slug> --for digest --select stage_inputs.runs
tomlctl plan duplicates --slug <slug>
```

- **An open `survey:<folder>` run whose note is written**: turn it into its milestone now, by [area-cleanup.md](area-cleanup.md), sections 3 and 4, so that the schedule below can name that milestone. One with no note yet holds up nothing; go on. When this session's agent for it has already returned without a whole note, dispatch it once more under the same run, or close the run after a second failure, by area-cleanup.md, section 2, once this pick is launched.
- **A folder under `Heavy duplication`**: once this pick is launched, dispatch its survey beside the workers, by area-cleanup.md, section 2.

The schedule names the milestone. It gives every milestone a state from its rows, its `elaboration`, its `after` list and the milestones its rows reach through `needs` and `coupling`, and picks the first one in store order whose upstream milestones are all done and committed:

```bash
tomlctl plan emit schedule --slug <slug> --get pick
tomlctl plan emit schedule --slug <slug> --rows milestones --select id,state,on,left
```

The first prints the pick, empty when nothing can run. The second prints each milestone as `{id, state, on, left}` in store order, where `on` names the milestones it waits or is held on and `left` counts its rows not `done`:

| `state` | Means |
|---|---|
| `runnable` | Every upstream milestone is done and committed; it can run |
| `started` | A row has a worker's edits and no commit; while one is, only it can be picked |
| `held` | It could run, but a `started` or `unstamped` milestone, named in `on`, comes first |
| `waiting` | An upstream milestone, named in `on`, is not done and committed |
| `parked` | No row is started, and a row is `parked` or every unfinished row is `deferred` |
| `deferred` | Its tasks carry no checks or premises yet; it is never picked |
| `elaborating` | Deferred, with an open `elaborate:<id>` run: another session is writing its tasks |
| `unstamped` | Every row is `done` and at least one carries no `commit` |
| `done`, `empty` or `dropped` | Finished: nothing to run. A dropped milestone was taken out of the flow and keeps only its record |

**A checkpoint first.** Before the first pick of an invocation, read whether a checkpoint between milestones is open, with `tomlctl plan next --slug <slug> --get checkpoint`:

- **One is open**: without `--milestone`, resume it by [checkpoint.md](checkpoint.md), section 5, before picking anything. With `--milestone`, leave it open and go on: either the checkpoint's own pass started this run, or the user named the milestone, and [finish.md](finish.md), "What follows the reconciles", tells the two apart when it lands.
- **None is open**: judge the newest milestone's offer by [checkpoint.md](checkpoint.md), sections 1 and 2, and ask it before anything runs when its "Ask now" rule holds. Skip this while the schedule reports a milestone `started`: no other milestone can run until that one lands, the pass's own included, and its finish judges the offer. An offer already answered, or one you judge not worth making, stops nothing.

**Parked milestones.** At the first pick of an invocation the user is here, so before taking it re-ask the parked rows of each milestone the schedule reports `parked`, as if it were about to run, by [finish-reentry.md](finish-reentry.md), section "Parked rows at the next invocation", read only when a milestone holds a parked row. At a later pick of the same invocation, hold them while the schedule names a pick: run it, and put each held question in the debrief with what waits on it. Ask at a later pick only when the pick is empty and a parked row is why, and only the rows not already asked in this invocation; a row the user left parked is not asked again in it. After any answer, read the schedule again: a row the user unparked may make that milestone, or one downstream of it, the pick.

**An empty pick.** With an `unstamped` milestone, go to the skill's Re-entry section, which stamps it or runs its gate again, and read the schedule again once it is settled. Otherwise nothing can run: end the invocation with the report, naming

- each `deferred` milestone, adding `/plan <slug> --elaborate <id>` when its `on` is empty, since nothing it stands on is unfinished;
- each `elaborating` milestone, being written in another session;
- each `parked` milestone, with the rows the user left parked;
- each `waiting` milestone, with its `on`.

A deferred milestone is never picked and never stops the engine; the schedule runs the milestones that do not stand on it, and reports it with the rest.

**`--milestone <id>`** names the milestone instead. It is taken when the schedule reports that milestone `runnable`, or when it is the pick, and refused otherwise, naming its state and its `on`: its rows' dependents would launch on unfinished work, or over another milestone's uncommitted edits.

**The stores.** Once the milestone is known, on every pick, a continuation to the next milestone included:

```bash
tomlctl plan check --slug <slug> --milestone <id>
```

It runs the task store's checks and the plan classes, and counts and prints only the findings on the milestone's rows, on its upstream milestones' rows, or naming no task, so a half-written milestone elsewhere stops nothing. It exits 1 on an error-class finding: report the findings and stop. The fix is a replan through audited verbs, never an edit that makes a check pass.

**The agents that judge a screen.** On every pick, see which UI path the milestone runs. It holds either surfaces or capture states, never both, and that alone decides:

```bash
tomlctl plan surface list --slug <slug> --milestone <id> --select id,job
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where id=<id> --where-has ui_states --select id --lines
```

The first lists its surfaces, `[]` for none, and the second prints a line only when it has capture states.

Then run check 6 of the [`flow-preflight`](../../flow-preflight/SKILL.md#6-the-agent-types) skill, which lists what each path needs and what to say when something is missing:

- **It holds surfaces**: its list for a milestone with surfaces, the one with `ui-critic`.
- **It holds `ui_states`**: its list for a milestone with capture states.
- **Neither**: nothing to check.

When anything on the list is missing, stop before the launch, as that check says.

**Gate probes.** A gate that cannot pass in this environment, such as one calling a tool that is not installed, would otherwise be found only after every worker of the milestone has run. A milestone may carry `gate_probes`, each a cheap command that fails where its gate cannot pass. They run here, once the milestone is known and before its first launch; a relaunch from the drain goes back to step 3 and does not run them again. A milestone with no stored probe skips this:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where id=<id> --select id,gate_probes --lines
```

Otherwise emit, read, run and record them as the premises are:

```bash
tomlctl plan probes --slug <slug> --emit --gates --milestone <id> > <scratch>/gate-probes-<id>.sh
timeout 540 bash <scratch>/gate-probes-<id>.sh > <scratch>/gate-probes-<id>.out
tomlctl plan probes --slug <slug> --record <scratch>/gate-probes-<id>.out --gates --milestone <id>
```

Read the script before running it, since `bash <file>` puts none of its commands in front of a permission prompt. A `p` line that only reads is a probe, one that reads over the network included, such as an image tag's existence check. A line that writes or builds is not, and the gate itself is never one. Stop and replan that probe rather than run it. A `# skipped <id>:<i>: empty probe` line is a probe nothing checks; it is not recorded and stops nothing. The rules for exit 124 and for a refused `--record` are the premise run's, in step 3.

`--record` prints `{"ok":true,"recorded":[{"milestone","gate_probe","verdict"}]}`, where `gate_probe` is the index into the milestone's `gate_probes`. Every verdict must be `holds`. On a `fails` or `broken` verdict, launch nothing: stop the engine, naming the gate the probe stands for and quoting the probe's row from the capture, its exit code, stdout and stderr. The fix is the environment, such as installing the missing tool, or a replan of the gate, and both are the user's.

**Blocking handovers.** A handover whose `blocks` names a task is an input only the user can supply, such as a token in `.env`, that the task needs before it starts. While the handover is not done, step 4's `plan emit launch-args` withholds the task as `handover:<id>` and drops its dependents as `needs-withheld:<task>`. Settle each one here, once the milestone is known and before its first launch, beside the gate probes; a relaunch from the drain does not ask again. List the undone handovers and the milestone's rows:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array handover --where done=false --select id,action,done_when,blocks,ready_check --lines
tomlctl tasks list --slug <slug> --where milestone=<id> --where status=pending --select id --lines
```

A handover whose `blocks` names none of those rows is not this milestone's and is skipped. For each one that does:

1. **Read its `ready_check`** before running it, by the rule step 3 gives for a premise line: it only reads, such as `grep -q '^NAME=' .env` or `test -n "$NAME"`, and it never makes a network call, builds or prints a secret's value. One that does any of those is not run: leave the handover undone, ask the user as in 2, and replan the check through `plan handover set` once the milestone is settled.
2. **Run it** under `timeout 60`. Exit 0 means the input is in place: settle the handover by the skill's rule 7, its `note` saying the `ready_check` passed at the pick. A non-zero exit, or a handover with no `ready_check`, goes to the user through `AskUserQuestion`, quoting its `action` and `done_when` and naming the blocked tasks, with two options: performed now, or not now. Ask at the first pick of an invocation, and at a later pick only when the handover holds every row the milestone could launch; otherwise treat it as declined, by 3, and let the debrief ask for it. On performed, settle it by rule 7, which runs the `ready_check` again and leaves the handover undone when it still exits non-zero.
3. **Declined, or still failing.** The handover stays undone and its tasks stay `pending`: launch-args drops them, their dependents wait, and the rest of the milestone launches. Never park the row or replan it, since nothing in the task is wrong. The milestone cannot reach its gate while a blocked row is not `done`, so the report names each one under `withheld:`, recorded with `kind = "withheld"` and `needs_person` left `true`, as `task <n>: handover <id> not done — <action>`. The next invocation asks again at the pick.

Every settled handover is committed in the same turn by rule 7, before step 3 runs, so the launch never stands on an uncommitted done-mark.

## 3. Premises

A premise is a code fact a task stands on, with a `check` that exits 0 while the fact holds. Premises run before every launch, the first and every relaunch, because the code under a task moves as earlier tasks land and as commits arrive since approval. tomlctl executes only the script files in the run directory a gate or task-check call is given, written from the approved plan's stored checks and the forms the project's `.claude/gates.toml` declares, and no stored command anywhere else, a premise included: it emits the premise script, and you run it, with your own rights.

**Emit** the milestone's premise script:

```bash
tomlctl plan probes --slug <slug> --emit --premises --milestone <id> > <scratch>/premises-<id>.sh
```

It covers each pending row of the milestone: every `base` premise, and every `after:<n>` premise whose task `<n>` is `done`. `--milestone` names a milestone the store carries, or the call is refused.

**Read the script before running it.** Each `p` line runs a stored command, and `bash <file>` puts none of them in front of a permission prompt, so this read is the review. A line that does anything but read, such as a write, a network call or a build, is not a premise check: stop and replan that premise rather than run it.

The script's comment lines are part of the answer:

| Line | Means | Do |
|---|---|---|
| `# skipped task <n>: status is not pending` | The row is outside this run | Nothing |
| `# skipped task <n>: not in the requested milestone` | The row belongs to another milestone | Nothing |
| `# skipped <n>:<i>: task <m> is not done` | An `after:<m>` premise that cannot hold yet | Release task `<n>` into the launch when `<m>` is in this milestone and pending; otherwise withhold it |
| `# skipped <n>:<i>: empty check` or any other reason | A premise nothing can check | Withhold task `<n>` |

A task whose premise is skipped for a reason of its own is withheld, because a premise nobody checked is not one that holds. An `after:<m>` premise is the exception when `<m>` is in this milestone and still pending: the task is released inside the launch rather than held for a later one. The Workflow dispatches it only once `<m>` has returned `done`, and its worker runs its own `after:` premise checks before it edits anything, returning `failed` with the premise named in its note when one is false. Step 4 reads those checks before the launch, as this step reads the premise script. When `<m>` is outside the milestone, or not dispatched in this launch, the task is withheld.

**Run** it under a timeout, with stdout to a file:

```bash
timeout 540 bash <scratch>/premises-<id>.sh > <scratch>/premises-<id>.out
```

Never pipe it: the capture must be the script's own stdout, opening with the `head<TAB><sha>` line. 540 seconds stays under the Bash tool's 600-second ceiling. The script sets no `errexit`, since a false premise exits non-zero and every later line must still run, so its exit status says nothing about the premises — except 124, which means the limit cut the run short. A cut capture records nothing: `--record` refuses a capture that does not cover every checkable premise in scope. The last row in the capture names the last premise to finish, and the script line after it is the one that hung. Narrow that check through a replan, or split the run with `--task <N1,N2>` on both `--emit` and `--record`, and emit again.

**Record** the verdicts:

```bash
tomlctl plan probes --slug <slug> --record <scratch>/premises-<id>.out --premises --milestone <id>
```

It prints `{"ok":true,"recorded":[{"task","premise","verdict"}]}`, where `premise` is the index into the task's `premises`, and stores each verdict on its premise for the worker view. A refusal naming a different command than the store holds, or a row the store does not expect, means the store changed after `--emit`: emit and run again. Act on each verdict:

| Verdict | Means | Do |
|---|---|---|
| `holds` | The check exited 0 | Nothing |
| `fails` | The check exited non-zero | Withhold the task |
| `broken` | A breakage marker in stderr (`command not found`, `fatal`, `syntax error`, `unexpected EOF`), whatever the exit | Withhold the task |

One `fails` verdict reads differently: an anchor premise, whose `check` opens `tomlctl review anchor `, on an apply row a worker already started. Read it by [apply-rows.md](apply-rows.md), section "Anchor premises on a started row", before withholding.

**Withholding.** A withheld task is not launched, and neither is any member of the milestone that transitively needs it. Step 4's `plan emit launch-args` reads the recorded verdicts and drops both, naming each in its `dropped` list. A withheld task goes to the drain replan with its premise and verdict, never to a stronger executor: a false premise means the task is written against code that is not there, and a stronger worker would only improvise on the same false ground. `broken` is the check's fault, not the code's, and its replan fixes the check. When the outcome itself rested on the false premise, the replan touches intent and goes to the user. Recording a verdict changes no status: the withheld row stays `pending`.

## 4. Launch

### Capture the old screens first

Only for a milestone where a surface has `replaces`, and only before its first launch: once a worker has edited the tree, the old screen is gone. When no `before:<id>` run of it has finished `ok` or been skipped, `tomlctl plan next --slug <slug>` names the step `before` as soon as the premises are recorded. Go by [finished-look.md](finished-look.md), section "Before the first launch", which opens and closes that run, and come back here. A relaunch finds it settled and captures nothing.

### Build the args

The args come from one call, made after step 3 has recorded the premises:

```bash
tomlctl plan emit launch-args --slug <slug> --milestone <id> [--max-compile-parallel <c>] > <scratch>/implement-<id>-<round>-launch.json
```

`<round>` counts the launches of this milestone in the session, starting at 1, so a relaunch never overwrites the launch output or args a drain still needs. The pool has no size cap: the dependency graph and file ownership decide how many workers run at once. A worker checks its task with one call, `tomlctl plan task-check`, which formats, lints and runs the task's own checks and records what passed; a worker never runs by hand a check that call runs. When the milestone's tasks are mostly `deep` or share one crate, where those calls contend on the build lock, bound those with `--max-compile-parallel`, a positive integer: it caps only the running tasks whose `files` hold a `.rs` path or a `Cargo.toml`, so a row that compiles nothing still starts beside them. Without it, they are not capped.

It prints `{args, args_sha256, store_digest, digest_at, after_checks, dropped}` and writes nothing. `args` is the object the Workflow takes, built from the milestone's membership rather than the frontier: every `pending` member that survives the drops below, with `executor` from its spec, `needs` narrowed to ids inside the set, `after` naming the tasks its released `after:` premises wait on, and `files` from its row. `args_sha256` is the SHA-256 of `args` as compact JSON, `max_compile_parallel` included, the digest `plan run start` records. `store_digest` is the task store's digest for the tasks in `args`, taken before the launch, and `digest_at` when it was taken; both go to `plan run start` unchanged. Never edit `args` by hand: anything wrong in `args` is fixed in the store, or in the flags, and emitted again.

The call fails, naming `plan probes --emit --premises --milestone <id>`, when a premise step 3 should have checked carries no verdict recorded on the files as they are now: a skipped premise run, or a file edited since it. Run step 3 and emit again.

**`dropped`.** Each member left out is listed once as `{id, reason}`, with the first reason that dropped it. The drain picks these up with the rest of the run:

| `reason` | Means | Where the row goes |
|---|---|---|
| `not-pending` | The row is `done`, `failed`, `parked` or `in-progress`, outside this launch | Nowhere |
| `withheld:<task>:<premise>:<verdict>` | Premise `<premise>` of the row did not hold: `fails`, `broken`, or `unchecked` for one with an empty check, an `after:` on a task outside the milestone, or an `after:` on a task this launch does not dispatch | The drain replan, with the premise and its verdict, by step 3's Withholding |
| `handover:<id>` | The row is named in the `blocks` of handover `<id>`, which is not done, the first such handover in store order | No replan: the row stays `pending` until the user performs the handover, asked at the pick by step 2's Blocking handovers, and reported under `withheld:` while it is not done |
| `needs-withheld:<task>` | The row transitively needs `<task>`, which was dropped for a reason of its own | Waits on `<task>`'s replan, or on its handover, then a later launch |
| `executor:<value>` | The spec's `executor` is neither `lite` nor `deep` (`none` when the row has no spec). A `tool` or `clerk` row has no worker in this slice | The `needs_human` report, with its executor |
| `no-files` | The row's `files` is empty: the Workflow refuses one, and a task that edits nothing has nothing to dispatch | The drain replan |
| `need-not-done:<task>:<status>` | A need is neither `done` nor dispatched, such as one left unfinished in another milestone | The drain, reporting the need and its status |
| `need-not-committed:<task>` | A need in another milestone is `done` but carries no `commit` stamp, so its edits are not yet in a gated commit | The drain, reporting the need |

**`after_checks`.** Each entry, `{task, premise, after, check}`, is an `after:<after>` premise of a dispatched `task` whose own target is in this launch, so its worker will run `check` once `after` returns `done`. Read every `check` before launch, as step 3 reads the premise script: the worker runs it with the same rights, and no permission prompt stands in front of it. One that does anything but read, such as a write, a network call or a build, is not launched around: stop, replan that premise as step 3 does for a premise line that writes, and emit again.

**Confirm a row is dispatchable.**

```bash
tomlctl tasks ready --slug <slug> --milestone <id>
```

It prints `{ready, held, next, blocked}`, each restricted to the milestone's rows; dependencies in other milestones still gate, so a row waiting on one appears under `next` or `blocked`, never `ready`. At least one id of `args.tasks` must sit in `ready`, or in `held`, whose entries are `{id, blocked_on_file, holder}`. If none does, nothing can start: launch nothing and go to the drain with `dropped`. `ready` is only this test, never the source of `args`: it names what could start now and next, while the Workflow walks the whole dispatch set itself. An empty `args.tasks` skips the launch the same way.

### Write the args file

Write the emitted `args` object, unchanged, with the Write tool to `<scratch>/implement-<id>-<round>-args.json`, for the record. Its shape:

```json
{
  "slug": "<slug>",
  "milestone": "<id>",
  "root": "<repository root>",
  "max_compile_parallel": 2,
  "tasks": [
    {"id": 3, "executor": "lite", "needs": [], "after": [], "files": ["src/a.rs", "tests/a.rs"]},
    {"id": 4, "executor": "deep", "needs": [3], "after": [3], "files": ["src/b.rs"]}
  ]
}
```

- `root` is the repository root, one line; each worker checks it is working there and returns `error` when it is not.
- `max_compile_parallel` is present only when `--max-compile-parallel` was given.
- A task entry carries `"builds": true` when `plan emit launch-args` finds a worker-run building check on its row, such as a fix row's reproducer. At most `max_build_parallel` (default 2, a positive integer when present in the args) of those run at once, counted beside `max_compile_parallel`; there is no exclusive build slot.
- `tasks` holds only the dispatch set; `needs` and `after` name only ids inside it, and `files` is never empty.
- A task with a non-empty `after` is dispatched once every task it names has returned `done`, and its prompt tells the worker to check its `after:` premises before editing.

The Workflow refuses the whole launch, starting no agent, when `slug`, `milestone` or `root` is malformed, a present `max_compile_parallel` or `max_build_parallel` is not a positive integer, `tasks` is empty, an id is not a positive integer or repeats, an `executor` is neither `lite` nor `deep`, `needs` or `after` names an id outside `tasks`, `files` is empty or holds a multi-line path, or the `needs` and `after` together form a cycle. The emit builds none of these, so a refusal means the args were not the emitted ones.

### Snapshot a self-edited engine

The rule for a milestone that edits an engine running it is the skill's, in [SKILL.md](../SKILL.md), section "Rules"; this is its procedure. At the milestone's first launch in this invocation, before the Workflow call, resolve where each engine skill and the shared `dialogue` skill live, following the config dir's links to their targets:

```bash
for s in implement-engine plan-engine review-engine apply-engine dialogue; do d="$(readlink -f "${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills/$s")" && echo "$s $d" && git -C "$d" rev-parse --show-toplevel --show-prefix; done
```

Each skill prints its name and resolved directory, then the top level and prefix of the repository that holds it. A snapshot is taken when, for any of them, the top level is this repository's root and a `files` path of any task in `args.tasks` starts with its prefix, or is a folder entry the prefix lies beneath. Then copy whole directories, never a list of named files, so a reference added, split or renamed since this text was written is still covered: each engine's `references/` directory, for each engine that has one, and the `dialogue` directory:

```bash
mkdir -p <runs>/engine-<id>/<skill> && cp -r <skill-dir>/references <runs>/engine-<id>/<skill>/
mkdir -p <runs>/engine-<id> && cp -r <dialogue-dir> <runs>/engine-<id>/dialogue
```

`<skill>` and `<skill-dir>` are each engine's name and resolved directory, and `<dialogue-dir>` is the resolved `dialogue` directory. From then until this milestone's commit, read every engine reference, this engine's and any other's, and every `dialogue` reference from `<runs>/engine-<id>/`, never from the skill directories. A relaunch from the drain reuses that snapshot and never copies again, so every round of the milestone runs the text it started with. A later invocation that finds `<runs>/engine-<id>/` already there for a milestone with no commit reuses it too: the edits since it was taken are the milestone's own. When no prefix names a launched path, or every skill resolves outside this repository, take no snapshot.

The snapshot covers references only. An edited `SKILL.md` or agent body reaching this session through the config dir's links is not used by it, as probes showed for a linked agent body on 2026-11-20 and a linked `SKILL.md` on 2026-12-03: such an edit takes effect from the next session, so no `SKILL.md` is read from the snapshot.

### Launch and record

```
Workflow({name: "implement-milestone", args: <the args object written above>})
```

A launch result carrying `error` stops the engine: report it, and do not fall back to the Agent tool, which this engine never uses for workers. Otherwise, in the same turn:

1. Keep the path on the `Transcript dir:` line of the launch result: write it with the Write tool to `<runs>/transcripts-<run_id>.txt`, `<run_id>` being the result's run id, the path alone on the first line. The drain's audit of what the workers ran, which allows each worker's one check call, and the report's audit ([report.md](report.md), "Record the report") read that file's directory, and nothing else reports it: the Workflow's index does not carry it, and the path, being machine-local, never goes in `plan.toml`. A launch result with no `Transcript dir:` line writes no file, and the report then records the run as not audited. Keyed on the run id rather than `<round>`, which restarts in each session, the file is found again by a drain in a later session, through the run id the lane check prints.
2. Record the launch with the emitted `args_sha256`, `store_digest` and `digest_at`, read from `<scratch>/implement-<id>-<round>-launch.json`, the result's run id and the ids of `args.tasks`, comma-separated:

```bash
tomlctl plan run start --slug <slug> --step implement:<id> --workflow implement-milestone --args-hash <args_sha256> --tasks <ids> --store-digest <store_digest> --digest-at <digest_at> --run-id <run_id> --session "$CLAUDE_CODE_SESSION_ID"
```

The call stores the emitted digest on the run, which the drain's lane check ([drain.md](drain.md), steps 3 and 5) compares to find a store write no worker may make; its window opens at `digest_at`, so a write landing between the emit and this call is caught too. `--run-id` is what the report's audit finds the kept file by, and `--tasks` is what tells that check which rows the run dispatched, so it is never left off, and it names the same ids as `args.tasks`, the set the digest was taken for. Dispatch the survey of a folder section 2 found due, by [area-cleanup.md](area-cleanup.md), section 2. Then end the turn.

Never launch with `resumeFromRunId`. Workers write their own task status, so a journal hit would replay a return the store has since moved past; every launch, relaunches included, is a fresh run built from fresh args.

While the run is live, its workers own the rows they hold: write no `tasks` field on the milestone's rows, and run nothing that edits their files. Progress is read from the rows' `status` (`tomlctl tasks ready --slug <slug> --milestone <id>` or glimpse), never from a worker's transcript.

### What comes back

The Workflow runs a rolling pool, not waves, with no size cap: at most `max_compile_parallel`, when given, of its running workers hold a crate source file, and whenever one returns, every task that can start does, in args order, being one whose `needs` and `after` ids have all returned `done`, whose files no running task holds, which a full compile cap does not hold back, and which, when it is marked `builds`, a full `max_build_parallel` cap does not hold back. A long task holds back only the tasks that wait on it or share its files.

**A question mid-run.** Before the notification, a worker may send a message whose first line is `QUESTION <input id> task <n>`: it met a choice its spec does not settle and is waiting on the user's answer. It arrives as a new turn while the run is live; handle it by [questions.md](questions.md), then end the turn and keep waiting for the notification.

**A request mid-run.** A worker may instead send a message whose first line opens `REQUEST `, as `REQUEST <request-id> task <n>`: it posted a request for a file its task does not hold or a correction to its own spec, and is waiting on your ruling, not the user's. Rule it by [requests.md](requests.md), then end the turn and keep waiting. Rule every waiting request before opening a question's picker, which blocks every later turn until the user answers.

The notification's result is an index, `{slug, milestone, tasks: [{id, status, note, error, deviations, handover, needs_files}], errors, script_version, escalations}`, with `drained: true` when a worker's `drain: true` return stopped the pool. `escalations` is `[{task, text}]`, one per worker that returned a text for you outside its status, each cut to 2000 characters, and sits last so a result cut short loses those texts before any task's status. The conversation sees at most 8,000 characters of a Workflow result: when the result says it was truncated, read the notification's output file with the Read tool for the whole index. Never write a script to parse a Workflow result, this one or any other; the index is read as it stands. A `needs_files` the Workflow refuses is emptied and its reason put in that entry's `error`. `needs_files` is empty unless the worker returned `failed` because its task cannot be done inside its `files`; it names the repo-relative paths the task would also need, none of which the worker edited, and its note gives one line per path saying why. The drain replan reads it to widen the task's `files`. An index whose `tasks` is empty and whose `errors` ends `no agent launched` is the Workflow refusing its args: a completed run, not a launch `error`. Close it as `errors`, report `errors`, and never relaunch the same args. Each entry's `status` is the worker's own (`done`, `failed`, `parked`) or one the Workflow sets:

| `status` | Set by | Means |
|---|---|---|
| `done`, `failed`, `parked` | The worker | Its final status, also written on its row |
| `blocked` | The Workflow | A need or `after` task returned something other than `done`, so it was never dispatched |
| `error` | The Workflow | The worker threw, or returned `error` for a wrong root; its row may still read `in-progress` |
| `no-return` | The Workflow | The worker returned nothing; its row may still read `in-progress` |
| `mismatch` | The Workflow | The worker returned another task's id |
| `held` | The Workflow | A drain request stopped the pool before it started the task; its row reads `pending` |

**A worker agent type not loaded.** When the runtime cannot find a worker's agent type, every task of the launch would fail alike, so the Workflow starts no task after the first such failure: that task's entry is `error`, the tasks in flight drain and return as usual, every unstarted task is `blocked`, and `errors` holds one line opening `task <n>: worker agent type not loaded:`. That is one launch failure, not a failure of the tasks: the drain closes the run, drains what the workers in flight returned, and relaunches nothing, by [drain.md](drain.md), step 2. The carrier's pre-flight should have caught the missing type; the fix is the link script and a new session, both the user's.

Reading the index, the notes, the drift and the replan is the drain's, in `drain.md`, with the replan in `replan.md`.
