Status: done — task-check now records a typed TaskResult in task-result.json, read through one function by the gate list and run notes

```toml run-note
files_touched = [
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/tests/plan_task_check.rs",
  "tomlctl/tests/plan_emit.rs",
  "tomlctl/tests/plan_run_records.rs",
  "tomlctl/tests/gate_replay.rs",
  "claude/skills/tomlctl/references/plan-task-check.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/SKILL.md",
]

[[deviations]]
what = "The gate list's reader now also refuses a task-result.json that resolves outside .implement-v2-runs/ once symlinks are followed, and one whose task field names another task"
why = "One reader serves both callers; run notes already had the symlink guard, so the shared function keeps it and the gate list gains it"
means = ""

[[deviations]]
what = "A task-result.json with a missing field or an outcome or reason this module does not write is read as no record at all, rather than as a record with unknown checks"
why = "The file has one writer; treating a malformed record as absent leaves every check pending in the gate list and keeps the note's own checks in run notes, the conservative side for both"
means = ""

[[tangential]]
kind = "other"
area = "tomlctl/src/plan/task_check.rs"
summary = "The first task-check call reported its rustfmt fix form as having changed tomlctl/src/agents/audit.rs, a sibling's file, alongside run_notes.rs"
why = "The fix form's changed-paths report seems to count any file that changed in the tree while the fix ran, so a concurrent sibling edit shows up as this task's fix; worth confirming the fix form never rewrote it"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 2"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_task_check::|^plan_emit::pending_|^plan_run_records::attempt|^gate_replay::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/task_check.rs`: the record goes to `task-result.json` (`TASK_RESULT`), beside the runner's `result.json`, which is no longer overwritten. New types `TaskResult` (task, digest, outcome, checks), `TaskOutcome` (`pass`, `fail`, `no_checks`), `RecordedCheck` and `CheckOutcome` (the shared `gate::run_dir::Outcome` or `noise`), with JSON writers and readers. One reader, `read_task_result`, holds the symlink guard and the parse, and `TaskResult::credits` answers the gate list's question. The run loop maps outcomes and not-run reasons through `Outcome` and `NotRunReason` instead of string lists. An empty list records `no_checks` and exits 0. The `digest` and `checks` fields keep their meaning.
- `tomlctl/src/plan/gate/list.rs`: `add_pending` reads through `read_task_result` and `credits`. Its own `TASK_RESULT = "result.json"`, `RUNS_DIR`, `TASK_PASSED` and the private `task_result` reader are gone. A `no_checks` record has no checks, so it credits nothing.
- `tomlctl/src/plan/run_notes.rs`: `recorded_checks` reads through `read_task_result` and maps `CheckOutcome` (passed to `pass`, `fail`/`timeout` to `fail`, `noise`/`not_run` to `not-run`). A `no_checks` record gives the attempt no checks. The module doc names `task-result.json`.
- Tests: the seeds and readers in `plan_task_check.rs`, `plan_emit.rs`, `plan_run_records.rs` and `gate_replay.rs` move to `task-result.json` and carry the top-level `outcome`. New tests:
  - `plan_emit::pending_task_result_file_keeps_its_credit_beside_a_runner_result`: a runner `result.json` beside the task's record leaves the credit intact.
  - `plan_task_check::task_result_file_sits_beside_the_runners_result_and_leaves_it_alone`: the runner's record keeps its own schema.
  - `plan_task_check::no_checks_outcome_an_empty_list_records_no_checks_and_exits_zero`.
- References: `plan-task-check.md` (section renamed to `task-result.json` with the `outcome` field and `no_checks` described), `plan-run.md`'s attempt checks, `plan.md`'s task-check entry, `plan-engine.md`'s pending tier, and the `SKILL.md` reference line. Mentions of the runner's own `result.json` are unchanged.

## Checks

The first task-check call failed on c12 (the gate-owned accept nextest) with E0603 in `tomlctl/src/agents/audit.rs`, a sibling's in-flight edit. That is noise, though the call reported it as `fail`. The rerun passed all 12 checks, and c12 ran the three new tests. I also ran the changed test modules that no accept check selects, narrowly: 32 passed.
