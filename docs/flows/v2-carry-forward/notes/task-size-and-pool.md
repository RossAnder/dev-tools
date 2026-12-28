Verdict: No size bound: big tasks have more defects only because they write more lines, and fewer per line; a full proof of files would have saved little, though widening the existing name sweep (`claude/skills/plan-engine/references/prove.md:35`) to tests that assert changed behaviour is worth a cheap try.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = ["docs/flows/v2-carry-forward/brief.md"]

[[source]]
path = ".claude/flows/reuse-before-copy/tasks.toml"
claim = "task size, needs, files and commits; the same store of the other five flows here was read the same way"

[[source]]
path = ".claude/flows/reuse-before-copy/plan.toml"
claim = "attempts, gate rounds, requests and recorded copies"

[[source]]
path = ".claude/flows/reuse-before-copy/review.toml"
claim = "confirmed review findings with file and line"

[[source]]
path = ".claude/flows/reuse-before-copy/agents.toml"
claim = "start, end and context of each worker"

[[source]]
path = ".claude/flows/harness-consolidation/plan.toml"
claim = "failed attempts caused by files outside the task"

[[source]]
path = ".claude/flows/harness-consolidation/tasks.toml"
claim = "tasks of the flow with most failed attempts"

[[source]]
path = ".claude/flows/trustworthy-flow-runs/plan.toml"
claim = "one failed attempt after a denied file, and a gate failed on tests nobody held"

[[source]]
path = ".claude/flows/flow-steering/plan.toml"
claim = "gate rounds failed on tests that expected the old behaviour"

[[source]]
path = ".claude/flows/accretion-guards/plan.toml"
claim = "a gate round failed on a test no task held"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 382
claim = "a task starts when its needs are done and no running task shares a file; there is no general cap"

[[source]]
path = "claude/skills/plan-engine/references/prove.md"
line = 35
claim = "every file naming a renamed, removed or reshaped name must already be in a task"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 266
claim = "a shared registration file is claimed by every task that adds to it, in order"

[[source]]
path = "docs/flows/v2-carry-forward/brief.md"
line = 314
claim = "the earlier claim that three big tasks hold 16 of 43 defects"
```

## Answer

Read: nine flows since 2026-12-14, six here and three of a private project; 1,009 committed tasks, 62 gated milestones.

- **Defects.** Per task they rise with size (S 0.26, M 0.59, L 0.98). Per 1,000 added lines they do not (S 2.7, M 1.35, L 1.36). Doubling a task's lines goes with about 1.6 times the defects, so halving tasks predicts no gain.
- **Copies.** Per line, also no worse in big tasks. In `reuse-before-copy`, 93 of 108 copies involved a task that already held the file the kept version belongs in.
- **File requests.** These do follow size: 29% of tasks over 12 files made a request of any kind, against 7% of the rest. The median ruling took 14 seconds.
- **Fix rounds.** 14 of 62 milestones failed a gate. In 6, a failing test sat in a file no original task held.
- **Chains.** Later tasks have somewhat more defects per line (1.7 against 1.0 for deep tasks). Order explains only part of it.
- **Size bound.** Would not have paid. Splitting L tasks and those over 12 files makes feature milestones about 11% slower if the halves run in turn, and at best 21% faster if they share no file.
- **Files proof.** Its ceiling is about 42 minutes of failed gates over 62 milestones, plus seconds per request. Files truly needed cost the pool nothing; one wrong extra file per task costs about 9%.
- **Tasks at once.** Feature milestones averaged 1.6, fix and cleanup ones 2.8. The order of tasks sets this, more than their size.

## Findings

- **Library/API or file**: `.claude/flows/reuse-before-copy/review.toml` and the same store of the other reviewed flows; `docs/flows/v2-carry-forward/brief.md:314`
- **Source**: each confirmed finding's line traced with `git blame` to its milestone commit, then shared equally among the tasks that touched the file there; lines from `git show --numstat`
- **Evidence-grade**: medium
- **Finding**: Task size predicts how many defects a task has, but not a higher rate per line, so a size bound has no support.
- **Details**: 397 feature tasks in reviewed milestones carry 192 defects (duplication counted apart). By planned files, defects per 1,000 lines are 2.26 up to 6 files (95% interval 1.74 to 2.86), 1.38 for 7 to 12 and 1.14 above 12 (0.72 to 1.68). The order holds for deep tasks alone, for major defects alone and for findings with one possible task. With each milestone held constant, defects grow as lines to the power 0.70 (standard error 0.08). L tasks are 15% of tasks, 35% of lines and 30% of defects.
- **Counter**: Reviewers may find fewer defects per line in large changes, which would flatter big tasks; a trial that splits comparable work both ways would settle it. Only 526 of 1,160 confirmed defects and cleanups could be tied to a task; most of the rest sit on older code.
- **Impact on plan / report**: add no size bound and no size warning.

- **Library/API or file**: `docs/flows/v2-carry-forward/brief.md:314`, the earlier flow's three big tasks
- **Source**: the same line count over that flow's stores (a private project, before this window)
- **Evidence-grade**: medium
- **Finding**: The evidence that suggested a bound was real there but did not repeat.
- **Details**: Those three tasks held 37% of the defects on 12% of the flow's feature lines, though 45% of their own milestone's. The post-mortem says big tasks there never ran their own tests; workers now do, through `tomlctl plan task-check`. The one signal left is context above 250k tokens: 1.72 defects per 1,000 lines (0.93 to 2.74) against 1.12 (0.82 to 1.45) for 160k to 250k, and the intervals overlap.
- **Counter**: Wrong if the next feature milestones show tasks above 250k tokens clearly worse; 33 such tasks are too few to tell.
- **Impact on plan / report**: watch context in the measurement of S14 rather than bounding files.

- **Library/API or file**: `.claude/flows/harness-consolidation/plan.toml`, `request` and `attempt` rows, with the same rows of the other eight flows
- **Source**: all 93 requests and all failed or parked attempts read
- **Evidence-grade**: high for the counts, medium for what a proof would have caught
- **Finding**: Missing files are mostly tests and fixtures that pin what the task changes, and they now cost little.
- **Details**: 59 requests asked for paths: 124 granted, 13 denied. 51 of those 137 paths are test files, 21 more are source files wanted for a test, fixture or literal inside, and 17 open an existing helper. Ten attempts failed because of a file outside the task, nine of them in `harness-consolidation`; none has since 2026-12-16.
- **Counter**: Wrong if workers bend a design rather than ask. A text match finds at most 77 of 1,130 recorded departures that mention a file limit, false hits included.
- **Impact on plan / report**: no proof that every file is listed; requests already cover it.

- **Library/API or file**: `claude/skills/plan-engine/references/prove.md:35`, "Renamed and removed names"
- **Source**: every failed gate round matched against the files its milestone's tasks held; `git log -S` dates the rule to November 2026
- **Evidence-grade**: medium
- **Finding**: The sweep covers changed names, not changed behaviour, and that gap is what a files proof would close.
- **Details**: The rule was in force for every run here, and tests still broke on an exact list, a version, a message or a default. In 6 of the 14 failed milestones such a test was in no original task's files: one each in `harness-consolidation`, `flow-steering`, `trustworthy-flow-runs`, `accretion-guards` and `reuse-before-copy`, and one in a private project. Those took about 42 minutes in all to the next passing round; all 14 took about 79. Most fixes edited only the test.
- **Counter**: Wrong if a search for the changed wording, list or default would not have found these tests; replaying it on the six cases would settle that, and was not done.
- **Impact on plan / report**: at most one sentence added to the existing sweep, naming exact lists, messages, versions and defaults; no new step or agent.

- **Library/API or file**: `.claude/flows/reuse-before-copy/plan.toml`, `duplicates` rows with source `check`
- **Source**: 111 recorded copies placed by file on the tasks of their milestone
- **Evidence-grade**: medium
- **Finding**: Neither a size bound nor a files proof addresses copies.
- **Details**: Copies per 1,000 lines are 9.4 for tasks of up to 3 files, 5.5 for 4 to 10 and 2.8 above 10. Of the 110 with an older site, 108 could be placed, and in 93 a task holding one of the sites also held the home file. In 33, one task held every site. Review findings on duplication across the reviewed flows are flat by effort, 0.36 to 0.56 per 1,000 lines.
- **Counter**: Wrong if the task that held the home was not the one that wrote the copy; the store does not say who wrote it.
- **Impact on plan / report**: leave copies to the measures under S4 to S7.

- **Library/API or file**: `claude/workflows/implement-milestone.js:382`, `canStart`
- **Source**: worker start and end times of 864 tasks in launches of four or more, replayed under the scheduler's rule; the replay gives 1,139 minutes for feature milestones against 1,159 recorded
- **Evidence-grade**: medium
- **Finding**: Declared order limits the pool; splitting tasks helps only when the halves share no file.
- **Details**: Feature launches held 1,850 worker-minutes. With `needs` dropped and only shared files kept, they would take 812 minutes; 333 of 992 `needs` links join tasks that share no file, and many of those will be real dependencies. Splitting 98 large tasks, at 110 seconds of extra reading each, gives 1,263 minutes in turn or 901 side by side. Workers on L tasks spend 58% of their time before the first edit, so each split repeats some reading. Adding the files later granted leaves 1,139 unchanged; adding 1, 2 or 4 random files of the same launch to each task gives 1,246, 1,342 or 1,494.
- **Counter**: The 901 assumes every large task divides cleanly by file, which nobody checked; it is a ceiling, not a forecast. `trustworthy-flow-runs` has no worker times and is left out.
- **Impact on plan / report**: if more tasks at once is wanted, question `needs` links between tasks that share no file; do not cut tasks smaller.

Coverage: read by script, the `tasks`, `plan`, `review` and `agents` stores of the nine flows and the worker transcripts still on disk; read in part, the brief, `implement-milestone.js`, `prove.md`, `write-and-prove.md` and post-mortem reports 05 and 07. Not run: any build, test or replay of the sweep. Ruled out: a bound at 12 files or at L effort (no higher rate per line), and slow rulings as a cost (93 requests waited about 32 minutes in all). No search beyond the two repositories.
