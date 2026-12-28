Verdict: Six duplicates, all in prose and none in shipped code; five tell a reader different things, and the one to fix first is how a missing `precedent` is settled, written again at `claude/skills/apply-engine/SKILL.md:214` beside its recorded owner `claude/skills/plan-engine/references/prove.md:15`.

```toml sources
read_at = "88e9e805eb40e2def7e7af6673ba305d401c9724"
dirty = ["claude/agents/plan-worker-deep.md", "claude/agents/plan-worker-lite.md", "claude/skills/apply-engine/SKILL.md", "claude/skills/implement-engine/references/duplicate-check.md", "claude/skills/implement-engine/references/questions.md", "claude/skills/implement-engine/references/replan.md", "claude/skills/implement-engine/references/shared-code.md", "claude/skills/plan-engine/references/elaborate.md", "claude/skills/plan-engine/references/write-and-prove.md"]

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
line = 214
claim = "Settles a plan/spec-no-precedent warning with a precedent naming the function the row is to call or extend, or none found; it names neither follow nor the use word an entry must open with."

[[source]]
path = "claude/skills/plan-engine/references/prove.md"
line = 15
claim = "Settles the same warning by an entry naming what the task calls, extends or follows, and says how the two sibling precedent warnings are settled."

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 131
claim = "Points to write-and-prove.md section 3 for the precedent rule."

[[source]]
path = "claude/skills/implement-engine/references/questions.md"
line = 75
claim = "Binds a user's answer, as a decision, to the asker and every other unfinished row it bears on."

[[source]]
path = "claude/skills/implement-engine/references/finish-reentry.md"
line = 109
claim = "Records a user's answer on a parked row in that row's own constraints only."

[[source]]
path = "claude/skills/implement-engine/references/shared-code.md"
line = 44
claim = "An old copy in a file another running task holds is named and left alone; line 45 says one in a file no task holds is asked for."

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 90
claim = "Tells the worker to ask for the file of each other old copy it found; line 51 gives the fallback for a reuse item, line 223 gives a shorter one."

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 222
claim = "Gives the shorter reuse fallback; lines 51 and 90 are the same as in the deep worker."

[[source]]
path = "claude/skills/tomlctl/references/plan-request.md"
line = 66
claim = "A path another remaining row of the task's milestone holds is denied mechanically."

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 268
claim = "Says the existing test is named in precedent as extend; the worked example at 195 and 222 names none, and 243 words the new-file rule again. Line 258 states the one-building-task rule twice."

[[source]]
path = "claude/skills/implement-engine/references/area-cleanup.md"
line = 40
claim = "Reuses the dispatch passage of duplicate-check.md word for word and says how to read older, not own."

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 202
claim = "Sends an elaboration to the spec rules of write-and-prove.md section 3 without reading the owner record."
```

```toml duplicates
[[duplicate]]
what = "how a plan/spec-no-precedent warning is settled, and what a precedent entry must say"
copies = ["claude/skills/apply-engine/SKILL.md:214", "claude/skills/plan-engine/references/prove.md:15"]
home = "claude/skills/plan-engine/references/prove.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which tasks the user's answer to a stopped task is recorded on"
copies = ["claude/skills/implement-engine/references/questions.md:75", "claude/skills/implement-engine/references/finish-reentry.md:109"]
home = "claude/skills/implement-engine/references/questions.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "which files holding an old copy a worker asks for"
copies = ["claude/skills/implement-engine/references/shared-code.md:44", "claude/agents/plan-worker-deep.md:90", "claude/agents/plan-worker-lite.md:90"]
home = "claude/skills/implement-engine/references/shared-code.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "how a plan row names the existing test its case goes into, and when a new test file is right"
copies = ["claude/skills/plan-engine/references/write-and-prove.md:268", "claude/skills/plan-engine/references/write-and-prove.md:195", "claude/skills/plan-engine/references/write-and-prove.md:222", "claude/skills/plan-engine/references/write-and-prove.md:243"]
home = "claude/skills/plan-engine/references/write-and-prove.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "what a worker does when a reuse item is not granted"
copies = ["claude/agents/plan-worker-deep.md:51", "claude/agents/plan-worker-lite.md:51", "claude/agents/plan-worker-deep.md:223", "claude/agents/plan-worker-lite.md:222"]
home = "claude/agents/plan-worker-deep.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "a capability two or more tasks need is built by one of them"
copies = ["claude/skills/plan-engine/references/write-and-prove.md:258", "claude/skills/plan-engine/references/write-and-prove.md:258"]
home = "claude/skills/plan-engine/references/write-and-prove.md"
class = "other"
shipped = false
older = true
```

## Answer

1. **Settling a missing precedent** (`differs`): home `prove.md`, 4a, its recorded owner, and the better copy. `apply-engine` should point there.
2. **Recording the user's answer** (`differs`): home `questions.md`, step 3, the better copy; `finish-reentry.md` still reaches one row only.
3. **Asking for the file of an old copy** (`differs`): home `shared-code.md`, its recorded owner; its table is the better copy, with one gap to close.
4. **Naming the existing test in a plan row** (`differs`): home the new rule at `write-and-prove.md:268`; the worked example above it should follow the rule.
5. **A reuse item not granted** (`differs`): home **Looking first** in both worker bodies; the tier sections should point to it.
6. **One building task per shared capability** (`other`): two adjoining sentences to merge into one.

This change wrote at least one copy of each. Items 1 to 3 matter most; 4 to 6 are small.

## Findings

- **Library/API or file**: claude/skills/apply-engine/SKILL.md:214, "Precedent"
- **Source**: claude/skills/plan-engine/references/prove.md:15; claude/skills/plan-engine/references/write-and-prove.md:251; `tomlctl owners list` entry "how a plan check warning is settled: claude/skills/plan-engine/references/prove.md"
- **Evidence-grade**: high
- **Finding**: The new passage says again how `plan/spec-no-precedent` is settled, and leaves out part of it.
- **Details**: `prove.md` accepts what a task calls, extends or follows, and covers `plan/precedent-no-use` and `plan/extend-outside-files` as well. The new text offers call or extend only, does not say that an entry opens with its use word, and lists only the one class, so an entry it causes to be written badly raises a warning nothing there reads. It points to `replan.md`, "New tasks", which itself points on to `write-and-prove.md`. `elaborate.md:268` already does it right, naming the three classes and linking to `prove.md`. Keep the when and the command in `apply-engine`, and link the how.
- **Counter**: The `replan.md` example it links to does open with `extend`, so a careful reader may still write a sound entry; no run of this passage was observed.
- **Impact on plan / report**: one edit in `claude/skills/apply-engine/SKILL.md`; `apply-rows.md:229` already points there and needs none.

- **Library/API or file**: claude/skills/implement-engine/references/questions.md:75, step 3
- **Source**: claude/skills/implement-engine/references/finish-reentry.md:109 and its example at 117
- **Evidence-grade**: medium
- **Finding**: Two pages say where the user's answer to a stopped task is recorded, and only the changed one reaches the other tasks it settles.
- **Details**: `questions.md` now binds the answer as a decision to the asker and to every unfinished row it bears on. `finish-reentry.md`, for a row parked with no posted question, writes it into that row's `spec.constraints` alone. A worker parks that way when it meets a second compromise after its one question, so the same kind of answer can bear on other rows there too. `finish-reentry.md` must still move the row back to `pending` with a reason; what it can take from `questions.md` is finding and binding the other rows.
- **Counter**: If parked-row answers were meant to stay local to their row, these are two rules; neither page says so, and the text there gives only the need for a recorded plan field as its reason.
- **Impact on plan / report**: touches `claude/skills/implement-engine/references/finish-reentry.md`, which is outside this milestone's listed files.

- **Library/API or file**: claude/skills/implement-engine/references/shared-code.md:44, "How far to fold in old copies"
- **Source**: claude/agents/plan-worker-deep.md:90 and claude/agents/plan-worker-lite.md:90; claude/skills/tomlctl/references/plan-request.md:66
- **Evidence-grade**: high
- **Finding**: The table tells a worker to leave a copy in a running task's file alone; the worker bodies tell it to ask for the file of each old copy.
- **Details**: The table is the better copy, since a request for such a file is always denied by rule 3 of `plan request add`. The changed row, "In a file no task holds", also leaves a gap: a file held by a task that is not running, such as one of a later milestone, fits neither row. The denial rule covers any remaining row of the same milestone, so the table's line falls best between "another remaining row of this milestone holds" and "any other file". The worker bodies then ask by that table.
- **Counter**: The denial is immediate and costs a worker nothing but the item, so the effect is confusion rather than a failed task.
- **Impact on plan / report**: edits in `shared-code.md` and in the shared block of both worker bodies, which must stay byte-identical.

- **Library/API or file**: claude/skills/plan-engine/references/write-and-prove.md:268, "The spec rules"
- **Source**: same file, lines 195, 222 and 243
- **Evidence-grade**: high
- **Finding**: The new rule says to name the existing test in `precedent` as `extend <path>::<test>`; the worked example adds to existing tests and names none.
- **Details**: Both example rows hold a test file, and line 243 says each adds its test to an existing file, yet their `precedent` lists hold only source entries. Line 243 also words the new-file rule a second time. The rule is the better copy. Add an `extend` entry for the test to each example row and let line 243 refer to the rule.
- **Counter**: A reader could take the example as adding a new test function to an existing file whose tests do not cover the subject, which the rule allows.
- **Impact on plan / report**: one file.

- **Library/API or file**: claude/agents/plan-worker-deep.md:223 and claude/agents/plan-worker-lite.md:222
- **Source**: line 51 of each file, "Looking first"
- **Evidence-grade**: medium
- **Finding**: The tier sections still say in short form what to do about a reuse item not granted, and leave out half of it.
- **Details**: **Looking first** has two cases: write the copy and record it as `copied`, or leave the old copy and name it in the note. The tier sections give the first only, so a worker refused the file of an old copy is told to write one. This change already replaced the same restatement at line 99 with "do as **Looking first** says"; these two were missed.
- **Counter**: Both sentences sit in a passage about files the task needs, so a reader may apply them only to the first case.
- **Impact on plan / report**: one phrase in each worker body, outside the shared block.

- **Library/API or file**: claude/skills/plan-engine/references/write-and-prove.md:258, "A shared capability has one owner"
- **Source**: same line, second and third sentences
- **Evidence-grade**: high
- **Finding**: The added sentence and the one after it both give a shared capability one building task.
- **Details**: The added one is the better opening, since it says when to look and is not limited to one milestone. The older one holds what the added one lacks: the named file and the `needs`. One sentence can carry both.
- **Counter**: Read as a step followed by its detail, the pair does no harm; that is why this is `other`.
- **Impact on plan / report**: no change needed before the gate.

## Seen beside the question

- `write-and-prove.md:256` now relies on the owner record read in its section 1. `elaborate.md:202` sends an elaboration to that rule, but nothing in `elaborate.md` reads the record, where the older text gave the command in place.
- `area-cleanup.md:40` copies the block passage of `duplicate-check.md` word for word, so a survey is now asked for `own`, "true when this change wrote" a copy, though a survey checks no change. It explains `older` and not `own`.
- The question behind this note did not list the key `own`, so the block leaves it out, which the format reads as unknown.

Coverage: read in full the diff of the 17 changed files, `shared-code.md`, `duplicate-check.md` and the task store's owner list for the 19 files; `gate-fix.md` and `cleanup.md` hold no change. Read in part the pages the changed text points to. Swept `none found: `, `owners list`, `spec-no-precedent`, `last look`, the attempt, decision and request reads, `no row owns`, the existing-test wording and `user-stated`. Ruled out: the shared block of the two worker bodies, a deliberate copy a script holds identical; the owner-list command in five pages, the `accept` and `check` keys in the worker bodies, `requests.md` and `plan-request.md`, the block's keys in the dispatch and `plan-duplicates.md`, the test rule in `test-gaps.md`, and the `binds` note at `questions.md:107`, which agree and are needed where they stand; the capability names in two rows of the pre-flight table, since each engine is checked by its own row; and the new links in `elaborate.md`, `apply-rows.md`, `replan.md` and `requests.md`, which point to a rule rather than repeat it.
