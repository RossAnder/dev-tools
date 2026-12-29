# Plan review on a flow: after the first run

Sections 10 to 13 of [plan-flow.md](plan-flow.md), each read only when the stub that keeps its heading there says its trigger fired: the re-check once section 9 has closed the first run, or from approval; the finish once the last run of the review has closed; an approved flow when `plan stage` reads `approved`, `running` or `done`; and re-entry when `plan stage` lists a `review` row under `open_runs`. Section 14, the small review of one later milestone, is read when that milestone's elaboration sends you there. A section number below that this file does not hold, 1 to 9, is plan-flow.md's, and so are `<slug>`, `<run>`, `<run-dir>`, `<scratch>` and the role rules.

## 10. Re-check

A plan review gets one re-check in total, and never more: the re-check's own findings are never re-checked, and whatever is left changed after it is waived at approval with the approve option's label as the reason, by the `plan-engine` skill's `references/approve.md`. Run that one re-check here when section 7 recorded at least one `applied` or `already` row, or recorded a row as addressed. Read the targets it covers from the store:

```bash
tomlctl review recheck-targets --run <run> --slug <slug>
```

It prints `{run, targets}`: the distinct `applied.target` of every finding `review apply` wrote in `<run>` and every `addressed` entry, sorted. With `targets` empty, skip to section 11.

**From approval.** `/plan`'s Approve step opens the re-check instead, by its `references/approve.md`, only when this section ran none: when `plan stage` prints a non-empty `review_delta` and no finished plan-family run since the review's first run carries `rechecks`. The delta is the plan records changed since the latest finished review run that covered them other than by a verified `review apply`, such as hand fixes, revised questions and rows added or moved. When a re-check already ran, approval opens none and offers the waiver. There is no first run: `<run>` is the newest finished run that reviewed or re-checked the plan, the last row of:

```bash
tomlctl review run list --slug <slug> --finished --where family=plan --where-missing recheck_milestone --lines
```

The listing leaves out every small review of one milestone (section 14), a row whose `recheck_milestone` is not null, though its `rechecks` is null too. Such a run is neither the plan's review nor its one re-check, and `run start` refuses a `rechecks` naming it. With no row left, the plan was never reviewed and there is nothing to re-check. Judge whether the re-check is spent from this same listing.

Its targets are the `review_delta` array `plan stage` printed, copied as it stands, in place of `review recheck-targets`; and its run start adds `--set recheck_scope=delta`, so the new run's `plan_digest` covers the delta and a clean finish empties it. Every other step below is unchanged.

**Run start.** A fresh run at `quick`, recording the run it re-checks; `--propose` scales to the run's recorded depth. `rechecks=<run>` names the run whose targets, or whose `plan_digest` the delta was measured against, this run re-checks:

```bash
tomlctl review run start --slug <slug> --command review-plan --family plan --depth quick --base HEAD --set-json 'scope=@<scratch>/review-scope.json' --set rechecks=<run> --set-json models=@<scratch>/review-models.json --set substrate=<workflow|agent-waves>
```

A re-check opened from approval adds `--set recheck_scope=delta` to that command. `substrate` follows the engine's rule, as at section 2.

Bind its `<recheck-run>` and `<recheck-dir>`.

**The pack.** A re-check runs no survey, so its directory holds no `pack.md` for the finders, and the launch below requires both copies to be in place first. The wrapper cannot carry them over: it has no shell, and passing the first run's pack path would move the pipeline's run directory, which it takes from that path's parent, into the first run. Copy them without reading them:

```bash
cp <run-dir>/pack.md <recheck-dir>/pack.md
cp <run-dir>/profile.md <recheck-dir>/profile.md
```

Its fences describe the plan before the edits, which the re-check's finders read against the records as they now stand.

**Launch.** Fresh, never a `resumeFromRunId` relaunch: the first launch's journal would replay agents over edited records.

```text
Workflow({
  name: "plan-review",
  args: {
    slug: "<slug>",
    run: "<recheck-run>",
    mode: "recheck",
    depth: "quick",
    run_dir: "<recheck-dir>",
    ledger_line: "ledger: .claude/flows/<slug>/review.toml",
    signals: {},
    targets: ["task:<ref>.spec.accept[1]", "brief#Background"],
    schemas: { cell_return: <cell-return schema>, verdict_return: <verdict-return schema> }
  }
})
```

`targets` is the `targets` array `review recheck-targets` printed, or, for a re-check opened from approval, the `review_delta` array `plan stage` printed, copied as it stands; never assemble it from the triage by hand. A recheck takes depth `quick` and a non-empty `targets`; the wrapper refuses anything else and launches nothing. `/plan`'s step row stays the one section 4 opened, or, for a re-check opened from approval, the new `review` row approve.md opened for it.

**On the return.** Read it by section 5, with the same fallback table, then mop up by section 6 against `<recheck-run>`. The re-check runs no follow-up wave except the one `review-finder` probe cell that collects its sweepers' escalations, as `compose.md` allows at `quick`.

**Its findings are never applied automatically**, whatever their tier:

- a user-tier finding is asked before approval, as in section 7, and an accepted one applied with `--user-accepted`. Re-probe by section 8 when it edits a `spec.accept` entry. A question-tier finding is asked and resolved as in section 7;
- every other open finding is left `open`. The gate lists each open re-check finding under `risks`, as a leftover the user approves past or acts on. A hand fix the user makes for one opens no second re-check: it shows in the approval's `review_delta`, which the user waives.

Then close `<recheck-run>` by section 9.

## 11. Finish

`/plan` closes its step row:

```bash
tomlctl plan run finish --slug <slug> --step review --outcome <outcome>
```

| The review | `--outcome` |
|---|---|
| Both runs finished clean, with no fallback | `ok` |
| A fallback fired, or a run finished `--incomplete` | `errors` |
| The user stopped the review | `stopped` |

Then `/plan` goes on to its gate, which shows `review_edits` and `risks`, and approves with `--review ran`; after a re-check opened from approval, it starts its Approve step again from step 1, which reads `review_delta` afresh. The one re-check is then spent, so a delta still left goes to the gate, where the user approves with **Approve, waive the delta**, whose label is the waiver reason; no further re-check opens. `plan approve` refuses while a plan-family run is unfinished, a user-tier or question-tier finding is open, or an edited `spec.accept` entry has no probe; `plan stage` applies the same rule, so `next` names what is left.

**Close summary.** Print it by the `dialogue` skill's Reports section, each finding said by what it would change, with its id as a trailing reference, and no tier, field or verb name in the prose. Open with what the review means for the plan: whether it stands, and what changed in it that matters. It must hold:

- each question still unanswered, said as pending; each edit the apply refused, with its reason; each changed test entry left without a probe, which blocks approval; and each open finding the re-check left, for the gate;
- each unhandled escalation, from the index's `escalations` and from the lead's `<run-dir>/payloads/escalations-w*.md` by cell and text, each offered as a backlog capture. Capture only the ones the user accepts, through `backlog-capture`'s check-then-add gate; the rest are dropped with the run;
- each edit that lost a race with an earlier edit and was left for the next review;
- the coverage map, when the lead wrote it at `deep` without asking: say it was not confirmed. A fallback, when one fired, said as the review having finished on the engine's own stages from stage `<n>`;
- what comes next: under `/plan`, its Approve step; under `/review-plan`, what the plan's stage now names.

Draw on the rest where it says something: the edits made without asking and those the user accepted, the findings fixed by hand, the re-check's yield, the backlog ids, each run's report path, and the outcome read for this plan, `tomlctl review stats --slug <slug> --plan-outcomes`.

## 12. An approved flow

When `plan.toml` holds an `[[approval]]` (stage `approved`, `running` or `done`), intent is frozen. Every edit is the user's, whatever its tier, and `review apply` refuses any call without `--user-accepted`. The one exception is a small review of a milestone still deferred, whose own rows the planner edits by section 14.

- Section 7's mechanical and cited rows are asked like user-tier rows, in the same `AskUserQuestion` batches. The question names the tier, so the user sees which edits the tool would have made alone. Accepted ids are applied with `--user-accepted`; vetoed ones are dismissed. `review stats --plan-outcomes` counts every dismissed tiered row other than `advisory` as a veto once its run started after the first approval; before it, only a dismissed user-tier row is one.
- Task rows, specs and milestones are written through the audited path on an approved plan, so each edit also leaves a `[[changes]]` row.
- An applied edit to `brief.md` changes the brief the approval recorded. `plan stage` then reports `plan/brief-changed`, and its `next` names `plan approve --amend --review ran`. Tell the user the amend is theirs to run.
- The brief and design edits `review apply` wrote are committed before the turn ends: with the amend's commit, or on their own when no amend follows, so the next `/implement` pre-flight does not find them out of lane.
- An edit to a `spec.accept` entry is re-probed by section 8 as before.

`/plan` reaches this section only through an amend: a re-check its Approve step opens under `plan approve --amend`, by its `references/approve.md`, triages by these rules. `/review-plan` reaches it on any flow it reviews after approval.

## 13. Re-entry

A `review` row that `plan stage` lists under `open_runs` is settled by the store, not by relaunching the wrapper:

- **Live in this session.** Its notification has not arrived. Wait for it.
- **From a dead session.** Read the flow's plan-family review runs:

  ```bash
  tomlctl review run list --slug <slug> --open --where family=plan --where-missing recheck_milestone --lines
  ```

  An open run with a `recheck_milestone`, which this listing leaves out, belongs to that milestone's elaboration: leave it alone, unless the milestone was dropped, merged or is no longer risky, when section 14's "When the milestone no longer needs it" closes it. Take the newest run it lists, the last row, bind it as `<run>` and `.review-runs/<slug>/<run>/` at the repo root as `<run-dir>`, and resume it at the first incomplete stage by section 5's table. A run already at triage resumes at section 7. Then continue, and close the step row by section 11.

Abandon the row only when the user drops the review: `tomlctl plan run abandon --slug <slug> --step review --reason '<why>'`. An abandoned review run does not settle the review stage, so the plan then needs a fresh review or `plan run skip --step review` with a reason.

## 14. A small review of one milestone

The elaboration of a later milestone `<id>` opens this for a risky one, between its cold read and its probes, by the `plan-engine` skill's `references/elaborate.md`, "The small review". It works whether or not the plan was ever reviewed, and it is never the review of the plan nor its one re-check.

**Setup.** Do step 1 of section 1, then sections 2 and 3, with a run start at `quick` that names the milestone and carries neither `rechecks` nor `recheck_scope`:

```bash
tomlctl review run start --slug <slug> --command review-plan --family plan --depth quick --base HEAD --set-json 'scope=@<scratch>/review-scope.json' --set recheck_milestone=<id> --set-json models=@<scratch>/review-models.json --set substrate=<workflow|agent-waves>
tomlctl review recheck-targets --slug <slug> --milestone <id>
```

**Launch** by section 4, with `mode: "milestone"`, `depth: "quick"` and `targets`, the `targets` array the second command printed, copied as it stands. Copy no pack: this mode runs its own survey. Record nothing with `plan run start`, since the open `elaborate:<id>` run stands for this one and a `review` row would hold up a run in another session. End the turn, and change no record of the plan until the run has returned.

**On the return**, go by section 5, then mop up by section 6. A fallback that composes on the engine keeps to the targets, by step 5 of the `compose` phase in the `plan-review-lead` agent's file.

**Triage** in place of section 7 and of section 12's first rule, for as long as the milestone is deferred. Read every open finding as section 7 does, and each against the code and the rows as they now stand:

- **An outcome, a decision, the brief or a handover.** The user's, whatever the tier: ask it as section 7's user or question tier says, and apply an accepted edit with `--user-accepted`. The elaboration's own amend (`references/elaborate.md`, section 6) stamps an accepted brief edit, in place of section 12's rule that the amend is the user's to run.
- **Anything else in this milestone's own rows.** Yours. Make the edit the finding calls for with `tasks update --ndjson`, each record with its `reason`, as the `plan-engine` skill's `references/cold-read.md` does under "Apply the results". Then record the finding, with `--targets <targets>` when the edit changed other records than its own `target`:

  ```bash
  tomlctl review triage <ids> --slug <slug> --addressed-file <run-dir>/payloads/addressed.md --expect-status open
  ```

- **An edit to any other record**, such as a contract or another milestone's row, stays the user's by section 12.
- **One you do not follow** is dismissed with the reason, staged first. A finding on something the user owns is never yours to dismiss.

  ```bash
  tomlctl review triage <ids> --slug <slug> --dismiss-file <run-dir>/payloads/dismissed.md --expect-status open
  ```

Keep a list of the edits made, for the elaboration's close. No second review follows them, and section 8 does not run: the elaboration probes the edited entries next.

**Close** the run by section 9, before the milestone is flipped, and go back to the elaboration. Sections 10 and 11 do not follow.

**When the milestone no longer needs it.** An unfinished small review whose milestone was dropped, merged or is no longer risky is closed, not resumed. Resolve any findings the first command lists, then finish the run, with that reason staged for both:

```bash
tomlctl review list --slug <slug> --run <run> --status open --select id --lines
tomlctl review triage <ids> --slug <slug> --resolve-file <run-dir>/payloads/not-needed.md --expect-status open
tomlctl review run finish <run> --slug <slug> --incomplete-file <run-dir>/payloads/not-needed.md
```
