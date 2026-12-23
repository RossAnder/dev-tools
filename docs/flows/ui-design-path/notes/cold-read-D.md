Verdict: not as written; 9 unactionable points stop tasks 24, 25, 26, 27, 29 and 30, and 2 false premises stand in tasks 29 and 32. Tasks 23, 28 and 31 can be carried out as written.

```toml sources
read_at = "0f5da302a2a4502c2d8dc624ae134dfcbf22b042"
dirty = ["docs/flows/ui-design-path/design/records.md", "docs/flows/ui-design-path/design/direction.md", ".claude/flows/ui-design-path/tasks.toml"]

[[source]]
path = "docs/flows/ui-design-path/design/records.md"
claim = "the critique block, the run directory, reading a critique and the finished look, as the worker views inline them"

[[source]]
path = "docs/flows/ui-design-path/design/direction.md"
claim = "the milestone D section every task here cites"

[[source]]
path = ".claude/flows/ui-design-path/tasks.toml"
claim = "the specs of tasks 23 to 32, and of tasks 12 to 18, which build the verbs they call"

[[source]]
path = "claude/workflows/implement-milestone.js"
line = 375
claim = "start() launches a worker with no expected time or timeout, and the script has no such value anywhere"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 122
claim = "a launch-args task entry holds id, title, executor, needs, after, files, conflicts and builds, and no surface"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 288
claim = "gate base add refuses a --copy that names a directory and tells the caller to link it"

[[source]]
path = "docs/design/planning.md"
claim = "holds no mention of a layout step: no match for layout, mock or visual"

[[source]]
path = "claude/skills/flow-preflight/SKILL.md"
line = 64
claim = "the plan row runs checks 1 to 5, not check 6, the agent types"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 188
claim = "a lite worker returns failed when a text the task names is absent"
```

## Unactionable

1. **Task 24, the answer page (unproven look).** "answers.html shows each pair large and unlabelled, asks which is better ... and ends with one line to paste into the chat." The user meets this page in handover H1, but neither accept entry touches it: one renders the pairs and measures the clean siblings, the other counts briefs. Missing: a check that opens or drives the page, showing that it holds twelve unlabelled pairs and produces the line.

2. **Task 25, what a critic is given for a pair.** Contract C3 says the critic "reads its assignment from the surface-args verb and from nowhere else", and task 23 has it run `tomlctl plan emit surface-args`. Task 13 specifies that verb by `--slug --milestone --surface --round --reading`, over a surface in a flow's store. A test pair has a folder and a `brief.toml` and no flow, milestone or surface. Missing: how `ui-judge.js` hands over a brief, its candidates and the note path, and whether C3 has an exception for it.

3. **Task 25, the planted breaks are never launched.** "One critic per pair and order, 24 in all" is exactly twelve pairs twice. The pass mark also needs "every planted break blocked with no clean sibling blocked", and those breaks are task 24's separate "second list". Missing: whether the Workflow runs them, how many launches that adds, and what each critic compares. The accept check covers pairs only.

4. **Task 26, a verdict over more than two candidates.** The Workflow "starts one critic per surface and order over all the candidates": two or three directions plus today's screen, so up to four. The critique block allows `better` only as `a`, `b` or `none`, and `candidate` as `a` or `b`. Its note path, `<milestone>-<surface>-r<n>-<k>.md`, needs a round that directions do not have. Task 15's `critique open` and `critique read` cover rounds only. Missing: pairwise or all-at-once judging, the labels, the note path, and who lays the candidates out under neutral names. Task 23 writes the critic from the same two-candidate block.

5. **Task 27, when the surface record is written.** The detail puts "recording", which is `plan surface set`, last, after the user's stop. Before that stop it launches `ui-directions` with the critic's argument strings and builds the directions page. As specified, `surface-args --directions` takes a surface id and prints that surface's job and must-haves, and `plan page --kind directions` prints the proposed must-haves and parts. Neither spec names a source for them other than the store. Missing: whether a draft record is set before the launch and replaced after the pick.

6. **Task 27, how dependency folders are copied.** "The trees, made with `tomlctl gate base add --at` outside the repository, dependencies copied." The verb cannot copy a folder: `--copy` on a directory is refused with "link it with `--link`" (`tomlctl/src/gate/base.rs:288`), and `--overlay` links a wholly ignored directory. D13 forbids links, and no task's files include `base.rs`. Missing: the command that copies them, and who runs it.

7. **Task 29, how the Workflow knows a row builds a surface.** "implement-milestone.js gives a row with `surface` its longer expected time." The script sees only its launch args, and a task entry there has no `surface` key (`tomlctl/src/plan/emit.rs:122`). Task 13, which edits `emit.rs`, does not add one, and task 29 does not hold that file. Missing: the key, the task that adds it, and the time to use. False premise 1 is about the same sentence.

8. **Task 30, a critic call outside the two rounds.** After the gate the critic is called again for a surface whose capture changed, and after a `change` answer the new row's "builder gets one fresh critic round". Task 15 refuses "a round past 2", and the round is read from disk, so a builder that used both rounds cannot open another. `final/` is not a round either. Missing: how either call is opened, numbered and read.

9. **Task 30, the third answer.** "Or go back to the screen as it was." The `[[look]]` row's `answer` is only `land` or `change`, and `plan next` knows only those two. Missing: what is recorded, how the surface's files are put back, and what becomes of its row and the milestone's commit.

## False premises

1. **Task 29:** "implement-milestone.js gives a row with `surface` its longer expected time." The script has no expected time to lengthen. `start()` passes `agentType`, `schema`, `label` and `phase` (`claude/workflows/implement-milestone.js:375`), and a search of the file for `timeout`, `elapsed` and `expected` finds only note-path and task-id comparisons. The existing `expected_s` belongs to an accept check, not a worker. The other half of the sentence holds: the pool does keep rows that share files apart.

2. **Task 32:** "docs/design/planning.md: where it describes the layout step, say what replaced it." The document describes no layout step: `rg -c -i "layout|visual|mock" docs/design/planning.md` printed nothing and exited 1. The task's executor is `lite`, whose procedure returns `failed` when a text the task names is absent, so this can stop the task. The CLAUDE.md half is actionable.

## Check commands

Run on the present tree, before any milestone A to C work. Where a chain stops at a missing file, only its first failing part ran.

| Task | Command | Result |
|---|---|---|
| 23 | `grep -q '^context: fork' claude/skills/ui-critique/SKILL.md` | exit 2, file absent: the missing change |
| 23, 29 | `bash scripts/verify-shared-blocks.sh` | `shared-block parity: OK`, exit 0 |
| 23 | C3, `grep -rq 'emit surface-args' claude/skills/ui-critique` | exit 2, directory absent |
| 24 | the `brief.toml` count | exit 1, directory absent |
| 24 | `bash claude/skills/ui-capture/fixtures/self-test.sh` | not run: the script does not exist yet, task 1 makes it |
| 25 | `node --test claude/workflows/tests/ui-judge.test.mjs` | `Could not find ...`, exit 1 |
| 26 | `node --test claude/workflows/tests/ui-directions.test.mjs` | exit 1, file absent |
| 27 | first grep of the chain | exit 2, file absent |
| 28 | the whole check | exit 1 |
| 29 | `grep -q 'surface-loop.md' claude/agents/plan-worker-deep.md` | exit 1 |
| 29 | `node --test claude/workflows/tests/harness.test.mjs` | 51 pass, 0 fail |
| 29, 30 | C4, `grep -q 'new_patterns' tomlctl/src/plan/run_note.rs` | exit 1, task 16 adds it |
| 30 | first grep of the chain | exit 2, file absent |
| 31 | `grep -q 'finished-look.md' claude/skills/implement-engine/SKILL.md` | exit 1 |
| 32 | greps for `/design` and `ui-critic` in CLAUDE.md | exit 1 each |
| 28 to 31 | C5, `git diff --quiet HEAD -- <the four old files>` | exit 0 |

Checks that cannot tell the whole change from part of it:

- **Task 28:** the behaviour says "the engine, Write, elaboration and Open each reach the new reference", but the command reads SKILL.md, write-and-prove.md and elaborate.md only. It passes with open-and-challenge.md, prove.md and plan-cold-reader.md untouched.
- **Task 29:** the harness test passes today, as its `guard` kind says, so it shows the surface row only if the worker adds a case for it.
- **Task 32:** no check reads docs/design/planning.md.
- **C5 and the `git diff --quiet HEAD` parts of 28 and 31:** they compare with HEAD, so they pass again once an edit to an old file is committed.

## Noted, not counted

- **Task 31:** "check 6 names the new agents", but the `plan` row runs checks 1 to 5 only (`claude/skills/flow-preflight/SKILL.md:64`). Planning launches `direction-builder` and `ui-critic`, and nothing there would find them missing.
- **Tasks 23 and 26:** no model or effort is given for the new agents. The precedents, `ui-inspector.md` and `plan-worker-deep.md`, carry values a worker can take.

## Coverage

Read: the worker views and file lists of tasks 23 to 32. Also the specs of tasks 7, 9 and 12 to 18 and the outcomes of the other earlier tasks, only to check the verbs this milestone calls, since none of those verbs is built. Every task here cites `design/direction.md#milestone-d`.

Files read in whole or searched: the two plan workers, `ui-inspector.md`, `plan-cold-reader.md`, `implement-milestone.js`, the Workflow tests and their loader, `pi/tests/workflow-host.test.mjs`, `scripts/shared-blocks.toml`, `.claude/gates.toml`, `.claude/ui-capture.toml`, the plan and implement engine files the tasks name, `ui-layout.md`, `flow-preflight/SKILL.md`, `docs/design/planning.md`, `CLAUDE.md`, `gate/base.rs`, `plan/emit.rs` and the dispatch tests for skills and Workflows.

Not checked: the other notes under `notes/`, several of which these tasks cite as precedents, left unread to keep the reading cold; whether a forked skill returns to a builder as D4 says; the full suite and the dispatch tests, which are the gate's.
