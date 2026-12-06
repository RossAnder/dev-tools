Verdict: a worker could not carry milestone C out as written in full: 5 unactionable points across tasks 20, 22, 26 and 27, and no false premise; tasks 21, 23, 24 and 25 are actionable.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = [".claude/flows/v2-verify-early/tasks.toml"]

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 84
claim = "the Checks section holds the compile check, the per-file format check, the owner list and the never-run-a-gate-check rule"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 40
claim = "the Done bullet outside the Checks section requires the compile check to be clean"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 32
claim = "procedure step 7 points at the reproducer rule in Checks"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 88
claim = "the worker runs the narrow check CLAUDE.md names for its kind of file even when the gate covers it"

[[source]]
path = "claude/agents/plan-worker-deep.md"
line = 141
claim = "the note's checks entry names the compile check"

[[source]]
path = "CLAUDE.md"
line = 80
claim = "a v2 worker runs cli::dispatch::tests after editing claude/**/*.md even when the gate covers it"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 19
claim = "the bullet holding 'Never run a gate in this conversation' and naming the verification agent as gate runner"

[[source]]
path = "claude/skills/implement-v2-engine/SKILL.md"
line = 30
claim = "rule 4 says the verification agent is the one Agent dispatch, which task 22's outcome makes false"

[[source]]
path = "scripts/gate-stamp.sh"
line = 114
claim = "run takes every further argument as a step id, so it cannot accept appended test filters"

[[source]]
path = "scripts/gate-stamp.sh"
line = 30
claim = "dispatch-tests is the raw cargo libtest command a rerun would need"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 343
claim = "owner_problem does not refuse run_by worker on a check that builds, which supports task 24's correction"

[[source]]
path = "claude/skills/tomlctl/references/plan.md"
line = 577
claim = "the reference says worker on a building check is refused"

[[source]]
path = "claude/agents/verification.md"
line = 43
claim = "the sentence that says VSTest has no narrow form"

[[source]]
path = "claude/skills/review-v2-lenses/checks/two-control-probe.md"
line = 58
claim = "the word narrow is already in the file at base"

[[source]]
path = ".claude/flows/v2-verify-early/tasks.toml"
claim = "milestone A and B tasks define the verbs, capability names, base_cleanup and the VSTest placeholder that milestone C depends on"
```

## Unactionable

1. **Task 20, scope of the compile-check removal.** The Action says "Rewrite the Checks section", and the Detail says "Remove the rules the call replaces: the hand-run compile check ... and the fix-row reproducer paragraph". The compile check and the reproducer also appear outside the Checks section: the `done` bullet ("the compile check is clean", `plan-worker-deep.md:40`), procedure step 7 ("When your task owns a reproducer ... run it before your first edit as **Checks** below says", `:32`) and the note's `[[checks]]` rule ("the compile check and each accept check", `:141`). The task does not say whether those lines may be edited. If they are left alone, they contradict the new Checks section. If they are edited, the worker goes past the Action's stated section.

2. **Task 20, the CLAUDE.md narrow-check paragraph.** The harness text says "never run a narrow test, a format check or a lint by hand". The Detail's removal list leaves out the paragraph at `plan-worker-deep.md:88`, which tells the worker to run the narrow check CLAUDE.md names for its kind of file, `cli::dispatch::tests` among them, even when the gate covers it. It is not clear that task-check replaces that check. Every dispatch-tests accept entry in this plan is `bash scripts/gate-stamp.sh run dispatch-tests`, which is identical to its covering gate, so it names no narrower selection for a proof. That puts it under neither task-check item 2 (`worker` owner) nor item 3 (proof). The worker has to decide whether to keep the paragraph, which conflicts with the harness text, or drop it, which loses the one-line-slip guard CLAUDE.md:80 exists for. The plan settles neither. Every milestone-C Detail itself says "Before returning run cargo test ... cli::dispatch::tests", a narrow test run by hand.

3. **Task 22, which SKILL.md rule.** The Action says to rewrite "the one rule of the engine's SKILL.md they hang from". Two rules change. One is the bullet at `SKILL.md:19` ("The `verification` agent runs the milestone's gates ... Never run a gate in this conversation"). The other is rule 4 at `SKILL.md:30` ("The `verification` agent is the one Agent dispatch"), which becomes false once a v2 gate dispatches no agent. The References index line at `SKILL.md:76` also says "the `verification` dispatch". The worker has to guess whether "one rule" lets it touch rule 4 and the index line. The Outcome ("the engine's written rule matches what it now does") argues for editing them, and the Action's wording argues against.

4. **Task 26, the rerun form of the wrapped libtest gates.** The Detail gives `gate-stamp.sh run dispatch-tests` and `gate-stamp.sh run plan-corpus` as "runner libtest" and nothing more. `scripts/gate-stamp.sh:114-118` takes every argument after `run` as a step id and exits with usage on an unknown one. A rerun or proof built by appending ids or `{args}` to the wrapped command would therefore fail. The Detail does not say whether to set a `rerun` override, presumably the raw cargo command from `gate-stamp.sh:30`/`:32` with `--exact {ids}` as CLAUDE.md's gate rule says, or an `extra_args`, or to leave both out. The Outcome promises "proofs for checks that narrow its wrapped test gates", and the worker cannot tell which keys deliver it.

5. **Task 27, the v2 worker's narrow-check sentence in CLAUDE.md.** The Detail says to replace "the sentences that tell a v2 worker which checks to run by hand". CLAUDE.md:80 ends its dispatch-tests rule with "A v2 worker runs it too, even when its task marks that command covered by the gate". This is the same open choice as point 2: whether that guard is replaced, and by what, is not settled. Tasks 20 and 27 must also agree with each other, and neither names the other's answer.

Also noted, not counted:
- Task 21 asks for VSTest's rerun form ("a --filter of FullyQualifiedName terms") but does not name the new template placeholder. Task 5 adds that placeholder to `rerun.rs` only by request (tasks.toml, task 5 detail). After milestone A the worker can read the name from `rerun.rs` or `references/gate.md`.
- Task 23 says "so the orchestrator no longer writes the capture declaration by hand after a park". `requests.md:55` already forbids hand-writing a granted target. The phrase reads as a rationale, not an instruction, so it does not block. Its report.md instruction (count allowed commands, list only breaches) is about printing. `plan run report --include audit` still records one entry per command (`tomlctl/src/plan/run_report.rs` `audit_entries`), and task 12 only removes duplicates, so the prose must describe printing a count rather than a recorded count.
- Running `tomlctl plan task-check` for another task's id, which is task 26's self-check, applies `fix` forms to that task's files when they fail. A worker should pick a task whose `.rs` files are committed and clean.

## False premises

None. Every premise probe holds at `923b8f4a`. Task 24's claim that the schema accepts `run_by = "worker"` on a building check is confirmed by `owner_problem` (`tomlctl/src/tasks/schema.rs:343-392`), which has no such refusal, while `claude/skills/tomlctl/references/plan.md:577` and `tasks-write.md:153` both say it is refused.

## Check commands

Premise probes, each `exit=0` (holds): task 20 `grep -q 'never one marked .Run by: gate.' claude/agents/plan-worker-deep.md`; task 21 `grep -q 'EXTRACT_EOF' ... && grep -q 'ids_regex.sh' ...`; task 22 `grep -q 'Never run a gate in this conversation' ... && grep -q 'keep_going' ...`; task 23 `grep -q 'store only tomlctl writes' ...requests.md`; task 24 `grep -q "a worker's own narrow run of such a test is named in" ...`; task 27 `grep -q 'covered_by' CLAUDE.md`.

Worker accept checks on the present tree, each `exit=1` as expected before the change:
- 20: the task-check/`never one marked` check → 1. `bash scripts/verify-shared-blocks.sh` → `shared-block parity: OK`, exit 0. That check is a guard and passes at base, as a guard should.
- 21: `grep -q 'tomlctl gate extract' ... && grep -q 'tomlctl gate rerun' ... && ! grep -q 'EXTRACT_EOF' ...` → 1.
- 22: the gate.md check → 1. The gate-fix.md check → 1 (`pre_gate` 0 hits, `base_cleanup` 0 hits). `base_cleanup` is the field task 8 adds, which the Detail calls only "the milestone's cleanup command". It is findable from the accept line.
- 23: → 1 (`task-check` 0 hits in drain.md, `gates.toml` 0 hits in requests.md).
- 24: → 1 (`gates.toml` 0 hits, `dry-run` 0 hits in prove.md).
- 25: → 1, but only one part of it discriminates. `grep -q 'narrow' claude/skills/review-v2-lenses/checks/two-control-probe.md` already matches at base (1 hit, line 58), so the check cannot show the two-control-probe edit was made. Only the falsifiability parts fail today. `grep -q 'grep'` is also weak, since any mention of grep passes it.
- 26: `test -f .claude/gates.toml && ...` → 1 (file absent). `grep -q 'fix'` would pass on any comment holding the word.
- 27: → 1 (`plan_task_check`, `gates_config`, `plan task-check`, `gates.toml` all absent).

Not run: `bash scripts/gate-stamp.sh run dispatch-tests`, the gate-owned guard on tasks 20 to 25 and 27. It builds tomlctl and is the orchestrator's to run.

## Coverage

Read the worker views and the files lists of tasks 20 to 27, `claude/agents/plan-worker-deep.md` (Procedure to Return; the lite copy's shared block diffs identical), `claude/agents/verification.md` lines 36 to 185, `claude/skills/implement-v2-engine/SKILL.md` lines 15 to 40, targeted searches of `gate.md`, `drain.md`, `requests.md`, `report.md` and `run-milestone.md`, `write-and-prove.md` lines 226 to 232, `tomlctl/references/{tasks-write,plan,tasks-store}.md`, both review-lens check files, `scripts/gate-stamp.sh`, `tomlctl/src/tasks/schema.rs` `owner_problem`, `tomlctl/src/plan/run_report.rs` `audit_entries`, the three carriers' `--require` lines, and CLAUDE.md. The verbs milestone C names (`plan task-check`, `gate run-list`, `gate extract`, `gate rerun`, `gate base add --dry-run`) are absent from the installed tomlctl 0.29.0 because milestones A and B are still pending. I checked them against the task store's A and B specs, not against a binary, and could not check their flag names.
