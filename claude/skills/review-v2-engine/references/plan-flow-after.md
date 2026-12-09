# Plan review on a v2 flow: after the first run

Sections 10 to 13 of [plan-flow.md](plan-flow.md), each read only when the stub that keeps its heading there says its trigger fired: the re-check once section 9 has closed the first run, or from approval; the finish once the last run of the review has closed; an approved flow when `plan stage` reads `approved`, `running` or `done`; and re-entry when `plan stage` lists a `review` row under `open_runs`. A section number below that this file does not hold, 1 to 9, is plan-flow.md's, and so are `<slug>`, `<run>`, `<run-dir>`, `<scratch>` and the role rules.

## 10. Re-check

A plan review gets one re-check in total, and never more: the re-check's own findings are never re-checked, and whatever is left changed after it is waived at approval with the approve option's label as the reason, by the `plan-v2-engine` skill's `references/approve.md`. Run that one re-check here when section 7 recorded at least one `applied` or `already` row, or recorded a row as addressed. Read the targets it covers from the store:

```bash
tomlctl review recheck-targets --run <run> --slug <slug>
```

It prints `{run, targets}`: the distinct `applied.target` of every finding `review apply` wrote in `<run>` and every `addressed` entry, sorted. With `targets` empty, skip to section 11.

**From approval.** `/plan-v2`'s Approve step opens the re-check instead, by its `references/approve.md`, only when this section ran none: when `plan stage` prints a non-empty `review_delta` and no finished plan-family run since the review's first run carries `rechecks`. The delta is the plan records changed since the latest finished review run that covered them other than by a verified `review apply`, such as hand fixes, revised questions and rows added or moved. When a re-check already ran, approval opens none and offers the waiver. There is no first run: `<run>` is the newest finished plan-family run, the one the delta was measured against, the last row of:

```bash
tomlctl review run list --slug <slug> --finished --where family=plan --lines
```

Its targets are the `review_delta` array `plan stage` printed, copied as it stands, in place of `review recheck-targets`; and its run start adds `--set recheck_scope=delta`, so the new run's `plan_digest` covers the delta and a clean finish empties it. Every other step below is unchanged.

**Run start.** A fresh run at `quick`, recording the run it re-checks; `--propose` scales to the run's recorded depth. `rechecks=<run>` names the run whose targets, or whose `plan_digest` the delta was measured against, this run re-checks:

```bash
tomlctl review run start --slug <slug> --command review-plan-v2 --family plan --depth quick --base HEAD --set-json 'scope=@<scratch>/review-scope.json' --set rechecks=<run> --set-json models=@<scratch>/review-models.json --set substrate=<workflow|agent-waves>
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
  name: "plan-v2-review",
  args: {
    slug: "<slug>",
    run: "<recheck-run>",
    mode: "recheck",
    depth: "quick",
    run_dir: "<recheck-dir>",
    ledger_line: "ledger: .claude/flows/<slug>/review-v2.toml",
    signals: {},
    targets: ["task:<ref>.spec.accept[1]", "brief#Background"],
    schemas: { cell_return: <cell-return schema>, verdict_return: <verdict-return schema> }
  }
})
```

`targets` is the `targets` array `review recheck-targets` printed, or, for a re-check opened from approval, the `review_delta` array `plan stage` printed, copied as it stands; never assemble it from the triage by hand. A recheck takes depth `quick` and a non-empty `targets`; the wrapper refuses anything else and launches nothing. `/plan-v2`'s step row stays the one section 4 opened, or, for a re-check opened from approval, the new `review` row approve.md opened for it.

**On the return.** Read it by section 5, with the same fallback table, then mop up by section 6 against `<recheck-run>`. The re-check runs no follow-up wave except the one `review-finder` probe cell that collects its sweepers' escalations, as `compose.md` allows at `quick`.

**Its findings are never applied automatically**, whatever their tier:

- a user-tier finding is asked before approval, as in section 7, and an accepted one applied with `--user-accepted`. Re-probe by section 8 when it edits a `spec.accept` entry. A question-tier finding is asked and resolved as in section 7;
- every other open finding is left `open`. The gate lists each open re-check finding under `risks`, as a leftover the user approves past or acts on. A hand fix the user makes for one opens no second re-check: it shows in the approval's `review_delta`, which the user waives.

Then close `<recheck-run>` by section 9.

## 11. Finish

`/plan-v2` closes its step row:

```bash
tomlctl plan run finish --slug <slug> --step review --outcome <outcome>
```

| The review | `--outcome` |
|---|---|
| Both runs finished clean, with no fallback | `ok` |
| A fallback fired, or a run finished `--incomplete` | `errors` |
| The user stopped the review | `stopped` |

Then `/plan-v2` goes on to its gate, which shows `review_edits` and `risks`, and approves with `--review ran`; after a re-check opened from approval, it starts its Approve step again from step 1, which reads `review_delta` afresh. The one re-check is then spent, so a delta still left goes to the gate, where the user approves with **Approve, waive the delta**, whose label is the waiver reason; no further re-check opens. `plan approve` refuses while a plan-family run is unfinished, a user-tier or question-tier finding is open, or an edited `spec.accept` entry has no probe; `plan stage` applies the same rule, so `next` names what is left.

**Close summary.** Print it in the report shape of the `v2-dialogue` skill, each finding said by what it would change, with its id as a trailing reference, and no tier, field or verb name in the prose:

1. **Opener.** One line saying the plan review finished, with or without a re-check, then what the user must do: "Nothing." or a numbered list of the **Needs you** items.
2. **Built.** The plan edits the review made: those applied without asking, those the user accepted, the advisory edits the user accepted, and the questions the user revised or kept; then the findings recorded as fixed by hand, revised questions among them.
3. **Needs you.** Each question still unanswered, said as pending; each edit the apply refused, with its reason; each changed test entry left without a probe, which blocks approval; each open finding the re-check left, for the gate; and each unhandled escalation, from the index's `escalations` and from the lead's `<run-dir>/payloads/escalations-w*.md` by cell and text, each offered as a backlog capture. Capture only the ones the user accepts, through `backlog-capture`'s check-then-add gate; the rest are dropped with the run.
4. **Decided for you.** The coverage map, when the lead wrote it at `deep` without asking: say it was not confirmed. A fallback, when one fired, said as the review having finished on the engine's own stages from stage `<n>`.
5. **Next.** Under `/plan-v2`, its Approve step; under `/review-plan-v2`, what the plan's stage now names.
6. **For the record.** Each run with its report path and counts line; the edits that lost a race with an earlier edit and were left for the next review; the re-check's yield; the backlog ids; and the outcome read for this plan, `tomlctl review stats --slug <slug> --plan-outcomes`.

## 12. An approved flow

When `plan.toml` holds an `[[approval]]` (stage `approved`, `running` or `done`), intent is frozen. Every edit is the user's, whatever its tier, and `review apply` refuses any call without `--user-accepted`.

- Section 7's mechanical and cited rows are asked like user-tier rows, in the same `AskUserQuestion` batches. The question names the tier, so the user sees which edits the tool would have made alone. Accepted ids are applied with `--user-accepted`; vetoed ones are dismissed. `review stats --plan-outcomes` counts every dismissed tiered row other than `advisory` as a veto once its run started after the first approval; before it, only a dismissed user-tier row is one.
- Task rows, specs and milestones are written through the audited path on an approved plan, so each edit also leaves a `[[changes]]` row.
- An applied edit to `brief.md` changes the brief the approval recorded. `plan stage` then reports `plan/brief-changed`, and its `next` names `plan approve --amend --review ran`. Tell the user the amend is theirs to run.
- The brief and design edits `review apply` wrote are committed before the turn ends: with the amend's commit, or on their own when no amend follows, so the next `/implement-v2` pre-flight does not find them out of lane.
- An edit to a `spec.accept` entry is re-probed by section 8 as before.

`/plan-v2` reaches this section only through an amend: a re-check its Approve step opens under `plan approve --amend`, by its `references/approve.md`, triages by these rules. `/review-plan-v2` reaches it on any flow it reviews after approval.

## 13. Re-entry

A `review` row that `plan stage` lists under `open_runs` is settled by the store, not by relaunching the wrapper:

- **Live in this session.** Its notification has not arrived. Wait for it.
- **From a dead session.** Read the flow's plan-family review runs:

  ```bash
  tomlctl review run list --slug <slug> --open --where family=plan --lines
  ```

  Take the newest run it lists, the last row, bind it as `<run>` and `.review-v2-runs/<slug>/<run>/` at the repo root as `<run-dir>`, and resume it at the first incomplete stage by section 5's table. A run already at triage resumes at section 7. Then continue, and close the step row by section 11.

Abandon the row only when the user drops the review: `tomlctl plan run abandon --slug <slug> --step review --reason '<why>'`. An abandoned review run does not settle the review stage, so the plan then needs a fresh review or `plan run skip --step review` with a reason.
