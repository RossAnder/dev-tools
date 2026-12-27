Verdict: Not quite as written: 9 of the 11 tasks can be carried out, and four points stop a worker, three in task 23 and one in task 26; two claims about the code or a command are false, and three forward checks pass before any work is done.

```toml sources
read_at = "c22b7f47b59019b67466149b1f442633452c02d8"
dirty = [".claude/flows/reuse-before-copy/tasks.toml", "docs/flows/reuse-before-copy/design/direction.md"]

[[source]]
path = ".claude/flows/reuse-before-copy/tasks.toml"
claim = "the specs of tasks 17 to 27, read through the worker view"

[[source]]
path = "docs/flows/reuse-before-copy/design/direction.md"
claim = "the record shape: outcome fixed carries tasks, deferred carries a backlog item"

[[source]]
path = "claude/skills/implement-engine/references/cleanup.md"
line = 39
claim = "ordinary cleanup rows each name a backlog item in closes, which is what can be reopened"

[[source]]
path = "claude/skills/implement-engine/references/cleanup.md"
line = 20
claim = "an item that fails the four tests loses the cleanup tag and is raised with the user"

[[source]]
path = "claude/skills/backlog-capture/references/in-a-flow.md"
line = 20
claim = "the cleanup tag needs all four tests, one being that the fix changes no behaviour"

[[source]]
path = "claude/skills/review-method/SKILL.md"
line = 55
claim = "a finding is ranked by severity; the page defines no duplicate class"

[[source]]
path = "claude/skills/flow-contract-task-store/SKILL.md"
line = 44
claim = "the only mention of precedent in the page is the sample line"

[[source]]
path = "claude/skills/review-lenses/lenses/duplication.md"
line = 50
claim = "the word better is already in the lens"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
claim = "the word beside is already in the page, and When every row is done exists"

[[source]]
path = "claude/skills/implement-engine/references/apply-rows.md"
claim = "no link to duplicate-check.md today"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 108
claim = "the sentence on what vets the work; the unasked rules nearby name only what never runs unasked"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 377
claim = "siblings holds the files of every pending and running task, as task 21 says"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
claim = "no test name matches cleanup or siblings today, and the filtered run still exits 0"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 34
claim = "step 2 holds the Owners sentence task 19 replaces"

[[source]]
path = "claude/skills/flow-preflight/SKILL.md"
line = 64
claim = "the capability table task 27 extends"
```

## Unactionable points

1. **Task 23, recording a survey before its tasks exist.** Step 2 says to read the code the survey cites, "then record it with `plan run duplicates --source survey --folder`". Step 3 then decides the tasks and what goes to the backlog. The design section gives each record an outcome: `fixed` carries `tasks = [12]` and `deferred` carries the backlog item. Neither id exists at step 2, and the page is to cover the steps "in the order it happens". Missing: whether recording comes after the rows are added, or how a survey is recorded without outcomes. Nothing says either what the stored `fixed` record becomes when step 6 removes its task.

2. **Task 23, no backlog item to reopen.** Step 6 says "remove the row, reopen its item with the patch's path in the reason", and task 24's stored line ends `backlog <B-id>`. Step 3 makes rows straight from the survey and sends only copies that do not fit to the backlog, so a joined row has no item. An ordinary cleanup row has one, because it is made from an item it names in `closes` (`cleanup.md:39`). Missing: whether each survey task first gets a promoted item, or an item is minted when the task is taken out.

3. **Task 23, who starts the survey when a review trips it.** Step 1 says a folder can fall due from a code review's findings, and the triage-and-close hook says "the engine starts the cleanup at the flow's next milestone". Step 2 dispatches the survey "while the milestone that set it off gates", and a review has no such milestone. The run-milestone hook only admits "the tasks a survey has ready", and the one read of `plan duplicates` in the run belongs to task 22, after a duplicate check. Missing: the step at which the engine reads `plan duplicates` for a folder a review made due, and when that survey runs.

4. **Task 26, triage "worst first, by class".** A review finding has a kind and a severity (`review-method/SKILL.md:55`), and that page defines no class. The classes `differs`, `rule-twice` and `passed-over` belong to a duplicate check's note, and the task adds no field. Missing: whether class means severity, or one of those names, and in the second case which existing field the finder writes it in.

Task 26 also has no `triage-and-close.md` in its files, so whatever order is meant has to be stated in the engine's `SKILL.md`.

## False premises

1. **Task 23, step 6.** Claim: `git diff HEAD -- <files>` saves the edits as a patch, "untracked files included". The command leaves untracked files out: in a scratch repository with one commit and an untracked `new.txt`, `git diff HEAD -- new.txt` printed nothing. A page written with that command would lose a file the cleanup created, just before the restore. The page needs a second form for untracked files.

2. **Task 25, the store contract.** Claim: `flow-contract-task-store` has "the sample and what it says of the field". A case-insensitive search for `precedent` finds only the sample, at line 44. The Specs bullets describe `accept`, `premises`, `means`, `executor` and `surface`, not `precedent`. The sample can be edited; the description would be new text, and the executor is `lite`.

## Check commands

Run on the present tree, read-only.

| Task | Check | Result today | Reading |
|---|---|---|---|
| 17 | page file present (stands in for both checks) | absent | fails for the missing change |
| 18 | `as X does` and `improve it` in review-method | exit 1 | discriminates |
| 18 | `better` in the lens, then `tomlctl review catalogue` | **exit 0** | cannot discriminate: `better` is at `duplication.md:50` ("a test reads better with inline") |
| 19 | first grep of the loop (`What you can use`) | exit 1 | discriminates |
| 19 | `bash scripts/verify-shared-blocks.sh` | exit 0, `shared-block parity: OK` | a guard, as labelled |
| 20 | `shared-code.md` and `helper` in requests.md | exit 1 | discriminates |
| 21 | `node --test --test-name-pattern='cleanup' claude/workflows/tests/harness.test.mjs` | **exit 0** (`tests 1`, `pass 1`) | cannot discriminate: no test name matches, and node counts the file as one pass |
| 21 | the same with `siblings` | **exit 0** (`tests 1`, `pass 1`) | cannot discriminate, for the same reason |
| 22 | `toml duplicates` in duplicate-check.md | exit 1 | discriminates |
| 22 | `beside` in drain.md, `duplicate-check.md` in apply-rows.md | first half exit 0, second half exit 1 | fails as a whole, but the drain half proves nothing: `beside` is already there |
| 24 | the three greps in report.md | exit 1 | discriminates |
| 25 | the use word in the three samples | exit 1 | discriminates |
| 25 | `` `call` `` in plan-cold-reader.md | exit 1 | discriminates |
| 26 | `--copies` in review.md (first grep) | exit 1 | discriminates |
| 27 | `tomlctl capabilities --require` with the six names | refused: tomlctl 0.35.0 lacks all six | expected before milestone A is built and installed |
| 27 | `shared-code.md` and `--copies` in CLAUDE.md | exit 1 | discriminates |

The two task 21 checks are the only forward proof of its behaviour. They would pass if the worker wrote no test, or gave its tests names without those words.

## Seen, not counted

- Task 22 sends a duplicate on a review-fix milestone to a `cleanup` backlog item "whatever its class". The tag needs a fix that changes no behaviour (`in-a-flow.md:20-26`), which a `differs` copy usually fails, and `cleanup.md:20` then takes the tag off and raises the item. Task 23 says the round takes the deferred copies, and its edit to cleanup.md can carry the exemption; `in-a-flow.md` is in no task's files.
- Task 21 says a cleanup task never counts against an own task's compile or build cap. It does not say whether a cleanup task may start while own tasks fill that cap. Read as written, it may.
- Task 23 names SKILL.md's "rule on what runs without being asked". The nearest text is the two "unasked" bullets under Out of scope, which list what never runs unasked. A worker can add to them.

## Coverage

Tasks read: 17 to 27, each by its worker view and its `files`. Tasks 17, 18, 19, 20, 21, 22, 24, 25 and 27 are actionable as written, with the check defects above and the false premise on 25.

Files read in full or in the parts the tasks name: both worker bodies (lite read, deep by its shared block), `implement-milestone.js`, the harness test names, the implement-engine `SKILL.md`, `duplicate-check.md`, `drain.md`, `cleanup.md`, `apply-rows.md`, `reentry.md`, `requests.md`, `report.md`, `run-milestone.md`, the review-engine `SKILL.md`, `compose.md` and `triage-and-close.md`, `review.md`, the duplication lens, and searches of `review-method`, `write-and-prove.md`, `elaborate.md`, `prove.md`, `plan-cold-reader.md`, `flow-contract-task-store`, `flow-preflight` and `codebase-review.md`. `replan.md` and `finish.md` were not read closely.

Not checked: every verb, flag, block and capability milestone A adds (`plan duplicates`, `plan run duplicates`, `plan drain --cleanup`, `beside` in `plan next`, the view's "What you can use" section), since none is built yet. The cargo checks of tasks 19, 22, 23 and 26 were left to the gate, and the full harness run of task 21 was not made.
