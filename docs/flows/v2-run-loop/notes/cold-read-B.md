Verdict: a worker could carry out most of milestone B as written; 3 unactionable points (tasks 20, 24/28/29, 37) and 1 false premise (task 24) stop it.

```toml sources
read_at = "2c3bef587bdd23fe1941e58da78365d8990341ca"
dirty = []

[[source]]
path = "claude/workflows/plan-v2-prove.js"
line = 74
claim = "Workflow scripts use a top-level return, so node --check fails with 'Illegal return statement'"

[[source]]
path = "claude/workflows/plan-v2-investigate.js"
line = 68
claim = "Same top-level return; node --check exits 1 on the present tree"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 64
claim = "The milestone close turns ignored paths into reconcile report lines; it asks no tracking question"

[[source]]
path = "claude/skills/implement-v2-engine/references/finish.md"
line = 103
claim = "Flow-store commit: ignored paths become reconcile lines, no question"

[[source]]
path = "claude/skills/implement-v2-engine/references/report.md"
line = 63
claim = "report --include ignored builds a reconcile entry per ignored path; no question"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 28
claim = "Plan Open is the one site that asks the ignored-path/tracking question"

[[source]]
path = "docs/flows/v2-run-loop/design/verbs.md"
line = 21
claim = "Meaning of tomlctl.flowStoresTracked values; this section is not cited by tasks 24, 28 or 29"

[[source]]
path = "claude/agents/verification.md"
line = 17
claim = "Rerun templates offer only {ids} and {ids_regex}; the 'pick the rerun form' list at :39 has no dotnet entry"

[[source]]
path = "claude/skills/implement-v2-engine/references/visual.md"
line = 165
claim = "Cap wording sites ('after round 2') exist as task 23 says"

[[source]]
path = "claude/skills/plan-v2-engine/references/write-and-prove.md"
line = 70
claim = "Project-limit paragraph exists; file is 503 lines (97 lines of room under 600)"

[[source]]
path = "tomlctl/src/cli/dispatch/tests/skills.rs"
line = 1509
claim = "carrier_invokes_required_skills table lists all six v2 carriers"

[[source]]
path = "claude/commands/review-v2.md"
claim = "Has no capabilities --require line of its own (the check lives in review-v2-engine SKILL.md:75); optimise-v2.md likewise"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 245
claim = "caught() turns each thrown agent error into a per-task return, as D11 says"

[[source]]
path = "claude/skills/tomlctl/references/inputs.md"
line = 139
claim = "inputs withdraw exists; question statuses are new/handled/withdrawn"

[[source]]
path = "scripts/link-v2-review.ps1"
line = 43
claim = "ui-capture entry that task 18 adds v2-dialogue beside"
```

## Unactionable

1. **Task 20, the dotnet rerun form.** The Action says to add "a dotnet rerun form for narrow reruns" to extract.sh, and the Detail lists every MTP and VSTest pattern but never the rerun form. The agent's templates offer only `{ids}`, which puts the ids in as separate arguments, and `{ids_regex}`, which joins them with `|` (verification.md:17, and the rerun-form list at :39). `dotnet test --filter` wants a prefixed term for each id (`FullyQualifiedName=A|FullyQualifiedName=B`), and neither placeholder produces that. So the worker has to invent the form, and possibly a new placeholder. The Detail cites notes/verification-preflight.md as the source of its patterns. I did not read that note, because this read stays cold, so it may define the form. The worker view does not.
2. **Tasks 24, 28 and 29, what `tomlctl.flowStoresTracked` means.** All three tasks are told to read the key before the ignored-path step, and tasks 24 and 29 are told to write it the first time the user answers. None of the three cites `design/verbs.md#flow-store-tracking-once-per-project` (verbs.md:21), which says the key holds `true` or `false`, is written with `tomlctl json set`, and makes `plan run report` build no ignored-path lines when it is `true`. Without that section the worker does not know what value to write for which answer, or what each value should skip at Open, at Approve, and at the close.
3. **Task 37, an accept check that can never pass.** The check ends `node --check claude/workflows/plan-v2-investigate.js && node --check claude/workflows/plan-v2-prove.js`. Every saved Workflow script uses a top-level `return`, so `node --check` exits 1 with `SyntaxError: Illegal return statement` (plan-v2-prove.js:74, plan-v2-investigate.js:68). All six scripts fail it on the present tree. The worker's own check fails whatever the worker does. The harness tests load these scripts in a way `node --check` cannot.

## False premises

1. **Task 24: "Write the tracking key with tomlctl json set when the user answers the tracking question for the first time."** finish.md and report.md ask no tracking question. The milestone close turns ignored paths into `reconcile` report lines (finish.md:64, finish.md:103, report.md:63). The only tracking question is at plan Open (open-and-challenge.md:28), and Approve runs a `git check-ignore` with no question (approve.md:124-130). D19's "the milestone close skip the ignored-path question" has the same mismatch. The worker would have to add a new question to the close, and the plan does not settle its wording, its options or when it is asked.

## Check commands (run on the present tree)

- All the worker-run grep checks for tasks 18, 19, 20, 21, 22, 24, 25, 26, 28, 29, 30, 31, 32, 33, 34 and 37 exit 1 or 2 today, so each one tells the change apart. Task 22's `! grep -q 'git worktree add'` exits 1 today, because gate.md:87 still has the line.
- **Task 23** `grep -q 'r. = 3' visual.md`: exit 1 today. The regex does not match the Action's own wording "pass r = 3". It matches only when a character sits between `r` and ` =`, as in "`r` = 3" with backticks. Tested: `pass r = 3` gives no match, ``pass `r` = 3`` matches. The check passes only if the worker happens to put `r` in backticks, as visual.md does elsewhere.
- **Task 30** `grep -q -- '--gate-rerun' … && grep -qi 'CI' …`: the first half exits 1 today. The second half cannot tell the change apart: `grep -ci 'CI'` already counts 29 lines ("decision", "specific" and so on).
- **Task 35** `node --test claude/workflows/tests/harness.test.mjs`: 29 pass, 0 fail today. **Task 36** `node --test claude/workflows/tests/visual.test.mjs`: 10 pass, 0 fail. The gate's `node --test claude/workflows/tests/` runs 39 and passes all 39 on node v26.12.1. Both checks pass before the change, so they tell it apart only through the tests the tasks add.
- **Task 37** `node --check`: exits 1 on both files today, and would exit 1 after the change too (see Unactionable 3).
- **Task 21** `bash scripts/verify-shared-blocks.sh`: "shared-block parity: OK", exit 0. It is a guard.
- **Task 27** `git check-ignore -q .implement-v2-runs/x/y.log`: exit 1 today, so it tells the change apart.
- **C2's check** fails today (exit 2, because there is no `claude/skills/tomlctl/references/gate.md`). Milestone A creates that file.

## Notes that are not findings

- Milestone A has not landed: the installed tomlctl is 0.28.0 and `tomlctl gate` is an unknown subcommand. Every premise about A's verbs and fields (`gate reap`, `gate base`, `--narrow`, `review triage --picks`, `plan next`, `commit-notes`, `writes` request items, `base_links` and `base_copies`) could only be checked against the design files and tasks.toml, not the code.
- Task 19 says "its capabilities --require list" for each carrier. review-v2.md and optimise-v2.md have no such line; their check lives in review-v2-engine/SKILL.md:75. The worker has to add a line to each carrier, or decide to put the names in the engine's line, which is not in its files.
- Task 21 leaves the release mechanism to the worker ("an inputs withdraw or a status the orchestrator sets"). Only `inputs withdraw` exists (inputs.md:139), so in practice the choice is settled.
- Every task cites `design/direction.md#milestone-b`. No task adds or reshapes a UI surface.

## Coverage

I read the worker views and files lists for tasks 18 to 37. I checked premises in: scripts/link-v2-review.{ps1,sh}, tomlctl/src/cli/dispatch/tests/skills.rs, claude/commands/{plan-v2,implement-v2,review-v2,optimise-v2,review-plan-v2,apply-v2}.md, claude/agents/{verification,plan-worker-lite,review-surveyor,review-verifier}.md, scripts/shared-blocks.toml, claude/skills/tomlctl/references/inputs.md, the implement-v2-engine SKILL.md and its references gate.md, visual.md, finish.md, report.md, run-milestone.md, drain.md, questions.md and apply-rows.md, plan-v2-engine SKILL.md, approve.md, open-and-challenge.md, elaborate.md and write-and-prove.md, review-v2-engine SKILL.md, plan-flow.md, triage-and-close.md, compose.md, survey.md and agent-waves.md, apply-v2-engine/SKILL.md, the six claude/workflows scripts and their tests, and .gitignore. I did not run the dispatch-tests gate, which is a crate build and is left to the orchestrator. I did not read the notes under docs/flows/v2-run-loop/notes/, which several Details cite, because this read stays cold.
