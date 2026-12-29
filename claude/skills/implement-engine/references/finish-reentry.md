# Finish leftovers: tangential discoveries, handovers, stamping on re-entry, the parked re-ask

The longer parts of [finish.md](finish.md). Section 8's "Look up the ground the milestone touched" runs at every milestone close, whether or not the run raised anything. Every other part is read only when the stub that keeps its heading in finish.md says its trigger fired. `<slug>`, `<id>`, `<scratch>`, `<round>` and `<run_id>` mean what they mean in [drain.md](drain.md).

## 8. Tangential discoveries

The procedure for both parts below is the `backlog-capture` skill's [in-a-flow.md](../../backlog-capture/references/in-a-flow.md): read it first. This section gives only what it needs from this engine. Every backlog write made here goes into the flow-store commit, not the milestone commit.

### Look up the ground the milestone touched

Do this before minting anything, so that it finds only what was known already. It waits for a milestone that is going on to its commit: one that ends here without it has settled nothing yet, and comes back through this step when it does. The paths are the ones the milestone changed:

```bash
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for work --get paths
```

Run in-a-flow.md, section 1, over them, giving a directory once in place of several files that sit in it. The work is finished, so its places read:

- **Settled by the work**: close it by section 2. The milestone is not committed yet, so the proof is the `file:line` that now does what the item asked for or, when its subject is gone, the path and name this milestone removed, seen in `git diff HEAD`.
- **Claimed by this flow**: leave it, whichever row closes it. The reconcile of [finish.md](finish.md), step 10, resolves it.
- **Settled in part, or made more pressing by the work**: raise it, by "Sort what the run raised" below.

### Sort what the run raised

**The candidates** are:

- the `tangential` entries of the attempts [drain.md](drain.md), step 3, recorded, each `{kind, area, summary, why}` with an optional `proposal`. Read them for every run of the milestone, since a relaunch leaves an earlier run's entries unsorted, with `tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,run_id,tangential --lines`, and skip an entry this step already minted or recorded when an earlier run ended here;
- each command whose outcome is `flaky` in the compact result of each gate run this milestone recorded ([gate.md](gate.md), step 7), or in that run directory's `result.json` when the result is no longer in this conversation. It is a `defect` tagged `flaky-test`: its `area` is the path the failed test lives in when its id names one, else the command's crate or package, its `summary` names the command and its `failed_ids`, and its `problem` says the test failed and then passed on a narrow rerun or a retry;
- whatever another step sent here.

An entry that reports breakage this milestone's own work caused in a file no row holds, such as a test a task's rename broke, is a replan input ([replan.md](replan.md)) and not a candidate. Nor is one that a `done` row fixed before the gate, by [replan.md](replan.md), "Small debts", whose second command prints those rows. Nor is one that reports a copy the milestone's duplicate check already settled, whatever the outcome: `tomlctl items list .claude/flows/<slug>/plan.toml --array duplicates --where milestone=<id> --lines` prints what it recorded.

**Check them** in one read. Stage one object per candidate with the Write tool, holding only `summary`, `kind`, `area`, `evidence` and `tags`, the keys a probe takes:

```bash
tomlctl backlog check --ndjson <scratch>/implement-<id>-<round>-probes.ndjson --template '{line} {verdict} {summary}'
```

Act on each verdict by the skill's [`check` gate](../../backlog-capture/SKILL.md#the-backlog-check-gate). Record the repeats in one call, one `{"id", "summary", "area", "evidence", "tags"}` object per line:

```bash
tomlctl backlog seen --ndjson <scratch>/implement-<id>-<round>-seen.ndjson
```

**Mint the new ones** in one call, each row with the `summary` and `area` its probe had, `origin` as `implement` and `flow` as `<slug>`. An entry's `why` fills `problem` and its `proposal` fills `proposal`. Set `need`, and the `cleanup` tag where it is earned, by in-a-flow.md, section 3; a clear `proposal` helps to show that a fix is small, and never shows it alone. A direction is written by its section 4:

```bash
tomlctl backlog add-many --ndjson <scratch>/implement-<id>-<round>-mint.ndjson --auto-base-sha --template '{line} {action} {id} {advisories}'
```

**Raise the rest** with section 3's options: each new item without the `cleanup` tag, and each one the lookup sent here. Leave out an item that records a pick the user has already made, such as a base failure they chose to backlog, a defect they accepted or a blocker they landed a surface with. Ask now or hold by the same section: a held item goes in the debrief ([report.md](report.md)) with your recommendation.

When the user picks one of the first two options, the work goes in by these rules. This milestone's gate has run by this step, so nothing more joins it:

- **Address it now**, when it is ready and [clear](../../backlog-capture/references/in-a-flow.md#3-sort-what-a-run-raised): it joins the cleanup round, by [cleanup.md](cleanup.md), section 1, "The user's picks". The option says when that round runs: at the next checkpoint, or before the close.
- **Address it now**, when it is larger, or the next milestone needs it first: a milestone of its own, placed with `--before` the next unfinished one, or last when none is left, and carrying `--serves` or `--support`. Its gates are resolved as the `apply-engine` skill resolves them for a fix milestone ([step 3](../../apply-engine/SKILL.md#3-resolve-the-gates)). Its rows take the shape of [replan.md](replan.md), "New tasks", with the new milestone's id.
- **A later milestone**: a row of that shape in it, or, when it is deferred, its goal, extended with `tomlctl plan milestone update`.

Each of these plan writes carries a `--reason`, or a `reason` on the row, naming the item and the pick.

### Sources

**Sources outlive the flow.** A worker records each outside value it verified in its note's `[[sources]]`, which [drain.md](drain.md), step 3, stores on its attempt; read them for every run of the milestone, since a relaunch leaves an earlier run's sources unpromoted, with `tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where milestone=<id> --select task,sources --lines`. Promote each into `docs/references/<topic>.md` with the Write or Edit tool, `<topic>` being the outside service or library the claim is about, lowercased and hyphenated (`cloudflare-workers`, `strapi`, `docker-hub`), one file per topic, opened with a `# <topic>` title when new. Each value is one `##` heading, the claim, followed by its `url` or `query`, its `how_verified`, its `fetched_at` date, its `version` when set, and `from: <slug> task <n>`. Skip a source whose url (or query) and claim that file already holds. You are the only writer of `docs/references/`, which workers, investigators and elaboration read before they search; each file you wrote goes in the flow-store commit ([finish.md](finish.md), step 10).

## 9. Handovers

A worker proposes a handover in its note and its index entry's `handover`: a step after landing that only a person can perform, with how to tell it is done. Only you write one. Read the proposal in the note and decide whether it is real: a step an agent could perform is not a handover, so it becomes a fix task in this milestone ([replan.md](replan.md), "New tasks") or, when it is follow-on work, a backlog candidate (step 8). Stage each real one in `<scratch>/implement-<id>-<round>-handover.toml`:

```toml
[[record]]
reason = "restart"
action = "Restart the Claude Code session."
when = "After the milestone commit"
done_when = "`tomlctl --version` in the new session prints the new version"
source_task = 7
```

```bash
tomlctl plan handover set --slug <slug> --new --ndjson <scratch>/implement-<id>-<round>-handover.toml
```

`--new` refuses a row carrying an `id`, so a new handover never overwrites one already recorded; to change a recorded handover, stage a row naming its `id` and call without `--new`.

`reason` is one of `restart`, `permissions`, `attended`, `observe`, `credentials` and `external`, whose meanings are in [plan.md](../../tomlctl/references/plan.md), section "`plan handover set`"; a proposal none of them fits is not human-only. `action`, `when` and `done_when` must each stand without the plan beside them, and `source_task` is the proposing task. `plan check` reports an undone handover missing any of them as an error, which the next invocation's pre-flight stops on.

A third-party console label, CLI flag or other platform fact you write into `action` or `done_when`, from the worker's proposal or your own, follows the outside-facts rule of [SKILL.md](../SKILL.md), section "Your role".

A handover proposed in the note but empty in the index, or the other way round, is still a proposal: the note is the fuller account.

**The look is not a handover** where the milestone's captures can settle it. On a milestone with `ui_states`, a proposal asking the user to review the look of a state, or to reproduce a visual defect, is work the visual pass does: write no handover for it. A state it names that the pass captures is judged there, by [visual.md](visual.md); one the pass does not capture is a look entry or a `ui_states` gap for the replan ([replan.md](replan.md)), not a person's step. On a milestone with surfaces the user has seen every state at the finished look, so a proposal to review one again is dropped.

## Stamping on re-entry

A milestone whose rows are all `done` with an empty `commit` is one whose run ended between the commit and the stamp, or before the gate. When `HEAD` is a milestone commit holding the rows' files, so that `tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for work --get paths` prints nothing and `git -c core.quotePath=false show --name-only --format= HEAD` lists them, stamp `HEAD`'s sha as [finish.md](finish.md), step 10, says, then, when the milestone holds an apply row, run [apply-rows.md](apply-rows.md) **Reconcile** before the flow-store commit, and make the flow-store commit, which local mode skips as step 10 says. A milestone whose plan store holds a `[[gate_accept]]` row of kind `accept` for its last gate round, read as the visual acceptance is read (`tomlctl items list .claude/flows/<slug>/plan.toml --array gate_accept --where milestone=<id> --where kind=accept --select round --lines`, against the highest round its `[[gate_round]]` rows hold), goes on to the visual pass or the commit once `plan next` names a step past the gate. While `plan next` still names `gate` for it, whether a row of the milestone was added after the accepted run decides, by the reads of [gate.md](gate.md), "An owing run at re-entry". With none added and a held command or an unjudged proof still owed, it owes a held run: settle that by the same section, not by the full list. In every other case, such as rows a finished look minted after the acceptance, the accepted run does not cover the work: run the full list, by [gate.md](gate.md), step 7. Without such an acceptance, or when `plan next` names neither `gate` nor a step past it, a milestone holding no apply row runs the gate again from [gate.md](gate.md), step 7, by way of [duplicate-check.md](duplicate-check.md) when `plan next` names `duplicates`, and one holding an apply row goes back through [drain.md](drain.md), step 6, "When every row is done", first, which runs the reproduce check, the settle drain and the duplicate check that are still owed, in its order, then the gate. Running the settle drain again is safe: it skips a finding an earlier pass recorded. On a milestone with `ui_states`, a gate that passes here runs the visual pass again before the commit, by [visual.md](visual.md), its round counted from the `visual <id> round ` reasons already minted; when the user accepted that round, its step 2 finds the `[[visual_accept]]` row, captures nothing and goes straight to the commit.

**A milestone with surfaces** is stamped from `HEAD` in the same way when `HEAD` holds its work. When it does not, go to the step `tomlctl plan next --slug <slug>` names, by the step index of [reentry.md](reentry.md), in place of the gate rerun above. A milestone whose gate passed and whose look the user put off comes back at `look`, and one they have landed at `commit`: neither is gated again.

## Parked rows at the next invocation

The skill's Re-entry runs this before run-milestone step 3, for each milestone the schedule reports `parked` before the invocation's first pick, as well as for the milestone about to run, and for each parked row of it. Between milestones of one invocation, [run-milestone.md](run-milestone.md), section 2, "Parked milestones", says when a row is held instead. A parked row of a cleanup milestone, one whose `support` is `cleanup`, is never asked about: take it out by [area-cleanup.md](area-cleanup.md), section 6. List the others:

```bash
tomlctl tasks list --slug <slug> --where milestone=<id> --where status=parked --select id,title --lines
```

A row parked on a question its worker posted is settled from the question, not the note: one left with an open question on the `plan` ledger is asked that question's own prompt and options, and one whose question is already answered is reset without asking, both by [questions.md](questions.md), section "At the drain", whose bound decision is the record of the answer in place of the constraint below.

Read each other row's note: its `Status:` line, its evidence and the decision it says would unblock it. Ask the user through `AskUserQuestion` by the `dialogue` skill, one question per row and at most four per call, with options drawn from the note: unblock it as the note proposes (recommended, its decision in the description), drop the task, or leave it parked, the question ending "or pick Other and tell me" for another way to unblock it. The answer is the picked option's label, or its description where that carries the decision, unless the user's note on the selection overrides it; when Other is picked, its text is the answer.

The answer must reach the store as a plan field, because moving `status` back to `pending` writes no `[[changes]]` row and so records no answer. Record it in `spec.constraints`, where the next worker reads it in its view, in the same row that unparks the task, with the answer as the `reason`:

```toml
[[record]]
id = 12
status = "pending"
reason = "user: keep the v1 field name; the rename belongs to a later plan"
[record.spec]
constraints = ["<each constraint the spec already holds>", "Keep the v1 field name `parked_at`"]
```

```bash
tomlctl tasks update --slug <slug> --ndjson <scratch>/implement-<id>-unpark.toml
```

When the answer settles other unfinished rows too, also bind it to those rows as a decision, by [questions.md, step 3](questions.md#3-record-the-answer), from 'Then bind the answer' on. No question was posted, so make no `inputs answer` call; `why` and `evidence` name the parked task and its note in place of the question's ids, and `binds` holds the other rows only, since this row's constraint already carries the answer.

An answer that changes more than a constraint, such as the task's outcome or its files, moves those fields in the same row. A task the user drops goes with `tomlctl tasks remove <n> --slug <slug> --force --reason '<the answer>'`, which re-points its dependents at its own needs; any edit it left in its files is the user's to keep or discard, and the next pre-flight names those files until someone does. Before the removal, give back the backlog items the row closes by [in-a-flow.md, section 5](../../backlog-capture/references/in-a-flow.md#5-give-back-the-items-of-a-removed-row), with the answer as the reason. Dropping an apply row also settles its findings, which the removal alone leaves `scheduled`: read the row's links before removing it, then reconcile each store and record the user's pick on each reopened finding, by [apply-rows.md](apply-rows.md), "Dropping an apply row". Say in that option's description that the finding is dismissed with the task. A row left parked stays parked; the milestone runs its disjoint work and cannot gate.
