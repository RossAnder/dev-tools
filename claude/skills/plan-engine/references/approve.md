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

Invoke the `review-engine` skill and follow its `references/plan-flow.md`, sections 1 to 11, as `/plan`: the review depth is this command's `--depth`, and there are no steering flags. Launch the `plan-review` Workflow first, by its section 4, then record the step in the same turn with the run id the launch printed:

```bash
tomlctl plan run start --slug <slug> --step review --workflow plan-review --run-id <runId> --session "$CLAUDE_CODE_SESSION_ID"
```

End the turn and resume on the task notification. Unlike Investigate and the cold read, a failed launch does not stop the step: fall back to the review engine's stages by `plan-flow.md` section 5. When the launch never reached `async_launched`, record the step with `plan run start --slug <slug> --step review --session "$CLAUDE_CODE_SESSION_ID"`, passing no `--workflow` or `--run-id`, before falling back, so `plan-flow.md` section 11 has a row to close.

The review ends with `plan run finish --step review`, by section 11. An open `review` row on re-entry is resumed from the store by section 13, never relaunched.

### Review delta

Plan records can change after a review run digested them. `plan stage` prints those records as `review_delta`, the records changed since the latest finished review run that covered them. A record a verified `review apply` wrote is not among them: the apply counts it as reviewed by the run that applied it. What stays in the delta is every other change: hand fixes, a question revised through the `plan` verbs, rows added or moved, and your own edits up to the gate.

A plan review gets one re-check in total. When the review's triage changed records, `plan-flow.md` section 10 ran it, and that is the one. Find out whether it is spent:

```bash
tomlctl review run list --slug <slug> --finished --where family=plan --where-missing recheck_milestone --lines
```

The listing leaves out each row whose `recheck_milestone` is not null, a small review of one later milestone: it is neither the review of the plan nor its re-check. With no row left the plan was never reviewed, so there is no re-check to offer, and the gate reads as with a spent one. Otherwise the re-check is spent when a row after the newest row whose `rechecks` is `null` names a run in `rechecks`: a re-check has already run over this review's first run.

Approve step 1 reads the delta. When it is non-empty, the review ran and the re-check is unspent, re-check exactly those records before the gate:

1. Record a new step row, by the Run section's launch rule: `tomlctl plan run start --slug <slug> --step review --workflow plan-review --run-id <runId> --session "$CLAUDE_CODE_SESSION_ID"` once the launch reports `async_launched`, or without `--workflow` and `--run-id` before a fallback.
2. Run the re-check by `plan-flow.md` section 10, **From approval**: `rechecks=` names the last row of the listing above; the run start adds `--set recheck_scope=delta`; copy that run's `pack.md` and `profile.md`; and the launch's `targets` is the `review_delta` array `plan stage` printed, never one assembled by hand.
3. Triage its findings and close it by sections 10 and 9, then finish the row by section 11.
4. Start Approve again from step 1. The re-check is now spent.

When the re-check is spent and the delta is still non-empty, open no other re-check. Go to the gate with the delta: `plan gate` shows it under `risks` as the `review-delta` row, and the gate question offers **Approve, waive the delta**, whose label is the waiver reason, and a leave-it option, by step 3. A waiver is never yours to give: only the user's pick gives it.

A review that was skipped digests nothing, so `review_delta` is then empty, or holds only records a small review covered. Under `plan approve --amend` the delta never refuses: show it at the gate, and offer the re-check while it is unspent, which then runs by `plan-flow.md` section 12.

## Approve

### 1. Confirm the stage

```bash
tomlctl plan stage --slug <slug>
```

Go on only when `stage` reads `ready`. Otherwise follow its `next` and come back; a blocker here is cheaper than a refusal after the plan is committed. An open run reads as a `relaunch step <s> or plan run abandon --step <s> --reason <why>` hint at any stage, and is settled by the open-run rule in `SKILL.md`.

Then read `review_delta` from the same output. A non-empty one is never a blocker `stage` names, but on a first approval `plan approve --review ran` refuses it without a waiver: re-check it by the Review delta section above before the gate while the one re-check is unspent; once it is spent, take the delta to the gate, where the user may waive it.

### 2. Scan for secrets

Notes, the brief and the design files are committed to a public repo. Before the gate, scan everything step 4 commits: both halves of the flow, the files a design session wrote for this plan, and `.claude/gates.toml` when Design wrote confirmed entries to it. Leave out the design files with no design session, and `.claude/gates.toml` when Design wrote no entry:

```bash
grep -rnE 'BEGIN [A-Z ]*PRIVATE KEY|ghp_[A-Za-z0-9]{20}|github_pat_|sk-ant-|AKIA[0-9A-Z]{16}|C:[\\/]Users[\\/]|/home/[^/<[:space:]]+/|/Users/[^/<[:space:]]+/' docs/flows/<slug>/ .claude/flows/<slug>/ <each design file the first commit takes> [.claude/gates.toml]
```

`grep` exits 1 and prints nothing when the scan is clean. Keep every hit for the gate. Do not redact on your own: the user decides at the gate whether a hit is a secret, a home path worth removing, or harmless.

### 3. Show the gate

```bash
tomlctl plan gate --slug <slug>
```

Show one screen, written by the `dialogue` skill's Reports section. This one is read to make a decision, so it is fuller than a debrief, but it has no fixed headings either: lead with what the plan will deliver and what deserves thought before a yes, and fold the routine into a line. Say each item in the user's terms: a decision by what it settles, a finding by what it would change, a record by what it is, with ids only as trailing references in parentheses and no array, field or tier name in the prose.

These must be on the screen, what needs thought first:

- each one-way door from `one_way_doors`, with how it was settled and what would reopen it (`revisit_if`);
- from `risks`: each skip reason; each review finding left open, a critical or major defect or an open re-check finding, by its severity, the record it targets and what it says, for the user to approve past or act on; and the records changed since the last review that covered them, from the `review-delta` row, which approving waives;
- each secret-scan hit, as `file:line` with the matched text, for the user to call a secret, a home path worth removing, or harmless;
- the assumed decisions from `assumptions`, which are ranked by how much they bind: what was assumed, why, and what follows if it is wrong. Give the ones the user could reasonably call differently in full; group the rest by kind of call (structure, look, UX, cost, vocabulary, architecture, compromise), one line each, so every assumption is still visible;
- each edit the review made without asking, from `review_edits`: one that changed a decision or what the user asked for in full, the cited and mechanical ones together in a line;
- the milestones, what each delivers and what it serves: the criterion in its own words, or the kind of support work it is. Each deferred one also with why it waits and what it is expected to add. On a first approval that has any, say too that the user is given an account of all the work left, and asked where it should go, before the first of them is detailed;
- each undone handover from `handovers` that blocks a task, with when and how the user will know it is done. One that only follows the work is named in a line and comes back when it is due.

Draw on the rest only where it says something: the task count and mix from `task_mix`, and the gate commands from `stops` with the size of each list from `gate_lists`. Where the user would take silence for an omission, say plainly that there is none: no one-way doors, no open findings, a clean secret scan. One sentence can carry all three.

**The approval question.** Ask with `AskUserQuestion`, by the `dialogue` skill's question rules, ending the question with "or pick Other and tell me what to change". The options depend on the gate:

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
- **Other**, a secret-scan hit to remove included, routes back into the plan: the step that owns the change (Surface, Design, Write or Prove) makes it, Prove re-runs as far as the change unprobes, and this step starts again from step 1. A deferred milestone to move or drop is carried out by [rest-of-flow.md, part 4](rest-of-flow.md#4-carrying-it-out), and by no other part of that page: record no run of step `direction` at approval, since it would mark the direction as agreed and the user would never be given the account.

### 4. Commit the plan

`plan approve` refuses while `git status` reports anything for `tasks.toml`, `plan.toml`, `brief.md` or `design/`, because the stamp names `HEAD` and that commit must hold the plan. Commit first, unless this clone keeps its flow stores local. Read the mode through the verb, never from a settings file:

```bash
tomlctl flow tracking --get mode
```

When it prints `local`, this clone keeps its flow and tomlctl stores as ignored files, by the user's choice at Open: commit nothing in this step and go to step 5. `plan approve` does not count an ignored plan file there, and its stamp names the code base the plan was approved against. A plan file `git status` still lists as modified or untracked is a path the local exclude block does not cover; show it to the user and stop rather than commit it. The files a design session wrote for this plan, and `.claude/gates.toml` when Design wrote confirmed entries to it, are ordinary project files and not among those: leave them uncommitted, and name them in step 7's close as the user's to commit before `/implement`, which would stop on them. Ask no tracking question here: it belongs to plan Open, which sets the mode.

Otherwise, `tracked` or `unset`, commit the plan. Before staging, check the shared files the second commit will carry. `.claude/active-flow.toml` is always one. `.claude/backlog.toml` is one when planning wrote to it, such as an item closed on proof at Open or work moved to the backlog, or when some task has `closes`; this prints nothing when none does:

```bash
tomlctl tasks list --slug <slug> --where-has closes --select id --lines
```

Then check each file that applies:

```bash
git status --short -- .claude/active-flow.toml [.claude/backlog.toml]
```

A modified backlog store may hold only this planning's own writes: read `git diff -- .claude/backlog.toml`, and when every changed item is one this planning minted, settled or took, go on.

When the diff also moves `schema_version` from 1 to 2, this planning's first backlog write converted the store, and the conversion is its own write too. It renames keys and kinds on every row, and may add an old kind as a tag, as [`backlog add`](../../tomlctl/references/backlog.md#backlog-add) describes; those changes alone never stop this step. Judge only the items that changed in any other way, such as a new status or wording. In step 7's close, tell the user how many items were converted and where the backup is, as the `converted` key of the write that converted the store gave it.

The first commit also carries the files a design session wrote for this plan ([write-and-prove.md, section 1](write-and-prove.md#1-design)): `.claude/design.toml`, the design document it names, and whatever else the `design-language` skill handed back. They count only when they changed for this plan; with no design session, skip them. Check them the same way, and read their `git diff`, or the whole file when it is new. What the session wrote with the user is this plan's own:

```bash
git status --short -- .claude/design.toml <design document> <each other file handed back>
```

`.claude/gates.toml` goes in the first commit the same way when Design wrote confirmed entries to it ([write-and-prove.md, section 1](write-and-prove.md#1-design)); when it wrote none, skip it. Check it and read its `git diff`, or the whole file when it is new. The confirmed entries are this plan's own:

```bash
git status --short -- .claude/gates.toml
```

Any other modification, in the shared files or these, is an edit this plan did not make, and one of the two commits would sweep it in. Name those edits to the user and offer two options before committing anything: the user commits or stashes those edits themselves and this step runs again, or stop. Never stage edits this engine did not make into either commit, and never offer to include them.

List what the first commit holds, beside the design files and `.claude/gates.toml` where this plan changed them:

```bash
git status --porcelain --untracked-files=all -- docs/flows/<slug>/ .claude/flows/<slug>/
```

When the mode read `tracked`, Open's ignored-path check already ran, so nothing in the list should be ignored; a `git add` that still refuses a path as ignored means an ignore rule changed since, so show the refusal to the user and stop. When it read `unset`, check that no path you are about to stage is ignored:

```bash
git check-ignore <every path from the list, each design file, and .claude/gates.toml when the commit takes it>
```

Notes are tracked by default, so the commit holds every path under `docs/flows/<slug>/` that `git status` lists, `notes/` included, every path under `.claude/flows/<slug>/`, each of those design files, and `.claude/gates.toml` when Design wrote entries to it, except any path `git check-ignore` printed. Stage each by name, never `git add -A` or `git add .`, and never `git add -f`. State the line `ENGINE-AUTOCOMMIT: plan` in the context you hand the `commit-conventions` skill, never in the commit message, and invoke it for the message and commit.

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

On success it prints `{"ok":true,"commit":"<sha>","transition":{"from":"draft","to":"in-progress"},"promoted":[...],"skipped_stale":[...]}`. Keep `promoted` and `skipped_stale` for step 7's report; a stale id is a backlog item that moved on before the plan closed it.

**Amend.** When a plan already approved has a changed brief, `plan stage` names `plan approve --amend --review <outcome>`. Amend only after the user agreed to the change to intent, by the same gate and commit as above, with `--amend` added and the same `--review` and `--reason`. It leaves `status`, the binding and the registry alone and reports no status transition.

### 6. Commit what the stamp wrote

When step 4 read the mode `local`, skip this step: the stamp's writes are to ignored stores and stay in this clone uncommitted.

Otherwise, the stamp's writes land after the commit it names, so they need a second commit: the approval row in `plan.toml`, `audit = true` in `tasks.toml`, `context.toml`'s new status, binding and `updated`, the registry entry, and any promoted backlog items, beside what planning itself wrote to the backlog. Stage, by name:

- every path `git status --porcelain --untracked-files=all -- .claude/flows/<slug>/` lists;
- `.claude/active-flow.toml` and `.claude/active-flow.toml.sha256`;
- `.claude/backlog.toml` and `.claude/backlog.toml.sha256`, when step 4 counted the backlog among the shared files.

State the line `ENGINE-AUTOCOMMIT: plan` in the context you hand the `commit-conventions` skill, never in the commit message, and invoke it for the message and commit.

### 7. Report

End with a short close by the `dialogue` skill's Reports section: the plan is approved, what runs first and that `/implement <slug>` starts it, and anything the user must do before then, such as committing an ignore-file edit Open named. Give the approved commit as a trailing reference; in a `local` clone, say that the plan's records stayed local and no flow file was committed, and name each design file still to be committed, with `.claude/gates.toml` when Design wrote entries to it. Name a promoted backlog item only where the user would not expect it, and always one that went stale before the plan closed it, since the plan was counting on it. Name each item Open closed on proof, with its proof in a few words, and each milestone that went to the backlog.
