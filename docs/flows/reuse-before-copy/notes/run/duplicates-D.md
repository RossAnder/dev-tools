Verdict: Twenty duplicates: thirteen already tell a reader or do different things, the worst being the verifier instruction (`claude/skills/review-engine/references/agent-waves.md:76` against `claude/workflows/review-pipeline.js:76`), and seven more repeat a rule or a helper in shipped code.

```toml sources
read_at = "8f29d8f6a19acbe6593c4edf90710602c3ed4304"
dirty = [
  "claude/skills/commit-conventions/SKILL.md",
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/questions.md",
  "claude/skills/implement-engine/references/replan.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/review-engine/references/agent-waves.md",
  "claude/skills/review-lenses/checks/two-control-probe.md",
  "claude/skills/review-lenses/lenses/plan-executor.md",
  "claude/skills/review-lenses/lenses/plan-grounding.md",
  "claude/skills/review-lenses/methods/dry-run.md",
  "claude/skills/review-method/SKILL.md",
  "claude/skills/review-method/references/plan-records.md",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/backlog.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/workflows/implement-visual.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/review-pipeline.js",
  "tomlctl/README.md",
  "tomlctl/src/agents/audit.rs",
  "tomlctl/src/backlog/evidence.rs",
  "tomlctl/src/flow/active.rs",
  "tomlctl/src/gate/runner/mod.rs",
]

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 76
claim = "verifierAsk, the instruction both Workflows now give a verifier; caught is at 356, the hand-written catches at 211 and 241, the two reproduce prompts at 159 and 194"

[[source]]
path = "claude/skills/review-engine/references/agent-waves.md"
line = 76
claim = "The fallback's verifier instruction is the old wording; lines 142 and 146 describe the index's escalations as they were before the change"

[[source]]
path = "claude/skills/review-lenses/lenses/plan-executor.md"
line = 74
claim = "An accept check no correct implementation can pass is critical"

[[source]]
path = "claude/skills/review-lenses/checks/two-control-probe.md"
line = 59
claim = "A probe verdict of broken is a critical defect; line 62 makes a healthy entry a coverage-note line"

[[source]]
path = "claude/skills/review-method/references/plan-records.md"
line = 131
claim = "The worked row for a broken probe carries severity major"

[[source]]
path = "claude/skills/review-method/references/finding-kinds.md"
line = 44
claim = "The worked row for a check that runs a test no task creates carries severity major"

[[source]]
path = "claude/skills/commit-conventions/SKILL.md"
line = 146
claim = "Step 5: each -m value in single quotes, never double quotes"

[[source]]
path = "claude/skills/implement-engine/references/finish.md"
line = 49
claim = "A commit template with a double-quoted message, as at line 121"

[[source]]
path = "claude/skills/implement-engine/references/run-milestone.md"
line = 34
claim = "A commit template with a double-quoted message"

[[source]]
path = "claude/skills/plan-engine/references/elaborate.md"
line = 373
claim = "A commit template with a double-quoted message"

[[source]]
path = "claude/skills/implement-engine/SKILL.md"
line = 65
claim = "The Visual pass row reads any gate acceptance as a settled gate, as does line 66; the Commit row at line 70 does not"

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 154
claim = "After an acceptance, go on only once gate_passed is true"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1319
claim = "check_accept takes a command as the run holds it or as the full command it stands for, for every kind"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 211
claim = "Says accept and extra-round name a command of the run; line 212 gives the wider form for base alone; line 250 states what the audit allows"

[[source]]
path = "claude/skills/implement-engine/references/drain.md"
line = 47
claim = "The done row lists deviations, a handover and a granted request, and no question; line 145 names the commands that are always breaches"

[[source]]
path = "claude/skills/implement-engine/references/questions.md"
line = 132
claim = "A done row can have a question that the drain must settle"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 457
claim = "A judged segment is allowed when it matches an accept check, with no exception for index changes or kills by name"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 1405
claim = "A trailing backslash is tested by hand, 12 lines above the call to line_goes_on; normalise is at 1123 and the default patterns at 26"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 1393
claim = "line_goes_on answers whether a line goes on with the next; shell_word is at 1826"

[[source]]
path = "tomlctl/src/backlog/ids.rs"
line = 29
claim = "ID_WIDTHS is 8, 10, 12, 14, 16"

[[source]]
path = "tomlctl/src/cli/types/backlog.rs"
line = 714
claim = "The help of backlog evidence dir says ids widen from 8 to 10 to 12"

[[source]]
path = "claude/skills/tomlctl/references/backlog.md"
line = 491
claim = "The widths in prose, all five"

[[source]]
path = "claude/skills/implement-engine/references/replan.md"
line = 75
claim = "How a widened row and a holder of its file are ordered; line 132 and line 138 order a minted row"

[[source]]
path = "claude/skills/review-method/SKILL.md"
line = 189
claim = "The coverage note holds counts only; a clean check is never a line of its own"

[[source]]
path = "claude/skills/review-lenses/methods/dry-run.md"
line = 18
claim = "Calls a confirmed premise a coverage-note line, where line 24 counts it"

[[source]]
path = "claude/skills/review-lenses/lenses/plan-grounding.md"
line = 51
claim = "Calls each confirmation a coverage-note line"

[[source]]
path = "tomlctl/README.md"
line = 69
claim = "Summarises the audit's default patterns, as line 490 does, without the evaluated scripts and the tree copies"

[[source]]
path = "claude/skills/tomlctl/references/agents.md"
line = 115
claim = "The full list of default patterns; line 166 adds the two checks made in code"

[[source]]
path = "tomlctl/src/backlog/evidence.rs"
line = 73
claim = "dir_for refuses an id that is not one path component"

[[source]]
path = "tomlctl/src/plan/open.rs"
line = 174
claim = "backlog_rows makes the same refusal with the same message"

[[source]]
path = "tomlctl/src/store_guard.rs"
line = 118
claim = "fold drops `.` and lets `..` pop"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 712
claim = "quote accepts the same bare characters as shell_word"

[[source]]
path = "tomlctl/src/flow/active.rs"
line = 408
claim = "upsert_entry drops a flow's rows and puts one back at the first's place; touch does the same at 617"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 122
claim = "cap cuts a text to a limit and ends it in a mark; the escalation block writes the same cut out at 111"

[[source]]
path = "claude/workflows/plan-review.js"
line = 81
claim = "The other carrier of the shared block that holds verifierAsk"
```

```toml duplicates
[[duplicate]]
what = "The instruction a review verifier is given"
copies = ["claude/skills/review-engine/references/agent-waves.md:76", "claude/workflows/review-pipeline.js:76", "claude/workflows/plan-review.js:81"]
home = "claude/workflows/review-pipeline.js"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "How an escalation is counted, trimmed and cut in a review wave's index"
copies = ["claude/skills/review-engine/references/agent-waves.md:142", "claude/skills/review-engine/references/agent-waves.md:146", "claude/workflows/review-pipeline.js:55"]
home = "claude/workflows/review-pipeline.js"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The severity of an accept check that cannot pass"
copies = ["claude/skills/review-lenses/lenses/plan-executor.md:74", "claude/skills/review-lenses/checks/two-control-probe.md:59", "claude/skills/review-method/references/plan-records.md:131", "claude/skills/review-method/references/finding-kinds.md:44"]
home = "claude/skills/review-lenses/lenses/plan-executor.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "How a commit message is quoted for the shell"
copies = ["claude/skills/commit-conventions/SKILL.md:146", "claude/skills/implement-engine/references/finish.md:49", "claude/skills/implement-engine/references/finish.md:121", "claude/skills/implement-engine/references/run-milestone.md:34", "claude/skills/plan-engine/references/elaborate.md:373"]
home = "claude/skills/commit-conventions/SKILL.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "When a milestone's gate counts as settled, so that the next step may run"
copies = ["claude/skills/implement-engine/SKILL.md:65", "claude/skills/implement-engine/SKILL.md:66", "claude/skills/implement-engine/SKILL.md:70", "claude/skills/implement-engine/references/gate-fix.md:154"]
home = "claude/skills/implement-engine/references/gate-fix.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "How a gate acceptance may name a command"
copies = ["claude/skills/tomlctl/references/plan-run.md:211", "claude/skills/tomlctl/references/plan-run.md:212", "tomlctl/src/plan/gate/record.rs:1319"]
home = "tomlctl/src/plan/gate/record.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Which rows the drain settles a worker's question for"
copies = ["claude/skills/implement-engine/references/drain.md:47", "claude/skills/implement-engine/references/drain.md:49", "claude/skills/implement-engine/references/questions.md:132"]
home = "claude/skills/implement-engine/references/questions.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "Which audited commands are a breach even when an accept check names them"
copies = ["claude/skills/implement-engine/references/drain.md:145", "claude/skills/tomlctl/references/plan-run.md:250", "tomlctl/src/plan/run_report.rs:457"]
home = "tomlctl/src/plan/run_report.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "Whether a shell line goes on with the next"
copies = ["tomlctl/src/agents/audit.rs:1405", "tomlctl/src/gate/runner/mod.rs:1393"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The widths a backlog id widens through on collision"
copies = ["tomlctl/src/cli/types/backlog.rs:714", "claude/skills/tomlctl/references/backlog.md:491", "tomlctl/src/backlog/ids.rs:29"]
home = "tomlctl/src/backlog/ids.rs"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "How a row that gains a file is ordered against a later milestone's row holding it"
copies = ["claude/skills/implement-engine/references/replan.md:75", "claude/skills/implement-engine/references/replan.md:138"]
home = "claude/skills/implement-engine/references/replan.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "What the coverage note says of a check that came out clean"
copies = ["claude/skills/review-method/SKILL.md:189", "claude/skills/review-lenses/checks/two-control-probe.md:62", "claude/skills/review-lenses/methods/dry-run.md:18", "claude/skills/review-lenses/lenses/plan-executor.md:39", "claude/skills/review-lenses/lenses/plan-executor.md:47", "claude/skills/review-lenses/lenses/plan-grounding.md:51"]
home = "claude/skills/review-method/SKILL.md"
class = "differs"
shipped = false
older = true

[[duplicate]]
what = "What agents audit reports by default"
copies = ["tomlctl/README.md:69", "tomlctl/README.md:490", "claude/skills/tomlctl/references/agents.md:115", "tomlctl/src/agents/audit.rs:26"]
home = "claude/skills/tomlctl/references/agents.md"
class = "differs"
shipped = true
older = true

[[duplicate]]
what = "The header, payload keys, record command and return schema of a reproduce prompt"
copies = ["claude/workflows/review-pipeline.js:159", "claude/workflows/review-pipeline.js:194"]
home = "claude/workflows/review-pipeline.js"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "The rule that a backlog id is one path component, with its refusal"
copies = ["tomlctl/src/backlog/evidence.rs:73", "tomlctl/src/plan/open.rs:174"]
home = "tomlctl/src/backlog/evidence.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Folding `.` and `..` out of a path without reading the disk"
copies = ["tomlctl/src/store_guard.rs:118", "tomlctl/src/agents/audit.rs:1123"]
home = "tomlctl/src/store_guard.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Quoting one word for the shell, with the characters that need no quotes"
copies = ["tomlctl/src/gate/runner/mod.rs:1826", "tomlctl/src/plan/task_check.rs:712"]
home = "tomlctl/src/gate/runner/mod.rs"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Replacing all of a flow's registry rows with one, at the first row's place"
copies = ["tomlctl/src/flow/active.rs:408", "tomlctl/src/flow/active.rs:617"]
home = "tomlctl/src/flow/active.rs"
class = "rule-twice"
shipped = true
older = false

[[duplicate]]
what = "Cutting a text to a limit so that it ends in a mark"
copies = ["claude/workflows/implement-visual.js:111", "claude/workflows/implement-visual.js:122"]
home = "claude/workflows/implement-visual.js"
class = "rule-twice"
shipped = true
older = true

[[duplicate]]
what = "Turning a thrown agent into a return, by hand beside the caught helper"
copies = ["claude/workflows/review-pipeline.js:211", "claude/workflows/review-pipeline.js:241", "claude/workflows/review-pipeline.js:356"]
home = "claude/workflows/review-pipeline.js"
class = "passed-over"
shipped = true
older = true
```

## Answer

The numbers are places in the block above.

- **Already different (1 to 13).** Every reported place except the five review findings is here, and each holds. Six are new: the wave index (2), always-breaches (8), the line-continuation test (9), the id widths (10), the order of rows holding a file (11) and the audit defaults (13). The clean-check wording (12) is new too.
- **A rule twice in shipped code (14 to 19).** F173, F309, F371 and F430 hold as reported. New are the two row replacements in `flow/active.rs` (18), both written by this change, and the cut with a mark (19).
- **A helper passed over (20).** F171 holds. `caught` must move above the reproduce branch, since a `const` cannot be used before its line.
- Most worth fixing first: 1, 4, 5 and 9, where following or running the weaker copy gives a wrong result.
- Least certain: 11 and 13, whose Counter lines say why.
- The text repeated by the `SHARED-BLOCK` markers in the Workflows is held equal by `scripts/shared-blocks.toml` and is not counted.

## Findings

- **Library/API or file**: 1. `claude/skills/review-engine/references/agent-waves.md:76`, Verifier prompt
- **Source**: read against `verifierAsk`, `claude/workflows/review-pipeline.js:76`
- **Evidence-grade**: high
- **Finding**: the fallback still carries the instruction the Workflows dropped; replace it with the text of `verifierAsk`
- **Details**: The page says the instruction is the Workflow's, yet it keeps the `blocked_on` paragraph, and line 81 the panel-seat sentence. The Workflow's is better: `claude/agents/review-verifier.md` already owns the unblock procedure. The page's `batch:` line at 73 also lacks the `defect` kind that line 120 dispatches.
- **Counter**: The fallback would need the longer text if its agent ran without its own body, which nothing suggests.
- **Impact on plan / report**: fix row on agent-waves.md

- **Library/API or file**: 2. `claude/skills/review-engine/references/agent-waves.md:142` and `:146`, The wave index
- **Source**: `collectEscalation`, `claude/workflows/review-pipeline.js:55-67`, and `escalated` at 458-460
- **Evidence-grade**: high
- **Finding**: the page says an escalation is returned as it came, cut to 2000 characters, and that every entry counts; the script now trims, drops blank ones, counts only the kept ones and ends a cut text in ` [cut]`
- **Details**: The script's is better, since a reader can see that a text was cut. Bring both lines of the page in step, in the same row as 1.
- **Counter**: Harmless if nobody compares a fallback index with a Workflow one, but the page promises one shape for both.
- **Impact on plan / report**: joins 1

- **Library/API or file**: 3. `claude/skills/review-method/references/plan-records.md:131` and `finding-kinds.md:44`
- **Source**: `plan-executor.md:74`; `two-control-probe.md:59`
- **Evidence-grade**: high
- **Finding**: both worked rows rate a check that runs a missing test `major`, where the lens and the probe check say `critical`; set both to `critical`
- **Details**: The row in plan-records.md even cites a probe verdict of `broken`, which two-control-probe.md maps to `critical` by name. The lens is the better copy, because it gives the reason. finding-kinds.md is outside this change's files.
- **Counter**: It would be `major` only if the task could still be executed as written, and the row says the command fails.
- **Impact on plan / report**: two one-word edits

- **Library/API or file**: 4. `claude/skills/implement-engine/references/finish.md:49`, Commit
- **Source**: `claude/skills/commit-conventions/SKILL.md:146`, Step 5
- **Evidence-grade**: high
- **Finding**: four commit templates print `-m "<message>"`, the form Step 5 now forbids; write them with single quotes and leave the rule to Step 5
- **Details**: In double quotes bash runs a name in backticks, so it drops out of the message. Step 5 is the better copy.
- **Counter**: An agent that loads the skill first may requote the template by itself.
- **Instances**: finish.md:49, finish.md:121, run-milestone.md:34, elaborate.md:373; swept with `commit -m` and `-m "` over `claude/` and `CLAUDE.md`; complete
- **Impact on plan / report**: one row over three files

- **Library/API or file**: 5. `claude/skills/implement-engine/SKILL.md:65`, step table
- **Source**: line 70 of the same table; `gate-fix.md:154`; `finish.md:25`
- **Evidence-grade**: high
- **Finding**: the Visual pass and Finished look rows take any acceptance as a settled gate, while the Commit row asks for `gate_passed` or a step past the gate; give both rows the Commit row's test
- **Details**: After an acceptance that leaves a held command owed, the Visual pass row does not skip, though gate-fix.md says to run the held command first. The Finished look row is saved by its last clause, which asks `plan next`. The Commit row is the better copy.
- **Counter**: An engine that always follows `plan next` never reads the weaker rows.
- **Impact on plan / report**: two table cells

- **Library/API or file**: 6. `claude/skills/tomlctl/references/plan-run.md:211`, Gate acceptances
- **Source**: `names` in `check_accept`, `tomlctl/src/plan/gate/record.rs:1319-1322`, used for every kind at 1387
- **Evidence-grade**: high
- **Finding**: the page allows the full command of a narrowed entry for `base` alone, where the code allows it for all three kinds; move that sentence above both bullets
- **Details**: The code is right, since a waiver by full command matches later runs of either scope.
- **Counter**: None found; the closure is not guarded by kind.
- **Impact on plan / report**: one sentence moves

- **Library/API or file**: 7. `claude/skills/implement-engine/references/drain.md:47`, status table
- **Source**: `questions.md:132-142`
- **Evidence-grade**: high
- **Finding**: the drain's table sends only a `parked` row to questions.md, which now also settles a question on a `done` row; add that case to the `done` row, with the link
- **Details**: The `done` cell says to do nothing unless there are deviations, a handover or a granted request, so an open question on such a row can stay open. questions.md is the better copy.
- **Counter**: The orchestrator that relayed the question knows it exists; one in a later session does not.
- **Impact on plan / report**: one table cell

- **Library/API or file**: 8. `claude/skills/implement-engine/references/drain.md:145`, What the run's agents ran
- **Source**: `Allowed::segment` and `accepts`, `tomlctl/src/plan/run_report.rs:457-474`; `plan-run.md:250`
- **Evidence-grade**: high
- **Finding**: the drain now calls an index-changing git command, a kill by name and an evaluated `scripts/` import breaches whatever check they match, but the verb records one as allowed when an accept check holds it, and plan-run.md says so
- **Details**: The drain's rule is the better one, as no check should license those. The verb already has such an exception for tree copies, in `Allowed::breach`. Put this one beside it and correct plan-run.md.
- **Counter**: It never shows if no accept check ever holds such a command.
- **Impact on plan / report**: needs a small code change with a test

- **Library/API or file**: 9. `tomlctl/src/agents/audit.rs:1405`, `without_heredoc_bodies`
- **Source**: `Nesting::line_goes_on`, `tomlctl/src/gate/runner/mod.rs:1393`, called at `audit.rs:1417`
- **Evidence-grade**: medium
- **Finding**: one loop asks twice whether a line goes on, once by a trailing backslash and once through `line_goes_on`; ask `line_goes_on` once
- **Details**: The hand test takes an escaped backslash, or one ending a comment, for a continuation. A shell named on that line then keeps the body of a heredoc on the next. `line_goes_on` is better; the change's own tests cover both cases for the delimiter but not for `start`. It also counts an open quote, so `start` would then span a quoted line break.
- **Counter**: Wrong only towards a false lead, never a hidden command; I read the code and did not run a case.
- **Impact on plan / report**: small edit; the guard's tests decide whether the quoted case may join

- **Library/API or file**: 10. `tomlctl/src/cli/types/backlog.rs:714`, `EvidenceOp::Dir`
- **Source**: `ID_WIDTHS`, `tomlctl/src/backlog/ids.rs:29`
- **Evidence-grade**: high
- **Finding**: the verb's help still says ids widen from 8 to 10 to 12; say only that they widen on collision
- **Details**: This change made that edit in `evidence.rs` and corrected `backlog.md:491`, and missed this copy. The constant is the home.
- **Counter**: None; the constant goes to 16.
- **Impact on plan / report**: one doc comment outside the change's files

- **Library/API or file**: 11. `claude/skills/implement-engine/references/replan.md:75` and `:138`
- **Source**: the two sections, read together
- **Evidence-grade**: medium
- **Finding**: a widened row parks when a later milestone's row has started on the file, while a minted row just adds itself to that holder's `needs`; state the order once and let "New tasks" point to it
- **Details**: The reason given for parking, that this milestone's commit would sweep in the other row's edits, holds for a minted row too. The widening list is the better copy. The cases for a pending holder and an existing path agree.
- **Counter**: A minted row may be meant to go on regardless, since parking it would leave a gate failure unfixed; the page does not say so.
- **Impact on plan / report**: confirm the intent before the edit

- **Library/API or file**: 12. `claude/skills/review-lenses/checks/two-control-probe.md:62`, healthy
- **Source**: `claude/skills/review-method/SKILL.md:189`
- **Evidence-grade**: high
- **Finding**: the method says a clean check is a count and never a line of its own, and these pages still ask for a coverage-note line each; write "counted in the coverage note"
- **Details**: The change moved the Coverage sections to counts but left these lines, so dry-run.md disagrees with itself at 18 and 24. The method is the better copy.
- **Counter**: The method's precedence rule lets the cap win over a per-item ask, which limits the harm.
- **Instances**: in the changed files, two-control-probe.md:62, dry-run.md:18, plan-executor.md:39 and :47, plan-grounding.md:51; elsewhere under `review-lenses/lenses/`, test-pruning.md:41, doc-drift.md:42, plan-dependencies.md:40, test-gaps.md:47, ripple.md:53, seams.md:37, diagnostics-dx.md:40, plan-risk.md:43, plan-premortem.md:37, feasibility.md:38; swept with `coverage-note line`; complete for that wording
- **Impact on plan / report**: one edit shape over fourteen files

- **Library/API or file**: 13. `tomlctl/README.md:69` and `:490`, agents audit
- **Source**: `DEFAULT_PATTERNS`, `tomlctl/src/agents/audit.rs:26-42`; `agents.md:115` and `:166`
- **Evidence-grade**: medium
- **Finding**: both README lines say what is reported by default and leave out evaluated `scripts/` imports, copies of the tree and builds outside it; link to agents.md for the list
- **Details**: The change rewrote both lines and is closer than before. agents.md is the better copy.
- **Counter**: A one-line summary may leave things out, if it is read as one.
- **Impact on plan / report**: optional; two lines

- **Library/API or file**: 14. `claude/workflows/review-pipeline.js:159` and `:194`, the reproduce prompts (F173)
- **Source**: read side by side
- **Evidence-grade**: high
- **Finding**: the header, the payload keys, the record command, the ban on other edits and the return schema are each written twice; build both prompts from shared parts as F173 says
- **Details**: The change shared only the `ledger:` line. Neither copy is better. How each agent judges, and that the checker writes only its `gone` lines, stay apart.
- **Counter**: Keep them apart only if the two agents' payloads were meant to differ; `review reproduce` reads one shape.
- **Impact on plan / report**: closes F173

- **Library/API or file**: 15. `tomlctl/src/plan/open.rs:174`, `backlog_rows` (F309)
- **Source**: `dir_for`, `tomlctl/src/backlog/evidence.rs:73`
- **Evidence-grade**: high
- **Finding**: the same test and the same message stand in both; split the check out of `dir_for` and call it
- **Details**: `evidence.rs` is better, since its comment says why the separators are tested by hand. `backlog/query.rs` already goes through `dir_for`.
- **Counter**: None; both guard a hand-edited id used as a file name.
- **Impact on plan / report**: closes F309; `backlog/mod.rs` must make the module visible

- **Library/API or file**: 16. `tomlctl/src/agents/audit.rs:1123`, `normalise` (F371)
- **Source**: `fold`, `tomlctl/src/store_guard.rs:118`
- **Evidence-grade**: high
- **Finding**: two bodies with the same behaviour; make `fold` visible to the crate and call it
- **Details**: `fold` is better, as it takes a base and any components. `resolve` in the same file needs both.
- **Counter**: None found; a `..` with nothing to pop is kept by both.
- **Impact on plan / report**: closes F371

- **Library/API or file**: 17. `tomlctl/src/plan/task_check.rs:712`, `quote` (F430)
- **Source**: `shell_word`, `tomlctl/src/gate/runner/mod.rs:1826`
- **Evidence-grade**: high
- **Finding**: both leave the same characters bare and quote the rest alike; keep `shell_word`
- **Details**: The sets are `_-./:=@%+,` and `_./-+@%:,=` beside letters and digits, which are equal. `shell_word` has the doc comment, and its module owns how a shell word is read.
- **Counter**: `quote` in `plan/probes.rs` is another thing: it always quotes and refuses a NUL.
- **Impact on plan / report**: closes F430

- **Library/API or file**: 18. `tomlctl/src/flow/active.rs:408` and `:617`, `upsert_entry` and `touch`
- **Source**: the two closures in the diff
- **Evidence-grade**: high
- **Finding**: both find the first row, drop all of the flow's rows and insert one there; put that in one function beside `drop_slug_rows`
- **Details**: Neither is better. The comment on `upsert_entry` calls it the one writer of a whole row, which `touch` now also is.
- **Counter**: Two statements each; the gain is the rule that one row is left, stated once.
- **Impact on plan / report**: small

- **Library/API or file**: 19. `claude/workflows/implement-visual.js:122`, `cap`
- **Source**: `collectEscalation`, line 111 of the same file and its seven other carriers
- **Evidence-grade**: high
- **Finding**: the block writes out the cut that `cap` makes, with another mark; put a cut that takes its mark in the `workflow-escalation` block and have `capDefect` call it
- **Details**: `cap` is the better shape, being a function. Both cut by code unit, so either can split a character, which `foldTo` in the same file avoids; the shared one should cut as `foldTo` does. The two marks stay as they are.
- **Counter**: The block needs the same edit in all eight carriers, for one caller outside it.
- **Impact on plan / report**: small

- **Library/API or file**: 20. `claude/workflows/review-pipeline.js:211` and `:241`, `runUnit` and `runCheckerBatch` (F171)
- **Source**: `caught`, line 356 of the same file
- **Evidence-grade**: high
- **Finding**: both write the catch and its error text by hand; move the `workflow-caught` block above the reproduce branch and call it
- **Details**: `caught` is better, as every other agent call in the scripts goes through it. Statuses and log lines need not change.
- **Counter**: None; only the block's place in the file stands in the way.
- **Impact on plan / report**: closes F171, best in one row with 14

Coverage: read the whole diff of the named files. No untracked file is among them. Read around each cited place in the files outside the change, and compared the owner record's entries for these paths by concern. Ran only reads and searches: no build, test or Workflow. Ruled out: the shared blocks, which the verifier keeps equal; the default type list and the sample table in the commit-conventions pages, the cold reader's and the planner's line on a check placed too early, the four fault kinds in the plan-executor body and the dry-run method, the rerun placeholders in gate.md, plan-engine.md and verification.md, and the baseline key naming, all prose that agrees; the stricter started-holder case in requests.md, marked there as a difference; `isObject` in two Workflows and the trimming of a trailing slash, older than this change and untouched by it; the repeated setup in the new tests.
