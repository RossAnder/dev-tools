Verdict: Add the cleanup tasks as marked rows of the next milestone before its first launch, since the pool's task list is fixed at launch (claude/workflows/implement-milestone.js:333); the pool then needs a "milestone's own tasks first" rule, and a failed row is taken out by saving and reverting its files, removing the row and running the full gate again.

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = ["docs/flows/reuse-before-copy/brief.md"]

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 333
claim = "The pool copies its task list from args once; lines 356-373 decide what may start, 377 builds siblings, 286 and 401 stop new starts"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 1276
claim = "launch-args builds the dispatch set from the pending rows whose milestone is the one named, in id order, with conflicts among them"

[[source]]
path = "tomlctl/src/tasks/milestones.rs"
line = 205
claim = "Only one started milestone can be the pick, the first in store order; the others are held"

[[source]]
path = "tomlctl/src/plan/lane.rs"
line = 387
claim = "The lane check reads the latest implement run of a milestone and compares a store digest taken before its launch"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 520
claim = "several_tasks leaves out only rows minted by a gate round or the duplicate check; added_after at 413 reopens the gate for any row added since"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 154
claim = "A requested path is refused while a pending, in-progress, failed or parked row of the milestone holds it"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 52
claim = "The whitespace carry looks only at files the milestone's present rows name; gate_sets_with at 308 takes commands from the milestone's gates and its rows' accept checks"

[[source]]
path = "tomlctl/src/plan/gate/verdict.rs"
line = 562
claim = "The narrow-run rule looks at rows added since the full run, never at rows removed"

[[source]]
path = "tomlctl/src/tasks/remove.rs"
line = 253
claim = "retire removes a row; --force is needed past pending, and dependents inherit its needs"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 145
claim = "The work commit lists the changed files of the milestone's rows"

[[source]]
path = "tomlctl/src/plan/progress.rs"
line = 37
claim = "plan drain writes one drain.json for the whole milestone, with no scope"

[[source]]
path = "tomlctl/src/cli/types/plan.rs"
line = 1224
claim = "A task check waits up to 240 s for the build lock, then the check is recorded not run"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 43
claim = "Every worker tests for drain.json before it returns; step 3 returns early only for a row already done"

[[source]]
path = "claude/skills/implement-engine/references/cleanup.md"
line = 54
claim = "The existing way to take an item out: remove the row, reopen the backlog item, leave its edits in the tree for the user"

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 154
claim = "Any pending row of the milestone sends the drain back to a launch"

[[source]]
path = "claude/skills/implement-engine/references/duplicate-check.md"
line = 11
claim = "The duplicate check lists every row of the milestone and its files"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 142
claim = "At most two counted fix rounds per milestone"

[[source]]
path = "docs/flows/reuse-before-copy/brief.md"
line = 130
claim = "The user's pick: the round's tasks join the running milestone, on free slots and unheld files, and land in its commit; S12 at line 100"
```

## Answer

1. **Way in:** add rows to the next milestone, after the triggering milestone commits and before the next one's first launch. Keep the work queued as backlog items tagged `cleanup` until then; if the survey is late, it waits for a later milestone. Nothing can enter a live pool.
2. **Which rows may join:** only small ones, whose files no row of that milestone holds (finished rows included) and whose files its gates already cover. The rest stay queued for the round before the close.
3. **Pool:** mark cleanup tasks in the args. Own tasks ignore them when counting the compile and build caps. A cleanup task starts only while own work is unfinished and slots remain for all of it, one compiling cleanup task at a time.
4. **Schedule:** no change, because the rows belong to the milestone. `plan next` must not count them towards "several tasks".
5. **Gate and commit:** both already read the milestone's rows, so checks, staging and stamps follow. The commit body and report should name the cleanup.
6. **Stopping:** `plan drain` stops everything, so add a cleanup-only stop file and return flag. Running cleanup tasks finish; unstarted ones come back `held`.
7. **Failure:** never relaunch or spend a fix round on a cleanup row alone. Take it out: save its patch, restore its files to `HEAD`, remove the row, reopen its item, and run the plain full gate list if a gate had run.
8. **What still costs time:** the build lock is shared, and a cleanup task still running when the last own task ends delays the gate by its remainder.

## Findings

- **Library/API or file**: claude/workflows/implement-milestone.js:333, `pending`; tomlctl/src/plan/emit.rs:1276, `Launch::build`
- **Source**: both files read; the `workflow-authoring` skill text (scripts have no filesystem access)
- **Evidence-grade**: high
- **Finding**: Rows must be in the store before the launch; a running pool cannot take more.
- **Details**: The script copies `a.tasks` once and learns of the outside only through agent returns. `launch-args` takes every pending row whose `milestone` matches. A store write during the run also moves the digest the lane check compares (lane.rs:387), so the orchestrator may not mint rows then. The first safe moment is between the triggering milestone's commit and the next launch. The survey only reads, so it can run beside the triggering milestone's gate.
- **Counter**: A scout agent inside the Workflow could return new tasks to the script, but their rows would still have to be written to the store mid-run.
- **Impact on plan / report**: Rows are formed at the pick. A later relaunch of the same milestone could take rows too, but only before its first gate run: `added_after` (next.rs:413) reopens the gate for any row added later.

- **Library/API or file**: tomlctl/src/tasks/milestones.rs:205, `schedule`
- **Source**: file read, with lane.rs, commit_paths.rs:145 and gate/list.rs:325
- **Evidence-grade**: high
- **Finding**: The other ways in cost more than adding rows to the next milestone.
- **Details**: See the table below. Launch args, gate list, commit paths, stamps, progress and `plan next` all select rows by `row.milestone`, so rows of the milestone need none of them changed to be included.
- **Counter**: If cleanup had to be committed apart from the milestone, a separate milestone would be the better base; the user chose one commit.
- **Impact on plan / report**: Take the first row of the table.

| Way | For | Against |
|---|---|---|
| Rows of the next milestone, marked | Launch, gate, commit and stamp already include them | An unfinished row blocks the milestone until taken out |
| A `cleanup-<n>` milestone whose rows are lent to the next one's launch | An unstarted row blocks nothing | Two milestones read `started`; the pick is the first in store order and holds the other. Launch, gate, commit, stamp and drain would each need to read two milestones |
| A second Workflow beside the main one | No pool change | Neither pool sees the other's files or caps; the gate still runs over both sets of edits; the same schedule conflict |
| A separate tree and commit | Failure is isolated | The user turned it down |

- **Library/API or file**: claude/workflows/implement-milestone.js:356-373, `heldIds`, `canStart`
- **Source**: file read; the `workflow-authoring` skill, which states 14 agents at a time per workflow on this machine, with excess calls queued
- **Evidence-grade**: high for the script; medium for the agent limit, which can differ by machine
- **Finding**: As written, a cleanup task can make an own task wait in four ways: a shared file, the compile cap, the build cap and the runtime's agent limit.
- **Details**: Proposed rules, with `cleanup: true` on the task entry. (a) `launch-args` drops a cleanup row that shares a file with any other row of the milestone, with its own `dropped` reason. (b) `compilingInFlight` and `buildingInFlight` skip cleanup tasks when judging an own task; cleanup gets a cap of one compiling task. (c) A cleanup task starts only when unfinished own tasks plus running cleanup tasks stay below the agent limit, passed in the args because the script cannot read it. (d) None starts once no own task is pending or running; the rest are `held`. (e) No own row may need a cleanup row.
- **Counter**: If milestones never approach the agent limit, (c) is unnecessary; recent milestones held up to 26 rows, though how many ran at once was not measured.
- **Impact on plan / report**: Changes to the script, its `harness.test.mjs` cases, `launch-args` and its tests. Rule (d) also bounds the tail to tasks already running, which is why only small rows should join.

- **Library/API or file**: tomlctl/src/cli/types/plan.rs:1224, `lock_wait_s`; .claude/gates.toml, `workspace-clippy`
- **Source**: both files read
- **Evidence-grade**: high for the mechanism; the size of the wait is unmeasured
- **Finding**: The build lock remains shared, so "never waits" can be met for workers and files but not for the lock.
- **Details**: Each task touching Rust here runs a whole-workspace clippy under the lock. A check that waits 240 s is recorded as not run and falls to the gate. One compiling cleanup task at a time limits this without removing it.
- **Counter**: Lock-wait figures from a real run showing negligible waits would remove the concern.
- **Impact on plan / report**: S12 names a worker or a file, so it can be met; state the lock cost openly.

- **Library/API or file**: tomlctl/src/plan/holders.rs:154, `holder`
- **Source**: file read, with claude/skills/implement-engine/references/requests.md, section 2
- **Evidence-grade**: high
- **Finding**: An own task that requests a file a cleanup row holds is denied, fails with `needs_files`, and would then be ordered behind the cleanup row.
- **Details**: `holder` counts pending, running, failed and parked rows of the same milestone. The simple remedy is at the drain: take the cleanup row out first, then widen the own row with no new `needs`. Granting during the run is possible only for an unstarted cleanup row, and would need that row stopped from starting; the worker's step 3 returns early only for `done`.
- **Counter**: If the pool learned of the grant and skipped the cleanup row, the own task would not need a relaunch.
- **Impact on plan / report**: One rule in replan.md: a cleanup row always gives way. The own task still loses one relaunch, so S12 holds only in part here.

- **Library/API or file**: tomlctl/src/plan/next.rs:520, `several_tasks`; claude/skills/implement-engine/references/duplicate-check.md:11
- **Source**: both files read
- **Evidence-grade**: high
- **Finding**: Joined rows would change which steps the milestone runs unless they are recognised.
- **Details**: A one-task milestone with a cleanup row would gain a duplicate check, and that check would read the cleanup files and could set off another round. A row linked to a review finding would also bring in the reproduce step. The steps already recognise rows by how their add `reason` opens, so a fixed prefix such as `cleanup: ` can serve as the marker with no new store field; `launch-args` would read the same prefix.
- **Counter**: A stored field would be sturdier if a row's origin ever had to change after it was added.
- **Impact on plan / report**: Leave marked rows out of `several_tasks` and out of the count that triggers a round. Link joined rows to backlog items through `closes`, not to findings.

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:308, `gate_sets_with`
- **Source**: file read, with claude/skills/apply-engine/SKILL.md, step 3
- **Evidence-grade**: high
- **Finding**: The gate runs the milestone's own commands, so cleanup in an area they do not cover would be committed with only its own accept checks.
- **Details**: Gate commands come from the milestone's `gates` and its rows' accept checks, not from the files changed. Adding a gate is possible through `plan milestone update --gate`, but lengthens the milestone.
- **Counter**: A project whose every milestone runs the whole suite has no such gap.
- **Impact on plan / report**: Join only covered rows. The orchestrator judges cover by apply-engine step 3; no command answers it today.

- **Library/API or file**: tomlctl/src/tasks/remove.rs:253, `retire`; claude/skills/implement-engine/references/cleanup.md:54
- **Source**: both files read
- **Evidence-grade**: high for the present behaviour; medium for the proposed steps, which were not run
- **Finding**: needs-plan. A failed row can be taken out, but today its edits stay in the tree, so the revert is new.
- **Details**: Because no other row holds its files and the milestone is uncommitted, `HEAD` is their state before the cleanup. Steps: confirm no other row or granted request now holds a file; save the patch and any new files under `.implement-runs/<slug>/`; restore the files to `HEAD` and move new ones out; `tasks remove <n> --force --reason`; reopen the backlog item, as cleanup.md does. An unstarted row needs only the last two. If a file is now shared, or an own task has begun to use the new code, use the ordinary fix round instead.
- **Counter**: A permission rule that blocks `git restore` in the user's session would leave the revert to the user.
- **Impact on plan / report**: State the exception to the rule that the engine never discards edits: the row owns these, and a copy is kept. Removing is better than moving a worked row, whose `agent` would mark the receiving milestone `started`.

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:52, `whitespace_round`; tomlctl/src/plan/gate/verdict.rs:562, `rows_since`
- **Source**: both files read
- **Evidence-grade**: high from reading; not reproduced
- **Finding**: After a take-out, neither shortened gate can be trusted.
- **Details**: Both rules look at the rows the milestone has now. Once the row is removed, its reverted files are out of sight, so `--after-round` could carry earlier passes and a narrow run could close the gate over a tree that has changed. Write the full list with neither `--narrow` nor `--after-round`, recorded as the next round.
- **Counter**: A check that also compared removed rows' files would make the shortened forms safe.
- **Impact on plan / report**: Put the plain full run in the take-out steps. The failed run still counts towards the cap of two rounds (gate-fix.md:142), so take the row out at the first failure that points at its files.

- **Library/API or file**: tomlctl/src/plan/progress.rs:37, `drain`; claude/agents/plan-worker-lite.md:43; claude/skills/implement-engine/references/replan.md:154
- **Source**: all three files read
- **Evidence-grade**: high
- **Finding**: Stopping only the cleanup needs a signal of its own, and the drain must not relaunch for cleanup rows left over.
- **Details**: Any worker that sees `drain.json` returns `drain: true`, which stops every new start. A separate file, tested in the same worker step and returned as a second flag, lets the pool hold only cleanup tasks; it takes effect when the next worker returns. Afterwards, `held` cleanup rows still read `pending`, which sends the drain back to a launch, so take out every unfinished cleanup row once the own rows are done.
- **Counter**: If stopping before the next milestone were enough, leaving the items queued would do and no signal would be needed.
- **Impact on plan / report**: Touches `plan drain`, both worker bodies, the script and drain.md.

Coverage: read in full: implement-milestone.js, schedule.rs, dispatch.rs, the engine's SKILL.md, run-milestone.md, drain.md, cleanup.md, finish.md, duplicate-check.md, gate.md, gate-fix.md, replan.md, checkpoint.md and the brief; read in part: emit.rs, lane.rs, next.rs, milestones.rs, holders.rs, remove.rs, drop.rs, commit_paths.rs, progress.rs, gate/list.rs, gate/verdict.rs, check.rs, requests.md, apply-engine and plan-worker-lite.md. There is no `launch_args.rs`; that code is in emit.rs. Checks run: read-only searches, `tomlctl` help and row counts for three flows; no build, test or pool simulation. Ruled out: a new schedule state (rows of the milestone need none), and marking rows through the milestone's `support` (it describes the whole milestone).
