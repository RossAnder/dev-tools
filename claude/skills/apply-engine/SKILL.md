---
name: apply-engine
description: "Orchestrator contract for applying the findings a review's triage selected — the argument rules, resolving the flow the fixes go to, the preview, opening and approving a new flow for a flow-less review, the settle milestone, the fix milestone and its gates, `review schedule`, the commits, the hand-over to `implement-engine` and the close summary, with re-entry; and the same for a batch of backlog items the user picked. Invoked by the /apply carrier after its pre-flight, before the first `tomlctl` call; not for direct use."
---

# Apply engine

This is the orchestrator's half of applying triaged review findings. The `/apply` carrier checks that the session can run it and then invokes this skill. This skill schedules; the `implement-engine` skill runs. Scheduling turns each selected finding into a fix task in a flow's task store, linked both ways: the task names its findings through `[[finding_links]]`, and the finding moves to `scheduled` with `apply_flow` and `apply_task`. From then on the findings ride the flow's own milestone: the execution engine gates and commits it, and a finding becomes `resolved` only when its task is committed.

**Load the `dialogue` skill first.** Invoke it before the first question or report to the user, unless the carrier's pre-flight already did. It is the rule for the one question this skill asks and every report it gives; where this skill differs from it on how to ask or how to report, it wins.

`<store>` below is the review store's repo-relative path, and `<store flag>` the flag that names it to every `tomlctl review` verb: `--slug <slug>` for `.claude/flows/<slug>/review.toml`, `--scope <scope>` for `.claude/review/<scope>.toml`. `<flow>` is the flow that receives the tasks, its home, and `<id>` the fix milestone's id. The examples below spell the store flag as `--slug <slug>`; a flow-less store takes `--scope <scope>` in its place.

## Your role

- **Triage decided the selection.** Ask the user nothing about which findings to apply, whether to go on, or whether to approve a new flow. The one exception is the question about unfinished plan work that step 2 asks. Every other condition below that this skill cannot settle is a stop that names the condition, never a question. The execution engine asks its own questions once it runs.
- **You run no build, test or gate.** The fix milestone's gates are commands the execution engine runs through `tomlctl gate run-list`; you only choose them.
- **You dispatch no agent.** Workers and the verifier are the execution engine's, launched as its own steps say.
- **Every store write goes through a `tomlctl` verb.** `plan.toml`, `tasks.toml` and the review store are never written with Write or Edit. The one file this skill authors by hand is a new flow's `docs/flows/<flow>/brief.md`.

## Rules

1. **Invoke the `tomlctl` skill before the first `tomlctl` call.** Its guidance canon holds throughout: payloads are files staged with the Write tool in the session's scratchpad directory, never heredocs, never piped, and `tomlctl` output is never piped into a text tool or redirected with `2>/dev/null`: `--select`, `--get`, `--limit` and `--max-chars` trim it at the source, where `head` or `cut` would also hide the notice that says rows were dropped.
2. **Nothing is opened, added or scheduled before the preview passes.** A milestone once added keeps its id and its record even when it is dropped, and a new flow once opened keeps its directories.
3. **A home whose plan is approved takes every plan write with a `--reason`**, since its task store is audited. The reason is `apply <store>: <finding ids>`, the form `review schedule` writes on each row it mints.
4. **Writes under `docs/flows/**` prompt in attended `default` mode and are denied under `dontAsk`.** The allow rule that pre-approves them is in the `plan-engine` skill's [open-and-challenge.md](../plan-engine/references/open-and-challenge.md), section "Writing under `docs/flows/`". Name it when a prompt or a denial interrupts the brief; add it to no settings file yourself.
5. **Commits stage each path by name**, drafted through the `commit-conventions` skill. For every commit, state the line `ENGINE-AUTOCOMMIT: apply` in the context you hand the skill, never in the commit message. Never `git add -A`, `git add .`, `git add -f` or `commit -a`, and never `--no-verify`. Never stage an edit this skill did not make.

## Arguments

Read the arguments before anything else:

- `--backlog <ids>`: a batch of backlog items, comma- or space-separated, by [A batch of backlog items](#a-batch-of-backlog-items). It excludes every other argument below: with one of them, or with no ids, stop and say so.
- `<slug>` or `--scope <scope>`: exactly one. With neither, or both, stop and say `/apply` needs one store.
- `<finding ids>` or `--all`: at most one. With both, stop and say they exclude each other. With neither, take the apply picks the user made at the last triage, below; never choose the findings yourself.

Anything else is not an argument: say so and stop, rather than guess what it was meant to change.

**The last triage's picks.** Triage records the user's apply picks on the review run as `apply_picks`. With no ids and no `--all`, read the store's finished runs:

```bash
tomlctl review run list --slug <slug> --finished --select id,family,apply_picks --lines
```

The first line is the rest of the object; each later line is one run, in id order. Take the last run whose `family` is `code` or `perf`; a `plan` run never hands off to apply. When there is no such run, or its `apply_picks` is `null` or empty, stop and say triage names the selection, as `/apply <store> F1,F4` or `/apply <store> --all`. Read no older run's picks in its place: a newer triage that picked nothing to apply is the user's answer. Otherwise those ids are the selection, exactly as if the user had passed them: name them with their summaries before step 1, and go on without asking.

```bash
tomlctl review show <picked-ids> --slug <slug> --for orchestrator --template '{id}: {summary}'
```

Say they are the picks of that run's triage (`<run>`), and that `/apply <store> <ids>` applies another selection. Every later step, the `--reason` of rule 3 included, reads `<finding ids>` as these ids.

## Steps

| Step | Skipped when |
|---|---|
| 1. Resolve the home | Never |
| 2. Preview | Never |
| 3. Resolve the gates | Re-entry found the fix milestone already added |
| 4. Open the new flow | The home is the reviewed flow, or re-entry found the new flow already opened |
| 5. Add the fix milestone, and the settle milestone before it | Re-entry found it already added |
| 6. Schedule | Nothing selected is still `open` |
| 7. Commit the new flow | The home is the reviewed flow, or the new flow is already approved |
| 8. Approve the new flow | The home is the reviewed flow, or the new flow is already approved |
| 9. Run | Never |
| 10. Close | Never |

### 1. Resolve the home

For `--scope <scope>`, the home is a new flow; step 4 names it. For `<slug>`:

```bash
tomlctl plan stage --slug <slug>
```

| `plan stage` | Home |
|---|---|
| `approved`, `running` or `done` | `<slug>` itself. A `done` plan moves back to `running` once the fix milestone lands |
| any other stage | none: stop, saying the plan of `<slug>` must be approved through `/plan <slug>` before findings can be applied to it |
| refused, naming no `plan.toml` | Run `tomlctl flow list --select slug --lines`. When `<slug>` is listed, it is a flow with no plan: stop, saying findings are applied only to a flow with an approved plan, made through `/plan <slug>`. When it is not listed, stop and say no flow `<slug>` exists |

`blockers` other than an open run stop the command with the entry quoted, as the execution engine's pre-flight would. An open run is the execution engine's to settle at step 9, so it does not stop this step.

### 2. Preview

Ask `review schedule` itself what it would do, writing nothing. On the reviewed flow, name it; for a flow-less review the home does not exist yet, so leave `--flow` out:

```bash
tomlctl review schedule <ids | --all> --slug <slug> --flow <slug> --dry-run
tomlctl review schedule <ids | --all> --scope <scope> --dry-run
```

It prints `{tasks, scheduled, settle, held, refused, dropped_deps, ordered, ordering_skipped}`. A `scheduled` or `settle` row is one finding with its `task` and `action`: `would-mint` for a task a real run would mint, `linked` for a finding already on a live task of the flow. Each task it would mint is one `tasks` row, `{task, kind, title, executor, files, needs, findings}`, `kind` being `fix` or `settle`. A selection with many findings overflows one read, so read a section at a time: `--rows tasks --template '{task} {kind} {executor} {findings}'` for the tasks, `--rows tasks --where task=<n> --get 'files.*'` for one task's files, and `--rows held` or `--rows refused` for those. Overlapping findings past the verb's `--max-findings` are split into several tasks ordered by `needs`; leave the cap at its default. Each `held` and `refused` row carries its reason. Each `ordered` row is a doc task that needs a code task: `task` needs `needs` because `finding`'s text names the path `names`. Each `ordering_skipped` row is a run whose catalogue could not be loaded, with its `reason`; its findings' pairs are left unordered. A `dropped_deps` row may carry `skipped: "cycle"` with `interacts_with`, an ordering edge left out because it would close a cycle. The rule it applies is in the `tomlctl` skill's reference `review-apply.md`, section `tomlctl review schedule`; never restate or second-guess it here. An explicit id that is unknown is a `refused` row: stop and name it.

Then read the findings that pass, for the report and the gates:

```bash
tomlctl review show <passing ids> --slug <slug> --for implementer
```

- **A fix's other files.** A `tasks` row's `files` already include each of its findings' `fix_files`, the files a fix edits or creates beyond its anchor, test files among them. A finding with no `fix_files` whose fix text names a file outside its row leaves the worker unable to make the fix: note the row and the path, and after step 6 schedules it and before step 9 runs it, widen that row's `files` with the path through the audited update of the `implement-engine` skill's [replan.md](../implement-engine/references/replan.md), its `reason` opening `apply <store>: ` and quoting the fix text. The widened path joins the dirty-files check below.
- **Blocked on evidence.** Note each finding under `settle`: those make step 5 add a settle milestone. Such a finding edits nothing yet, so it takes no part in the dirty-files check below or in step 3's gates.

- **Already scheduled.** A finding refused with `status is scheduled, not open` already has `apply_flow` naming a flow and is past this skill: Re-entry, below, says what follows. With `--all` the verb skips non-open findings without a refused row, so find them from the home's links instead: for `<slug>` the home is `<slug>`, and for `--scope` it is the flow Re-entry's "A new flow already opened" finds by its brief (none when no such flow exists).

```bash
tomlctl items list .claude/flows/<flow>/tasks.toml --array finding_links --select ref,store,fixes,settles --lines
```

  Keep the rows whose `store` is `<store>`; their findings are the already-scheduled set, and `--all` reports no refused row for them.
- **Nothing to schedule.** When no selected finding passes the rule and the already-scheduled set is empty too, report each one with the reason it is held or refused and stop. No flow is opened and no milestone added.
- **Dirty files.** Collect the `files` of every `tasks` row whose `kind` is `fix`. Then:

```bash
git status --porcelain -- <every edited path>
```

  Any path it prints holds edits a fix worker would build on and the milestone commit would sweep in. Stop and name each; the user commits, moves or discards them, never this skill. A review of uncommitted work always stops here until that work is committed: say that the reviewed changes must be committed first and that the same command can then be rerun.

- **Unfinished plan work.** Called [from a checkpoint](#called-from-a-checkpoint), skip this question: the order is decided. Otherwise, on the reviewed flow, list the rows the plan has not finished:

```bash
tomlctl tasks list --slug <slug> --where-not status=done --select id,status,milestone --lines
```

  When it prints any row, the execution engine runs any milestone its schedule allows, so the fix milestone can run before the plan's unfinished milestones when nothing orders it. That is plan work nobody asked this command for. Ask one `AskUserQuestion` pick, as the `dialogue` rule shapes it, naming the milestones and their row counts: run the plan's unfinished work first (recommended), which adds `--after <id>` for each unfinished milestone to the fix milestone's add (and to `settle-<n>` when there is one); let the fixes run as soon as they can; or stop, the leave-it option. On stop, or a dismissed or empty answer, nothing has been written; say that `/implement <slug>` finishes the plan and that this command can be rerun after it. A new flow has no earlier rows and skips this.

Report what will be scheduled, held and refused, each with its reason in the user's terms and the finding id as a trailing reference, and go on.

### 3. Resolve the gates

The fix milestone is gated, since a fix that passes no gate proves nothing. The commands come from each directory's instructions file: its `CLAUDE.md`, or its `AGENTS.md` when it has no `CLAUDE.md`. The edited paths from step 2 place the fix in crates or packages: the nearest enclosing directory with a manifest (`Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`) and the commands the instructions files name for it, read from the repository root's instructions file and that directory's own when it has one. A path no manifest encloses takes the commands the root instructions file names for that path's tree, such as a test it says runs when such paths change.

- **On the reviewed flow**, start from the gates of the flow's latest milestone that has any:

```bash
tomlctl plan gate --slug <flow> --rows stops --lines
```

  The first line is the rest of the object; each later line is one `stops` row, `{kind, milestone, command}`, in store order. Take the commands of the last milestone those rows name. Add the build, test and lint commands of each crate or package the edited paths sit in that those commands do not already cover.
- **For a new flow**, the gates are the build, test and lint commands the instructions files name for the crates and packages the edited paths sit in.

When no test command resolves, stop before step 4 and say so, naming the edited paths and the instructions files read. Never write a gate the instructions files do not name.

### 4. Open the new flow

Name it `<scope>-apply`, or `<scope>-apply-<n>` with the smallest `n` from 2 up when that is taken. A name is taken when this lists it:

```bash
tomlctl flow list --select slug --lines
```

Re-entry, below, says when an existing `<scope>-apply` flow is this skill's own unfinished one rather than a taken name. Open it:

```bash
tomlctl plan open --slug <flow>
```

`plan open` writes `docs/flows/<flow>/brief.md` with seven empty sections. Fill Request and the four `plan check` requires with the Edit tool, from the request and the review run; read each run the selected findings came from with `tomlctl review run show <run> --scope <scope>`:

- **Request**: what the user asked for as they gave it, the `/apply` line they typed and the ids they picked at triage.
- **Intent**: apply the selected findings of `<store>`, one line per finding, `<id>: <summary>`. Take the lines and any count from the stores, never by eye or from memory: the lines are the output of `tomlctl review show <passing ids> --scope <scope> --for orchestrator --template '{id}: {summary}'`, pasted as printed, and a count is the number of lines it printed. A brief is frozen at approval, so a miscount in it is corrected only by a new approval.
- **Non-goals**: apply only; no change the selected findings do not name, and no finding outside the selection.
- **Scope budget**: one fix milestone over the edited paths from step 2, and the run's bounds (its base and head, its scope).
- **Success criteria**: each selected finding is `resolved` by the commit of the task that fixes it, after the milestone's gates pass.

Leave Background and Unknowns empty, or put the store path and run ids under Background. Write no `design/` file: the tasks carry their own specs.

### 5. Add the fix milestone

The milestone's id is `apply-<n>`, with the smallest `n` from 1 up for which no milestone of the home is `apply-<n>` or `settle-<n>`:

```bash
tomlctl items list .claude/flows/<flow>/tasks.toml --array milestones --select id --lines
```

Add it with one `--gate` per command from step 3, in the order step 3 resolved them. A `--goal` that states how many findings it fixes takes that number from the count of step 2's passing ids, the same one the brief uses. On a new flow, whose plan is a draft:

```bash
tomlctl plan milestone add --slug <flow> --id <id> --goal 'Fix <finding ids> from <store>' --support apply --gate '<command>'
```

On the reviewed flow, whose plan is approved, add `--reason 'apply <store>: <finding ids>'`. Every fix milestone carries `--support apply`, and every settle milestone `--support settle`, exactly those words, whether or not a checkpoint called this skill. Called from a checkpoint, also place each milestone as [that section](#called-from-a-checkpoint) says.

**The settle milestone.** When step 2 noted a finding blocked on evidence, add a settle milestone first, so it runs before the fix milestone and the fix milestone is the milestone right after it. Its id is `settle-<n>`, with the same `n` as the fix milestone's `apply-<n>`, and it has no `--gate`: its rows write proposal notes, which no build or test proves.

```bash
tomlctl plan milestone add --slug <flow> --id settle-<n> --goal 'Settle <finding ids> from <store>' --support settle
tomlctl plan milestone add --slug <flow> --id apply-<n> --goal 'Fix <finding ids> from <store>' --support apply --gate '<command>' --after settle-<n>
```

The fix milestone runs after its settle milestone by that `--after settle-<n>` edge, not by store adjacency: settle rows have no needs, so without the edge the engine could run a non-empty `apply-<n>` first and the settle drain would add rows to a committed milestone. The execution engine's settle drain judges each proposal when the settle milestone's rows are `done`, asks the user once about those only the user can accept, and names the fix milestone by its id pair, `apply-<n>` for `settle-<n>`, to schedule the accepted findings into it. When every selected finding is blocked on evidence, `apply-<n>` starts with no rows and takes its tasks from that drain. Step 3 still resolves its gates, from the edited paths of the findings it fixes now, or when there are none, from the paths of the blocked findings' `file`, where their fixes are expected to land.

### 6. Schedule

```bash
tomlctl review schedule <ids> --slug <slug> --flow <flow> --milestone <id>
```

With a settle milestone, add `--settle-milestone settle-<n>`; without it the verb refuses every finding blocked on evidence:

```bash
tomlctl review schedule <ids> --slug <slug> --flow <flow> --milestone apply-<n> --settle-milestone settle-<n>
```

Pass `--all` in place of the ids when the arguments did. The verb mints the task rows with their specs and links under the task store's lock, then marks each finding `scheduled`. Report its `scheduled` and `settle` rows as finding, task and `action` (`minted` or `linked`), and its `held`, `refused`, `dropped_deps` and `skipped_stale` rows each with its reason. Report each `ordered` row as the doc task needing the code task, with the finding and the path it names, and each `ordering_skipped` row as the run and its reason, saying its pairs were left unordered; a `dropped_deps` row with `skipped: "cycle"` names the finding and the one it `interacts_with`. Those names say what to read; print each row in the user's terms, its finding and task ids as trailing references, by the `dialogue` report rule. When it fails, report its error and stop; a rerun resumes by Re-entry.

**Project constraints.** A minted fix task's constraints come from its finding alone, so a rule the project sets for the files it edits, such as a test budget, a size cap or a banned pattern, reaches no fix worker and an overrun shows only at the gate. Before the real call, run the same `review schedule` command with `--dry-run` and read each proposed task's `files`. Read what the project's `CLAUDE.md` or `AGENTS.md`, each `.claude/rules/*.md` whose `paths` match those files, and its decision records state for them. For each rule that applies, pass `--constraint '<glob>=<rule (source)>'` on the real call, repeating the flag per rule: the verb appends the rule after the constraints it builds, to each minted row with a `files` entry the glob matches, and leaves linked rows untouched. Name the file that states each rule in the rule's `(source)`, add none from memory, and pass no `--constraint` when no rule applies. No second write or script adds a constraint after the call.

**Precedent.** A minted fix row names the code it builds on only when its finding does. After the real call, and before the launch, list the rows that name none, once for each milestone the call scheduled into:

```bash
tomlctl plan check --slug <flow> --milestone <id> --rows findings --where class=plan/spec-no-precedent --lines
```

Settle each with `tasks update`, from the code its finding cites. What a `precedent` entry may say, and how to settle a `plan/precedent-no-use` or `plan/extend-outside-files` warning that an entry raises, is in the `plan-engine` skill's [prove.md, section 4a](../plan-engine/references/prove.md#4a-check-the-store). Stage one record a row, its `id`, a `reason` by rule 3 and `precedent` under `[record.spec]`, with the Write tool as `<scratch>/apply-precedent.toml`:

```bash
tomlctl tasks update --slug <flow> --ndjson <scratch>/apply-precedent.toml
```

A settle row carries its own entry and gives no warning.

When `scheduled` and `settle` are both empty, the milestones stay with no rows: report that, say a rerun with another selection reuses it, and stop. The execution engine passes over a milestone with no rows.

### 7. Commit the new flow

`plan approve` refuses while `git status` reports the flow's `tasks.toml`, `plan.toml` or `brief.md`, because its stamp names `HEAD`. The review store, which sits outside the flow, holds the `scheduled` marks those rows answer, so the two land in one commit. Commit both first.

Steps 7 and 8 follow the `plan-engine` skill's [approve.md](../plan-engine/references/approve.md), sections 4 to 6 (commit the plan, stamp the approval, commit what the stamp wrote), with `<flow>` as the slug and these deltas only:

- **Dirty registry.** When `git status --short -- .claude/active-flow.toml .claude/active-flow.toml.sha256` prints a path, stop and name it; the user commits or discards those edits and reruns. Offer no options.
- **First commit's listing.** `<store>` and `<store>.sha256` join the paths section 4 lists, and go through the same `git check-ignore` check.
- **No gate screen.** Skip section 3. Run `tomlctl plan check --slug <flow>` and, on an error-class finding, report it and stop: the fix is to the verb or the brief, never to the store by hand. Then stamp with `tomlctl plan approve --slug <flow> --review skipped-flag --reason 'triage of <store> selected these findings'`. The triage is the approval.
- **The engine marker.** Both commits state the line `ENGINE-AUTOCOMMIT: apply` in the context handed to `commit-conventions`, in place of the `ENGINE-AUTOCOMMIT: plan` line approve.md names, and never in the commit message.

### 8. Approve the new flow

Covered by step 7's pointer: the plan check, the stamp and the second commit. Skip approve.md's section 7: this skill prints no approval report; step 10's close stands in for it.

### 9. Run

Called [from a checkpoint](#called-from-a-checkpoint), run only this call's milestones, as that section says. Otherwise invoke the `implement-engine` skill and follow it from its Arguments section with `<flow>` as the slug, and no `--milestone`. The engine picks each milestone by its schedule and says itself when it goes on and when it ends, in the implement-engine skill's [finish.md](../implement-engine/references/finish.md), "Next". A milestone of the plan still unfinished runs before the fix milestone only when step 2's answer added `--after` for it; otherwise the fix milestone runs as soon as its own edges allow.

The engine's report is the run's outcome; this skill adds nothing to it but the close.

### 10. Close

Called [from a checkpoint](#called-from-a-checkpoint), print no close and offer none of the flow's: the checkpoint reports and closes. Otherwise, after the execution engine's report, read where each selected finding stands:

```bash
tomlctl review show <selected-ids> --slug <slug> --for orchestrator --template '{id} {status}: {summary}'
```

`<selected-ids>` are the selection's ids; with `--all`, they are those step 6 scheduled or linked. Print the close by the `dialogue` skill's Reports section. It follows the execution engine's own report, so it repeats nothing that report said. Draw on:

- each finding now `resolved`, as what got fixed in the user's terms, from its summary, with its id trailing; a long list is grouped by what the fixes change;
- each finding still `scheduled`, whose fix is not yet committed, with `/implement <flow>` as what carries it on, and each one step 2 or step 6 held or refused, with its reason. These are always said;
- for a no-ids invocation, that the selection was the last triage's picks, with `/apply <store> <ids>` as how to apply another;
- the fix milestone's gates, only when step 3 had to choose them in a way the user might question;
- the new flow's name, when step 4 opened one.

## Called from a checkpoint

A checkpoint pass hands its picks to this skill on the reviewed flow, which is a home with an approved plan. The order is already decided, so:

- **Step 2** skips the unfinished-work question and adds no `--after` for the plan's unfinished milestones.
- **Step 5** adds each settle and fix milestone with `--before <id>`, the next unfinished milestone of the flow that the schedule reports neither `started` nor `unstamped`, so they run ahead of it: one with work in it lands first. With none left they go last, with no `--before`. The `--support` words are the same as outside a checkpoint.
- **Step 9** runs each of those milestones through the `implement-engine` skill with `--milestone <id>`, settle first, and runs no other milestone.
- **Step 10** is left to the checkpoint: return to it once those milestones are finished.

## A batch of backlog items

`/apply --backlog <ids>` fixes backlog items the user picked, with no review behind them. The ids are the user's pick and the approval, so ask nothing about them. The steps run as for a flow-less review, except:

- **Step 1.** The home is always a new flow, even while another is open, named `backlog-batch`, or `backlog-batch-<n>` with the smallest free `n` from 2 up. While another flow is open, say in the preview, in one line, that this batch opens a flow of its own and that the open flow's cleanup round could take the items instead; do not stop for it.
- **Step 2.** Look first for a flow this batch already has, by the last point below. Otherwise read each item with `tomlctl backlog get <ids> --text-view`, against the code as it is, in place of the `review schedule` preview. Leave out, and name with the reason:
  - one that is not `open`;
  - one the code has settled, closed on proof by [in-a-flow.md](../backlog-capture/references/in-a-flow.md), section 2;
  - one whose `need` is not `ready`, or that is not clear, by section 3 there. Name `/plan --from <id>` for it.

  An item may change behaviour, since the user picked it. With none left, stop with nothing opened. When that stop follows a close on proof, name each closed item with its proof, and commit `.claude/backlog.toml` and its `.sha256` by name, by rule 5; when `tomlctl flow tracking` reads `local`, commit nothing. The dirty-files check covers the files the fixes will edit. Always check `.claude/backlog.toml` too, first of all, before an item is closed on proof or a flow is opened, since the approval promotes the items there: an edit this batch did not make, such as a sweep's, stops it until the user commits it.
- **Step 4.** Open with `tomlctl plan open --slug <flow> --from <ids>`, the ids that passed, which writes the Intent lines itself. Request holds the line the user typed and those items' summaries. The success criteria are that each item is resolved by the commit of its task.
- **Step 5.** The milestone is `cleanup-1`, with `--support cleanup` and step 3's gates, and there is no settle milestone. A row that fails is then taken out and its item goes back to the backlog, by the rules a cleanup milestone has.
- **Step 6.** Write the rows by [cleanup.md](../implement-engine/references/cleanup.md), section 2, "Its rows", each item being a pick, in place of `review schedule`. The project's rules for the files go into each row's constraints. Promote nothing: the approval promotes the items the rows close.
- **Steps 7 and 8.** No review store joins the first commit, and the stamp's reason is `the user picked these backlog items`.
- **Step 10.** Read where each item stands with `tomlctl backlog get <ids> --template '{id} {status}: {summary}'`. Name each one not `resolved`, with why.
- **Re-entry.** A `backlog-batch` flow whose brief names these items is this batch's own. Not yet approved, go on from the first step it still lacks. Approved and not closed, go to step 9 when one of these items is still `promoted` to it or it holds a row with no `commit`. Otherwise it is done with these items: name it as still open, with `/implement <flow>` to close it, or `tomlctl plan close --slug <flow>` when it holds no row, treat its name as taken, and go on from step 2 with a new flow for the items that read `open`.

## Re-entry

Every invocation reads where the apply stands from the stores, never from memory, so an interrupted run resumes by running `/apply` again with the same arguments.

- **A new flow already opened.** At step 4, a `<scope>-apply` or `<scope>-apply-<n>` flow is this store's own when its `brief.md` Intent names `<store>` and its plan is not yet approved, or when a selected finding's `apply_flow` names it. Take it as the home instead of a taken name, and skip `plan open`. A flow of that name whose brief names another store is taken.
- **A fix milestone already added.** At step 5, an `apply-<n>` milestone of the home that holds no row is an earlier invocation's milestone that never got its tasks:

```bash
tomlctl tasks list --slug <flow> --where milestone=<id> --select id --lines
```

  Do not reuse an empty `apply-<n>` when a selected finding is blocked on evidence with no proposal and no `settle-<n>` sits beside it: step 5 adds `settle-<m>` and `apply-<m>` with a fresh `n`, so the settle milestone precedes its fix milestone. Otherwise reuse the last such milestone, skipping steps 3 and 5, unless a `settle-<n>` milestone of the same `n` holds a row: that `apply-<n>` is waiting for its settle drain, so it is not reused, and step 5 adds new milestones. A `settle-<n>` with no row beside an empty `apply-<n>` is reused with it, and passed to step 6 as `--settle-milestone` when a selected finding is blocked on evidence.
- **Findings already scheduled.** A selected finding that is `scheduled` into the home is not scheduled again; `review schedule` itself links a finding whose live task already holds it rather than minting a second. When every selected finding is already scheduled into the home, go to step 7 on a new flow that is not yet approved, and to step 9 otherwise. A finding `scheduled` into a different flow is reported with that flow and left alone.
- **An approval already stamped.** When the new flow's `plan stage` reads `approved`, `running` or `done`, steps 7 and 8 are done, unless `git status` still lists the approval's writes, which step 8's last commit then takes.

## Out of scope

- **Judging proposals.** This skill adds the settle milestone and schedules its settle tasks; the execution engine's settle drain reads their proposals, asks the user and schedules the accepted findings. A finding still blocked on a decision, a design, a measurement or alternatives is refused by `review schedule` and reported, never scheduled; a decision triage answered is no longer a block, and its answer reaches the fix task as a constraint.
- **Plan-family findings.** `tomlctl review apply` writes them to plan records; `review schedule` refuses them.
- **Running, gating, committing and reconciling the fix milestone.** These are `implement-engine`'s.
- **Closing the flow.** When every milestone is committed, the execution engine's report offers to close the flow.
