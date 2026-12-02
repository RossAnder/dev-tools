Verdict: a worker could carry out milestone B as written except at four points: two in task 20, one in task 21 and one in task 24. Task 27 also rests on one false premise.

```toml sources
read_at = "c09a0935436e42e0ed84c676ba90ab4d31d8b027"
dirty = []

[[source]]
path = "claude/agents/verification.md"
line = 183
claim = "Block field list starts at outcome: and has no command: entry; tail: is a block field of today's returned text"

[[source]]
path = "claude/agents/verification.md"
line = 187
claim = "duration_s is the budget when there is no EXIT= line, a value cN.exit cannot supply"

[[source]]
path = "claude/agents/verification.md"
line = 90
claim = "Step 1a echoes EXIT/DUR to stdout and writes no cN.exit today"

[[source]]
path = "tomlctl/src/plan/gate_blocks.rs"
line = 160
claim = "Parser skips everything after tail:, so a tail-free blocks file parses the same"

[[source]]
path = "tomlctl/src/plan/run_gate.rs"
line = 833
claim = "tomlctl copies the non-pass log's tail itself (keep_tail)"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 56
claim = "Today the orchestrator writes the agent's returned text to a scratch file and passes it as --blocks"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 91
claim = "Base-rerun skip: lines go at the position of each left-out command, and a provisioning-failed block is replaced by a skip: line"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 266
claim = "held is a Set of exact fileKeys; canStart tests held.has"

[[source]]
path = "claude/skills/implement-v2-engine/references/run-milestone.md"
line = 47
claim = "Pre-flight says paths under docs/flows/<slug>/ are never listed"

[[source]]
path = "claude/skills/implement-v2-engine/references/drain.md"
line = 102
claim = "Audit reads one transcript dir per launch, kept in <scratch>/implement-<id>-<round>-transcripts.txt"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 61
claim = "Report rows, audit and handover rows included, are staged by hand today"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 94
claim = "finish reads commit-paths ignored once before recording the report"

[[source]]
path = "claude/skills/apply-v2-engine/SKILL.md"
line = 190
claim = "Project constraints step re-issues constraints with tasks update --ndjson"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 100
claim = "Flow-bound head is the newest stamp; scope is the union of stamped commits' files"

[[source]]
path = "claude/skills/review-v2-engine/references/triage-and-close.md"
line = 142
claim = "Convert paragraph today has no summary or schema rule"

[[source]]
path = "claude/skills/plan-v2-engine/references/elaborate.md"
line = 124
claim = "elaborate.md's only plan contract call adds new task ids to existing contracts' tasks, so it updates rows by id"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 51
claim = "The contract call is the exact string the task 27 accept check greps for, without --new"

[[source]]
path = "claude/commands/implement-v2.md"
line = 29
claim = "Carrier checks subcommands and features with two capabilities --get calls"

[[source]]
path = "claude/skills/review-v2-engine/references/plan-flow.md"
line = 38
claim = "plan-flow pre-flight checks a feature list by capabilities --get features"

[[source]]
path = "scripts/shared-blocks.toml"
line = 48
claim = "No shared block lists claude/agents/verification.md"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 933
claim = "Skill references are capped at 600 lines (write-and-prove.md is 499)"
```

## Unactionable

1. **Task 20: what does the agent return?** The Action says "return the contents of blocks.txt". The Detail says "Keep the tail out of blocks.txt" and "The returned text keeps today's format, so the v1 carriers that read the text are unaffected". Today's format puts a `tail:` field in every fail and timeout block (verification.md:193, example at :218). A worker cannot meet both rules. It has to choose between two options. The first is to return blocks.txt as it stands, which drops the tail for v1 carriers. The second is to return today's text with the tail, which is not "the contents of blocks.txt". The plan settles neither. It also says nothing on where `TANGENTIAL: flaky-test` lines go (in blocks.txt or only in the reply).
2. **Task 20: where entry.sh gets its values when there is no cN.exit.** The signature `entry.sh N <outcome> [retried/rerun lines]` takes the exit and duration from cN.exit. A timeout with no `EXIT=` line has no cN.exit (Step 1b on LAUNCH_FAILED or PENDING, verification.md:127). Its block needs `exit: none` and `duration_s: <the budget>` (verification.md:186-187), and entry.sh's arguments never carry the budget. The refused-mutation block (verification.md:163-169) has no cN.sh to copy the command from. For a transient retry, the plan also does not say whether entry.sh reads cN.exit or cNt.exit, or whether the log is cN or cNt. A worker would have to invent these cases.
3. **Task 21: placing the base-rerun skip: lines.** The Detail says the skip lines are "appended to blocks.txt before the call". gate.md:91 requires a `skip:` line "at the position of each command left out of the dispatch", with "the i-th entry answer[ing] the i-th failing command". Appending them at the end breaks that order whenever a left-out command is not last. gate.md:91 also says a whole-command rerun that failed before reaching its tests has its block replaced by a `skip:` line. Doing that means editing the agent-written file, which the same task forbids ("goes back to the verification agent, never to a hand edit"). The plan does not say how either case is handled. One option is a separate merged file built by a script. Another is to have the agent emit the skip lines.
4. **Task 24: the `--transcripts <dir>` value and the printed audit section.** A drain keeps one transcript dir per launch (`<scratch>/implement-<id>-<round>-transcripts.txt`, drain.md:102), and an invocation can launch several rounds. The single `--include audit --transcripts <dir>` call needs a rule for which dir, or whether several dirs are passed. The plan gives none. The task also says "Do not change how the report is printed" while it removes the hand steps that produce the audit and handover lines. It does not say where the printed `audit:` and `handovers:` sections now come from: the verb's output, or the drain's `agents audit` call that drain.md:115 still lists.

## False premises

1. **Task 27:** "elaborate.md's contract call write[s] new rows". elaborate.md:124-130 shows the only `plan contract` call (`--ndjson <scratch>/elaborate-contract.toml`) sits under "Then the edges and binds", which says "Add the new ids to ... each contract's `tasks`". So it updates existing contracts by id. With `--new` it would refuse every row, because each carries an `id`. The task's own rule ("Leave calls that update a row by id without --new") means elaborate.md needs no edit, yet the task lists it in Files. Adding `--new` there as the Action says would break elaboration's bind step.

## Check commands

The read-only forward greps, run at HEAD, all exited 1, so each one tells the before state from the after state:
- task 20 `grep -q 'entry.sh' … && grep -q 'blocks.txt' claude/agents/verification.md`: exit 1
- task 21 `grep -q 'blocks.txt' …/gate.md`: exit 1
- task 23 `grep -q -- '--preflight' …/run-milestone.md`: exit 1
- task 24 `grep -q -- '--include' …/report.md`: exit 1; `grep -q 'handover reopen' …/SKILL.md`: exit 1
- task 25 `grep -q -- '--constraint' claude/skills/apply-v2-engine/SKILL.md`: exit 1
- task 26 `grep -q 'capabilities --require' claude/skills/review-v2-engine/SKILL.md`: exit 1; `grep -q 'review schema finding' …/triage-and-close.md`: exit 1
- task 27 `grep -q 'plan contract --slug <slug> --ndjson <scratch>/contract.toml --new' …/write-and-prove.md`: exit 1. The current line (write-and-prove.md:51) is that string without ` --new`, so the check works.
- task 28 three-carrier grep: exit 1
- task 29 two-file grep: exit 1

Guard and gate checks:
- task 20 `bash scripts/verify-shared-blocks.sh`: printed `shared-block parity: OK`, exit 0. **This check cannot tell anything about this task.** No block in scripts/shared-blocks.toml lists claude/agents/verification.md, and the file holds no shared-block markers. It passes whatever the task does to the file. The constraint "Leave any shared-block markers ... byte-identical" is harmless but empty.
- task 22 `node --test claude/workflows/tests/harness.test.mjs`: `tests 27, pass 27, fail 0`. It is marked `forward` but passes on the present tree. It only discriminates once the worker adds the folder-overlap cases, so it does not prove the behaviour unless those tests are actually written.
- `cargo test … cli::dispatch::tests` (tasks 22-29): not run. It builds, and it is covered by the `dispatch-tests` gate. Line caps: skill references are capped at 600 lines (skills.rs:933) and SKILL.md bodies at 500. write-and-prove.md is 499 lines and task 27 adds at most 4; run-milestone.md is 307 and drain.md is 347. None of them is near its cap.

## Premises confirmed

- Task 20: Step 1a writes no cN.exit (verification.md:90), and the block field list starts at `outcome:` (:185). The parser skips lines after `tail:` (gate_blocks.rs:160-169), and run_gate.rs keep_tail copies the log tail itself.
- Task 21: gate.md:56 has the hand copy into `<scratch>/implement-<id>-<n>-gate.txt`.
- Task 22: `held` is a Set and `canStart` uses `held.has(fileKey(f))` (implement-v2-milestone.js:266-283). `claims::owns_folded` does not exist yet; milestone A task 1 creates it, and design/claims.md#ownership-rule gives the rule.
- Task 23: run-milestone.md:47 and drain.md:71 both say flow-doc paths are "never listed". The `--preflight` output comes from task 5's update to plan-engine.md, which the worker reads after milestone A.
- Task 24: report.md stages the audit and handover rows by hand. finish.md:94 reads `ignored` before recording. SKILL.md rule 7 has the handover rule.
- Tasks 25, 26, 28 and 29: the anchors exist as described (apply SKILL.md:190, review SKILL.md:75-78 and :100, triage-and-close.md:142, the carriers' `--get` checks). Every new feature name these tasks list matches task 19's FEATURES list. Task 19 says `--require` checks subcommands too, so the carriers can still check `plan` and `review` in the same call.
- Every task cites design/direction.md#milestone-b, and each spec follows that direction. No task touches a UI.

Coverage: I read the worker views and files for tasks 20-29. Files read: claude/agents/verification.md, implement-v2-engine gate.md, run-milestone.md, drain.md, report.md, finish.md and SKILL.md, implement-v2-milestone.js, harness.test.mjs (run only), apply-v2-engine SKILL.md, review-v2-engine SKILL.md, triage-and-close.md and plan-flow.md, review-v2-method SKILL.md, plan-v2-engine write-and-prove.md and elaborate.md, the five carriers, plus gate_blocks.rs, run_gate.rs, shared-blocks.toml and dispatch/tests/skills.rs. I read task 19's spec only to confirm feature names. Not checked: the behaviour milestone A's verbs will have (`lane-check --preflight` output, `run report --include`, the `--constraint` glob dialect), since that code does not exist yet; and the `cli::dispatch::tests` build.
