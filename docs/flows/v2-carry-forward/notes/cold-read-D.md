Verdict: A worker could carry out six of the ten tasks exactly as written; five points in tasks 22, 23, 94 and 95 leave a choice the plan does not settle, and one small claim in task 23 is false.

```toml sources
read_at = "f175baab19826708d4aead85e386ea08413bba71"
dirty = []

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 32
claim = "One early end of the page leaves the backlog store uncommitted and says so"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 183
claim = "Another early end of the page commits what was written, by section 6's list"

[[source]]
path = "claude/skills/implement-engine/references/checkpoint.md"
line = 123
claim = "Additions are proposed today whether or not a milestone remains"

[[source]]
path = "claude/skills/tomlctl/references/plan-next.md"
line = 86
claim = "`agreed` is when the newest finished run of step `direction` finished"

[[source]]
path = "claude/skills/plan-engine/references/approve.md"
line = 105
claim = "The block task 23 removes, asked on a first approval"

[[source]]
path = "claude/skills/plan-engine/SKILL.md"
line = 59
claim = "The only line of the file that names the second read-back"

[[source]]
path = ".claude/owners.toml"
line = 3813
claim = "The recorded owner of when a checker may call a fixed finding gone is review-checker.md"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 187
claim = "A worker reports a concern its file note marks as owned, word for word, for a thing it built"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 273
claim = "An interrupted run resumes by running /apply again with the same arguments"

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 244
claim = "The launch args are refused while a premise still needs a run"
```

## Unactionable points

1. **Task 22, an elaboration the answer ends.** "The milestone asked for may be merged or dropped by the answer; then go on with the one that took its work, or end." By then the page has written a decision, a `direction` run and task-store changes. The task does not say whether that end commits them. The page has two precedents that differ: `elaborate.md:32` ends with the backlog store uncommitted and says so, and `elaborate.md:183` commits by section 6's list. Missing: whether an elaboration that ends here commits, and by which list.

2. **Task 22, a checkpoint with no work left.** Part 1 says "A null `agreed` means ... a stop is due". A checkpoint accepted after the flow's last milestone can have an empty work left and a null `agreed`, so read literally the user is stopped for an account of nothing. Today the additions of `checkpoint.md:123` are proposed there anyway. Missing: what the page does when no milestone is left, and whether additions are still proposed.

3. **Task 23, a drop at the first approval.** "A user who wants one moved or dropped now says so through Other, and it goes by rest-of-flow.md." Part 5 of that page records a finished `direction` run, which is what sets `agreed` (`plan-next.md:86`). Followed whole at approval, it marks the direction as agreed, and D29 says approval does not count and the account always comes before the first later milestone. Missing: that only the carrying-out part applies at approval, with no `direction` run, or that D29 yields here.

4. **Task 94, the concern noted on `review-verifier.md`.** The Files list marks it "(owns: when a checker may call a fixed finding gone)". The task's own Owners list and `.claude/owners.toml:3813` give that concern to `review-checker.md`. The task removes the rule: no checker calls a fixed finding gone any more. The detail gives `review-verifier.md` only the shared sentence. The worker body has a worker report an owned concern for a thing it built (`plan-worker-deep.md:187`), and nothing built here answers this one. Missing: whether the note is a mistake, or what the verifier's page should say.

5. **Task 95, running the command again on an approved batch.** Preview leaves out every item that is not `open`, and "With none left, stop with nothing opened". Approval promotes the items, so after an interruption past approval the same command finds none and stops. `apply-engine/SKILL.md:273` promises that the same arguments resume an interrupted run. The task covers only "An unapproved flow whose brief names these items". Missing: whether items promoted to an approved `backlog-batch` flow send the rerun to step 9, as scheduled findings do, or stop and name `/implement <flow>`.

## False premises

1. **Task 23**: "**SKILL.md**: the Directions row of the step table, and the reference lines that name the second read-back." No reference line names it. `rg 'second read-back' claude/skills/plan-engine/SKILL.md` prints line 59 alone, the Directions row. The effect is small: there is nothing further to edit there. The sentence at the end of the Read-back paragraph in `open-and-challenge.md` does name it, and that file is in the task.

## Actionable as written

Tasks 24, 25, 26, 27, 28 and 29 gave no stopping point. Task 29 waits on all the others, so its figures can only be taken once they land.

Precedent `call` entries: all can be reached. For task 23, `rest-of-flow.md` is task 22's to build, and its detail promises that a first plan uses the listing.

## Check commands

- `node --test claude/workflows/tests/harness.test.mjs` (tasks 25 and 94): 63 tests, 63 pass, 0 fail. It is a falsifier, so passing now is right.
- Every other accept check of the ten tasks was run as printed in the views. Each fails on the present tree because the change is missing: exit 1, or exit 2 where the file to be made does not exist (task 22's second to fourth, both of task 29).
- Part of one check cannot discriminate: task 28's first ends with a grep for `asks of each fixed defect` in `apply-rows.md`, which already holds. The rest of that check does discriminate. Task 94 edits that file but not that sentence.
- Task 25's reads: `review recheck-targets --slug v2-carry-forward --milestone D` printed the targets; `review run list ... --where recheck_milestone=D` returned an empty list with `ok: true`; the growth query over `changes` returned exactly the two rows added since approval, 94 and 95.
- Task 26's `backlog reconcile --flow v2-carry-forward --select buckets.unlinked` printed an empty list, as a valid read.
- Task 28's five capability names pass `tomlctl capabilities --require`.
- Task 29's method reproduces the older figures: 199,046 and 417,332 bytes for the two reference folders, 42,211 for `plan-worker-deep.md` and 39,659 for `elaborate.md`, all at 396e04bf.

## Noted, not counted

- Task 22 says to move surfaces and `binds` "by hand" in a merge. Both live in stores written only through verbs; `plan surface set` and `remove`, and `plan decide`, exist for it.
- Task 28 ties the skip to the step `plan next` names. That verb takes no `--milestone` and answers for its own pick, so under `/implement --milestone <id>` it can name another milestone's step. `run-milestone.md:244` catches a wrong skip, since the launch args are refused.

## Coverage

Read: the worker views and file lists of tasks 22 to 29, 94 and 95. Read whole or nearly so: `elaborate.md`, `checkpoint.md`, `approve.md`, `cleanup.md`, `replan.md`, `drain.md`, `plan-flow.md`, `plan-flow-after.md`, `in-a-flow.md`, `what-to-remove.md`, `plan-review.js`, `plan-review-lead.md`, and the skill bodies of `plan-engine`, `apply-engine`, `dialogue` and `flow-preflight`. Read in part, at the passages the tasks name: `open-and-challenge.md`, `write-and-prove.md`, `finish-reentry.md`, `run-milestone.md`, `apply-rows.md`, `area-cleanup.md`, `plan-next.md`, `plan-probes.md`, `compose.md`, `review-pipeline.js`, `harness.test.mjs`, the seven agent files with the shared sentence, `commands/apply.md`, `commands/backlog.md`, `commands/review.md` and the root `CLAUDE.md`.

Not checked: the milestone's gates, which are the orchestrator's; whether 7,500 bytes hold all five parts of `rest-of-flow.md`; and the `task-check` calls, which write. The premise commands were not rerun one by one: most were confirmed by reading the same text, and the views show each `base` one holding at this commit.
