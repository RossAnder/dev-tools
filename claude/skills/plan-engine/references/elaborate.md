# Elaborate a deferred milestone

Elaboration writes the checks, premises and precedent of a milestone that was deferred at plan time, once the milestones it stands on have built what it needs. It runs in an attended session as `/plan <slug> --elaborate <id>`, on a flow whose plan is approved or already running, and it may run while `/implement` runs another milestone of the same flow in a second session. `<slug>` is the flow, `<id>` the milestone, and `<scratch>` the session scratchpad, as in [write-and-prove.md](write-and-prove.md). Payloads are staged with the Write tool as `.toml` record files, one `[[record]]` per row.

The steps, in order: preconditions, with the account of the work left ([rest-of-flow.md](rest-of-flow.md)) before the run is recorded, surface and decide, revise the rows, prove while the milestone is still deferred, flip it to elaborated, then finish the run and commit. The order is the point of the procedure. `/implement` picks a milestone once it is no longer deferred, so the milestone stays deferred through the store check, the premises, the `cold-read:<id>` cold read, the small review of a risky milestone and the probes, and the flip is the last write to `tasks.toml`. No verb and no Workflow filters on deferral (several checks on its rows and gates stay silent while it is deferred, and sections 4a and 5 say what to do about each), so everything can be proved before the flip. From the flip on `/implement` may start the milestone at any moment, so never count on taking it back: sending one back is for a milestone to be reshaped, by [A milestone sent back](#a-milestone-sent-back), and only while no worker has touched it.

The run rows are milestone-scoped: `elaborate:<id>` for the whole procedure, `cold-read:<id>` for its cold read and `directions:<id>` for each launch that draws its surfaces. `/implement` leaves all of them alone, `plan stage` lists them in `open_runs` without a blocker after approval, and `plan emit schedule` reports a deferred milestone with an open `elaborate:<id>` run as `elaborating`, so another session does not start the same work. An open `checkpoint:<id>` run is `/implement`'s: leave it open through the whole procedure, since the checkpoint may be what asked for this milestone.

## A milestone sent back

A milestone that is already upfront or elaborated comes back here when the user wants it reshaped: its goal still belongs in the flow, but what earlier milestones built or taught makes its tasks the wrong way to reach it. That is usually the user's answer to the account of the work left, and otherwise their own ask. One whose goal no longer belongs is dropped or moved to the backlog instead, by [rest-of-flow.md, part 4](rest-of-flow.md#4-carrying-it-out), and one that only needs a task corrected is a replan, not this.

Send it back only on the user's say-so, and only while every one of its rows is `pending` or `deferred` and the schedule reads it neither `started`, `unstamped` nor `done`: a milestone with work in it is finished or replanned by `/implement`.

```bash
tomlctl tasks list --slug <slug> --where milestone=<id> --select id,status --lines
tomlctl plan milestone update --slug <slug> --id <id> --defer --reason '<what changed and what to reshape>'
```

It keeps its rows, gates and `serves`, the schedule stops picking it, and the reason is what the elaboration starts from. Return each row kept to `pending` with `tomlctl tasks update <ids> --slug <slug> --status pending` before section 4, since the cold read and the probes take pending rows only. Remove an unwanted `deferred` row with `--force` beside `--reason`, after re-pointing any row that needs it. Then elaborate it by sections 1 to 7 like any deferred milestone. In section 3, revise the rows that still fit, and remove one the new shape does not want with `tomlctl tasks remove <row> --slug <slug> --reason '<why>'`. Where the reshaping changes what the milestone delivers or serves, update `--goal` and `--serves` or `--support` on the same verb, testing it by "What belongs" in [write-and-prove.md, section 1](write-and-prove.md#1-design).

## Follow-up milestone

`/plan <slug> --add-milestone` adds a milestone to a plan that is already approved, running or with every task done, as long as its flow is not closed: work the user wants that no stored milestone holds, such as an optimisation pass found mid-run, a feature they ask for next, or a milestone that must run before one not yet run. It adds the milestone deferred and then elaborates it by sections 1 to 7, so nothing in it is runnable until it is proved. A gate command moved out of a failing gate into a milestone of its own is the implement engine's re-scope at the gate ([gate-fix.md](../../implement-engine/references/gate-fix.md)), not this path.

**The goal.** `--add-milestone` takes no value. Run section 1's three precondition commands first, and stop by its rules on a stage other than `approved`, `running` or, with the flow not closed, `done`. Then ask in plain chat what the milestone should deliver, and end the turn. Read the answer against the schedule: when the new work must land before a milestone not yet run, one the schedule reads `deferred`, `elaborating`, `waiting`, `held`, `runnable` or `parked`, ask through `AskUserQuestion` where it goes, appending it after the last milestone as one option and running it before each such milestone, at most three, as the others, with the order's cost in the question. A milestone the schedule reads `started` or `unstamped` is already being run by `/implement` and is never a `--before` target: the running session has picked it, and its `after` list would gain a milestone it never waits on.

**What it serves.** Before recording anything, test the goal by "What belongs" in [write-and-prove.md, section 1](write-and-prove.md#1-design), with its three answers, and settle what the milestone will carry: `--serves` or `--support`. The plan is approved now, so a criterion added for this milestone changes what the user agreed to. Say it as that, a wider goal, in words such as "this widens the goal of the flow to include X", and never report the milestone as passing the test because a criterion was written for it. Where the answers lead:

- **Widen the goal**: add the criterion to the brief with the Edit tool, once the decision below records the user's yes and names the criterion. Section 6's amend stamps it.
- **Keep as support work**: go on, with `--support`.
- **Move to the backlog**: record the direction and end here, with no milestone added. Say in the close that the backlog store's change is uncommitted.

A plan approved before criteria were numbered has none to name. Judge the goal against its criteria as written, leave the brief's bullets unnumbered, and say in `--support` which of them the milestone works towards.

**The decision.** Record the user's ask before any store write, as a new decision. A new row carries no `id`, since `--new` refuses a batch whose row names one, and each `rejected` entry is an `{option, because}` table, never a bare string:

```toml
[[record]]
decision = "Add milestone P to profile and cut the import path, run before milestone B."
why = "B builds on the import path P reshapes, so P running after B would redo B's work."
provenance = "user-stated"
door = "two-way"
class = "structure"
rejected = [{ option = "Append after the last milestone", because = "B would build on the import path before P reshapes it" }]
evidence = "the user's words in this session"
```

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/follow-up-decide.toml --new
```

`provenance` is `user-stated` when the user asked for the milestone and `user-confirmed` when they picked a position you offered. Its `binds` gets the new rows' ids in section 3's "Then the edges and binds".

**The milestone.** Pick an id no milestone uses:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --select id,gates,external_gates --lines
```

Add it deferred, always: `plan emit schedule` reads a milestone with no rows and no `--defer` as `empty`, which section 1 refuses to elaborate. `--before <later>` stores it just ahead of `<later>` and adds its id to `<later>`'s `after`, so the schedule runs it first; without `--before` it is stored last, and runs last only through an `--after <id>` edge for each milestone the schedule reads neither `done`, `empty` nor `dropped`. The store is audited, so `--reason` is required either way, and it doubles as the defer reason:

```bash
tomlctl plan milestone add --slug <slug> --id <new> --goal '<goal>' --serves S2 --defer --reason '<why-added>' --before <later>
tomlctl plan milestone add --slug <slug> --id <new> --goal '<goal>' --support '<what-it-is>' --defer --reason '<why-added>' --after <id>
```

The second form shows the append answer: repeat `--after <id>` for each milestone the schedule reads neither `done`, `empty` nor `dropped`. Either form takes `--serves` or `--support`, whichever the test above settled.

Pass the milestone's gates on the same call with `--gate` and `--external-gate`, taken from the gates the listed milestones run over the same code, or set them in section 2 through `plan milestone update`.

**Then elaborate** from section 1, with `<id>` the new milestone: record the `elaborate:<new>` run, read what it stands on, surface and decide, and write its rows in section 3 as new rows. Every `tasks add-many` row on an approved store carries a non-blank `reason`, the batch refusing a row without one, as here:

```toml
[[record]]
title = "Cache the parsed import manifest"
effort = "S"
files = ["src/import/manifest.rs", "tests/import.rs"]
milestone = "P"
reason = "follow-up milestone P, added at the user's request"
action = "Parse the import manifest once per run and reuse it."
[record.spec]
outcome = "The import path parses its manifest once per run."
precedent = ["extend src/import/manifest.rs", "extend tests/import.rs"]
executor = "lite"
[[record.spec.accept]]
behaviour = "the manifest is parsed once"
check = "cargo nextest run -E 'test(manifest_parsed_once)'"
kind = "forward"
```

The rest runs as written: the cold read, the probes, the flip, the commit of section 6's list, and its amend when the goal was widened. The close names `/implement <slug>`, which runs the new milestone where the schedule places it.

## 1. Preconditions

```bash
tomlctl flow doctor --slug <slug>
tomlctl plan stage --slug <slug>
tomlctl plan emit schedule --slug <slug>
```

`stage` must read `approved`, `running` or `done`. An earlier stage means the plan is still being authored: stop, and name `/plan <slug>` without `--elaborate`. `done` means only that every stored row is done, which a deferred milestone with no rows does not change, so read whether the flow is closed:

```bash
tomlctl flow list --where slug=<slug> --get status
```

`complete` is a closed flow: stop, since no verb refuses the writes that would follow, and new work there is a new plan. Any other status goes on. A `blockers` entry other than an open run, such as a brief changed since approval, stops the procedure with that entry quoted; a changed brief is settled with `plan approve --amend` by [approve.md](approve.md) before elaborating. The one exception is this procedure's own brief edit, a criterion added for a follow-up milestone or a correction met on a resume, by section 7.

Find `<id>` in the schedule's `milestones` and act on its `state`:

| `state` | Do |
|---|---|
| `deferred` | Continue |
| `elaborating` | An `elaborate:<id>` run is open. Read its row (below). This session's own row is a resume, by section 7. Another session's row means that session holds the milestone: ask the user through `AskUserQuestion` whether that session is dead before anything else, and abandon its run only on a yes |
| anything else | Refuse. The milestone is upfront, already elaborated or dropped. Where the user wants an untouched one reshaped, [send it back](#a-milestone-sent-back) first |

```bash
tomlctl plan view --slug <slug> --for digest --select stage_inputs.runs
```

**An `on` that is not empty** names upstream milestones not yet done and committed. Their code is not built, so a check or premise written now would describe code that does not exist. Put it to the user through `AskUserQuestion`, naming each milestone in `on` and its state, with stopping until they are committed as the default. Continue only on the user's say-so, and write premises that depend on unbuilt code as `after:<task>` rather than `base`.

**Agree the work left**, by [rest-of-flow.md](rest-of-flow.md), before the run is recorded. When a stop is due, the turn ends on its question, and this section goes on once the answer is carried out and recorded. The answer may have merged or dropped `<id>`: go on with the milestone that took its work, from this section's checks on its state, or end here. An elaboration that ends here has no run to close: commit what that page wrote by section 6's list, scan included, and say in the close what became of the milestone.

**Record the run before any other write**, so a second session sees the milestone as `elaborating` and a dead session leaves its trace:

```bash
tomlctl plan run start --slug <slug> --step elaborate:<id> --session "$CLAUDE_CODE_SESSION_ID"
```

**Read what the milestone stands on.** The goal, which may name work added since the plan was approved, the defer reason, the brief, the notes and the milestone's rows as they are. Every piece of work the goal names gets a row in section 3. Read each note verdict first, by [open-and-challenge.md, section 2](open-and-challenge.md#2-investigate): its `Verdict:` line and answer, and a finding record only when a decision this elaboration makes rests on it.

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --select id,rationale,serves,support,elaboration,defer_reason,gates --lines
tomlctl tasks list --slug <slug> --where milestone=<id> --select id,title,status,files,needs --lines
tomlctl plan view --slug <slug> --for worker --task <task>
```

Then read what the upstream milestones actually built, from the code at HEAD, not from their rows' `outcome`: each row's `commit` names the commit that landed it, and `git show --stat <sha>` the files it touched. A deferred milestone was deferred because its detail depended on this, so a row whose estimated `files` or `outcome` the built code no longer fits is revised in section 3, and an `outcome` that no longer holds goes to the user.

**Read what the runs recorded**, once per planning session and for all its milestones together. In order: departures from the plan, decisions, requests with their rulings (the denied ones above all), attempts that stopped, and what was built for others in the milestones this work stands on:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where-has deviations --select task,deviations.*.what --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array decision --select id,decision,provenance --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array request --select id,milestone,task,paths.*.path,paths.*.ruling,changes.*.what,changes.*.ruling,writes.*.path,writes.*.ruling --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where-in status=parked,failed --select task,milestone,status,summary --lines
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where-in milestone=<ids> --where-has provides --select task,provides.*.symbol,provides.*.path --lines
```

Open a task's note, or a `why`, only for a line that bears on this work. The worker view shows what was built only for tasks a row already needs, so the last read is what a new row's `needs` and `precedent` come from.

**Look up the backlog on this ground**, by [in-a-flow.md, section 1](../../backlog-capture/references/in-a-flow.md#1-look-up-what-is-already-known), over the `files` of the milestone's rows and the paths its goal names, leaving out what this session's account of the work left ([rest-of-flow.md](rest-of-flow.md)) already covered. Give each item one of the three outcomes of [open-and-challenge.md, section 1](open-and-challenge.md#1-open), "The backlog on this ground", with two differences: the picks are asked in section 2's first round, within its budget, and a picked item goes into the `closes` of the row that does the work (section 3), never into the brief, since a changed brief needs an amend.

**Read what was changed by hand.** [`plan drift`](../../tomlctl/references/plan-engine.md#plan-drift) adds only what the run record cannot show, commits no row owns, against the decisions they touch:

```bash
tomlctl plan drift --slug <slug>
```

For each `affected_decisions` entry, read the decision (`tomlctl plan view --slug <slug> --for human`) and each of its `commits` with `git show <sha>`, against its `binds_hit` paths. A decision whose text still holds against what those commits did is left alone. One whose text no longer holds, such as a decision naming a library a hand commit replaced, goes into section 2's Surface round, with every brief line that names the same choice. Keep the list of stale decisions and brief lines in `<scratch>/elaborate-stale.md`, leaving out what this session's account of the work left already settled.

## 2. Surface and decide

Put each assumption the elaboration rests on through the three tests of [open-and-challenge.md, section 5](open-and-challenge.md#5-surface). The budget is four questions in the first round, section 1's backlog picks included, asked in one `AskUserQuestion` call of up to four; when more survive, ask the four whose `if_false` changes the most for the user. A backlog item the budget leaves out is named in the text before the question, by its id and what it asks for, so the user can take it up in their answer. A question an answer opens is asked in a further call outside the budget, and rounds go on until no answer opens a new one, never answered by assumption. Each is recorded first as a decision with `surfaced = true` and a `class`, and its answer recorded after. When nothing survives, record nothing.

**New pages, services and tables.** Extending or generalising what exists is the default for the rows. Put to the user in this round, outside the four-question budget, each new page, service or table the rows need that they have not been shown, in the direction picked or in the account of the work left: beside what it would sit next to, from [the listing](rest-of-flow.md#the-listing), and with why that is not extended. One that first shows in section 3 is put to them before its row is written.

**Stale decisions.** Each decision section 1 found stale is an item of this round, outside the four-question budget, put to the user with the commits that made it stale and the brief lines naming the same choice, and the amended text first. On a yes, amend it inside this elaboration rather than leaving it for a second cycle: re-issue the decision through `plan decide` with its new text, `surfaced = true` and the user's provenance, and correct each brief line in `docs/flows/<slug>/brief.md` with the Edit tool. The user's yes is the agreement to the change of intent that [approve.md](approve.md)'s "Amend" asks for, so section 6 stamps `plan approve --amend` with this elaboration's commit and shows no second gate. A no keeps the decision's text, and its reason is recorded on it with `plan decide`: the picked option's label, or its description where the label is too short to hold it, unless the user's note on the selection overrides it, by the `dialogue` skill. The reason is never asked for separately.

**The UI call.** Read what the milestone's store row holds first, since that decides which reference plans it:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where id=<id> --select id,ui,ui_states --lines
```

A milestone that already holds `ui_states` stays with [ui-layout.md](ui-layout.md), here and to its end, one sent back to be reshaped included. Every other one goes by [ui-directions.md](ui-directions.md): judge it by that file's section 1 before any row is written or revised, and tell the user the call rather than asking it. Record the call as a decision of class `structure`, or keep the one Design recorded when it still holds, and set it on the milestone:

```bash
tomlctl plan milestone update --slug <slug> --id <id> --ui yes --reason '<why>'
tomlctl plan milestone update --slug <slug> --id <id> --ui no --reason '<why>'
```

A UI milestone then runs the rest of its reference before section 3. By `ui-directions.md`, the surfaces are recorded, their directions built and read, and the user picks and confirms the must-haves at one stop, which stands outside this section's budget of questions; each pick is a decision of class `look`, and its picture goes under `docs/flows/<slug>/design/ui-<id>/`. Its launch is checked with the excludes of section 4c. By `ui-layout.md`, the user picks among drafted layouts, and the pictures and `design/ui-<id>.md` are written under `docs/flows/<slug>/design/`.

When `ui-directions.md` finds no capture command, the milestone cannot be elaborated yet. Tell the user, abandon the `elaborate:<id>` run with that reason, leave the milestone deferred, commit what this elaboration wrote by section 6's list, and name `/plan <slug> --add-milestone` for a milestone before this one that sets the command up. When the schedule already holds one that will, name that one instead.

Refine the milestone's section of `design/direction.md` where the pick changes it, and cite that section from each row of the milestone in `spec.design`.

**Outside facts.** A row's `action`, `detail` or `spec` written here, and a handover written here, follow the source rule of [write-and-prove.md, section 1](write-and-prove.md#1-design), "Outside facts": a fact about something outside the repo cites a fetched source covering that same object, or is fetched under the `research-methods` source hierarchy, or sent to an investigator lens, before it is written. A version or image tag pinned here gets its existence check as that rule says, a `--gate-probe` through `plan milestone update` or a local premise, so section 4d probes it before the flip.

Each choice the revised rows rest on is a `plan decide` row, in the shape of [write-and-prove.md, section 1](write-and-prove.md#1-design), `provenance = "agent-assumed"` unless the user said or confirmed it:

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/elaborate-decide.toml --new
```

`--new` keeps a misnumbered row from overwriting an existing decision; a stale decision's re-issue above names its `id` and goes without it.

Write `docs/flows/<slug>/design/<name>.md` only where a row needs prose no record holds, cited as `design/<name>.md#<anchor>`, by the "Design files" paragraph of the same section. A gate the elaboration changes goes through `plan milestone update` with `--gate`, `--external-gate`, `--clear-gate` or `--gate-probe` and a `--reason`, since the store is audited; a call that changes one kind of gate restates every stored gate of the other kind, or the verb refuses it.

**CI parity.** When the elaboration adds or changes a gate of this milestone, read the repo's CI definitions, such as `.github/workflows/`, by the CI rule of [write-and-prove.md, section 1](write-and-prove.md#1-design). List each CI step whose paths this milestone's rows touch and no gate of the milestone covers, and propose each as a gate through `AskUserQuestion`, one question per step with adding it as the recommended option and leaving it out as the leave-it option. A confirmed step is added on one `plan milestone update` call that restates every stored gate of the milestone plus the new one, `--gate` for each plain gate and `--external-gate` for each external one, read from `items list ... --array milestones --select gates,external_gates`, since those flags replace the whole list and a lone `--gate` would drop the stored gates; its `--reason` names the CI step it mirrors. A repo with no CI definitions proposes nothing.

## 3. Revise the rows

The store has had rows, so this is a revision: never predict an id, change existing rows with `tasks update --ndjson`, and add new rows with `tasks add-many`. Every row needs a non-blank `reason`, because an approved store is audited and refuses a plan-field change without one. The spec's keys and rules are [write-and-prove.md, section 3](write-and-prove.md#3-write), "The spec rules"; elaboration adds what deferral left out, an `accept` entry's `check`, the `premises` and the `precedent`, and tightens `files` against the code section 1 read. Before you name a precedent, read the [owner record](write-and-prove.md#1-design). The rows of a milestone with surfaces follow [ui-directions.md, section 13](ui-directions.md#13-the-rows).

**New rows** go in with `milestone = "<id>"` and `needs` only on ids that already exist, in this milestone or in a milestone stored before it in `[[milestones]]`:

```bash
tomlctl tasks add-many --slug <slug> --ndjson <scratch>/elaborate-add.toml
```

A row that would need a row of a milestone stored after this one means the plan's milestone order is wrong, and `milestone/invalid-cut` would refuse it anyway. Do not write it: stop and put the order to the user, since reordering milestones changes what every later milestone waits on.

**Existing rows** take their plan fields under `[record.set]`, and `spec`, `reason`, `ref` and `file_notes` as row keys. `tasks update --ndjson` refuses `action` or `detail` outside `set`, though `add-many` takes them as row keys. A changed `title` needs its new `ref` beside `id`, by write-and-prove's "Retitling a row". A `spec` key replaces each field it supplies whole and keeps the others, so re-issue the whole `accept` list:

```toml
[[record]]
id = 14
ref = "render-the-colour-field-from-the-kit-tokens"
reason = "elaborated against the token barrel milestone B landed"
[record.set]
title = "Render the colour field from the kit tokens"
action = "Replace the hard-coded swatches in ColourField.tsx with the kit's token list."
detail = "Read the tokens from the kit's public barrel. The swatch order follows the barrel's export order."
milestone = "C"
[record.spec]
precedent = ["follow src/fields/SizeField.tsx"]
[[record.spec.accept]]
behaviour = "the colour field reads the kit's tokens"
check = "grep -q 'KIT_TOKENS' src/fields/ColourField.tsx"
kind = "forward"
writes_build = false
[[record.spec.premises]]
claim = "the kit's public barrel exports KIT_TOKENS"
check = "grep -q 'export.*KIT_TOKENS' packages/kit/src/index.ts"
at = "base"
```

```bash
tomlctl tasks update --slug <slug> --ndjson <scratch>/elaborate-update.toml
```

**Then the edges and binds.** Add `needs` between new rows with a `set.needs` update naming the `rows[].id` that `add-many` printed, each with its `reason`. Add the new ids to each decision's `binds` and each contract's `tasks`, by write-and-prove's "Then bind":

```bash
tomlctl plan decide --slug <slug> --ndjson <scratch>/elaborate-bind.toml
tomlctl plan contract --slug <slug> --ndjson <scratch>/elaborate-contract.toml
```

**Backlog items.** A row doing work a backlog item asks for names it in `closes`. Once the rows are written, promote each such open item, since approval is past:

```bash
tomlctl backlog triage <id> --promote --to <slug> --expect-status open
```

Before you remove a row, here or in a milestone sent back, give back the items it closes by [in-a-flow.md, section 5](../../backlog-capture/references/in-a-flow.md#5-give-back-the-items-of-a-removed-row).

**Then the renamed-names sweep** of [prove.md, section 4a](prove.md#4a-check-the-store), "Renamed and removed names", for every name a revised `outcome` renames, removes or reshapes, against the rows as written now.

## 4. Prove while deferred

The milestone is still `deferred` through every part of this section, so nothing here makes its rows runnable. Run the parts in this order; any spec edit after the probes sends the entries it changed back to 4d.

### 4a. The store check

```bash
tomlctl plan check --slug <slug> --milestone <id>
```

`--milestone` reports the findings on this milestone's rows and its upstream milestones' rows, and the graph, cut and handover classes whatever they name, so another milestone's half-finished state does not refuse this one. Fix every error and re-run until none is left, except `plan/brief-changed` after a brief line this elaboration corrected, a criterion it added or a brief edit the user accepted in the small review: section 6's amend settles that one. `plan/accept-no-check` is still relaxed here because the milestone is deferred, so read each row's `accept` list yourself now: an entry with a blank `check` is an error section 5's check will report after the flip. `plan/surface-unbuilt` is relaxed in the same way, so see that each surface of the milestone is named by the spec key `surface` of exactly one row. So is `plan/generated-output-unheld`, so read each row's `files` against `.claude/generated.toml`, where the project has one, and add each output a held input is missing. Settle each `plan/spec-no-precedent`, `plan/precedent-no-use` and `plan/extend-outside-files` warning on this milestone's rows before going on, by [prove.md, section 4a](prove.md#4a-check-the-store).

### 4b. Premises

```bash
tomlctl plan probes --slug <slug> --emit --premises --milestone <id> > <scratch>/elaborate-premises.sh
```

Read the script, run it under a limit and record the capture with the same scope, by [prove.md, section 4b](prove.md#4b-premises):

```bash
timeout 540 bash <scratch>/elaborate-premises.sh > <scratch>/elaborate-premises.out
tomlctl plan probes --slug <slug> --record <scratch>/elaborate-premises.out --premises --milestone <id>
```

A false premise is replanned in section 3's terms, never handed to a stronger executor. A premise check is usually a grep, which can hold while the claim it stands for is false, so a clean premise run is not a reason to skip the cold read.

### 4c. The cold read

One `plan-cold-reader` reads this milestone's rows as a worker would, through `plan-prove` with this milestone only. It is skipped only under [cold-read.md, section 4c](cold-read.md#4c-cold-read)'s rule for a few deep tasks, recorded with `tomlctl plan run skip --slug <slug> --step cold-read:<id> --reason '<why>'`; `--depth quick` does not skip it here, because nothing else reads an elaborated milestone before a worker does.

**Delete** `docs/flows/<slug>/notes/cold-read-<id>.md` if it exists: a cold reader writes nothing over an existing file and must not read its predecessor.

**The args.** Write `{slug: "<slug>", milestones: [{id: "<id>", tasks: [<pending ids>]}]}` to `<scratch>/elaborate-prove-args.json`, the pending ids from:

```bash
tomlctl tasks list --slug <slug> --where milestone=<id> --where status=pending --select id --lines
```

**The excludes.** A live `/implement` run in another session edits code, writes run notes and commits while the cold read runs, and the fan-out check would report each of those as a change. Exclude what that session may write: every file in the `files` of every row of each milestone whose schedule `state` is neither `done`, `empty`, `deferred` nor `elaborating`, not only the one running now, since the run may move on to its next milestone during the read; `docs/flows/<slug>/notes/run`; `.claude/owners.toml` and `.claude/inputs.toml`, each with its `.sha256`, which that run's flow-store commit can take; and, when the task store has `[[finding_links]]`, each review store they name and its `.sha256`. Run the schedule again for the states, then read the files and stores:

```bash
tomlctl plan emit schedule --slug <slug>
tomlctl tasks list --slug <slug> --where milestone=<milestone> --select files --lines
tomlctl items list .claude/flows/<slug>/tasks.toml --array finding_links --select store --lines
```

Keep the list in `<scratch>/elaborate-excludes.txt`, one path per line with repeats dropped, because the check must pass exactly the paths the snapshot took; the script refuses a check whose `--exclude` paths differ from the snapshot's. With any `--exclude`, the check also lets HEAD move through the other session's milestone and flow-store commits; [open-and-challenge.md, section 3](open-and-challenge.md#3-the-fan-out-check), "What it leaves out", says which commits still fail it, which is the injection guard the excludes keep.

**Snapshot, launch, record.** `<skill-dir>` is this skill's base directory, as in [open-and-challenge.md, section 3](open-and-challenge.md#3-the-fan-out-check). Take a fresh snapshot immediately before the launch, every `--exclude` ahead of the note path:

```bash
bash <skill-dir>/scripts/fanout-check.sh snapshot <scratch>/fanout-cold-read-<id> <slug> --exclude <path> --exclude docs/flows/<slug>/notes/run --exclude .claude/owners.toml --exclude .claude/owners.toml.sha256 --exclude .claude/inputs.toml --exclude .claude/inputs.toml.sha256 docs/flows/<slug>/notes/cold-read-<id>.md
```

```
Workflow({name: "plan-prove", args: {slug: "<slug>", milestones: [{id: "<id>", tasks: [14, 15]}]}})
```

From the snapshot until its check passes, make no repo write of any kind, by the rule "No repo writes while a launch is open" in [open-and-challenge.md, section 3](open-and-challenge.md#3-the-fan-out-check): a correction to the brief, a decision's design file or a note found in that window waits in `<scratch>` and is applied after the check.

A result carrying `error` stops the step: report it, and never fall back to the Agent tool. Otherwise, in the same turn, record the launch under the milestone's step name and end the turn:

```bash
hash=$(sha256sum <scratch>/elaborate-prove-args.json | cut -d' ' -f1)
tomlctl plan run start --slug <slug> --step cold-read:<id> --workflow plan-prove --args-hash "$hash" --run-id <runId> --session "$CLAUDE_CODE_SESSION_ID"
```

**On the notification**, close the run by cold-read.md's outcome table (`ok`, `errors` or `stopped`), then check the tree with the snapshot's exact arguments:

```bash
tomlctl plan run finish --slug <slug> --step cold-read:<id> --outcome <outcome>
bash <skill-dir>/scripts/fanout-check.sh check <scratch>/fanout-cold-read-<id> <slug> --exclude <path> --exclude docs/flows/<slug>/notes/run --exclude .claude/owners.toml --exclude .claude/owners.toml.sha256 --exclude .claude/inputs.toml --exclude .claude/inputs.toml.sha256 docs/flows/<slug>/notes/cold-read-<id>.md
```

Exit 1 or 2 stops the elaboration, as open-and-challenge.md section 3 says: show the user the output, change nothing yourself, and leave the milestone deferred. Read the index entry by cold-read.md's status table; an entry that fails its one relaunch is recorded as the "without a cold read" decision of the same section, and the milestone may then be flipped only on the user's say-so, since no approval gate will show that decision.

**Apply the points** by cold-read.md's "Apply the results": read each against the code it cites, settle what a worker would have guessed, replan each false premise, adopt a reported command as a `check` only when it asserts the stated `behaviour`, and take nothing that touches intent from a note. Every fix is a `tasks update --ndjson` with a `reason`. Then run 4a again. Rerun the cold read only under cold-read.md's "Rerun a milestone's cold read" rule, with the note deleted, a fresh exclude list and a fresh snapshot.

### The small review

A risky milestone gets a small review of its plan here, before the probes, because the review's edits change checks. First look for one already begun, by section 7, whatever the risk. A milestone is risky when any of these holds for its rows as they are now written:

- one changes stored data: a schema, a migration or a saved format;
- one adds a page or a service;
- it has grown to at least twice the tasks it had when the plan was approved, one approved with none included. That is so when the second and third counts below, the rows added and the rows moved in, are together at least half the first, `<refs>` being the refs the fourth command prints, comma-separated, with the old ref of any row retitled since.

```bash
tomlctl tasks list --slug <slug> --where milestone=<id> --count
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where 'field=*' --where 'old=' --where-in ref=<refs> --count-distinct ref
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where field=milestone --where new=<id> --where-in ref=<refs> --count-distinct ref
tomlctl tasks list --slug <slug> --where milestone=<id> --pluck ref --raw --lines
```

Any other milestone keeps the cold read alone: say in one line why, close an unfinished small review by "When the milestone no longer needs it" in the section 14 below, and go on to 4d.

For a risky one, take up the review already begun, by section 7. With none, invoke the `review-engine` skill and follow its [plan-flow-after.md, section 14](../../review-engine/references/plan-flow-after.md#14-a-small-review-of-one-milestone), which starts the run, launches it over this milestone's records, and says which findings you settle yourself and which are the user's. Once it has closed, run 4a again, and 4b when a premise changed. Rerun the cold read only by the rule that ends 4c.

### 4d. Probes

Probe this milestone's accept entries, then its gate probes, by [prove.md, section 4d](prove.md#4d-probes). `plan/probe-absent` never reports a row added after approval, so nothing else will notice an elaborated row that was never probed: this step is the only guard.

```bash
tomlctl plan probes --slug <slug> --emit --milestone <id> > <scratch>/elaborate-probes.sh
timeout 540 bash <scratch>/elaborate-probes.sh > <scratch>/elaborate-probes.out
tomlctl plan probes --slug <slug> --record <scratch>/elaborate-probes.out --milestone <id>
tomlctl plan probes --slug <slug> --emit --gates --milestone <id> > <scratch>/elaborate-gates.sh
timeout 300 bash <scratch>/elaborate-gates.sh > <scratch>/elaborate-gates.out
tomlctl plan probes --slug <slug> --record <scratch>/elaborate-gates.out --gates --milestone <id>
```

Read each script before running it. Act on every verdict by prove.md's verdict table until every entry is `healthy` and no gate reads `fails` or `broken`.

Then prove this milestone's baseline gates, by the **Baseline proofs** paragraph of [prove.md, section 4d](prove.md#4d-probes), for this milestone alone: a null-control proof for a gate whose tool a row of the milestone creates, otherwise one `verification` run on the tree as it stands, with a `fail` taken to the user before the flip. Approval's proofs never covered it, since `plan/baseline-gate-unproved` skips a deferred milestone, so nothing proves these gates if this step does not.

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones --where id=<id> --select baseline_gates,baseline_proofs --lines
```

When the milestone declares base links, copies or overlays, dry-run them by the **Base declarations** paragraph of [prove.md, section 4d](prove.md#4d-probes), for this milestone alone, since Prove passed over it while it was deferred. Fix each refusal with `plan milestone update` and a `--reason` before the flip.

## 5. Flip

**Before the flip**, since no approval follows an elaboration, list the decisions that are agent-assumed, one-way and never surfaced:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array decision --where provenance=agent-assumed --where door=one-way --where surfaced=false --select id --lines
```

Surface each through `AskUserQuestion`, recorded by `plan decide`, before the flip below.

Only now, with the cold read and any small review closed and applied and every probe healthy, mark the milestone elaborated. It is the last write to `tasks.toml` in this procedure:

```bash
tomlctl plan milestone update --slug <slug> --id <id> --elaborated --reason '<what-landed>'
tomlctl plan check --slug <slug> --milestone <id>
```

`--reason` names what landed: the decisions, the rows added and revised, and the cold read's outcome. The check runs once more because the checks that were silent while the milestone was deferred now apply to it. An error here, `plan/brief-changed` from this elaboration's brief edit aside, is fixed with `tasks update --ndjson`, and the entries that fix touches are probed again by 4d before the commit; the milestone is already runnable, so do this before ending the turn. Every warning this check reports on this milestone's rows or gates is settled by [prove.md, section 4a](prove.md#4a-check-the-store) before the commit, though none fails the check, `plan/generated-output-unheld`, `plan/gate-unrecognised` and `plan/proof-unreadable` among them. A `plan/baseline-gate-unproved` warning means one of its baseline gates went unproved in 4d, so prove it there.

## 6. Finish and commit

```bash
tomlctl plan run finish --slug <slug> --step elaborate:<id> --outcome ok
```

Commit once, stating the line `ENGINE-AUTOCOMMIT: plan` in the context you hand the `commit-conventions` skill, never in the message, and using the message it gives, staging each path by name, never the whole flow directory: `.claude/flows/<slug>/plan.toml`, `.claude/flows/<slug>/tasks.toml`, both `.sha256` sidecars, `docs/flows/<slug>/brief.md` when this elaboration changed it, every file this elaboration wrote under `docs/flows/<slug>/design/`, the `<name>.md` files and the PNG or text-grid pictures beside them included, and `docs/flows/<slug>/notes/cold-read-<id>.md`, every note an investigator lens of this elaboration wrote, `docs/flows/<slug>/notes/<lens>.md`, plus, for a milestone with surfaces, the critic's notes at `docs/flows/<slug>/notes/run/ui-<id>-<surface>-directions-<reading>.md` and the files a design session wrote for this elaboration, `.claude/design.toml` among them, plus `.claude/gates.toml` when this elaboration changed it, by [approve.md, step 4](approve.md#4-commit-the-plan), which says how a confirmed entry is checked and when it stays uncommitted, plus `.claude/backlog.toml` and its sidecar when this elaboration wrote them, plus `.claude/flows/<slug>/review.toml` and its sidecar when a small review ran or was closed.

Before any commit by this list, run the scan of [approve.md, step 2](approve.md#2-scan-for-secrets) over exactly these paths. Bring any hit to the user, and commit only once they have settled it.

```bash
git add -- <each-path>
git commit -m '<message>' -- <each-path>
```

`tasks.toml` is one file, so the commit also carries whatever the other session's running rows read at that moment; its own flow-store commit records them later. A store write from the other session landing between the two `git add` reads leaves a store and sidecar that differ, and the pre-commit hook refuses the commit: stage both again and commit. Never `--no-verify`.

**The amend.** When section 2 amended a stale decision or corrected the brief, a follow-up milestone widened the goal, or the user accepted an edit to the brief in the small review, stamp the change of intent the user agreed to now, after this commit, by [approve.md](approve.md)'s "Amend" with the `--review` value and `--reason` it names, then commit what the stamp wrote by its section 6:

```bash
tomlctl plan approve --slug <slug> --amend --review <outcome>
```

The amend moves `plan drift`'s baseline to this commit, so the next elaboration reads only commits made after it.

**A concurrent flow-store commit.** While this procedure runs, a `/implement` in another session may make its flow-store commit, which stages all of `.claude/flows/<slug>/` and so sweeps in this session's half-revised rows. That is safe: the milestone stays deferred until section 5, so no committed row of it is runnable, and this procedure's own commit records the finished state.

**The close.** Report the milestone elaborated, the rows added and revised, the cold read's outcome and the probe verdicts. When the small review ran, list each edit made for it and each finding still open; when it did not, say why in a line. Name each new page, service or table the rows add. List every `agent-assumed` decision this elaboration recorded: no approval gate will show them, so the close is where the user sees them. No re-approval is needed beyond the amend above, which already carries any brief or decision this elaboration changed. A criterion added here is named as a wider goal the user agreed to. The last line names `/implement <slug>`, which picks the milestone once the schedule reads it `runnable`.

## 7. Re-entry and open runs

`/plan <slug> --elaborate <id>` on a milestone the schedule reads `elaborating` finds an open `elaborate:<id>` row. Read it, and any open `cold-read:<id>` or `directions:<id>` row, with `session` and `run_id`:

```bash
tomlctl plan view --slug <slug> --for digest --select stage_inputs.runs
```

- **This session's own run** resumes where the store stands: decisions recorded, rows written, a `cold-read:<id>` row open or closed, probe verdicts recorded, the milestone's `elaboration`. Each section above re-runs safely from its start; skip what the store shows done. Read where each surface stands by [ui-directions.md, "Where you are"](ui-directions.md#where-you-are), before drawing or asking again. A `plan stage` blocker `plan/brief-changed` on a resume is this run's own brief edit when the user's yes to it is on a decision this run recorded: it is settled by section 6's amend, not by section 1's stop.
- **An open `cold-read:<id>` run** follows cold-read.md's "Relaunch" rule, with `<scratch>/elaborate-prove-args.json` as the args file. Because this launch's snapshot took the excludes, its fan-out check lets HEAD move through another session's milestone and flow-store commits. Otherwise abandon it with `tomlctl plan run abandon --slug <slug> --step cold-read:<id> --reason '<why>'`, delete the note unless it opens `Verdict:` and no row changed since, and launch afresh.
- **An open `directions:<id>` run** is waited for while its launch is live in this session. A dead one of this session is abandoned as that table's section says, before the table is read.
- **A small review** leaves no run row here, only its run in the review store. Skip the first command when `.claude/flows/<slug>/review.toml` does not exist: none has begun, and section 14's run start creates the store.

  ```bash
  tomlctl review run list --slug <slug> --where family=plan --where recheck_milestone=<id> --lines
  tomlctl items list .claude/flows/<slug>/plan.toml --array run --where step=elaborate:<id> --select started,finished --lines
  ```

  One with `finished` null, of a milestone still risky, is resumed, never started again, a dead session's included: `<run>` is its id and `<run-dir>` is `.review-runs/<slug>/<run>/` at the repo root. Wait for one still live in this session. Otherwise take it up at the first incomplete stage by the table in section 5 of the `review-engine` skill's `references/plan-flow.md`, and one already at triage at section 14 of its `references/plan-flow-after.md`. A finished one that started after this elaboration's own run, the open row of the second listing, is done: go on to 4d. An older one reviewed the milestone in an earlier shape and does not count.
- **Another session's run** is never abandoned silently. Ask the user through `AskUserQuestion` whether that session is still working, with leaving it as the default. Only on the user's answer that it is dead, abandon each of its open rows and start afresh from section 1:

```bash
tomlctl plan run abandon --slug <slug> --step elaborate:<id> --reason '<why>'
```

A `/plan <slug>` without `--elaborate` leaves `elaborate:<id>`, `cold-read:<id>` and `directions:<id>` rows alone, as `/implement` does: they belong to the session elaborating that milestone.
