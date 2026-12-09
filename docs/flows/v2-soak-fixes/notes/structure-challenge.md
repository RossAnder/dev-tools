Verdict: restructure (targeted): give the gate run directory one typed contract in `gate/`, separate task-check's record from the list runner's `result.json`, move command path-scoping into `gate::runner`, and add one `flow::tracking` module for the tracked/untracked choice; everything else extends in place.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = []

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 359
claim = "result.json and blocks.txt are written once, after every command has run"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 1131
claim = "stop::install is a no-op on Windows, so a stopped runner there is killed and writes nothing"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 86
claim = "Outcome and NotRunReason define the outcome/reason vocabulary as strings"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 398
claim = "run_list hand-parses list.toml"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 135
claim = "list.toml is written as a hand-built toml Table"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 121
claim = "prepare refuses an occupied run directory"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 329
claim = "record.rs parses list.toml a second time"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 368
claim = "RunDir::unrun reads result.json by literal keys and credits only reason tier; any other unrecorded command stays owed"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 657
claim = "check_complete refuses a full round missing an owed command"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 471
claim = "scope_dir/workspace_root/join_rel, cargo [workspace] only, used by mark() for base blame"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 424
claim = "second, already diverged copy of scope_dir/workspace_root/join_rel used by is_noise"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 122
claim = "task-check wipes its run dir at start"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 134
claim = "an empty check list runs nothing and passes"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 163
claim = "task-check re-matches outcome and reason strings by literal"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 208
claim = "task-check writes its own result.json into the same dir run_list just wrote result.json to"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 528
claim = "add_pending reads task-check result.json by path and literal keys"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 555
claim = "gate_passed: a passing narrow run never passes the gate"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 585
claim = "narrow_list is built from the recorded run's failures, not filtered by the milestone's current gates"

[[source]]
path = "tomlctl/src/plan/run_notes.rs"
line = 186
claim = "third reader of task-check result.json, with its own literal outcome match"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 38
claim = "Adapter trait already carries per-runner facts (narrows, report ids, build lock)"

[[source]]
path = "tomlctl/src/gate/runner/mod.rs"
line = 587
claim = "narrows requires equal runner and scope, the per-class .NET proof gap is adapter-local"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 424
claim = "refuse_uncommitted refuses ignored or untracked flow files, which untracked mode makes permanent"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 514
claim = "the only code reader of the tracking choice is private, bool-valued and reads tracked .claude/settings.json"

[[source]]
path = "tomlctl/src/plan/commit_paths.rs"
line = 68
claim = "--for flow always scopes the flow's stores into a commit"

[[source]]
path = "tomlctl/src/plan/drift.rs"
line = 70
claim = "drift refuses when the approval commit no longer resolves, e.g. after a rebase"

[[source]]
path = "tomlctl/src/io.rs"
line = 1447
claim = "store locks live under .claude/.locks/, created with no ignore of their own"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 33
claim = "one of six independent .implement-v2-runs literals (also run_list, task_check, holders, run_notes, record)"

[[source]]
path = ".gitignore"
line = 50
claim = "only this repo's own .gitignore hides .implement-v2-runs/; other repos get no such entry"

[[source]]
path = "claude/skills/plan-v2-engine/references/open-and-challenge.md"
line = 28
claim = "engine prose reads the tracking key with json get and forbids recording false"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 337
claim = "the pool already has a stop-new-starts, drain-in-flight mode (missingAgent)"

[[source]]
path = "claude/workflows/tests/harness.test.mjs"
line = 29
claim = "Workflow globals are args, agent, parallel, pipeline, phase, log, workflow: no file access"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 22
claim = "audit defaults are one pattern table; compile-check false positives are local"
```

## What the change does to the code as it stands

Most of the intent fits the existing seams. Per-runner facts such as .NET per-class proofs, `--no-build` and MTP/VSTest go to the `Adapter` impls (`gate/runner/mod.rs:38`, with `narrows` at `:587`). Gate-list policy goes to `plan/gate/list.rs`: a narrow round closing the gate is `gate_passed` at `:555`, and a narrow list following current gates is a filter in `narrow_list` at `:585`. Transient and long-test retry policy goes to `Runner::run_entry` (`gate/run_list.rs:627-765`). Drain goes to the pool's existing stop-new-starts path (`implement-v2-milestone.js:337-344`). Audit defaults are one table (`agents/audit.rs:22`), and CLI output shaping is all in `output.rs`. None of those needs a move.

Four places would force the same edit at several sites, or a collision.

### 1. The run-directory contract has no owner, and keeping credit for a stopped run forces edits on both sides

- **Writer.** `run_list` writes `result.json` and `blocks.txt` only after every command (`gate/run_list.rs:359-365`). On Windows `stop::install` is a no-op (`:1131`), so a stopped runner is killed and leaves nothing. To keep credit for what passed, and to publish gate progress, the runner must persist each command's result as it finishes.
- **Reader.** `plan/gate/record.rs` `RunDir` re-parses `list.toml` (`:329`) and reads `result.json` by literal keys. It credits a missing command only when it is `not_run` with reason `"tier"` (`:379-383`). Every other missing command stays owed, and `check_complete` refuses the round (`:657`). So recording a stopped run forces new literal-string handling at `record.rs:379` that mirrors `NotRunReason::as_str` (`run_list.rs:116`).
- **`list.toml` has three hand-rolled codecs.** It is written in `plan/gate/run_dir.rs:135`, parsed in `gate/run_list.rs:398`, and parsed again in `record.rs:329`. Any new per-command key, such as a credit or progress state, lands in all three.
- **Proposed fix.** A new `tomlctl/src/gate/run_dir.rs`, which reads no flow store and so fits `gate/mod.rs`'s rule. It would own:
  - the `list.toml` entry type with its read and write,
  - `Outcome`, `NotRunReason`, `CommandResult` and `RunListResult` (moved out of `run_list.rs:65-277`),
  - `result.json`, rewritten after each command with a `state` (`running`, `done` or `stopped`). That file is the documented progress file for a running gate.
  - typed readers for `.log.ids` and `.log.passed`.
- **What uses it.** `run_list.rs` keeps only execution: `Runner`, attempts, locks and stop. `plan/gate/run_dir.rs` keeps `prepare` and `script` but writes through the shared type. `record.rs` `RunDir` becomes a thin caller.
- **Relaunch.** `prepare` refuses an occupied dir (`plan/gate/run_dir.rs:121`). A relaunch therefore records the stopped run and then gates the remainder through the existing `--rerun` merge (`record.rs:172,199`). No new credit store is needed.
- **Refuted if** the chosen design puts no new state into `result.json` and `record.rs` never needs to read a stop reason, for example if stopped credit is taken from `blocks.txt` alone.

### 2. Task-check's record shares the list runner's file name, and keeping stopped credit makes that a collision

- **The shared file.** `plan task-check` runs the list runner into its dir (`task_check.rs:125,143`), and the runner writes `<dir>/result.json`. Task-check then overwrites the same path with a different schema, `{task, digest, checks}` (`task_check.rs:208`).
- **The readers.** That schema is read by `list.rs:528` (`add_pending` credit, keyed on `digest` and `checks`) and by `run_notes.rs:186`. Each builds the path itself and matches outcome strings by literal (`list.rs:37,489-493`, `run_notes.rs:203-207`, `task_check.rs:163-166`).
- **What breaks.** Once the runner writes `result.json` mid-run (claim 1), a task-check killed mid-run leaves the runner's schema at that path. Both readers then silently find no `digest` or `checks`, and all credit is lost. Task-check also wipes the dir at start (`task_check.rs:122`), which discards whatever a stopped run passed.
- **Proposed fix.**
  - Give task-check's record its own file name and a `TaskResult` type in `task_check.rs`, with one `read_task_result(root, slug, task)` used by `list.rs` and `run_notes.rs`.
  - Map outcomes through `Outcome::passed()` rather than string lists.
  - The empty-list pass at `task_check.rs:134` becomes an explicit outcome in the same type.
- **Refuted if** `run_list` keeps writing only at the end and task-check is never stopped mid-run on any platform. On Windows, `run_list.rs:1131` says it is.

### 3. Path scoping for blame lives twice, outside the runner module, and only knows cargo

- **Two copies.** `scope_dir`, `workspace_root` and `join_rel` exist in `record.rs:471-531`, used by `RunDir::mark` to set `base = "skip"`, and in `task_check.rs:424-488`, used by `is_noise`. The copies have already diverged: only task-check handles an unrecognised command's `cd`.
- **Cargo only.** `workspace_root` finds a root only through a `Cargo.toml` `[workspace]` line (`record.rs:496-511`).
- **What it forces.** A blame fix for bun workspaces that resolves log paths against the package rather than the repository root has to be made in both copies.
- **Proposed fix.** Move the three functions once into `gate::runner` as `runner::path_scope(command, config, root)`, with an `Adapter` hook for workspace roots (cargo `[workspace]`, `package.json` workspaces). Both callers use it.
- **Refuted if** the bun-workspace blame fix does not change how a failing log's paths resolve, for example if it is purely a base-list `cwd` change in `list.rs:691`.

### 4. The tracked/untracked choice has one private, two-valued reader; untracked mode needs at least four code consumers

- **Today's reader.** `run_report.rs:514` `flow_stores_tracked` is private and returns `false` for both "unset" and "untracked". It reads `.claude/settings.json`, which is itself a tracked file. The engine prose reads the same key with `json get` and forbids recording `false` (`open-and-challenge.md:28`).
- **Consumers untracked mode adds:**
  - `approve.rs:424` `refuse_uncommitted`, which refuses ignored flow files with `--ignored`. That makes approval impossible in untracked mode.
  - `commit_paths.rs:68` `--for flow`, which must list nothing.
  - `run_report.rs:85`.
  - `drift.rs:70` `refuse_unresolved`. An approval or row commit stamp that a rebase rewrote stops resolving, which is the stale-stamp failure.
- **"A tracked repo never stops on run or lock files".** `.implement-v2-runs/` is ignored only by this repository's own `.gitignore:50`. `.claude/.locks/` is created at `io.rs:1447-1477` with no ignore at all. The runs root is built from six separate literals (`list.rs:33`, `run_list.rs:39`, `task_check.rs:33`, `run_notes.rs:27`, `record.rs:68`, `holders.rs:73`).
- **Proposed fix.** Add `tomlctl/src/flow/tracking.rs`, holding:
  - a tri-state `Mode` (`Unset`, `Tracked` or `Untracked`), read from a location that is never committed;
  - the short list of path roots tomlctl owns, which the exclude writer uses for untracked mode;
  - `runs_root(root)` and the lock-dir creation, each writing a self-ignoring `.gitignore` (`*`) on first creation;
  - a small verb such as `tomlctl flow tracking [--set]` that the engines call in place of `json get`.

  The four consumers above call it, and the six runs-root literals call `runs_root`.
- **Refuted if** untracked mode is implemented without `plan approve` changing, which `approve.rs:424-456` rules out, or if every consumer can keep reading a bool, which cannot tell "never asked" from "chose untracked".

## What stays as it is, and the alternatives ruled out

- **The milestone Workflow stays.** It has no file access (`harness.test.mjs:29`), so it can neither publish a progress file nor poll a drain request.
  - Progress is derived by tomlctl from the task statuses workers already write.
  - Drain reaches the pool through a worker's return. The pool launches only after a return (`implement-v2-milestone.js:356-360`), so the existing missing-agent stop path (`:337-344`) only needs a second trigger.
  - No restructure there.
- **No single registry for every flow path.** About 50 files hold flow-path literals. Untracked mode moves no file; it only needs the handful of ignore roots in `flow::tracking`, so a registry is not forced.
- **No "credit" module unifying whitespace carry, task-check credit, proofs and stopped-run credit.** Each keys on different evidence: plan-store tree digests (`list.rs:53`), the row's files digest (`list.rs:479`), suite ids (`record.rs:565`), and the same round's run. A stopped relaunch reuses the `--rerun` merge, so unifying would not remove an edit.
- **No split of `record.rs` (1600 lines) by mode.** The intent's edits in it land in `RunDir`, which claim 1 moves out, and in `mark`, which claim 3 thins. `record_base` and `record_accept` are untouched.
- **No further split of `run_list.rs`.** The transient-retry and long-failure-rerun policies are both inside `run_entry` (`:645`, `:662`). After claim 1 the file is execution only.
- **No restructure of the engine prose.** The new procedures (re-scope at gate, insert or append a milestone, stop a gate to fix, two plan sessions, fix-round counting) are new sections under `implement-v2-engine/references/` and `plan-v2-engine/references/`.

**Coverage.** Read in full: `tomlctl/src/gate/run_list.rs`, `tomlctl/src/plan/gate/list.rs`, `tomlctl/src/plan/gate/run_dir.rs`, `tomlctl/src/plan/commit_paths.rs` and `claude/workflows/implement-v2-milestone.js`. Read in part:
- `tomlctl/src/plan/gate/record.rs` (`:1-720` and its outline)
- `tomlctl/src/plan/task_check.rs` (`:1-310` and `:395-488`)
- `tomlctl/src/gate/runner/mod.rs` (Adapter, Scope, `narrows`, `log_paths`)
- `tomlctl/src/gate/runner/dotnet.rs` and `js.rs` (headers and option tables)
- `tomlctl/src/plan/approve.rs` (header, `refuse_uncommitted`)
- `tomlctl/src/plan/drift.rs` (header, `refuse_unresolved`)
- `tomlctl/src/plan/run_report.rs` (`flow_stores_tracked`)
- `tomlctl/src/plan/run_notes.rs` (`recorded_checks`)
- `tomlctl/src/agents/audit.rs` (header and outline)
- `tomlctl/src/io.rs` (lock path)
- `tomlctl/src/gate/mod.rs`
- `claude/workflows/tests/harness.test.mjs` (globals)
- `.gitignore`
- the tracking passages of `plan-v2-engine/references/open-and-challenge.md` and `approve.md`

No build or test was run.
