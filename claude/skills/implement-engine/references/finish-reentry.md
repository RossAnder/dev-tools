# Finish leftovers: tangential discoveries, handovers, stamping on re-entry, the parked re-ask

The conditional parts of [finish.md](finish.md). Each section is read only when the stub that keeps its heading in finish.md says its trigger fired; a milestone with no backlog candidate, no handover proposal, nothing unstamped and no parked row reads none of it. `<slug>`, `<id>`, `<scratch>`, `<round>` and `<run_id>` mean what they mean in [drain.md](drain.md).

## 8. Tangential discoveries

The candidates are the `tangential` entries of the attempts [drain.md](drain.md), step 3, recorded for this run, each `{kind, area, summary, why}`, and one `flaky-test` candidate for each command whose outcome is `flaky` in the list runner's compact result of each gate run this milestone recorded ([gate.md](gate.md), step 7), or in that run directory's `result.json` when the result is no longer in this conversation, which is not a note and so is never recorded as an attempt: its `area` is the path the failed test lives in when its id names one, else the command's crate or package, its `summary` names the command and its `failed_ids`, and its `why` says the test failed and then passed on a narrow rerun or a retry. A tangential entry that reports breakage this milestone's own work caused in a file no row holds, such as a test a task's rename broke, is a replan input ([replan.md](replan.md)) and not a candidate. Each other one is a backlog candidate, and the `backlog-capture` skill owns what earns a row. Never mint blind: stage one JSON object per candidate (`summary`, `kind`, `area`) in `<scratch>/implement-<id>-<round>-tangential.ndjson` with the Write tool, then check them against the store in one read:

```bash
tomlctl backlog check --ndjson <scratch>/implement-<id>-<round>-tangential.ndjson --template '{line} {verdict} {summary}'
```

Mint only what the verdict allows: nothing on `duplicate` or `duplicate-id`, nothing on `likely-duplicate` until you have read the named row and found yours a different problem, and on `related` mint with `--related <the candidate id>`:

```bash
tomlctl backlog add --summary "<summary>" --kind <kind> --area <area> --context "<why it matters>" --origin implement --flow <slug> --auto-base-sha
```

The summary and context are an agent's words, so quote them into the command only when they hold no quote or `$`; otherwise stage the row as a JSON object and pass it with `--json '@<path>'`. A write to `.claude/backlog.toml` goes into the flow-store commit, not the milestone commit.

**Sources outlive the flow.** A worker records each outside value it verified in its note's `[[sources]]`, which [drain.md](drain.md), step 3, stores on its attempt; read them with `tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where run_id=<run_id> --select task,sources --lines`. Promote each into `docs/references/<topic>.md` with the Write or Edit tool, `<topic>` being the outside service or library the claim is about, lowercased and hyphenated (`cloudflare-workers`, `strapi`, `docker-hub`), one file per topic, opened with a `# <topic>` title when new. Each value is one `##` heading, the claim, followed by its `url` or `query`, its `how_verified`, its `fetched_at` date, its `version` when set, and `from: <slug> task <n>`. Skip a source whose url (or query) and claim that file already holds. You are the only writer of `docs/references/`, which workers, investigators and elaboration read before they search; each file you wrote goes in the flow-store commit ([finish.md](finish.md), step 10).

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

**The look is not a handover** where the milestone's captures can settle it. On a milestone with `ui_states`, a proposal asking the user to review the look of a state, or to reproduce a visual defect, is work the visual pass does: write no handover for it. A state it names that the pass captures is judged there, by [visual.md](visual.md); one the pass does not capture is a look entry or a `ui_states` gap for the replan ([replan.md](replan.md)), not a person's step.

## Stamping on re-entry

A milestone whose rows are all `done` with an empty `commit` is one whose run ended between the commit and the stamp, or before the gate. When `HEAD` is a milestone commit holding the rows' files, so that `tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for work --get paths` prints nothing and `git -c core.quotePath=false show --name-only --format= HEAD` lists them, stamp `HEAD`'s sha as [finish.md](finish.md), step 10, says, then, when the milestone holds an apply row, run [apply-rows.md](apply-rows.md) **Reconcile** before the flow-store commit, and make the flow-store commit, which local mode skips as step 10 says. A milestone whose plan store holds a `[[gate_accept]]` row of kind `accept` for its last gate round, read as the visual acceptance is read (`tomlctl items list .claude/flows/<slug>/plan.toml --array gate_accept --where milestone=<id> --where kind=accept --select round --lines`, against the highest round its `[[gate_round]]` rows hold), is never gated again: it goes on as a gate that passed, to the visual pass or the commit. Otherwise a milestone holding no apply row runs the gate again from [gate.md](gate.md), step 7, and one holding an apply row goes back through [drain.md](drain.md), step 6, "When every row is done", first: the **Reproduce check** when a row fixes a finding, then the **Settle drain** when a row settles one, then the gate. Running the settle drain again is safe: it skips a finding an earlier pass recorded. On a milestone with `ui_states`, a gate that passes here runs the visual pass again before the commit, by [visual.md](visual.md), its round counted from the `visual <id> round ` reasons already minted; when the user accepted that round, its step 2 finds the `[[visual_accept]]` row, captures nothing and goes straight to the commit.

## Parked rows at the next invocation

The skill's Re-entry runs this before run-milestone step 3, for each milestone the schedule reports `parked` before the invocation's first pick, as well as for the milestone about to run, and for each parked row of it. Between milestones of one invocation, [run-milestone.md](run-milestone.md), section 2, "Parked milestones", says when a row is held instead:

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

An answer that changes more than a constraint, such as the task's outcome or its files, moves those fields in the same row. A task the user drops goes with `tomlctl tasks remove <n> --slug <slug> --force --reason '<the answer>'`, which re-points its dependents at its own needs; any edit it left in its files is the user's to keep or discard, and the next pre-flight names those files until someone does. A row left parked stays parked; the milestone runs its disjoint work and cannot gate.
