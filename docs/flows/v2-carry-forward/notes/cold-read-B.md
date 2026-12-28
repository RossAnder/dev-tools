Verdict: a worker could carry out tasks 9, 14, 15, 16 and 17 as written; four points, one each in tasks 10, 11, 12 and 13, leave a worker to guess, and one size claim in task 9 does not hold on this repository's data.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
line = 68
claim = "names the bare `tomlctl owners list`, on a page task 10 does not hold"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 250
claim = "the bare `tomlctl owners list` that task 10 replaces"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 51
claim = "a reuse item that is not granted never fails the task: the worker writes the copy"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 95
claim = "a denied reuse item means write the copy and record it as copied"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 86
claim = "a request can ask for a file, a spec correction or a write under .claude/, and nothing else"

[[source]]
path = "claude/skills/tomlctl/references/plan-request.md"
line = 65
claim = "a path another remaining row of the milestone could edit is denied"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 219
claim = "a lite worker fails when a pattern has more sites than its task lists and the request for the file is denied"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 192
claim = "step 6 runs `review schedule`"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
line = 221
claim = "the settle drain's step 5 also runs `review schedule`"

[[source]]
path = "tomlctl/src/review/schedule.rs"
line = 1043
claim = "a settle row is minted with executor deep"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 907
claim = "the no-precedent warning covers every row with a lite or deep executor and an empty precedent"

[[source]]
path = "claude/skills/implement-engine/references/questions.md"
line = 99
claim = "`binds` is the task id alone, as task 12 says"

[[source]]
path = ".claude/flows/reuse-before-copy/plan.toml"
claim = "the attempts, decisions and requests the sizes in the false premise were measured on"
```

## Unactionable points

1. **Task 10, the scope of a constraint.** "No page prints the bare `tomlctl owners list` as a command to run without a filter or a template."
   - Missing: whether "no page" means the four pages the task holds or every page.
   - `claude/skills/implement-engine/references/shared-code.md:68` also names the bare command ("The recorded owner of the concern, when `tomlctl owners list` has one"). Task 10 does not hold that file. Task 14 does, and its detail does not mention the line.
   - The task is `lite`, and that tier is told to request the file, then fail, when a pattern has more sites than the task lists (`plan-worker-lite.md:219`). No accept check covers the constraint, so nothing else settles it.
   - Settled by: "none of these four pages", or by giving line 68 to task 14.

2. **Task 11, what a worker does when a neighbour is to build the thing it needs.** "When your task is about to add the same thing, do not write a second one: say so in your one request or question, or, when neither fits, in the note."
   - Missing: how the task then ends. Nothing says whether the worker finishes without the thing, returns `failed`, or parks.
   - The block now says the opposite for the nearest case. A reuse item that is not granted "never fails the task: write the copy you wanted to avoid" (`plan-worker-deep.md:51`, again at `:95`).
   - The request has no fitting item: it carries paths, spec changes and `.claude/` writes only (`:86`). A path request for the neighbour's file is denied by rule while that row is unfinished (`plan-request.md:65`), which leads straight to "write the copy".
   - D4 settles that the neighbours are shown, not what follows. The editing worker would be choosing a rule for every later worker.

3. **Task 12, the command does not print what the step needs.** "Read the titles and outcomes of the unfinished rows (`tomlctl tasks list --slug <slug> --where-not status=done --select id,milestone,title --lines`)".
   - The command selects no outcome. Adding `outcome` to `--select` prints rows without it and gives no error, because the outcome is in the spec.
   - This form printed all four fields when run: `tomlctl tasks list --slug <slug> --where-not status=done --with summary,spec --select id,milestone,title,spec.outcome --lines`. It still matches the task's accept grep.
   - Pasted as written, the page would have the orchestrator judge which tasks an answer settles by title alone.

4. **Task 13, which page holds the new step.** "Say it once, in the page that schedules the rows, and point to it from the other."
   - Two of the task's pages schedule rows: `apply-engine/SKILL.md`, step 6 (line 192), and `apply-rows.md`, settle drain step 5 (line 221). The accept check passes with the text in either, so it does not settle the choice.
   - Also worth a line in the detail: settle rows are minted `deep` (`schedule.rs:1043`), so the warning will name them too (`check.rs:907`). They write a proposal file and call or extend no function, and the detail does not say what to put for them.

## False premises

1. **Task 9**: "the whole list is eight times the size of the rest", said of `provides`.
   - Measured on `reuse-before-copy`, the only flow here with more than 3 KB of `provides`: 77,804 bytes of `provides` against 34,792 bytes for the four reads the task lists, about 2.2 times.
   - The figure may come from a flow in another repository, which I could not check. The instruction to leave `provides` out still stands on its other reason. The figure should not be copied onto the page.

## Check commands

Each forward check was run on the present tree. All fail now because the text they look for is not there yet, so they discriminate.

| Task | Check | Exit |
|---|---|---|
| 9 | four run-record reads in `elaborate.md` | 1 |
| 9 | link to `in-a-flow.md#1-look-up-what-is-already-known` | 1 |
| 9 | link to `approve.md#2-scan-for-secrets` | 1 |
| 10 | short form on three pages, `owners:` in the challenger | 1 |
| 11 | neighbours, `owns = `, `"check":"<command>"` in both bodies | 1 |
| 11 | neither body grew by more than 1 KB (guard) | 0 |
| 11 | `bash scripts/verify-shared-blocks.sh` (guard) | 0, `shared-block parity: OK` |
| 12 | binding rule in `questions.md` | 1 |
| 13 | `precedent` in `replan.md`, the warning in either apply page | 1 |
| 14 | the two phrases in `write-and-prove.md` | 1 |
| 15 | `extend <path>::<test>`, `existing test or table` | 1 |
| 16 | `` `own` `` and `` `size` `` | 1 |
| 17 | seven features in the `implement` row | 1 |

Two edits have no accept check of their own: `requests.md` in task 12, which only contract C2's grep reaches (that part exits 1 today), and the table row of `shared-code.md` in task 14, which nothing reaches. Both are internal wording, so neither is counted.

Not run: `bash scripts/gate-stamp.sh run dispatch-tests` (task 9), which builds and is the gate's.

## Coverage

- **Tasks read:** 9 to 17, each by its worker view and its `files`. No task holds a surface, and the milestone has no `ui_states`. Every task cites `design/direction.md#milestone-b`.
- **Upstream rows:** the action and detail of tasks 1 to 8, and the specs of 3 and 4, to judge what milestone A promises. The names this milestone relies on match: `Planned beside this task`, `owns`, `accept` and `check`, `own`, `size` and the seven features.
- **Read in full:** `elaborate.md`, `in-a-flow.md`, `requests.md`, `cleanup.md`, `duplicate-check.md`, `shared-code.md`, `report.md`, `replan.md`, `test-gaps.md`, `apply-engine/SKILL.md`, `flow-preflight/SKILL.md`, `plan-investigator.md`, `plan-challenger.md`, `plan-worker-deep.md`, and `plan-worker-lite.md` by its diff against the deep body.
- **Read in part:** `write-and-prove.md`, `open-and-challenge.md`, `approve.md`, `gate-fix.md`, `apply-rows.md`, `questions.md`, `schedule.rs`, `check.rs`.
- **Premises that hold:**
  - the link anchors tasks 9 and 10 point at exist;
  - task 9's four reads all run (the stopped-attempts read returned no rows on `reuse-before-copy`);
  - the short owner list is 19,533 bytes and the bare one 153,621;
  - `plan task-check --list` prints an `accept` key;
  - `plan check` takes `--milestone`;
  - the old binding sentence is at `questions.md:99`.
- **Not checked:** figures the decisions cite from other notes, which a cold reader does not open, and anything that rests on milestone A as built, since none of it is built yet.
