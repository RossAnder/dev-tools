Verdict: a worker could carry out milestone B mostly as written. Two points are unactionable (tasks 23 and 27) and three premises are false (tasks 21, 23, 24). None of them blocks the milestone outright, but task 27's action, read literally, writes a broken rerun.

```toml sources
read_at = "1da5f601e6ce5efe1ae63213cc75671b1ef408d5"
dirty = []

[[source]]
path = "claude/skills/implement-engine/references/gate-fix.md"
line = 74
claim = "says a failed proof mints a fix row as a failed accept check does; nothing about a could-not-judge proof minting no row"

[[source]]
path = "claude/skills/implement-engine/references/gate.md"
line = 22
claim = "holds 'Read that, not the record' and 'plan-marked held rows are not owed by the first record'; task 21's accept regex matches both today"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 98
claim = "argProblems validates args by hand; the only schema object in the file is RETURN_SCHEMA (line 50)"

[[source]]
path = "claude/workflows/implement-visual.js"
line = 179
claim = "inspectorPrompt already prints a states: list of '- <state>: looks <ks>' lines"

[[source]]
path = "claude/agents/ui-inspector.md"
line = 51
claim = "Controls section forbids none of the reads task 24 bars; the file carries no SHARED-BLOCK markers"

[[source]]
path = "scripts/shared-blocks.toml"
line = 68
claim = "the plan-worker-forbidden-ops block covers plan-worker-deep.md and plan-worker-lite.md; no block lists ui-inspector.md"

[[source]]
path = "claude/skills/ui-capture/SKILL.md"
line = 80
claim = "tells the inspector it never reads the declaration's controls, naming where controls are listed"

[[source]]
path = "claude/agents/verification.md"
line = 37
claim = "example rerun: dotnet test tests/App.Tests {ids_each:--filter-method}"

[[source]]
path = "claude/agents/verification.md"
line = 43
claim = "says MTP takes one --filter-method per test and reruns as {ids_each:--filter-method}"

[[source]]
path = "claude/agents/verification.md"
line = 157
claim = "the placeholder list's worked example uses {ids_each:--filter-method}"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 658
claim = "the MTP default rerun is '--filter-method {ids_methods}': the flag comes before the placeholder"

[[source]]
path = "tomlctl/src/gate/runner/rerun.rs"
line = 12
claim = "{ids_methods} fills bare methods, single-quoted and space-separated, with no flag"

[[source]]
path = "claude/skills/implement-engine/references/questions.md"
line = 40
claim = "asserts that a SendMessage arriving while a picker is open is queued, an observation nobody has recorded"

[[source]]
path = "claude/skills/implement-engine/references/requests.md"
line = 35
claim = "makes the same queued assertion"

[[source]]
path = "claude/skills/ui-capture/references/defects.md"
line = 119
claim = "models a 60 px reserved band as the plant"

[[source]]
path = "claude/skills/plan-engine/references/ui-layout.md"
line = 83
claim = "models a 60 px band as the plant; section 5 is at line 77, its milestone update command at line 86"

[[source]]
path = "claude/skills/review-lenses/lenses/plan-risk.md"
line = 61
claim = "says a handover row is checked, never applied"

[[source]]
path = "claude/skills/review-engine/references/plan-flow.md"
line = 287
claim = "the close leaves user-tier and question-tier rows open, which answers task 22's 'say how the close treats it'"

[[source]]
path = "claude/commands/implement.md"
line = 27
claim = "the step-3 capabilities --require list that task 29 extends"

[[source]]
path = "claude/commands/plan.md"
line = 36
claim = "the step-3 capabilities --require list that task 29 extends"
```

## Context

Milestone A (tasks 1 to 20) is still pending at HEAD. B's premises about the new binary are therefore unobservable now: the `gate_standing`, `ui_describe`, `relative_transcripts` and `handover_review_edits` features, `--ui-describe` and `visual.describe` in gate-list. Each is promised by a named A task (16 and 20 for the features, 2 and 3 for the standing, 4 for handovers). I took those promises as given. The notes the tasks cite all exist under `docs/flows/trustworthy-flow-runs/notes/`. I did not read them, to stay cold. `notes/live-check.md`, which task 28 needs, does not exist yet. That is expected: handover H1 writes it before B starts.

Every task cites `design/direction.md#milestone-b`, so none is unactionable for having no direction. No task is a UI surface, so the look-choice and unproven-look classes do not apply.

## Unactionable

1. **Task 27, Action: "Replace {ids_each:--filter-method} with {ids_methods} at verification.md:37 and :43".**
   - Read literally, this swaps one placeholder for the other. That turns line 37 into `dotnet test tests/App.Tests {ids_methods}`, which fills to bare quoted method names with no flag.
   - I checked with `tomlctl gate rerun --form "dotnet test a --filter-method {ids_methods}"`. It printed `dotnet test a --filter-method 'NS.T.M' 'NS.T.N'`, so the flag has to stay in front of the placeholder, as tomlctl's own default does (dotnet.rs:658).
   - Line 43's prose ("takes one `--filter-method` per test") also has to be rewritten, not just its placeholder.
   - Line 157 is a second site the accept check requires gone. Its worked example uses `{ids_each:--filter-method}`, but the action only says to "name {ids_methods}" there.
   - What is missing: the exact replacement text, `--filter-method {ids_methods}`, and that the :157 example must change too.
2. **Task 23, Detail: "gain an optional describe object keyed by state or control name".** The plan leaves three validation and rendering choices to the worker:
   - Whether `argProblems` refuses or ignores a `describe` key that names neither a state nor a control. `plan check` only warns on that case (task 16).
   - Whether a value must be a one-line string. The prompt is line-based, and the other path args are checked against `ONE_LINE`.
   - What line a state with no description gets in a launch that has `describe`. If clean states are described and a control is not, that difference marks the control, the very leak the task exists to stop.

   The constraint "a launch without describe works as today" covers only the case where `describe` is absent altogether.

## False premises

1. **Task 21, Detail: "gate-fix.md:74 says a could-not-judge proof mints no code fix row because its narrow rerun settles it."**
   - gate-fix.md:74 actually says: "A proof that failed … mints a fix row as a failed accept check does."
   - No implement-engine reference has a could-not-judge sentence. I grepped for `could not judg`, `not judg`, `settles it` and `unproved`: no hits in gate-fix.md or gate.md.
   - So the worker has to write the unjudged-proof rule fresh, not correct an existing sentence.
2. **Task 23, Detail: "The args schema and argProblems (near 53-115)".**
   - implement-visual.js has no args schema. Lines 50-71 are `RETURN_SCHEMA`, and args are validated only by `argProblems` (lines 98-136).
   - The prompt also already has a `states:` section (line 186), so "adds a States section" means extending the existing lines.
3. **Task 24, Constraint: "Leave the agent file's shared blocks byte-identical."**
   - claude/agents/ui-inspector.md carries no `SHARED-BLOCK` marker, and no block in scripts/shared-blocks.toml lists it.
   - So the constraint is vacuous, and its guard check passes whatever the edit does.

Citation drift, not counted: task 27 cites rerun.rs:78 for the MTP default rerun's use of `{ids_methods}`. Line 78 is the `methods()` helper; the default rerun is built at dotnet.rs:658.

Also not counted, a gap outside B's files: task 20 adds `handover_review_edits`, but task 29 adds it to no carrier's `--require` list. A stale binary running task 22's prose would therefore not be stopped at pre-flight.

## Check commands (run on the present tree)

- **Task 21:** `! grep -qiE 'not the record|are not owed by the first record' claude/skills/implement-engine/references/gate.md`
  - Fails today: gate.md:22 matches both phrases. It discriminates.
- **Task 22:** `! grep -qiE 'never applied|no write path' claude/skills/review-lenses/lenses/plan-risk.md`
  - Fails today on plan-risk.md:61. It discriminates.
- **Task 23:** `node --test claude/workflows/tests/visual.test.mjs`
  - Printed `tests 14, pass 14, fail 0`. It passes today, so it shows nothing until the worker adds the new described-control test.
  - Its row says "Writes build: yes", but it builds nothing. That is harmless.
- **Task 24:** the three-way `grep -q` for `ui-capture.toml`, `.claude/flows/` and `notes/run/` in ui-inspector.md.
  - All three counts are 0 today, so the check fails and discriminates.
  - The `.` in the patterns is unescaped, which is harmless here.
- **Task 24 guard:** `bash scripts/verify-shared-blocks.sh` printed `shared-block parity: OK`. It cannot discriminate for this file (false premise 3).
- **Task 25:** `! grep -q '60 px' …defects.md …ui-layout.md` returns 1 today, since both files match. `grep -q -- '--ui-describe' …ui-layout.md` also returns 1. Both discriminate.
- **Task 26:** `grep -qi 'copy the tree'` counts 0 in both workers today, and the verifier prints OK. The check discriminates.
- **Task 27:** `grep -q 'ids_each:--filter-method'` matches verification.md:37 and :157 today, and `ids_methods` is absent. The check discriminates.
  - The check does not catch the dropped flag from unactionable 1.
- **Task 28:** neither `live-check` nor `2026-12` appears in questions.md, so the check fails today and discriminates.
- **Task 29:** `gate_standing` and `ui_describe` are absent from the carriers today, so the check discriminates.

## Coverage

I read the worker view and the files row of tasks 21 to 29, and the A task rows (actions and details only) to confirm what B relies on.

Files read:
- the gate.md, gate-fix.md, checkpoint.md, reentry.md, visual.md, questions.md and requests.md references under implement-engine
- plan-flow.md (plus the handover lines of review-dispositions.md)
- plan-risk.md
- implement-visual.js and visual.test.mjs
- ui-inspector.md and ui-capture/SKILL.md
- defects.md and ui-layout.md
- the forbidden-ops block of both plan workers
- verification.md
- rerun.rs and dotnet.rs (near 658)
- implement.md and plan.md (step 3)
- scripts/shared-blocks.toml

What I could not check:
- anything that depends on A having landed: the installed binary's `gate_standing`, `--ui-describe`, `visual.describe`, A's edits to plan-run.md, plan-engine.md and review-dispositions.md, and the new features
- task 28's input, notes/live-check.md, which does not exist yet
- the task-check runs, which record outcomes in the store and are not read-only
