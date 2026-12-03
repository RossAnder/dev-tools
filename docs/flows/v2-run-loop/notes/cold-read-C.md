Verdict: Milestone C is mostly carry-out-able as written, but three points stop it (tasks 38, 40 and 41 must fix links in files they are not allowed to touch) and one premise is false (task 38's `#feature-gate` anchor).

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = ["docs/flows/v2-run-loop/notes/context-budget.md"]

[[source]]
path = "claude/skills/tomlctl/references/review.md"
line = 31
claim = "links ../SKILL.md#rows-and-header-per-command, a subsection that task 38 moves out of SKILL.md"

[[source]]
path = "claude/skills/tomlctl/SKILL.md"
line = 229
claim = "the heading is 'Feature-gate with `tomlctl capabilities`', so its anchor is #feature-gate-with-tomlctl-capabilities, and no link targets #feature-gate"

[[source]]
path = "claude/skills/tomlctl/SKILL.md"
line = 258
claim = "the moved Feature-gate text links (#output-options) as a same-file anchor, which breaks once it is in references/capabilities.md"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 192
claim = "cites 'Check each fix row against the decisions' in gate.md, which is fix-path text that task 40 moves"

[[source]]
path = "claude/skills/implement-v2-engine/references/apply-rows.md"
line = 169
claim = "cites gate.md's 'Check each fix row against the decisions', which task 40 moves"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 54
claim = "cites gate.md for the last-round gate acceptance, which task 40 moves"

[[source]]
path = "claude/skills/implement-v2-engine/references/apply-rows.md"
line = 150
claim = "one of several links to drain.md step 6 (Replan) 'New tasks' outside task 41's files (also apply-rows.md:63,185,229,247,259)"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 173
claim = "links drain.md step 6 'New tasks', which task 41 moves"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 130
claim = "links drain.md step 6, which task 41 moves (also gate.md:152); gate.md is in task 40's files, not task 41's"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 164
claim = "section 6 Replan runs from line 164 to 316"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 76
claim = "the fix path starts at '### Fix rounds'; 'Two rounds at most' (162) and 'Past the last round' (170) are bold paragraphs, not headed sections"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 132
claim = "elaborate.md links write-and-prove.md#4a to #4d (lines 132, 152, 163, 215, 228), plus prose references to write-and-prove's outcome table, status table, 'Apply the results' and 'Relaunch' rule"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 257
claim = "section 4 Prove starts at line 257, 4c Cold read at 287, 4d at 413; sections 1 to 3 have no links into section 4"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 93
claim = "the Re-entry section starts at line 93 and runs to the end of the file (about 6K characters)"

[[source]]
path = "docs/flows/v2-run-loop/notes/context-budget.md"
line = 7
claim = "the four run paths with their before counts at 2c3bef58, which task 43 re-measures"
```

## Unactionable

1. **Task 38: the link to "Rows and header per command".** The Action says to move "Output options section (with Rows and header per command)" and to keep "every existing #output-options and #feature-gate anchor" resolving. But `claude/skills/tomlctl/references/review.md:31` links `../SKILL.md#rows-and-header-per-command`, and that subsection moves out. review.md is not in the task's files, and the constraint says "Touch no file outside this task's files". The direction (`design/direction.md#milestone-c`) says every anchor pointing into a moved section is updated. The worker would have to guess: leave the link broken, keep a stub `### Rows and header per command` heading in SKILL.md, or edit review.md against the constraint. Fix: add review.md to the files, or say to keep a stub heading.
   - A smaller related point: the Feature-gate text being moved links `(#output-options)` as a same-file anchor at SKILL.md:258 and :298, which breaks once the text sits in `references/capabilities.md`. Task 38's constraint says "Moved text is verbatim." with no exception for links, while tasks 39 to 42 and the direction allow link edits. A worker can probably resolve this from the direction, so I have not counted it.

2. **Task 40: links into the fix path from files outside the task.** The fix procedure that moves into gate-fix.md is cited from files task 40 may not touch:
   - `visual.md:192` and `apply-rows.md:169` cite "Check each fix row against the decisions" in [gate.md].
   - `finish.md:54` cites gate.md for the accepted last round.
   - `drain.md:248` cites "gate.md, step 7" for the shape of a gate-round fix task.

   The task's Detail mentions only the SKILL.md index. "Moved text is verbatim except links" and "Touch no file outside this task's files" leave the worker unable to update these citations, although the direction requires it. Also unstated: whether `run-milestone.md:258`'s list of references read from the snapshot needs gate-fix.md. That depends on how milestone B's D20 rewrite words it, and run-milestone.md is in no task of C.

3. **Task 41: "Update every link into drain.md's Replan section" contradicts the files list.** The links into drain.md step 6 sit almost entirely outside the task's files:
   - `apply-rows.md:63,150,185,229,247,259`
   - `visual.md:173`
   - `gate.md:130,152`, where gate.md belongs to task 40
   - `implement-v2-engine/SKILL.md:20`, which is in the files.

   The Detail orders those links updated, and the constraint forbids touching any of the files that hold them. The worker cannot do both. Fix: add apply-rows.md, visual.md and gate.md to task 41's files. They do not overlap any running C task, since 41 already needs 40.

Points I checked and did not count:
- Task 39: elaborate.md (in the files) also refers in prose, not links, to write-and-prove's "outcome table", "status table", "Apply the results", "Rerun a milestone's cold read" and "Relaunch" rule (elaborate.md:202, 209, 211, 289). plan-v2-engine/SKILL.md:111 names write-and-prove.md for the Relaunch rule. All of these move to prove.md or cold-read.md. The Action's "every link into the moved sections" can reasonably be read to cover them, and all of them sit in the task's files, but the accept check would not catch a stale prose reference.
- Task 40: the Action names "round-cap and past-the-last-round sections". At HEAD these are bold paragraphs inside `#### Mint the milestone's own failures` (gate.md:162, :170), not headed sections. Milestone B's task 22 rewrites gate.md before this runs. Read as "from `### Fix rounds` to the end of the file", the move is clear enough.
- Task 42: `tomlctl plan next` does not exist in the installed 0.28.0 (`error: unrecognized subcommand 'next'`). Milestone A adds it (D23) and reinstalls before C, so this is not a false premise at the time C runs. The pointers into the Re-entry section (run-milestone.md:77, finish.md:119, commands/implement-v2.md:38) say "the skill's Re-entry section", and the stub the task leaves still satisfies them.
- Task 43: the note names the four paths and their per-file counts, and the per-file names (carrier, SKILL, and so on) map onto real paths. The worker must decide which of the new files each path loads "after", for example whether plan-v2 standard loads prove.md and cold-read.md. The step tables after tasks 39 to 42 settle that.
- Task 38 size margin: removing the two sections (14,550 + 10,085) leaves about 24,535 characters before the stubs and the two new References lines. Tasks 5 and 14 in milestone B (both needs) also edit SKILL.md. The size under 26,000 is likely but not certain until B lands.

No task falls under "open look choice", "unproven look" or "no direction". None is a UI task, and each cites `design/direction.md#milestone-c`, whose section matches its spec.

## False premises

1. **Task 38: "every existing #output-options and #feature-gate anchor still resolves".** There is no `#feature-gate` anchor. The heading at `claude/skills/tomlctl/SKILL.md:229` is "Feature-gate with `tomlctl capabilities`", whose slug is `#feature-gate-with-tomlctl-capabilities`, and a search of `claude/` finds no link to either form. The impact is low, because keeping the heading text unchanged keeps whatever anchor exists. The anchor that does matter, `#rows-and-header-per-command` (unactionable point 1), is the one the task does not name.

## Check commands

Each was run on the present tree (HEAD 2c3bef58, before milestones A and B):

- 38: `test $(wc -c < claude/skills/tomlctl/SKILL.md) -lt 26000 && grep -q '^## Output options' claude/skills/tomlctl/SKILL.md` gave exit 1 (SKILL.md is 49,170 characters). It fails only for the missing change. It does not check that review.md:31's anchor still resolves.
- 39: `test -f claude/skills/plan-v2-engine/references/prove.md && ! grep -rq 'write-and-prove.md#4' claude/skills` gave exit 1 (no prove.md; elaborate.md holds 5 `write-and-prove.md#4` links). It discriminates, but does not check cold-read.md or the prose references.
- 40: `test -f .../references/gate-fix.md && grep -q 'gate-fix.md' .../SKILL.md` gave exit 1. It fails only for the missing change. It passes on any file with any mention, and does not check that gate.md lost the moved text or that outside links were updated.
- 41: `test -f .../references/replan.md && grep -q 'replan.md' .../SKILL.md` gave exit 1. Same weakness as 40, and it does not see the stale `drain.md, step 6` links.
- 42: `test -f .../references/reentry.md && grep -q 'reentry.md' .../SKILL.md` gave exit 1. Same weakness.
- 43: the four `grep -q` commands on `docs/flows/v2-run-loop/design/context-counts.md` gave exit 2 (`No such file or directory`). It fails for the missing file and checks only that the four path names appear, not the counts.

Coverage: I read the worker views and files lists of tasks 38 to 43. I checked these files: claude/skills/tomlctl/SKILL.md (headings, section sizes, anchors), claude/skills/tomlctl/references/{review,query,tasks,inputs}.md (links into SKILL.md), claude/skills/plan-v2-engine/{SKILL.md, references/write-and-prove.md, references/elaborate.md}, claude/skills/implement-v2-engine/{SKILL.md, references/gate.md, drain.md, visual.md, apply-rows.md, finish.md, run-milestone.md}, and docs/flows/v2-run-loop/notes/context-budget.md (named by task 43). I checked the files lists of needs 5 and 14.

I could not check what milestones A and B do to these files: tasks 5, 14, 22, 25, 26, 29 and 30 rewrite several of them before C runs. So section names, line numbers and the 26,000-character margin are as of HEAD. I read no other notes.
