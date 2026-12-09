# Review and Approve

The last two steps. Review runs plan review or records why it was skipped, which `plan stage` needs before it reads `ready`. Approve shows the gate, takes the user's answer, commits the plan, stamps the approval, commits what the stamp wrote and reports.

Stage prose for a `--set-file` flag with the Write tool in the session's scratchpad directory, never under `.claude/`, where a Write is a protected-path write, and never under `docs/flows/<slug>/`, which is committed.

## Review

Settle review when `plan stage` reads `review`, the stage that applies exactly while review is unsettled. At `ready` it is already settled, and a second skip would show twice under `risks`.

### Skip

Review runs unless a row of this table applies. `--review` rules out the second row:

| When | Reason | `plan approve --review` |
|---|---|---|
| `--no-review` was given | `the user passed --no-review` | `skipped-flag` |
| You judge the plan low risk | your judgement in one line, naming what makes the plan low risk: few tasks, no one-way door, every `accept` entry probed `healthy`, nothing touching auth, data or a shared contract | `skipped-low-risk` |

Low risk is a judgement on this plan's evidence, not a threshold; when in doubt, run the review. Record the skip:

```bash
tomlctl plan run skip --slug <slug> --step review --reason '<reason from the Skip table>'
```

Keep the reason and the row's `--review` value: Approve passes both to `plan approve`, and the gate shows the reason under `risks` as `kind = "skip-reason"`.

### Run

Invoke the `review-v2-engine` skill and follow its `references/plan-flow.md`, sections 1 to 11, as `/plan-v2`: the review depth is this command's `--depth`, and there are no steering flags. Launch the `plan-v2-review` Workflow first, by its section 4, then record the step in the same turn with the run id the launch printed:

```bash
tomlctl plan run start --slug <slug> --step review --workflow plan-v2-review --run-id <runId> --session "$CLAUDE_CODE_SESSION_ID"
```

End the turn and resume on the task notification. Unlike Investigate and the cold read, a failed launch does not stop the step: fall back to the review engine's stages by `plan-flow.md` section 5. When the launch never reached `async_launched`, record the step with `plan run start --slug <slug> --step review --session "$CLAUDE_CODE_SESSION_ID"`, passing no `--workflow` or `--run-id`, before falling back, so `plan-flow.md` section 11 has a row to close.

The review ends with `plan run finish --step review`, by section 11. An open `review` row on re-entry is resumed from the store by section 13, never relaunched.

### Review delta

Plan records can change after a review run digested them. `plan stage` prints those records as `review_delta`, the records changed since the latest finished review run that covered them. A record a verified `review apply` wrote is not among them: the apply counts it as reviewed by the run that applied it. What stays in the delta is every other change: hand fixes, a question revised through the `plan` verbs, rows added or moved, and your own edits up to the gate.

A plan review gets one re-check in total. When the review's triage changed records, `plan-flow.md` section 10 ran it, and that is the one. Find out whether it is spent:

```bash
tomlctl review run list --slug <slug> --finished --where family=plan --lines
```

It is spent when a row after the newest row whose `rechecks` is `null` names a run in `rechecks`: a re-check has already run over this review's first run.

Approve step 1 reads the delta. When it is non-empty, the review ran and the re-check is unspent, re-check exactly those records before the gate:

1. Record a new step row, by the Run section's launch rule: `tomlctl plan run start --slug <slug> --step review --workflow plan-v2-review --run-id <runId> --session "$CLAUDE_CODE_SESSION_ID"` once the launch reports `async_launched`, or without `--workflow` and `--run-id` before a fallback.
2. Run the re-check by `plan-flow.md` section 10, **From approval**: `rechecks=` names the newest finished plan-family run, the one the delta was measured against; the run start adds `--set recheck_scope=delta`; copy that run's `pack.md` and `profile.md`; and the launch's `targets` is the `review_delta` array `plan stage` printed, never one assembled by hand.
3. Triage its findings and close it by sections 10 and 9, then finish the row by section 11.
4. Start Approve again from step 1. The re-check is now spent.

When the re-check is spent and the delta is still non-empty, open no other re-check. Go to the gate with the delta: `plan gate` shows it under `risks` as the `review-delta` row, and the gate question offers **Approve, waive the delta**, whose label is the waiver reason, and a leave-it option, by step 3. A waiver is never yours to give: only the user's pick gives it.

A review that was skipped digests nothing, so its `review_delta` is empty. Under `plan approve --amend` the delta never refuses: show it at the gate, and offer the re-check while it is unspent, which then runs by `plan-flow.md` section 12.

## Approve

### 1. Confirm the stage

```bash
tomlctl plan stage --slug <slug>
```

Go on only when `stage` reads `ready`. Otherwise follow its `next` and come back; a blocker here is cheaper than a refusal after the plan is committed. An open run reads as a `relaunch step <s> or plan run abandon --step <s> --reason <why>` hint at any stage, and is settled by the open-run rule in `SKILL.md`.

Then read `review_delta` from the same output. A non-empty one is never a blocker `stage` names, but on a first approval `plan approve --review ran` refuses it without a waiver: re-check it by the Review delta section above before the gate while the one re-check is unspent; once it is spent, take the delta to the gate, where the user may waive it.

### 2. Scan for secrets

Notes, the brief and the design files are committed to a public repo. Before the gate, scan the plan's half of the flow:

```bash
grep -rnE 'BEGIN [A-Z ]*PRIVATE KEY|ghp_[A-Za-z0-9]{20}|github_pat_|sk-ant-|AKIA[0-9A-Z]{16}|C:[\\/]Users[\\/]' docs/flows/<slug>/
```

`grep` exits 1 and prints nothing when the scan is clean. Keep every hit for the gate. Do not redact on your own: the user decides at the gate whether a hit is a secret, a home path worth removing, or harmless.

### 3. Show the gate

```bash
tomlctl plan gate --slug <slug>
```

Show one screen in the report shape of the `v2-dialogue` skill, mapping the gate's arrays onto it. Say each item in the user's terms: a decision by what it settles, a finding by what it would change, a record by what it is, with ids only as trailing references in parentheses and no array, field or tier name in the prose.

1. **Opener.** One line saying the plan is ready for approval, then what the user must do: "Nothing." when **Needs you** below is empty, or a numbered list of its items.
2. **Built.** The plan: its milestones, the task count, and each milestone's gate commands from `stops`, with the size of its gate list from `gate_lists`: how many commands the gate runs and how many accept checks a suite's results prove instead.
3. **Needs you.** In this order, because it puts what needs thought first:
   - each one-way door from `one_way_doors`, with how it was settled and what would reopen it (`revisit_if`);
   - from `risks`: each skip reason; each review finding left open, a critical or major defect or an open re-check finding, by its severity, the record it targets and what it says, for the user to approve past or act on; and the records changed since the last review that covered them, from the `review-delta` row, which approving waives;
   - each secret-scan hit, as `file:line` with the matched text, for the user to call a secret, a home path worth removing, or harmless;
   - each undone handover from `handovers`, the step the user takes once the work lands, with when and how they will know it is done.
4. **Decided for you.** Each assumed decision from `assumptions`, in the order given, which ranks them by how much they bind, grouped by kind of call (structure, look, UX, cost, vocabulary, architecture, compromise): what was assumed, why, what it binds and what follows if it is wrong. Then each edit the review made without asking, from `review_edits`, in the order given: decisions first, then user, cited and mechanical.
5. **Next.** The approval question below.
6. **For the record.** The task mix by size and executor from `task_mix`, each deferred milestone with its reason, `secret scan: clean` when the scan found nothing, and the totals: tasks, milestones, assumptions and one-way doors.

A part with nothing in it is left out, except that an empty source the user expects to see, such as no one-way doors or no open findings, is one line under **For the record**, so the user can tell an empty section from a missing one.

Then show what approving does to the v1 carriers. Print this block verbatim as a quoted block, with only `<slug>` filled in, never paraphrased or shortened, once in this invocation:

> Bare v1 carriers will now pick this flow, `/review` and `/optimise` included, and none can run it: `tasks import-plan --slug` refuses it, `/implement` has no named halt for that, and `/review-plan` falls back to plan mode and can overwrite `brief.md`. Review it with `/review-plan-v2`, whose flow mode edits the plan's records. `/implement-v2` is the command that runs it. Pass `--flow` to v1 carriers, or clear it with `tomlctl flow active remove --slug <slug>`.

Ask with `AskUserQuestion`, by the `v2-dialogue` skill's question rules, ending the question with "or pick Other and tell me what to change". The options depend on the gate:

| The gate | Options, in order |
|---|---|
| Review ran, no `review-delta` row | **Approve (Recommended)**, **Not yet** |
| Review skipped, a `skip-reason` row | **Approve (Recommended)**, **Review now**, **Not yet** |
| A `review-delta` row, the one re-check spent | **Approve, waive the delta (Recommended)**, **Not yet** |
| A `review-delta` row under `--amend`, the re-check unspent | **Re-check the delta (Recommended)**, **Approve, waive the delta**, **Not yet** |

- **Approve** goes on to step 4.
- **Approve, waive the delta** goes on to step 4, and step 5 passes the waiver reason: the label `Approve, waive the delta`, or the user's note on the pick when they wrote one.
- **Review now** runs the Review step's Run section, then this step starts again from step 1, approving with `--review ran`; the skip row stays in `plan.toml` and still shows under `risks`.
- **Re-check the delta** runs the Review delta section, then this step starts again from step 1.
- **Not yet** approves nothing and ends the step: say the plan is ready and waiting for approval.
- **Other**, a secret-scan hit to remove included, routes back into the plan: the step that owns the change (Surface, Design, Write or Prove) makes it, Prove re-runs as far as the change unprobes, and this step starts again from step 1.

### 4. Commit the plan

`plan approve` refuses while `git status` reports anything for `tasks.toml`, `plan.toml`, `brief.md` or `design/`, because the stamp names `HEAD` and that commit must hold the plan. Commit first, unless this clone keeps its flow stores local. Read the mode through the verb, never from a settings file:

```bash
tomlctl flow tracking --get mode
```

When it prints `local`, this clone keeps its flow and tomlctl stores as ignored files, by the user's choice at Open: commit nothing in this step and go to step 5. `plan approve` does not count an ignored plan file there, and its stamp names the code base the plan was approved against. A plan file `git status` still lists as modified or untracked is a path the local exclude block does not cover; show it to the user and stop rather than commit it. Ask no tracking question here: it belongs to plan Open, which sets the mode.

Otherwise, `tracked` or `unset`, commit the plan. Before staging, check the shared files the second commit will carry. `.claude/active-flow.toml` is always one. `.claude/backlog.toml` is one only when some task has `closes`; this prints nothing when none does:

```bash
tomlctl tasks list --slug <slug> --where-has closes --select id --lines
```

Then check each file that applies:

```bash
git status --short -- .claude/active-flow.toml [.claude/backlog.toml]
```

A checked file already modified holds edits this plan did not make, and the second commit would sweep them in. Name them to the user and offer two options before committing anything: the user commits or stashes those edits themselves and this step runs again, or stop. Never stage edits this engine did not make into either commit, and never offer to include them.

List what the first commit holds:

```bash
git status --porcelain --untracked-files=all -- docs/flows/<slug>/ .claude/flows/<slug>/
```

When the mode read `tracked`, Open's ignored-path check already ran, so nothing in the list should be ignored; a `git add` that still refuses a path as ignored means an ignore rule changed since, so show the refusal to the user and stop. When it read `unset`, check that no path you are about to stage is ignored:

```bash
git check-ignore <every path from the list>
```

Notes are tracked by default, so the commit holds every path under `docs/flows/<slug>/` that `git status` lists, `notes/` included, and every path under `.claude/flows/<slug>/`, except any path `git check-ignore` printed. Stage each by name, never `git add -A` or `git add .`, and never `git add -f`. Invoke the `commit-conventions` skill for the message and commit.

### 5. Stamp the approval

When the review ran:

```bash
tomlctl plan approve --slug <slug> --review ran
```

When it was skipped, pass the Skip table row's `--review` value and its reason verbatim:

```bash
tomlctl plan approve --slug <slug> --review skipped-low-risk --reason '<reason from the Skip table>'
```

A review run after a skip, through "review now", approves with `--review ran`.

When the user picked **Approve, waive the delta** at the gate, pass the waiver reason that pick gave: the label `Approve, waive the delta`, or the note the user wrote on the pick, which overrides the label. Never write a reason of your own. Pass it single-quoted like a skip reason, writing each `'` inside a note as `'\''`:

```bash
tomlctl plan approve --slug <slug> --review ran --waive-review-delta 'Approve, waive the delta'
```

The reason is stored as the approval's `delta_waiver`. A blank one is refused.

Each precondition is a `kind=validation` refusal, and nothing is written until all pass:

| Refusal | What clears it |
|---|---|
| A run is open; the message names the open steps | The open-run rule in `SKILL.md`: relaunch the oldest open step, or `plan run abandon --step <s> --reason <why>`, then step 1 again |
| A surfaced decision is still `agent-assumed` | Ask it through `AskUserQuestion` and record the answer with `plan decide`. A surfaced decision is never answered on the user's behalf |
| A decision is `agent-assumed` with door one-way and was never surfaced (a silent one-way door); `plan stage` reports it as a blocker | Ask it through `AskUserQuestion` and record the answer with `plan decide`, setting `surfaced = true`. A one-way door is never left assumed without the user seeing it |
| `plan check` reports an error | The verb `plan stage` names for that class, then Prove from the change on. Step 1 should have caught this; a refusal here means something changed after it |
| `` `--review ran` refused: `` with no finished plan-family run, or an unfinished one | Close the run by the review engine's `plan-flow.md` section 9, or resume an interrupted one by its section 13 |
| `` `--review ran` refused: `` with an open user-tier or question-tier finding | Ask it by `plan-flow.md` section 7: a user-tier row is accepted and applied with `--user-accepted`, or vetoed and dismissed; a question-tier row is revised through the `plan` verbs or kept, then resolved with `review triage --resolve` |
| `` `--review ran` refused: plan records changed since the last finished review run `` on a first approval, naming the records and `--waive-review-delta <why>` | While the one re-check is unspent, re-check them by the Review delta section, then step 1 again; once it is spent, show the gate and approve with `--waive-review-delta` only when the user picks **Approve, waive the delta**, passing the reason that pick gave |
| `` `--review ran` refused: `` with an applied `spec.accept` edit whose entry has no probe | Re-probe by `plan-flow.md` section 8; an entry the emit skips needs its `check` fixed through Prove first |
| The flow's `status` is neither `draft` nor `in-progress` | An approved plan is refused without `--amend`, which is for a user-agreed change to intent (below). Any other status is not this engine's to change; stop and name it |
| `git status` reports `tasks.toml`, `plan.toml`, `brief.md` or a `design/` file, ignored and untracked files included, an ignored one not counting in a `local` clone | Commit it as in step 4. An ignored design file cannot be staged without `-f`: ask the user whether it belongs in the plan, and move it out of `design/` when it does not |

A flow with no `plan.toml` is `kind=not_found`, naming `tomlctl plan open --slug <slug>`: check the slug's spelling with `flow list`.

On success it prints `{"ok":true,"commit":"<sha>","transition":{"from":"draft","to":"in-progress"},"promoted":[...],"skipped_stale":[...]}`. Keep `promoted` and `skipped_stale` for step 8's report; a stale id is a backlog item that moved on before the plan closed it.

**Amend.** When a plan already approved has a changed brief, `plan stage` names `plan approve --amend --review <outcome>`. Amend only after the user agreed to the change to intent, by the same gate and commit as above, with `--amend` added and the same `--review` and `--reason`. It leaves `status`, the binding and the registry alone and reports no status transition, so step 6 records nothing.

### 6. Record the transition

`plan approve` reports the transition and writes no execution-record entry. When `transition.from` differs from `transition.to`, stage a one-line summary, such as `plan approved at <commit>`, with the Write tool and record it:

```bash
tomlctl flow record --slug <slug> --type status-transition --set agent=plan-v2 --set from_status=draft --set to_status=in-progress --set-file summary=<staged-summary>
```

Take `from_status` and `to_status` from `transition`, not from this example. When they are equal, record nothing. Then regenerate the rendered log, which is derived from the record:

```bash
tomlctl flow render-progress-log --slug <slug>
```

### 7. Commit what the stamp wrote

When step 4 read the mode `local`, skip this step: the stamp's writes are to ignored stores and stay in this clone uncommitted.

Otherwise, the stamp's writes land after the commit it names, so they need a second commit: the approval row in `plan.toml`, `audit = true` in `tasks.toml`, `context.toml`'s new status, binding and `updated`, the registry entry, any promoted backlog items, and the record from step 6. Stage, by name:

- every path `git status --porcelain --untracked-files=all -- .claude/flows/<slug>/` lists;
- `.claude/active-flow.toml` and `.claude/active-flow.toml.sha256`;
- `.claude/backlog.toml` and `.claude/backlog.toml.sha256`, when step 4 found a task with `closes`.

Invoke the `commit-conventions` skill for the message and commit.

### 8. Report

End with a close in the report shape of the `v2-dialogue` skill. The opener says the plan is approved, then what the user must do: "Nothing." or a numbered list, such as running `/implement-v2 <slug>`, or committing an ignore-file edit Open named. **Built** names the approved commit and the second commit, or in a `local` clone the commit the stamp names, with a line that the plan's records stayed local and no flow file was committed; **Next** names `/implement-v2 <slug>` and the stage `plan stage` now reports; **For the record** lists any promoted backlog items and any that went stale before the plan closed them, ids as trailing references.

Print the v1-carrier warning from step 3 only when this invocation did not print it, which happens when a session resumed past the gate: then verbatim as a quoted block with the slug filled in, never paraphrased or shortened.
