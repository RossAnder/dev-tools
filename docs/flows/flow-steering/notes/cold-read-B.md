Verdict: not yet as written; tasks 18, 19, 20, 22, 24, 25 and 26 can be carried out, and eight points stop tasks 21, 23, 27, 28 and 29 (seven unactionable, one false premise).

```toml sources
read_at = "b9b4ef9fde8f5deb500336fa1b63a0d0d4df05ee"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 73
claim = "The close offer runs before the flow-store commit; lines 87 and 89 put the close's writes in that commit"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 67
claim = "The step table places the close offer after the reconciles and before the flow-store commit"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 119
claim = "The Next rule and the close offer have no case for a run started from a checkpoint"

[[source]]
path = "claude/skills/apply-engine/SKILL.md"
claim = "Steps 3 and 5 settle the milestone id and the gate source for apply and settle milestones, and nothing does for cleanup"

[[source]]
path = "tomlctl/tests/flow_tracking_e2e.rs"
line = 340
claim = "A test outside task 29's files calls backlog add with --context"

[[source]]
path = "tomlctl/tests/output_options.rs"
line = 626
claim = "Cases outside task 29's files use --context and, at line 630, a context payload key"

[[source]]
path = "tomlctl/tests/backlog_read.rs"
line = 173
claim = "A test outside task 29's files uses --context with the kind flaky-test"

[[source]]
path = "tomlctl/tests/backlog_check_batch.rs"
line = 30
claim = "A test outside task 29's files uses --context"

[[source]]
path = "claude/commands/backlog.md"
line = 48
claim = "A request to change kind, area or summary is held for the user because no verb edits those"

[[source]]
path = "claude/skills/flow-contract-user-inputs/SKILL.md"
line = 156
claim = "The request rule declines content edits the carrier does not make, summaries among them"

[[source]]
path = "claude/skills/plan-engine/references/prove.md"
line = 15
claim = "The store check step lists which findings are expected; the task does not say what changes here"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 5
claim = "Says no flag moves a milestone back to deferred, which task 23 rightly calls wrong"

[[source]]
path = "docs/flows/flow-steering/design/planning.md"
line = 5
claim = "The criterion bullet form S<n>: is settled here, in a section task 23 does not cite"

[[source]]
path = "claude/commands/review.md"
line = 30
claim = "The review carrier's pre-flight holds no capability list"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 77
claim = "The review capability list is here"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"
line = 29
claim = "The capability test reads only the implement and apply carriers"

[[source]]
path = ".claude/flows/flow-steering/tasks.toml"
claim = "File lists and the milestone's gates"
```

## Unactionable

1. **Task 27, where the checkpoint sits against the close.** "Read plan checkpoint once after the flow-store commit" and "finish.md gains the step before Next and before the close offer" cannot both hold on the last milestone. Today the close offer comes before the flow-store commit (`finish.md:73`, `SKILL.md:67`), so that the close's writes land in it (`finish.md:87`, `:89`). Missing: whether the close offer moves after the flow-store commit, and then which commit takes the close's writes and the recorded report; or whether the last milestone reads the checkpoint facts earlier.

2. **Task 27, what a nested run does at its end.** An accepted checkpoint runs the settle, fix and cleanup milestones through this same engine with `--milestone`. The task says only that `reentry.md` ignores the open checkpoint in that case. It does not say whether the nested run's finish skips the checkpoint offer, the final cleanup round and the close offer. Read literally, a cleanup milestone run as the flow's last reaches all three again inside the checkpoint. Also missing: how a fresh session tells a `--milestone` run "from inside one" from one the user typed while a checkpoint is open.

3. **Task 27, how the cleanup milestone is made.** "cleanup.md turns the queue into one gated support milestone", with "the flow's usual gates". Missing: its id form, and where the gates come from. The apply engine settles both for its own milestones (steps 3 and 5: `apply-<n>`, and the gates of the latest milestone that has any plus the project's commands). The task does not say to reuse that rule, and a flow's milestones can carry different gates.

4. **Task 29, the files list is too short for its outcome.** Removing `--context` and the `context` key breaks tests the task does not hold, and its constraint forbids touching them:
   - `tomlctl/tests/flow_tracking_e2e.rs:340`, which is in no task's files in either milestone;
   - `tomlctl/tests/output_options.rs:626` and `:630`;
   - `tomlctl/tests/backlog_read.rs:173` and `:217`;
   - `tomlctl/tests/backlog_check_batch.rs:30`.

   Earlier tasks hold the last three files and may convert these calls, but nothing read here says they do. The full suite is a gate of this milestone, so whatever is left fails there.

5. **Task 21, user input records.** Two routes are left open in `commands/backlog.md` and the user-inputs contract, which the task lists as an edit without saying what changes in it.
   - A request to change `kind`, `area` or `summary` is held for the user "because no verb edits those" (`commands/backlog.md:48`; `flow-contract-user-inputs/SKILL.md:156`). Content fields become editable, so that reason is gone. Missing: whether such a request is now applied, or still put to the user.
   - The empty-answer rule posts the options promote, dismiss, resolve and keep open (`commands/backlog.md:86`). Missing: whether take and park join them, and what the drain does with a park answered without a reason.

6. **Task 23, the form of a numbered criterion.** "criteria are numbered" does not give the form. The checker needs each bullet to open `S<n>:`, with numbers never reused. That is settled in `design/planning.md`, section "Criteria and milestones", but the task cites only "Deciding what belongs". Citing the first section as well closes this.

7. **Task 23, `prove.md`.** It is listed as an edit, and the detail covers Open, Design, Approve, the follow-up milestone and elaboration, with nothing for Prove. Missing: what changes there. The likely answer is how to settle the new findings (a milestone serving nothing, an unknown criterion, unnumbered criteria), which are also in the uncited section.

## False premises

1. **Task 28: "Add each feature to the carriers whose engine uses it", with `claude/commands/review.md` listed as an edit.** That carrier has no capability list. Its pre-flight (`review.md:30`) only invokes the `tomlctl` skill. The list is in `claude/skills/review-engine/SKILL.md:77`, which task 25 holds and is not told to change. As written, `review_unreviewed` is never required, and a stale binary fails on the flag during a review. The line belongs in task 25.

Premises that held: `plan milestone update --defer` exists, so the sentence task 23 calls wrong (`elaborate.md:5`) is wrong; `plan milestone add --before` exists; the apply steps task 24 names exist as described; every existing file the tasks edit exists.

## Check commands

Run on the present tree, which is before milestone A. "Fails as expected" means non-zero only because the change is missing.

| Task | Check | Printed |
|---|---|---|
| 18 | `--touching` in `in-a-flow.md` (first clause) | exit 2, no such file; fails as expected |
| 18 | capture skill: `backlog seen`, `read-first`, no `likely-duplicate` | exit 1; fails as expected |
| 18 | `references/in-a-flow.md` in the capture skill | exit 1; fails as expected |
| 19 | new verbs and filters | exit 1; fails as expected |
| 19 | no removed spelling | exit 1, hits from `backlog-edit.md:37`; fails as expected |
| 20 | `--serves` in `plan-milestone.md` (first clause) | exit 1; fails as expected |
| 21 | `--unsorted` in `backlog.md` (first clause) | exit 1; fails as expected |
| 21 | `ready` present and `kind = annoyance` absent | exit 1, on the second clause only |
| 22 | no retired kind in the agents | exit 1, hits from `implement-deep.md:103`; fails as expected |
| 22 | `bash scripts/verify-shared-blocks.sh` | exit 0, `shared-block parity: OK` (a guard) |
| 23 | `--serves` in `write-and-prove.md` (first clause) | exit 1; fails as expected |
| 23 | `in-a-flow.md` in `open-and-challenge.md` | exit 1; fails as expected |
| 23 | `grep -qi 'reshape' elaborate.md` | exit 0 already |
| 24 | `from a checkpoint` (first clause) | exit 1; fails as expected |
| 25 | `--unreviewed`; `checkpoint` | exit 1 each; fail as expected |
| 26 | `in-a-flow.md` (first clause) | exit 1; fails as expected |
| 26 | no removed spelling | exit 1, hit at `finish-reentry.md:16`; fails as expected |
| 27 | `checkpoint` in `reentry.md` | exit 1; fails as expected |
| 27 | `grep -q 'dropped' run-milestone.md` | exit 0 already |
| 28 | `plan_checkpoint` in `implement.md`; `checkpoint` in `CLAUDE.md` | exit 1 each; fail as expected |
| 29 | no `context_file` in the CLI types | exit 1; fails as expected |
| 29 | premise, no documented `--context` | exit 1, hits only in files tasks 19 and 26 hold |
| C2 | at least five files link the procedure | exit 1; fails as expected |

Three checks prove less than they claim:

- **Task 23, elaboration covers a reshaped milestone:** passes now, on "reshapes" at `elaborate.md:20`, `:24` and `:131`.
- **Task 27, a dropped milestone counts as finished:** passes now, on the launch args' `dropped` key at `run-milestone.md:199` and `:203`.
- **Task 21, clearing goes by need:** `grep -q 'ready'` matches "already" at `backlog-clear/SKILL.md:77`, so only the absence clause tests anything.

## Coverage

Tasks read: 18 to 29, each by its worker view and file list.

Files read in full or at the parts the tasks name: the capture, clear, user-inputs and apply skills; both backlog commands; the implement engine's `SKILL.md`, `finish.md`, `finish-reentry.md`, `reentry.md` and `report.md`. Searched rather than read through: the rest of the implement engine's listed references, the plan and review engines' listed files, the agents, the carriers, the tomlctl reference pages and task 29's sources and tests.

Beyond the worker's material, I read the opening of `design/planning.md` and searched the task store for milestone A's feature names and file lists, to see whether names used here will exist. They are planned there under the same names. No other note was opened.

Not checked: anything that needs milestone A's binary, since 0.31.0 is installed. That covers the new verbs' flags, output and refusals, on which tasks 18 to 27 rely. Task 28's capability test and task 29's `backlog_write` test build the crate and were left to the gate. A full test run after milestone A would settle which tests in point 4 still use the old spellings.
