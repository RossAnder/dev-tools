Verdict: Of 142 shipped copies the checks named, 103 were written or left behind by the milestone checked; the worker's own search, aimed first at the files it is editing, would have prevented 46, and the plan naming the code and giving the task its file 39 (rule today: `claude/agents/plan-worker-deep.md:47`)

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = []

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-A.md"
line = 216
claim = "thirteen shipped copies of milestone A, before the reuse rules"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-B.md"
line = 70
claim = "two shipped copies of milestone B, one a script the page could have called"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-apply-1.md"
line = 173
claim = "two shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-cleanup-1.md"
line = 62
claim = "one copy marked shipped whose repeating side is a test"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-C.md"
line = 334
claim = "twenty shipped copies, most of them older code"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-apply-2.md"
line = 205
claim = "seven shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-cleanup-2.md"
line = 219
claim = "thirteen of the fifteen copies are on no line the change wrote"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-apply-3.md"
line = 164
claim = "seven shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-cleanup-3.md"
line = 130
claim = "three shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-D.md"
line = 372
claim = "fourteen shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-cleanup-4.md"
line = 233
claim = "seven shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-apply-4.md"
line = 282
claim = "nine shipped copies"

[[source]]
path = "docs/flows/reuse-before-copy/notes/run/duplicates-apply-5.md"
line = 128
claim = "one shipped copy, whose owner entry named the right file"

[[source]]
path = ".claude/flows/reuse-before-copy/tasks.toml"
line = 4182
claim = "fold rows told workers to leave a copy in a file they do not hold and not to request the file"

[[source]]
path = ".claude/flows/reuse-before-copy/plan.toml"
claim = "the stored outcome of each check, and each worker's reuse, tangential and files_touched records"

[[source]]
path = ".claude/owners.toml"
line = 2057
claim = "the entry for whether a milestone is committed names a file and no function"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 47
claim = "a worker lists what it is about to add and searches the tree before its first edit"
```

## Answer

Each copy has one cause: the first measure that would have been enough. The labels are my reading, so take them as good to a few either way.

| Would have prevented it | reuse-before-copy | Private project | All |
|---|---|---|---|
| The worker's own search | 25 | 21 | 46 |
| The plan naming the code, and giving the task its file | 28 | 11 | 39 |
| The plan giving a shared need one builder | 4 | 5 | 9 |
| An owner entry naming the function | 2 | 0 | 2 |
| Knowing what a task beside it was writing | 0 | 0 | 0 |
| Nothing practical | 4 | 3 | 7 |
| Not the milestone's: every copy was there before | 38 | 1 | 39 |

- **The two that prevent most:** the first two rows, 85 of the 103. The search needs a new aim: in 37 of its 46 one task held every copy's file.
- **In the five feature milestones** (39 copies): search 14, plan naming 13, one builder 8, nothing 3, older 1. There the third measure matters too.

## Findings

- **Library/API or file**: `docs/flows/reuse-before-copy/notes/run/duplicates-C.md:334`, and the twelve other check notes of that flow
- **Source**: all 21 check notes of the two flows; `git show <milestone commit>^:<file>` for the cited symbols; each task's `files`, `needs` and `precedent`; the workers' `reuse` and `tangential` records
- **Evidence-grade**: medium
- **Finding**: The labels, copy by copy, so that any one can be checked.
- **Details**: *Search*: the older code could be called as it stood, or one task held every copy's file. *Plan naming*: the code sat in a file the task did not hold, or a fold left an old caller there. *One builder*: two tasks of a milestone needed it and no row owned it. *Older*: no side was written, and no new shared version made, by the milestone. Numbers are the places in each note.
  - Search: A 2, 4, 8, 11, 12; B 1; apply-1 2; C 3; apply-2 4, 8; cleanup-2 1; apply-3 2, 6, 7; cleanup-3 3; D 6, 9, 18, 19; cleanup-4 2, 7; apply-4 1, 2, 7, 8.
  - Plan naming: A 1, 3, 6, 7, 10; apply-1 1; C 4 to 7 and 16 to 20; apply-2 7; cleanup-2 2; apply-3 1, 3, 5; cleanup-3 1; D 1, 2, 8, 10; cleanup-4 1; apply-4 4, 9.
  - One builder: A 5, 9, 13; D 13. Owner entry: apply-2 2; apply-5 1. Nothing: B 5; cleanup-1 1; cleanup-4 6, 8.
  - Older: C 1, 2, 8 to 15; apply-2 1, 5, 6; cleanup-2 3 to 15; apply-3 4; cleanup-3 2; D 14 to 17, 20; cleanup-4 3, 4; apply-4 5, 6, 10.
  - Private project, search / plan / builder / nothing / older: first feature milestone 2, 4, 2, 0, 1; its fixes 4, 3, 0, 0, 0; second 3, 1, 3, 1, 0; its fixes 1, 0, 0, 1, 0; third 3, 3, 0, 1, 0; its fixes 8, 0, 0, 0, 0.
- **Counter**: A second reader would move some copies between search and plan naming, since a plan that names a helper also spares the search; only their sum, 85, is firm.
- **Impact on plan / report**: Rank the measures by this table, not by the count of copies a check prints.

- **Library/API or file**: `claude/agents/plan-worker-deep.md:47`, Looking first
- **Source**: that line; the task rows' `files` against each copy's paths; commit 542619c1, which brought the rule
- **Evidence-grade**: medium
- **Finding**: The search rule looks outward before the first edit, while most missed copies were in the files being edited; add a second look over the finished edit.
- **Details**: 19 of the 25 search copies in reuse-before-copy, and 18 of the private project's 21, had every side in files one task held. Many were written twice by that task: a condition in four queries, one alert in four places. 19 of the 25 came after the rule had landed, 15 of those in the task's own files. A last step fits the pattern: read your own diff, and for each rule in it look through the files you hold for another version. 32 of the 46 came from fix, fold and cleanup milestones, not feature ones.
- **Counter**: A worker told to reread its diff may miss them as it did the first time; only a trial on a few milestones would show the yield.
- **Impact on plan / report**: Bears on S6 and S13. A change to one existing step, with no new agent.

- **Library/API or file**: `.claude/flows/reuse-before-copy/tasks.toml:4182`, a constraint on the fold rows
- **Source**: the constraint, which stands in 69 rows; duplicates-C.md records 4 to 7 and 16 to 20; the workers' tangential records
- **Evidence-grade**: high
- **Finding**: About half the plan-naming copies, 19 of 39, are old callers left when a shared version was made, because no row that held their file was told to move them.
- **Details**: The constraint says to leave such a copy and not request the file. Workers often did as told and reported it, for example the shared git directory in C 7. The other 20 needed code opened up, such as a private function or an inline rule, in a file the task did not hold. In the private project one row named the exact query as a pattern to follow without giving its file, and the worker copied it. The eleven fix rows I read there named no code to build on.
- **Counter**: The constraint kept parallel tasks off each other's files; lifting it without giving every site a row would bring collisions instead.
- **Impact on plan / report**: A row that makes a shared version should come with a search for its other callers, each site given to a row. S6 should ask for the file as well as the name.

- **Library/API or file**: `docs/flows/reuse-before-copy/notes/run/duplicates-A.md:216`, copies 5, 9 and 13
- **Source**: that note; the `needs` of tasks 4, 5, 6, 7 and 9; the private project's notes and rows
- **Evidence-grade**: medium
- **Finding**: No copy needed live knowledge of a running task; where two tasks wrote the same thing, the plan could already have seen it.
- **Details**: In eight of the nine the later task waited on the earlier, or on a chain that held it, so the first copy was finished when the second was written. The exception is D 13, where two tasks of one launch corrected the same list on two pages; both rows asked for that, so one builder would have settled it.
- **Counter**: Tests and prose were outside this question, and a copy a check missed is not counted.
- **Impact on plan / report**: S4 is not supported by the copies. Any case for it must rest on something else, such as failed checks or repeated questions.

- **Library/API or file**: `.claude/owners.toml:2057`, "whether a task row or milestone is committed"
- **Source**: the entry; duplicates-apply-5.md record 1; the worker's `reuse` record for that task
- **Evidence-grade**: high
- **Finding**: Naming the function in the owner record would by itself have prevented two copies.
- **Details**: In apply-5 the entry gave the right file and the worker called a smaller function there. In apply-2 2 the entry for reading a shell command's words named the runner's file, but not its reader `lex`. The record was young in both flows, so a fuller one could count for more later.
- **Counter**: The entries also feed the planner, and a named function would help the 39 plan-naming cases; this counts only copies where the entry was the last thing missing.
- **Impact on plan / report**: S5 earns little alone. Its value is in serving S6.

- **Library/API or file**: `docs/flows/reuse-before-copy/notes/run/duplicates-cleanup-2.md:219`
- **Source**: that line; the symbols looked up in each milestone's parent commit
- **Evidence-grade**: high
- **Finding**: More than a quarter of what the checks named, 39 of 142, was older on every side, so no measure in the milestone could have prevented it.
- **Details**: 23 of the 39 are in C and cleanup-2, whose checks were pointed at known copies. The `older` key does not separate these: it is true when any one copy was there before, which held for nearly every record.
- **Counter**: A few of these lines were rewritten in place by the milestone, and a stricter reader would count them as its own.
- **Impact on plan / report**: S13's target of two should count only copies the milestone wrote, and the check's record needs a key that says so.

Coverage: read all 21 duplicate-check notes of both flows whole but for their source lists, with the task rows, worker records and owner entries behind the copies. Counted: every record marked shipped, or listed by an older note under shipped code or configuration, plus copies 1 and 5 of milestone B, whose note has no such mark. The two later cleanup checks of the private project named none. Left out: the seven folder surveys, which look for old copies on purpose, and copies in tests or prose alone. No build or test was run, and the workers' transcripts were not read, so what a worker saw is inferred from its record. The private project's notes are not listed as sources, because its paths may not be named here.
