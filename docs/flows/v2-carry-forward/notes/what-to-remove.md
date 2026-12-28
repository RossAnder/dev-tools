Verdict: Remove the per-milestone "keep it?" questions first (23 asked, 23 kept; `approve.md:105`, `checkpoint.md:96`), then narrow the second read-back, the premise rerun at every launch and the reproduce check on cleanups; keep the cold read, the challenge and the plan re-check; the checkpoint costs most but finds real defects.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = [".claude/backlog.toml", "docs/flows/v2-carry-forward/brief.md"]

[[source]]
path = "claude/skills/plan-engine/references/approve.md"
line = 105
claim = "Approval asks one question per deferred milestone, keep recommended"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 96
claim = "Every checkpoint asks again about each remaining milestone, one question each"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 105
claim = "A keep is recorded nowhere, so a resumed pass asks again"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 83
claim = "The first read-back"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 15
claim = "The second read-back"

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 177
claim = "Premises run before every launch, the first and every relaunch"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 79
claim = "The first reproduce pass checks every unit, whatever the kind of finding"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 142
claim = "Elaboration runs plan drift"

[[source]]
path = ".claude/flows/reuse-before-copy/plan.toml"
claim = "Run rows, gate rounds, duplicate outcomes and the approval waiver of that flow"

[[source]]
path = ".claude/flows/reuse-before-copy/review.toml"
claim = "480 reproduce verdicts, 4 of them still standing, and the review yields"

[[source]]
path = ".claude/flows/reuse-before-copy/agents.toml"
claim = "698 agents with start, end and token use"

[[source]]
path = ".claude/flows/ui-design-path/plan.toml"
claim = "Run rows and gate rounds of that flow"

[[source]]
path = ".claude/flows/ui-design-path/review.toml"
claim = "Yields of its two plan-review waves"

[[source]]
path = ".claude/flows/ui-design-path/agents.toml"
claim = "119 agents with start, end and token use"

[[source]]
path = ".claude/flows/ui-design-path/tasks.toml"
line = 3510
claim = "The task that removes the old visual path"

[[source]]
path = ".claude/flows/accretion-guards/review.toml"
claim = "123 reproduce verdicts, 1 still standing, and its plan-review yields"

[[source]]
path = "docs/flows/reuse-before-copy/notes/cold-read-C.md"
line = 1
claim = "A cold read that found 8 points stopping a worker"

[[source]]
path = "docs/flows/v2-verify-early/notes/postmortem-digest.md"
line = 96
claim = "Premise probes and the second plan-review wave were judged low value in the post-mortem"

[[source]]
path = ".claude/backlog.toml"
claim = "B-c3b389d3 holds the cost of the duplicate check, 13 to 24% of the time to the first gate"

[[source]]
path = "docs/flows/v2-carry-forward/brief.md"
claim = "S10, S12 and S14, and the user's words about the running flow"
```

## Answer

Least value first. Costs are from the stores and session records of four flows run 2026-12-16 to 12-28: `reuse-before-copy`, `ui-design-path`, `accretion-guards` and a private project's running flow.

1. **"Keep this milestone?"**, at approval and at each checkpoint: 23 questions, 23 kept, 18 of them in the private project's flow, whose user then objected to where its milestones were heading. Let S10's joint account replace both places, not join them.
2. **The second read-back**: with the first, 6 of 6 answered "matches", 44 minutes of waiting. Ask it only when a point changed, and give the first S12's point-by-point form.
3. **Premises rerun at every launch**: all 7 failures found were wrong line numbers in findings; none was a changed fact. Rerun only when the code or the rows changed.
4. **Reproduce check on cleanups**: 4 of 662 verdicts still stood, against 2 of 391 for defects. Drop it for cleanups.
5. **The old visual path**: 77 KB of text, 31 agents in one flow. `ui-design-path` milestone F already removes it.
6. **Rereading procedure**: one running session read 2.0 MB of reference pages, `run-milestone.md` 14 times.

Not for removal: the plan re-check, which the brief calls low value, found major defects in all four flows. The checkpoint is the largest cost, so S8 should add no agents there. The figures for S14 are in the tables below.

## Figures to set S14 beside

"New tokens" is input, cache writes and output as the agent store records them, without cache reads. Minutes run from the first launch to the last passing gate. "Tests" is the share of added lines in files with `test` or `spec` in the path, so Rust tests inside source files are missed. Flow stores and flow notes are left out of the lines.

| Feature milestone | Minutes | Agents | New tokens | Duplicate check | Net lines | New files | Tests |
|---|---|---|---|---|---|---|---|
| Private project, A | 90 | 32 | 5.1M | 7 min | +9,082 | 24 | 46% |
| Private project, B (UI) | 67 | 29 | 3.5M | 5 min | +5,017 | 17 | 35% |
| Private project, C | 61 | 19 | 3.5M | 5 min | +5,019 | 6 | 47% |
| `ui-design-path` A | 58 | 13 | 2.2M | 4 min | +5,363 | 53 | 18% |
| `ui-design-path` B | 100 | 15 | 4.2M | 7 min | +15,110 | 25 | 31% |
| `ui-design-path` C | 18 | 7 | 0.7M | 2 min | +998 | 8 | 50% |
| `ui-design-path` D | 34 | 17 | 2.9M | 6 min | +5,197 | 160 | 14% |
| `reuse-before-copy` A | 40 | 19 | 2.5M | 6 min | +3,708 | 9 | 33% |
| `reuse-before-copy` B | 18 | 14 | 1.6M | 3 min | +569 | 2 | 5% |
| `reuse-before-copy` C (fixes) | 78 | 114 | 14.8M | 9 min | +464 | 1 | 15% |
| `reuse-before-copy` D (fixes) | 32 | 74 | 6.7M | 8 min | +327 | 0 | 13% |

**Stops.** No picker opened between a milestone's first launch and its gate in any of the eleven. All stops are in planning, elaboration and checkpoints.

| Other steps | Minutes (of which waiting for the user) | Agents | New tokens | Pickers / questions |
|---|---|---|---|---|
| Planning, private project | 174 (71) | 66 | 8.8M | 15 / 40 |
| Planning, `ui-design-path` | 209 (109) | 67 | 9.0M | 12 / 37 |
| Planning, `reuse-before-copy` | 141 (41) | 59 | 7.8M | 9 / 23 |
| Elaboration, `reuse-before-copy` C (12 abandoned, then 20) and D | 32 (0) and 17 (1) | 2 and 1 | 0.3M and 0.4M | 2 / 2 and 1 / 3 |
| Checkpoint after private A | 104 (33) | 153 | 14.7M | 6 / 15 |
| Checkpoint after private B | 85 (16) | 95 | 10.1M | 3 / 9 |
| Checkpoint after private C | 153 (47) | 114 | 12.7M | 4 / 13 |
| Checkpoint after `reuse-before-copy` B | 131 (69) | 100 | 9.2M | 3 / 9 |
| Checkpoint after `reuse-before-copy` C | 152 (58) | 109 | 11.8M | 6 / 16 |

A checkpoint's figures include its fix and cleanup milestones. The planning and elaboration agent counts leave out the investigators and the challenger, which these stores did not record.

| Text read | Figure |
|---|---|
| Worker's context at its first reply, before it opens a file | 38k to 39k tokens (private project, 12-23), 41k to 42k (`ui-design-path`), 44k to 45k (`reuse-before-copy`, 12-27) |
| Worker's whole context, median | lite 67k to 71k, deep 129k to 160k |
| Worker view, median and 90th percentile | lite 10 to 13 KB and 14 to 20 KB; deep 16 to 18 KB and 27 to 34 KB |
| Planning session, private project | 385 KB of reference pages and 99 KB of skill bodies; peak context 364k tokens, 4 compactions |
| Running session, private project, A to C with checkpoints | 1,993 KB of reference pages in 142 reads and 173 KB of skill bodies; peak 366k, 16 compactions |
| Elaborating sessions, `reuse-before-copy` C and D | 202 KB and 377 KB of reference pages; peak 531k and 529k |
| Engine text on disk | plan-engine references 199 KB, implement-engine references 417 KB, `plan-worker-deep.md` 42 KB, `elaborate.md` 40 KB |

Compare the next three feature milestones with private A to C, the same project and kind of work. The dev-tools sessions edit the engine's own pages, so their text figures mix procedure with subject.

**Answers.** In the three flows measured in full, 184 questions were answered: 160 took the first option, 10 another, 14 were typed or took several. In the private project's flow all 7 of the last kind but one came from its planning interview, so the open questions there are the ones that steer.

## Findings

- **Library/API or file**: `claude/skills/plan-engine/references/approve.md:105` and `claude/skills/implement-engine/references/checkpoint.md:96`
- **Source**: the pickers and answers in the session records of the four flows, replays after a compaction left out
- **Evidence-grade**: high
- **Finding**: Asking about each remaining milestone separately has never changed one, and missed the user's real objection.
- **Details**: Approval asked 7 (5 private, 2 in `ui-design-path`) and checkpoints 16 (13 private, one of them covering six milestones at once; 2 in `reuse-before-copy`; 1 in `accretion-guards`). All 23 took the recommended keep. A keep is stored nowhere (`checkpoint.md:105`), so the same milestones came back after A, B and C.
- **Counter**: The user would have dropped or reshaped one had the question described what the app already has; that argues for S10's account, not for these questions.
- **Impact on plan / report**: S10 should delete both passages. Added beside them it makes the flow heavier, against S14.

- **Library/API or file**: `claude/skills/plan-engine/references/open-and-challenge.md:83` and `claude/skills/plan-engine/references/write-and-prove.md:15`
- **Source**: the session records of the three plans authored since 12-23
- **Evidence-grade**: high
- **Finding**: Neither read-back has caught anything.
- **Details**: Six of six answers were "matches", after waits of 7, 8, 15, 12, 1 and 2 minutes. The private project's plan passed both although a feature had entered it from an aside, which the brief records under "How a plan drifts".
- **Counter**: The waits include the user reading the account, which may be worth having without a correction.
- **Impact on plan / report**: S12 changes the first one's form. Make the second conditional on a changed point, or fold it into the direction question.

- **Library/API or file**: `claude/skills/implement-engine/references/run-milestone.md:177`
- **Source**: `plan probes --premises` calls in the session records, and the recorded reasons for changed premises in the task stores
- **Evidence-grade**: medium
- **Finding**: The premise rerun has raised only false alarms in these flows.
- **Details**: Three flows hold 505 premises and made 89 calls that emitted or recorded them, about 390 KB of output. Seven verdicts read `fails`, on 6 tasks, and each recorded reason says the finding had a wrong or moved line while the text still stood. The post-mortem found none false in about 240 runs. The cold readers did find 9 false claims about the code in 8 reads.
- **Counter**: Sessions trimmed some of the output, so a failure that left no store change could have been missed.
- **Impact on plan / report**: Skip the rerun when neither `HEAD`, the working tree nor the rows changed since the last verdicts, and let an anchor premise match on text rather than line.

- **Library/API or file**: `claude/skills/implement-engine/references/apply-rows.md:79`
- **Source**: `[[reproductions]]` in four review stores (the three above and the closed private flow of the post-mortem), with agents counted outside the review runs' own times
- **Evidence-grade**: high
- **Finding**: The reproduce check confirms what the fix already did in 1,047 of 1,053 verdicts.
- **Details**: Still standing: 4 of 662 cleanup verdicts, 2 of 317 minor defects, 0 of 74 major ones. It took 289 agents and 17.7M new tokens in three flows, 13% of all agent tokens in `reuse-before-copy`, but only 32 minutes, since its agents run at once.
- **Counter**: Workers may fix with more care because the check exists.
- **Impact on plan / report**: Leaving out cleanups removes 63% of the verdicts and would have missed 4 half-done tidy-ups. Agents fall by less, since one agent takes a whole task's findings.

- **Library/API or file**: `claude/skills/plan-engine/references/approve.md:59`, the plan re-check
- **Source**: runs `U2` in the review stores of the four flows
- **Evidence-grade**: high
- **Finding**: The re-check is not low value now, unlike what the post-mortem and the brief's Background say.
- **Details**: It confirmed 6, 23, 4 and 7 major defects before merging repeats, for 13 to 19 agents and 10 to 28 minutes each. All four plans were still approved with the same waiver of the last edits, so that waiver tells nobody anything.
- **Counter**: Some of those defects were made by the first wave's own edits, so better first edits would shrink it.
- **Impact on plan / report**: Keep it, and base S2's small review on it. The waiver option could become a line of the approval question.

- **Library/API or file**: `claude/skills/implement-engine/references/checkpoint.md:3`
- **Source**: checkpoint run rows, agent records and review runs of the private project's flow and `reuse-before-copy`
- **Evidence-grade**: high
- **Finding**: The checkpoint is the largest cost of a milestone and earns it, so savings belong inside it.
- **Details**: In the private project it used 2.9 to 3.6 times the new tokens of the milestone before it. Its three reviews left 56 defects after merging, 11 of them major before merging. All eight offers to run or skip one were answered as recommended, and "apply all" was picked in all eight triages that offered it.
- **Counter**: No milestone was run without one in that project, so what the defects would have cost later is unknown.
- **Impact on plan / report**: S8's architecture lens should take a cell from the existing ceiling. A standing answer given at approval could replace the offer, which is a decision for the user.

- **Library/API or file**: `claude/skills/implement-engine/references/duplicate-check.md` and `area-cleanup.md`
- **Source**: `[[duplicates]]` in `.claude/flows/reuse-before-copy/plan.toml`
- **Evidence-grade**: high
- **Finding**: The duplicate check pays on feature milestones, less on fix and cleanup ones, and least as a folder survey.
- **Details**: Two feature checks found 40 and 34 were fixed. Nine checks of fix and cleanup milestones found 71 and 18 were fixed, in 37 minutes. Seven surveys by 10 agents (4.4M new tokens) named 175, of which 11 were fixed, 94 put off and 70 dropped.
- **Counter**: On 2026-12-27 the user chose to keep the check on fix and cleanup milestones, and put-off items may still be fixed.
- **Impact on plan / report**: Outside this plan by its Non-goals; a candidate for B-c3b389d3's comparison.

Smaller, with no record of their own: `plan drift` (`elaborate.md:142`) was called 28 times for about 210 KB of output, and listed no affected decision in the 12 results that showed the field. Each fix or cleanup milestone in dev-tools runs its own full gate of 6 to 7.5 minutes, so S3's fixes before a milestone's own gate save one.

Coverage: read in full the plan engine's SKILL.md and the post-mortem digest; read in part the implement engine's SKILL.md, `approve.md`, `checkpoint.md`, `apply-rows.md`, `run-milestone.md`, `open-and-challenge.md`, `write-and-prove.md` and the planning post-mortem. Parsed by script the plan, task, review and agent stores of the flows named, 14 session records for questions and probes, 9 of them for text read, and every agent record of three flows. Cold reads were counted from the verdict lines of 8 notes (45 points that stopped a worker, 9 false claims). Ruled out: the cold read, the challenge (one agent, 4 to 8 minutes; the post-mortem credits it with both one-way decisions) and file requests. Not measured: dollar cost, investigator and challenger tokens at planning, and whether a removed step would have been missed.
