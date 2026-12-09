Verdict: not as written. 7 points stop a worker in milestone B: 3 tasks can't write the tests their checks run, 3 tasks don't own the file where the change has to land, and 1 ownership gap depends on how task 1 lands. There are no false premises. Two more accept checks already pass on the present tree.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = []

[[source]]
path = "tomlctl/tests/gate_run_list.rs"
line = 288
claim = "the integration test module gate_run_list exists; transient_a_failure_matching_a_transient_pattern_is_retried_once already matches task 19's filter"

[[source]]
path = "tomlctl/tests/it.rs"
line = 38
claim = "gate_run_list is a module of the it binary, so ^gate_run_list:: names only tests in tomlctl/tests/gate_run_list.rs"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 369
claim = "the list.toml row type (Entry, List) and the result types (Outcome, NotRunReason, RerunResult, CommandResult) live in run_list.rs today, and D7 moves them to gate::run_dir"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 1132
claim = "stop::install is a no-op on non-unix; the decisions cite :1131"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 896
claim = "dirty_files exists, which task 17's tree digest can build on"

[[source]]
path = "tomlctl/src/gate/run.rs"
line = 77
claim = "launch polls with a stop closure (&dyn Fn() -> bool), the 'launch poll closure' task 17 names"

[[source]]
path = "tomlctl/src/io.rs"
line = 2427
claim = "atomic_write with transient rename retry is the io.rs persist helper"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 173
claim = "the per-command report path <id>.report is fixed here and written into list.toml report.path"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 441
claim = "proof ids are read here (log.passed, log.ids) and judged at record.rs:600 and judge() at :631"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 951
claim = "narrows_no_dotnet_selection asserts None for the forms task 22 makes provable, and it matches the filter dotnet.*narrows"

[[source]]
path = "tomlctl/tests/plan_probes.rs"
line = 472
claim = "a_bad_capture_line_shows_the_expected_shape... is a #[test] matching task 29's filter expected_s"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 819
claim = "fix_rows dates row additions from the task store's [[changes]], which task 27's condition (e) can reuse"

[[source]]
path = "claude/skills/review-v2-engine/SKILL.md"
line = 99
claim = "the Bounds and scope rule task 34 implements exists"
```

## Unactionable

1. **Task 17: the test file it needs is not in its files.** Its accept check is `cargo nextest run ... -E 'test(/^gate_run_list::.*(killed|progress)/)'`. `^gate_run_list::` matches only tests in `tomlctl/tests/gate_run_list.rs`, which is a module of the `it` binary (tomlctl/tests/it.rs:38). Unit tests in `src/gate/run_list.rs` would be named `gate::run_list::tests::…` and would not match. Task 17's files are run_list.rs, run_dir.rs, run.rs and gate.md, and its constraint says "Touch no file outside this task's files". No test matches the filter today. The worker can either break the constraint or ship a check that runs nothing. Missing: `tomlctl/tests/gate_run_list.rs` in its files.
2. **Task 18: same gap.** Its check filter is `^gate_run_list::.*resume` and its files leave out `tomlctl/tests/gate_run_list.rs`. No test matches today.
3. **Task 19: same gap.** Its filter is `^gate_run_list::.*(transient|retry_once)`, and the tests it needs (the no-parsed-ids guard, the DNS default, `retry = 1` recorded flaky) belong in `tomlctl/tests/gate_run_list.rs`, which is not in its files. The filter also already matches `transient_a_failure_matching_a_transient_pattern_is_retried_once` (tests/gate_run_list.rs:288), so as written it passes without the change (see Check commands).
4. **Task 21: the report directory is set in a file it doesn't own.** The Action gives each command a report directory `<D>/<id>.reports`. Today the report path is fixed when the list is written, at `tomlctl/src/plan/gate/run_dir.rs:173` (`dir.join(format!("{id}.report"))`), and that path goes into list.toml `report.path` and fills `{report_dir}`/`{report_name}`. Task 21's files (runner/dotnet.rs, runner/report.rs, gate/run_list.rs) leave that file out. A worker must guess at a workaround (for example, deriving the directory from `{report}` in the dotnet template) or go outside its files. Missing: the owner of the report path change, or `plan/gate/run_dir.rs` in its files.
5. **Task 22: the proof judging code is in a file it doesn't own.** The task proves dotnet accept checks from FQNs stored as `.log.passed.fqn`, with the constraint "Never prove from display names". Proof ids are read and judged in `tomlctl/src/plan/gate/record.rs`: `ids()` at :441 reads `log.passed`, and the proof at :600 calls `judge()` at :631. Task 22's files (runner/dotnet.rs, runner/mod.rs, runner/report.rs, gate/run_list.rs) leave out record.rs. So the worker can write the `.fqn` file and the patterns but cannot make a proof read them. The `--project` under `--solution` rule (assembly present in a TRX `storage`) also has to be enforced where the proof is judged. Missing: record.rs in its files, or a statement of which function moves where.
6. **Task 23: same record.rs gap for per-runner proofs.** "Prove an accept check only through the inner runner whose match recognises it" needs the proof reader at record.rs:441/:600 to read `<id>.<runner>.log.passed` and to choose the inner runner. Task 23's files leave out record.rs. Its own files only cover the `narrows` call in list.rs:237, which is the plan-check pre-filter, not the proof.
7. **Tasks 19, 20 and 23: list.toml and result.json types (depends on task 1).** D7, which is in each of these tasks' views, says `gate::run_dir` owns list.toml, the outcome vocabulary, result.json and the id files. C1 says task 1 moves `Outcome`/`NotRunReason` into `tomlctl/src/gate/run_dir.rs`. The row types `Entry`/`List`/`RerunResult`/`CommandResult` are at run_list.rs:66-223 and :369-395 today. Task 19 adds list.toml keys (`transient`, `retry`) that run-list must read. Task 20 adds `rerun_max_s` to the entry and `rerun.skipped`, `estimate_s`, `rerun.duration_s` and `total_s` to the result rows. Task 23 adds `runners` and per-runner id files. None of the three lists `tomlctl/src/gate/run_dir.rs`; only tasks 17 and 18 do. Task 1 has not run, so I could not confirm where its types end up. If task 1 does what D7 says, these three workers must edit a file they don't own. Missing: `tomlctl/src/gate/run_dir.rs` in the files of 19, 20 and 23, or a statement that the row types stay in run_list.rs.

No task is unactionable for a missing direction. Every task cites `design/direction.md#milestone-b`, and the gate tasks also cite the matching `design/gate-rules.md` or `design/progress.md` section. No task in B has a UI surface, so the look checks don't apply.

## False premises

None. The task premises and code references I checked all hold:
- the task 22 and task 33 probes hold;
- the `dirty_files` map (run_list.rs:896), the stop closure in `launch` (run.rs:77) and `atomic_write` with retry (io.rs:2427) exist;
- `ReportCase` (report.rs:29) and `NO_TESTS_IS_ERROR` (dotnet.rs:47) exist;
- `narrow_list`/`full_command`/`gate_sets`/`gate_passed` (list.rs) and `task_check::build` (task_check.rs:227) exist;
- `apply_base`/`mark` (record.rs:932/:413) exist;
- the narrow-accept refusal (record.rs:1165) and `flow_stores_tracked` (run_report.rs:514) exist;
- `load_at_head` exists, called from list.rs:198;
- the arg structs `ReviewRunStartArgs` (review/runs.rs:62) and `ReviewEscalationRecordArgs` (review/escalation.rs:60) exist; both are in task 34's files;
- the Workflow index `escalations` shape `{cell, text}` (review-v2.js:367) matches the record rows;
- the review engine's Bounds and scope rule exists (SKILL.md:99);
- `FEATURES` (cli/types/mod.rs:40) exists.

One small mismatch: D7 and D8 cite `run_list.rs:1131` for the no-op `stop::install`, but it is at :1132. The claim itself is true.

## Check commands

Run read-only from the repo root at cad29023:
- Task 22 premise `grep -q 'No selection translates' tomlctl/src/gate/runner/dotnet.rs`: holds (exit 0).
- Task 33 premise `grep -q 'fn refuse_uncommitted' tomlctl/src/plan/approve.rs`: holds (exit 0).
- C1 `grep -q 'pub(crate) enum Outcome' tomlctl/src/gate/run_dir.rs && …`: exit 2, "No such file or directory". That is expected, because task 1 creates the file.
- C4 `grep -q 'gate-run-list' tomlctl/src/gate/run_list.rs && … tomlctl/src/plan/progress.rs …`: exit 1. Expected before tasks 17 and 32.
- Task 35 `grep -q 'plan_progress' tomlctl/src/cli/types/mod.rs && grep -q 'flow_tracking' …`: exit 1, so it tells the before and after states apart.

I did not run the nextest accept checks. Each one builds the crate and belongs to the gate. Instead I compared each filter with the test names on the present tree:
- **Pass today, so they cannot tell whether the change landed:**
  - Task 19 `^gate_run_list::.*(transient|retry_once)` matches `gate_run_list::transient_a_failure_matching_a_transient_pattern_is_retried_once` (tests/gate_run_list.rs:288).
  - Task 22 `dotnet.*narrows` matches `gate::runner::dotnet::tests::narrows_no_dotnet_selection` (dotnet.rs:951). That test asserts `None` for `FullyQualifiedName=`, a bare value and `--filter-method`, the forms task 22 makes provable, so the worker must rewrite it. The task doesn't say so.
  - Task 29 `expected_s` matches `plan_probes::a_bad_capture_line_shows_the_expected_shape_and_a_cut_copy_of_the_line` (tests/plan_probes.rs:472), a `#[test]`.
- **Match no test today, so they tell the states apart:** tasks 17, 18, 20, 21, 23, 24, 25, 26, 27 (both checks), 28, 30, 31, 32, 33 and 34. nextest fails when no test matches.
- Task 35 `^capabilities::` is a guard over an existing test module and is fine as a guard.

## Coverage

Read the worker view and the files list of tasks 17 to 35, and the `files` of tasks 1 to 16 to see what milestone A provides.

Checked against code:
- `tomlctl/src/gate/{run_list.rs, run.rs, base.rs, runner/mod.rs, runner/dotnet.rs, runner/report.rs}`
- `tomlctl/src/plan/gate/{run_dir.rs, list.rs, record.rs}`
- `tomlctl/src/plan/{task_check.rs, approve.rs, stage.rs, run_report.rs, records.rs, commit_paths.rs}`
- `tomlctl/src/gates_config.rs`, `tomlctl/src/io.rs`, `tomlctl/src/tasks/{schema.rs, add.rs, update.rs}`
- `tomlctl/src/review/{runs.rs, escalation.rs}`, `tomlctl/src/cli/types/{cmd.rs, mod.rs}`
- `tomlctl/tests/{gate_run_list.rs, it.rs, plan_probes.rs}`, `tomlctl/README.md`, `claude/workflows/review-v2.js`, `claude/skills/review-v2-engine/SKILL.md`

Not checked:
- the code shape after milestone A: `gate/run_dir.rs`, `flow::tracking`, `runner::path_scope`, task-check's result file. Point 7 depends on it.
- the nextest outcomes, which need a build.
- whether `tasks/update.rs` is the only writer that changes a task row's status (task 32 assumes it is). Other modules match `Status::`, and I did not trace them all.
