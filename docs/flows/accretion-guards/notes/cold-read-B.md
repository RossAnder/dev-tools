Verdict: Not as written. Seven points would leave a worker guessing, in tasks 12, 13, 14, 18 (two), 21 and 22, and three accept checks cannot fail on the present tree. Tasks 11, 15, 16, 17, 19, 20, 23 and 24 are actionable.

```toml sources
read_at = "76465e0182cb1294b5fc4b540be6ea4a6997d39a"
dirty = []

[[source]]
path = "claude/commands/review-plan.md"
line = 10
claim = "review-plan runs the review-engine's stages in order, Stage 0 included, so today it requires both the engine's Stage 0 list and plan-flow.md section 1's list"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 77
claim = "the Stage 0 capability list that review, optimise and review-plan all run"

[[source]]
path = "claude/skills/review-engine/references/plan-flow.md"
line = 37
claim = "the plan-family capability list in section 1"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/carriers.rs"
line = 182
claim = "the carrier-to-skills map covers review.md, optimise.md and review-plan.md as well as the four carriers task 13 edits"

[[source]]
path = "claude/commands/review.md"
line = 30
claim = "review.md invokes the tomlctl and dialogue skills itself, in a file task 13 does not hold"

[[source]]
path = "claude/commands/optimise.md"
line = 23
claim = "optimise.md invokes the tomlctl and dialogue skills itself, in a file task 13 does not hold"

[[source]]
path = "claude/skills/plan-engine/references/write-and-prove.md"
line = 175
claim = "the canonical example's first record lists src/retry.rs as a new file, and fetch lives only in the second record's src/a.rs"

[[source]]
path = "claude/skills/plan-engine/references/open-and-challenge.md"
line = 175
claim = "the fan-out check is a plan-engine procedure run through plan-engine's scripts/fanout-check.sh; the implement-engine has no such step"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 32
claim = "the loader is a module-local const that the file does not export"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 372
claim = "the cold-read canned return is routed by stripping a 'milestone ' prefix, so the milestone id is the label's second word"

[[source]]
path = "claude/workflows/plan-prove.js"
line = 134
claim = "the plan-prove label today is milestone <id>"

[[source]]
path = "claude/workflows/review-pipeline.js"
line = 328
claim = "a label whose second word is not an id: check batch <n>"

[[source]]
path = "claude/skills/review-engine/SKILL.md"
line = 156
claim = "mechanical_lenses: already matches grep 'lenses:'"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 194
claim = "the word 'conflicts' already appears here, so task 21's after:9 premise holds at base"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 184
claim = "step() derives reproduce, settle, visual and gate in order; this is where task 11 inserts the duplicates step"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 441
claim = "RunState has Skipped and Finished, as task 11's 'finished or skipped' needs"

[[source]]
path = "scripts/verify-shared-blocks.sh"
claim = "the verifier runs no Workflow lint; that lint is workflow_script_problems in tomlctl/src/cli/dispatch/tests/lint.rs"
```

## Unactionable

1. **Task 12, which lists make up the `review-plan` row.** The task says "Build each row from the list that engine's carrier or skill holds today", in the singular. Today /review-plan runs two lists. It runs the review-engine's stages in order (claude/commands/review-plan.md:10), so it runs the Stage 0 list at claude/skills/review-engine/SKILL.md:77, and it also runs the plan-flow section 1 list at claude/skills/review-engine/references/plan-flow.md:37. The two lists differ: the first holds review_survey, review_schedule and others the second lacks. The row could be the plan-flow list alone or the union of both. The constraint "No capability name is dropped" points to the union, but the task never says so. The two lists also overlap, so the union needs either a third call or a merged row.

2. **Task 13, the carriers.rs map for review.md and optimise.md.** The task says "In carriers.rs, update the map of skills each carrier must invoke: each carrier now invokes flow-preflight". The map at tomlctl/src/cli/dispatch/tests/carriers.rs:182 also covers review.md and optimise.md. Task 13 does not hold either file, and each still invokes `tomlctl` and `dialogue` itself (claude/commands/review.md:30-31, claude/commands/optimise.md:23). If the map requires flow-preflight of them, dispatch-tests fails. If it does not, those two carriers keep their own copy of the pre-flight steps, which the milestone direction says goes. The task has to say what these two map entries become, or add the two files.

3. **Task 14, the canonical example.** The task asks to replace the `test -f src/retry.rs` entry with "an entry that proves fetch reaches the guard through the precedent the example names". In the example (write-and-prove.md:175-213), the first record still lists `src/retry.rs` and `tests/retry.rs` as `(new)`, and fetch lives in `src/a.rs`, which only the second record holds. An accept entry on record 1 that fetch reaches the guard would test record 2's work. The task leaves open whether to rework record 1's `files` and `file_notes` (for example to extend `src/backoff.rs`) and record 2. Without that rework the example still teaches a new file. "Keeping the example's other entries … true" does not settle which way to go.

4. **Task 18, how to tell which tasks built a shared capability.** The detail reads "for each committed task that built a capability for other tasks to need, add its owner entry with tomlctl owners add". No field, prefix or rule marks such a task. A row having dependents does not mean it built a capability. The worker writing finish-reentry.md has to invent the test the orchestrator applies, and also where the `concern` line comes from.

5. **Task 18, "take the fan-out precautions the engine takes for a note-writing agent".** The implement-engine and apply-engine take none: rg for fanout or fan-out under both finds nothing. The only such precaution is the plan-engine's fan-out check (open-and-challenge.md section 3), run through `<skill-dir>/scripts/fanout-check.sh`, where `<skill-dir>` is the plan-engine's base directory. An implement run never loads that skill. The task does not say whether duplicate-check.md should name that script by repo path, copy its procedure, or skip it.

6. **Task 21, "make visual.test.mjs load scripts through harness.test.mjs's loader and drop its own copy".** The loader at claude/workflows/tests/harness.test.mjs:32 is a module-local `const`, not exported. If visual.test.mjs imports harness.test.mjs, every harness test registers again in the visual process, and under `node --test claude/workflows/tests/` they run twice. The other way is a shared helper module, but that would be a file outside the task's `files`. The two loaders also return different shapes: visual's returns `{source, script}`, harness's returns the function. The task leaves the mechanism open.

7. **Task 22, the plan-prove label and "The id stays the second word of every label".** The required plan-prove form, 'cold read <milestone> · <n> tasks', puts the milestone id third. The test router strips `^milestone ` (harness.test.mjs:372), and the detail says to "route canned returns by … the id token, which stays the label's second word". The constraint and the required form cannot both hold. The premise behind "stays" is also not true today for every label: `check batch <n>` (review-pipeline.js:328), `reverify x<n>`, `surveyor`, `baselines x<n>`. Separately, "the shared block the scripts already carry" depends on how task 21 splits its blocks. If no block is carried by all six scripts, the worker has to choose where the label helper goes.

## False premises

None counted. Two premise checks cannot discriminate, reported below. Unactionable point 7 notes that "stays the second word" does not hold today for every label.

## Check commands

Every read-only forward check below exits 1 on the present tree, as a forward check should: 11b, 12a, 13a, 13b, 13c, 13d, 14a, 14b, 14c, 15, 16a, 16b, 16c, 17, 18a, 18b, 18c, 19, 20, 21a, 21b, the AsyncFunction half of 21d, 22b, 23c, 24a, 24b, 24c, and contracts C5 and C6. The base premises of tasks 11, 12, 13(b), 14, 16(a), 18, 21(a, c), 22, 23 and 24 hold (exit 0). CLAUDE.md is 5676 words. The after: premises of tasks 13, 16, 17 and 21 are not yet true, as expected; task 21's after:9 premise is the exception (see the conflicts check below).

These checks cannot fail, or cannot prove what they claim:

- **Task 22, `node --test --test-name-pattern='label' claude/workflows/tests/harness.test.mjs`.** Exits 0 today: no test name contains "label", the filter matches nothing and node passes. No Means fixes the new tests' names, so the check passes even when no label test is written.
- **Task 23, `node --test --test-name-pattern='stage' pi/tests/`.** Exits 0 today for the same reason, and has no Means on test names. This is the only check that proves the user-visible run line.
- **Task 22, `grep -q 'lenses:' claude/skills/review-engine/SKILL.md`.** Exits 0 today because `mechanical_lenses:` at SKILL.md:156 matches, so the check cannot tell whether cells were given lenses.
- **Task 21's premise "launch-args documents conflicts".** `grep -q 'conflicts' claude/skills/tomlctl/references/plan-engine.md` already holds at base, from "conflicts with `--base`" at line 194, so it does not show that task 9 landed.
- **Task 21's last accept.** It claims "the Workflow script lint passes" through `bash scripts/verify-shared-blocks.sh`. That script runs no Workflow lint; the lint is `workflow_script_problems` in tomlctl/src/cli/dispatch/tests/lint.rs. The milestone's dispatch-tests gate does cover it.
- **Task 24's guard.** "The gates that read CLAUDE.md" (dispatch-tests): no dispatch test reads CLAUDE.md. rg over tomlctl/src/cli/dispatch/tests/ finds none, so the guard proves nothing about CLAUDE.md.

Baselines I ran:

- `bash scripts/verify-shared-blocks.sh` printed "shared-block parity: OK", exit 0.
- `node --test claude/workflows/tests/`: 57 tests, 57 pass.

Not run, since they build or are gate-owned: task 11's `cargo nextest … -E 'test(duplicates_step)'` (nextest fails on a filter that matches no test, so it can discriminate), `bash scripts/gate-stamp.sh run dispatch-tests`, and the full `node --test pi/tests/` and `visual.test.mjs` runs.

## Coverage

Read the worker view and files list of tasks 11 to 24. Checked these against the code:

- tomlctl/src/plan/next.rs (step(), the reproduce and run helpers), plan/schema.rs RunState, plan/stage.rs, the dispatch tests' mod.rs, carriers.rs, carrier_capabilities.rs, skills.rs (500-line body and 600-line reference ceilings) and lint.rs (the Workflow lint)
- the pre-flight of the plan, implement, apply, backlog, review, optimise and review-plan carriers; review-engine Stage 0, plan-flow.md section 1, and backlog-clear Step 0
- write-and-prove.md (example and spec rules), the prove.md headings, plan-executor.md, duplication.md, intent-fidelity.md and compose.md:33
- vocabulary.toml (the test signals); implement-engine SKILL.md (step table and line 102), drain.md step 6, finish-reentry.md, apply-rows.md, and open-and-challenge.md sections 3 and 4
- plan-investigator.md, plan-worker-deep.md and plan-worker-lite.md, ui-inspector.md, scripts/shared-blocks.toml, the six Workflow scripts' helpers and labels, and both Workflow test files
- pi workflow.ts, workflow-host.ts, the pi tests and docs/design/pi-harness.md

Not checked: whether Claude Code's Workflow runtime accepts a `phase()` title that `meta.phases` does not declare (task 22 relies on it), and anything that needs milestone A's code, which is not yet on the tree.
