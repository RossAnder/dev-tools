Verdict: milestone A is mostly actionable as written, but 6 points stop or mislead a worker (tasks 2, 3, 6, 8, 15) and no false premise was found; three accept checks cannot discriminate.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = ["docs/flows/v2-soak-fixes/design/direction.md", "docs/flows/v2-soak-fixes/design/tracking.md"]

[[source]]
path = "tomlctl/tests/plan_run_records.rs"
line = 422
claim = "an integration test helper writes plan task-check's record as result.json, outside task 2's files"

[[source]]
path = "tomlctl/tests/plan_emit.rs"
line = 1749
claim = "an integration test helper writes checks/task-<id>/result.json, outside task 2's files"

[[source]]
path = "tomlctl/tests/plan_task_check.rs"
line = 222
claim = "the task-check integration tests read result.json from the task's run dir, outside task 2's files"

[[source]]
path = "tomlctl/tests/plan_run_records.rs"
line = 441
claim = "existing tests already named *task_result* match task 2's nextest filter test(/task_result/)"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 296
claim = "existing test plan::gate::run_dir::tests::run_dir_a_fix_is_written_to_the_list_and_its_own_script matches task 1's filter test(/gate::run_dir::/)"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 269
claim = "Scope carries cd, manifest_path, packages, cwd; only manifest_path feeds the workspace-root lookup"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 427
claim = "task-check's scope_dir derives a workspace package only from a cargo --manifest-path"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 471
claim = "record.rs scope_dir returns empty for an unrecognised command, unlike task_check's copy"

[[source]]
path = "tomlctl/src/gate/runner/js.rs"
line = 355
claim = "the JS adapter's recognise sets no manifest path; a JS command's location is only cd/--cwd"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 427
claim = "mark joins log paths under scope_dir, so moving a JS command's scope to the workspace root changes base=skip"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 61
claim = "--for work prints paths, ignored, unmatched and untracked_by_folder today"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 192
claim = "an audit override matches by collapsed command text; no ref field exists today"

[[source]]
path = "tomlctl/src/plan/milestone.rs"
line = 461
claim = "check_after only refuses an after id not stored earlier; --after has no deferred or approval-time refusal"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 208
claim = "task-check overwrites the run dir's result.json with {task, digest, checks}"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 34
claim = "list.rs reads task-check's record through const TASK_RESULT = result.json"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 66
claim = "Outcome, NotRunReason, CommandResult and RunListResult are defined in run_list.rs today"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 73
claim = "the only non-test runs-root literals are the four consts plus this format!, as task 5 lists"

[[source]]
path = "tomlctl/src/io.rs"
line = 1474
claim = "the lock dir .claude/.locks is created with no ignore file"

[[source]]
path = "tomlctl/tests/common/mod.rs"
line = 431
claim = "the fixture cache notes that lock files travel with the cached .git, which tracks them"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 514
claim = "the legacy tomlctl.flowStoresTracked settings key tracking.md names is read here today"

[[source]]
path = "docs/flows/v2-soak-fixes/design/tracking.md"
claim = "the tracking mode, verb, exclude block and self-ignoring dirs task 4 implements"

[[source]]
path = "docs/flows/v2-soak-fixes/design/direction.md"
claim = "the milestone A direction every task cites"

[[source]]
path = "claude/skills/tomlctl/references/plan-engine.md"
line = 42
claim = "plan-engine.md already holds the words 'gone' and 'stage', so task 6's doc check passes today"
```

## Unactionable

1. **Task 2, file set too narrow for the rename.** "Write task-check's record to task-result.json ..." with the constraint "Touch no file outside this task's files." Three integration tests outside the task's files write or read task-check's record as `result.json`: `tomlctl/tests/plan_run_records.rs:422` (`write_task_result`, used by the `attempt_checks_come_from_the_task_result_*` tests), `tomlctl/tests/plan_emit.rs:1749` (`.../checks/task-{task}/result.json`) and `tomlctl/tests/plan_task_check.rs:222`. After the rename, those tests no longer seed or find the record, so the suite fails at the gate. The other option is to break the constraint. The plan does not settle which, so the three test files need to be added to task 2's files.

2. **Task 2, the empty-list outcome is left open.** "An empty check list becomes an explicit outcome of the type rather than an unmarked pass." The task does not name the outcome value or its field in `TaskResult`. It also does not say whether task-check then exits non-zero, or whether `plan/gate/list.rs`'s pending-check credit and `run_notes.rs` count an empty record as credit or as none. The worker would have to invent the vocabulary that milestone B's task-check coverage work then depends on.

3. **Task 3, the JS workspace root has no input.** "whose workspace root comes from an adapter hook: cargo [workspace] and package.json workspaces", and the accept check "a package.json workspace member resolves to the workspace root". Today the only input to `workspace_root` is the package directory taken from a cargo `--manifest-path` (`task_check.rs:427`, `record.rs:471`). A JS command carries only `cd`/`--cwd` (`gate/runner/mod.rs:269`, `js.rs:355`). The task never says which part of a JS command names the "member". It also never says whether a `cd web && bunx vitest ...` scope should move from `web` to the workspace root. `record.rs:427` joins log paths under that scope to decide `base = "skip"`, and vitest prints paths relative to its own root, so the choice changes base attribution for JS. The constraint only pins "The cargo behaviour is unchanged."

4. **Task 6, the definition of `paths` drops new files.** "paths (the commit pathspec: paths in the index or HEAD)". Read literally at emit time, a new untracked file the milestone created is in neither the index nor HEAD, so it would appear under `stage` but not under `paths`. A pathspec commit would then leave it out. The task needs to say that `paths` is the set that will be in the index or HEAD once `stage` is added, which is stage ∪ already-staged ∪ tracked, less `gone`. It also needs to say whether the existing `unmatched` key survives, since the constraint names only `ignored` and `untracked_by_folder`.

5. **Task 8, the override row's shape is left open.** "let a plan run report override row name ref instead of the command text". `overrides` (`run_report.rs:192`) matches on `text` today. The task does not say whether the ref goes in a new ndjson key (for example `ref`) or in `text`. It also does not say which run row `--include audit` reads the transcript directories from (the latest non-skipped `implement:<milestone>` row?), or whether `--transcript-dir` is accepted only on an `implement:` step, as `--store-digest` is (`records.rs:778`). The engines in milestone C will have to name these.

6. **Task 15, an unparseable constraint.** "refuse a deferred named milestone's approval-time rules exactly as --after does." `--after` has no deferred-milestone or approval-time refusal. `check_after` (`milestone.rs:461`) refuses only an id that is not stored earlier, and `add` otherwise checks only `require_open` and the audited store's `--reason`. A worker cannot tell what to refuse. The task also does not say whether, on an audited store, the edit to the named milestone's `after` list gets its own `changes` entry.

## False premises

None found. Each premise probe holds at `cad29023`: `enum Outcome` in run_list.rs, `list.toml` in record.rs, `const RESULT: &str = "result.json"` in task_check.rs, `fn workspace_root` in both files, `--no-renames` in worktree.rs, and `dotnet` in audit.rs. The cited evidence lines (run_list.rs:355-365, task_check.rs:34/208, list.rs:34/526-539) match. Task 5's list of literals (`RUNS_DIR` ×3, `GATE_RUNS_DIR`, `BUILD_LOCK`, holders.rs:73 `format!`) is complete for non-test code. Task 16's claim that the other link paths are already split per component holds (base.rs:195). The legacy key that tracking.md names is the one run_report.rs:514 reads.

## Check commands

Worker-run checks, run on the present tree. All are expected to fail before the change.

- T1 `grep -q 'pub(crate) enum Outcome' tomlctl/src/gate/run_dir.rs && grep -q 'pub(crate) enum NotRunReason' tomlctl/src/gate/run_dir.rs`: exit 2, "No such file or directory". It discriminates.
- T1 `! grep -q 'enum Outcome' tomlctl/src/gate/run_list.rs`: exit 1. It discriminates.
- T1 `grep -q 'gate::run_dir' tomlctl/src/plan/gate/record.rs && grep -q 'gate::run_dir' tomlctl/src/plan/gate/run_dir.rs`: exit 1. It discriminates.
- T2 `grep -q 'task-result.json' tomlctl/src/plan/task_check.rs`: exit 1. It discriminates.
- T2 `! grep -q 'const TASK_RESULT: &str = "result.json"' tomlctl/src/plan/gate/list.rs`: exit 1. It discriminates.
- T3 `! grep -qs 'fn workspace_root' tomlctl/src/plan/gate/record.rs tomlctl/src/plan/task_check.rs`: exit 1. It discriminates. The C3 contract check `grep -q 'pub(crate) fn path_scope' tomlctl/src/gate/runner/mod.rs` also exits 1.
- T4 `grep -q 'flow tracking' claude/skills/tomlctl/references/flow.md`: exit 1. The C2 check on `flow/tracking.rs` exits 2 because the file is absent. Both discriminate.
- T5 `! grep -rqE 'const [A-Z_]+: &str = "\.implement-v2-runs' tomlctl/src`: exit 1. It discriminates and also catches `BUILD_LOCK`.
- T6 `grep -q 'gone' .../plan-engine.md && grep -q 'stage' .../plan-engine.md`: **exit 0 on the present tree. It cannot discriminate**, because plan-engine.md:42-44 already says "is gone" and "stage" appears 19 times.
- T8 `grep -q 'transcript-dir' claude/skills/tomlctl/references/plan-run.md`: exit 1. It discriminates.

Gate-run nextest checks were not run, because each compiles the crate; that is left to the orchestrator. Their filters were checked by name instead:
- T1 `test(/gate::run_dir::/)` **cannot discriminate**. It already matches `plan::gate::run_dir::tests::run_dir_a_fix_is_written_to_the_list_and_its_own_script` (plan/gate/run_dir.rs:296), so it passes before the new module exists. Anchor it as `test(/^gate::run_dir::/)`.
- T2 `test(/task_result/)` **cannot discriminate**. It already matches `plan_run_records::attempt_checks_come_from_the_task_result_*` (plan_run_records.rs:441, 505). Once the rename lands, those tests fail for the reason in point 1.
- The other forward filters (path_scope, runs_root_ignores_itself, staged_rename|created_then_deleted, time_prefix|single_project_build|git_index_breach, audit_ref, transcript_dir, list_with_spec|commit_unresolved|dotted_spec_key, list_flow_filter, max_chars_text|template_implies_select|rows_alias, review_list_count, spec_git_index, at_separators, `^plan_drift::.*stale`, `^plan_milestone::.*before`) match no existing test function. The guard filters `^plan_commit_paths::` and `agents::audit::|^agents_audit::` match existing suites, as a guard should.

## Unverified risk (not counted)

Tasks 4 and 5 make `.claude/.locks` and `.implement-v2-runs` write a `.gitignore` of `*` when they are created. `tomlctl/tests/common/mod.rs:431` notes that fixture lock files "travel with the cached .git, which tracks them". Fixture repos without an ignore rule for these directories may therefore change what they commit, or what `commit-paths` and `report --include ignored` list. Only a full suite run would settle this, and the affected test files are outside both tasks' files.

## Coverage

Read: the worker view and file list of tasks 1-16, `design/direction.md` and `design/tracking.md`, plus the code each task names: gate/run_list.rs, gate/mod.rs, gate/runner/{mod,js}.rs, gate/base.rs, plan/gate/{run_dir,record,list}.rs, plan/{task_check,run_notes,holders,commit_paths,worktree,drift,milestone,records,run_report,check}.rs, agents/audit.rs, review/query.rs, io.rs lock dir, tasks/update.rs (by grep), cli/types/{plan,tasks,backlog,shared}.rs (by grep), and the integration tests named above. Every task cites `design/direction.md#milestone-a`. Tasks 1, 4, 5, 7, 9, 10, 11, 12, 13, 14 and 16 read as actionable as written. Not checked: whether task 11's `rows` alias can be done inside output.rs alone, since the "available fields" refusal is raised in convert.rs, which is outside its files; this needs a closer read of output.rs's path rewriting. Task 9's dotted-key message was checked only by grep (update.rs:821).
