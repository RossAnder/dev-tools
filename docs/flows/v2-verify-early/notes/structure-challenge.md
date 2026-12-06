Verdict: restructure: move what the tooling knows about each test runner (recognising a command, its narrow and rerun forms, whether it stops at the first failure, failed and passed ids from its log) out of the verification agent's prompt shell, gate.md's prose and four scattered Rust sites into one slug-free `tomlctl/src/gate/runner` module. The gate list, the gate record, the run-report audit and the verification agent all call that module. Everything else in this work extends the code where it already sits.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = "claude/agents/verification.md"
line = 54
claim = "extract.sh, a heredoc in the agent's Step 0, is the only failed-id and summary parser, with per-runner awk/grep/sed for nextest, libtest, bun, vitest, jest, pytest, dotnet; it extracts failed ids only"

[[source]]
path = "claude/agents/verification.md"
line = 43
claim = "the rerun form for each runner is prose the agent and orchestrator apply by judgement"

[[source]]
path = "claude/agents/verification.md"
line = 135
claim = "each command is its own Step 1 launch (plus polls), Step 2 extract call and Step 4 entry call: agent turns grow with list length"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 41
claim = "when a gate carries no stored rerun the orchestrator judges one per runner"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 175
claim = "gate_sets lists every gate-owned accept check as its own command and skips a `covered` one with no proof it ran"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 470
claim = "escape_regex re-implements ids_regex.sh from verification.md, by its own comment"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 996
claim = "without_passes knows nextest and libtest pass lines only; record already reads each gate log through read_gate_log"

[[source]]
path = "tomlctl/src/plan/gate/blocks.rs"
line = 243
claim = "the record takes failed ids from the `<log>.ids` file extract.sh writes"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 350
claim = "narrow_test recognises only cargo test --lib and nextest as a worker's allowed narrow test"

[[source]]
path = "tomlctl/src/plan/run_report.rs"
line = 45
claim = "WORKER_CHECKS hard-codes this repo's tomlctl and bun commands"

[[source]]
path = "tomlctl/src/agents/audit.rs"
line = 17
claim = "default audit patterns flag any bun/npm test, vitest, pytest, dotnet test run as a gate-owned run"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 329
claim = "Accept::owner derives gate ownership from writes_build; covered_by names a gate but carries no test id"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 431
claim = "MilestoneSpec keeps per-gate attributes as parallel arrays keyed by gate text (external_gates, baseline_gates, gate_reruns, gate_locks)"

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 11
claim = "stated stance: tomlctl never runs a stored command"

[[source]]
path = "tomlctl/src/gate/run.rs"
line = 51
claim = "gate run already executes whatever argv it is given, e.g. `<SH> <D>/cN.sh`"

[[source]]
path = "tomlctl/src/gate/mod.rs"
line = 1
claim = "the gate group is slug-free machinery for orchestrator and verification agent alike"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 61
claim = "--link refuses a file and a path already in the checkout; --copy refuses a directory: ignored files under a tracked directory cannot be brought in"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 111
claim = "remove already unlinks, force-removes the worktree, then remove_dir_all and prune"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 102
claim = "unwritable refuses any .claude/ target that has a .sha256 sidecar as a store only tomlctl writes"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 518
claim = "worker view prints every decision whose binds reach the row through bind_names"

[[source]]
path = "tomlctl/src/plan/view.rs"
line = 651
claim = "bind_names lets a directory bind reach every file under it and a task bind reach every row sharing one of its files"

[[source]]
path = "claude/agents/plan-worker-lite.md"
line = 84
claim = "shared worker Checks block forbids running any `Run by: gate` check and makes the format check conditional on CLAUDE.md naming one"

[[source]]
path = "claude/workflows/implement-v2-milestone.js"
line = 309
claim = "a `builds` task runs only on an empty pool; workflow scripts launch agents and run no shell"

[[source]]
path = "tomlctl/src/plan/emit.rs"
line = 752
claim = "`builds` is true for a row owning a worker-run check that writes the build"

[[source]]
path = "tomlctl/src/generated.rs"
line = 14
claim = "precedent for a project-level command config (.claude/generated.toml) read by plan check, gate-list, the worker view and request add"
```

## What the change does to the code as it stands

Most of the future state lands where it would be expected to: base.rs, holders.rs, view.rs, the worker's Checks prose and the pool. One concern in it is spread across seven sites in two languages, and this change adds to every one of them. That concern is knowing a test runner: what command it is, how to rerun only its failures, whether it stops at the first failure, and which tests a log shows failed or passed.

Where that knowledge lives today:

- `claude/agents/verification.md:54-81`: `extract.sh`. This is awk, grep and sed inside a heredoc in a haiku agent's prompt, covering nextest, libtest, bun, vitest/jest, pytest, `go test` and dotnet (MTP and VSTest). It writes `<log>.ids` (failed ids only), a summary line and a flaky-marker count.
- `claude/agents/verification.md:43` and `claude/skills/implement-v2-engine/references/gate.md:41`: prose naming each runner's rerun form. When the milestone stores none, the orchestrator judges a rerun template.
- `tomlctl/src/plan/gate/list.rs:437-481`: `fill_rerun` and `escape_regex`. The second's doc says it is "the same escape `ids_regex.sh` applies" (`verification.md:83-85`).
- `tomlctl/src/plan/gate/record.rs:996`: `without_passes` knows the nextest and libtest pass lines only.
- `tomlctl/src/plan/run_report.rs:350-360`: `narrow_test` accepts only `cargo test --lib -- <name>` and nextest filters as a worker's own test. `WORKER_CHECKS` (`:45`) hard-codes this repository's commands.
- `tomlctl/src/agents/audit.rs:17-23`: regexes that treat any bun, npm, vitest, pytest or dotnet test run as a gate's.

No test exercises `extract.sh`. `rg verification tomlctl/tests` finds only agent-type rows and one refusal-text fixture.

What the future state forces on those sites:

1. **(6) "every test an accept check names is proved to exist and to have run and passed".** The gate has to read passed ids out of a suite's log or report, for nextest, libtest, bun, vitest, pytest and dotnet, and the `covered` skip at `list.rs:177` must become a proof that the record checks. As things stand that means a passed-id parser in the shell heredoc, which writes something like `<log>.passed`, plus a reader in `blocks.rs`, or a second parser in Rust inside `record.rs`, which already reads the log (`record.rs:1013`). Either way the same log formats end up parsed in two places. The failed-id half has to stay where the agent can call it, because Step 3.4.2 (`verification.md:178`) narrows its rerun from those ids.
2. **(5) and (11) "no test runs twice" and "a milestone's gate list is the milestone's own gates and no more".** `gate_sets` (`list.rs:175-205`) has to decide whether a gate-owned accept check is a narrowed run of one of the milestone's suite gates. It must decide from the accept `check` strings already stored, because (11) replays existing project stores that carry no new field. That means parsing a command into runner, scope (manifest, package, `cd` prefix) and named tests. `run_report.rs:350` does this today for cargo alone.
3. **(4) "flaky told apart without a fix round".** The narrow rerun works only when a template exists. Deriving one from the runner, instead of from orchestrator judgement (`gate.md:41`), needs the same command recognition.
4. **(7) "one run of a suite shows all of its failures".** Something has to know which runner stops early: cargo test without `--no-fail-fast`, `bun test --bail`, `pytest -x`, `vitest --bail`. A plan-time check in `plan/check.rs` needs that per-runner fact.
5. **(2) "a test a task wrote or changed has run and passed before the gate".** However the planner places that run, the worker's narrow test on bun, vitest, pytest or dotnet is a `breach` under `run_report.rs:312` and `:350`, because `narrow_test` knows only cargo.
6. **(3) "the long run starts only after the cheap checks pass".** Ordering needs a cheap-or-long class for each gate. The class can be stored as one more parallel per-gate array (`schema.rs:431-460`, about 24 sites in `milestone.rs` for `gate_locks` alone), or it can be derived from runner recognition. Only the derived class works on the replayed stores of (11) without re-authoring them.

Without one home for this knowledge, each item edits two to four of those seven sites, half of them untested shell in an agent prompt. With one, each item is one adapter edit plus a call.

## Drafted structure

**New: `tomlctl/src/gate/runner/`**, slug-free, inside the `gate` group, whose charter at `gate/mod.rs:1-3` already says "machinery a gate run stands on, for the orchestrator and the verification agent alike". It runs nothing.

- `recognise(command) -> Option<Recognised>`: the runner (nextest, libtest, bun, vitest, jest, pytest, dotnet MTP, dotnet VSTest), its scope (the `cd` prefix, `--manifest-path` or `-p`, path args), the named tests when the run is narrowed, `stops_early: bool`, and a cost class (`cheap` for format, lint and type-check commands that run no tests, `suite` otherwise).
- `parse_log(recognised_or_none, bytes) -> LogFacts {summary, failed, passed, flaky_markers, passed_any}`. This ports `extract.sh` line for line and adds passed ids. With no recognised runner it tries every format, as `extract.sh` does now. An alternative inside the same module is to read JUnit or TRX reports instead of console text, if the planner chooses to add report flags to the gates. That adds one more fact to each adapter and changes nothing else.
- `rerun`: `fill_rerun` and `escape_regex` move here from `list.rs:437-481`, plus `default_rerun(&Recognised)` for a gate with no stored template.
- `without_passes` moves here from `record.rs:996`, made runner-wide.

**New leaf verb: `tomlctl gate extract --log <L> [--command-file <cN.sh>]`.** It prints exactly the lines `extract.sh` prints today (`SUMMARY`, `PASSED_ANY`, `FAILED_COUNT`, `FAILED_IDS`, `FLAKY_MARKERS`, `--- tail ---`) and writes `<L>.ids` plus a new `<L>.passed`. The heredoc in `verification.md` Step 0 shrinks to a call to it, and `entry.sh` and every v1 caller see the same lines. `ids_regex.sh` gives way to `tomlctl gate rerun --template <t> --ids-file <f>`, so only one escape exists. The agent already depends on `tomlctl gate run` for every command (`verification.md:137`), so this adds no new dependency.

**Optional second step, which the planner may veto independently: `tomlctl gate run-list --run-dir <D>`.** It runs Steps 1–4 of `verification.md` for every `cN.sh` in order, using the options the agent writes to `<D>/list.toml`, and does the classification, the one transient retry, the narrow rerun and the `blocks.txt` entry itself. The agent's job becomes one detached launch, polling, and returning `blocks.txt`. This answers the intent's "stepped through one command at a time by an agent" and future-state (5). It executes nothing that `gate run` (`run.rs:51`) does not already execute, since each command still runs as `<SH> <D>/cN.sh` written by the agent, and it reads no flow store. That keeps it outside the "never runs a stored command" stance at `probes.rs:11-14`, but the planner should state that reading explicitly.

**Callers after the move:**

- `plan/gate/list.rs` `gate_sets`: a gate-owned or `covered` accept check whose `recognise` is a narrowed run of a milestone suite gate with the same runner and scope becomes a `proofs: [{task, accept, gate, ids}]` entry instead of a command. Accept checks that are not tests in a gate's suite stay as commands or move to the cheap tier, which is the planner's call. Gates are emitted cheap before suite. `rerun` comes from the stored `gate_reruns`, or else from `runner::default_rerun`.
- `plan/gate/record.rs`: for each proof, read the covering gate's log through the existing `read_gate_log` and `runner::parse_log`. A proof whose id is absent from `passed` records as a failure of that accept check, which covers both "never existed" and "did not run". This is the check that (6) needs.
- `plan/run_report.rs`: `narrow_test` becomes `runner::recognise(seg).is_some_and(narrowed)`.
- `plan/check.rs`: a milestone suite gate whose `recognise` says `stops_early` is reported at plan time, for (7).
- `plan/gate/blocks.rs`: unchanged; it still reads `<log>.ids`.

## Where the present structure holds

Each item below is a local edit, and the alternative was not drafted.

- **(8) base rerun.** `base.rs:61-100` refuses a file under `--link`, refuses a destination that already exists in the checkout, and refuses a directory under `--copy`, so ignored files inside a tracked directory cannot get in. The fix is one more mode in `add`, for example `--copy` of a directory meaning its `git ls-files --others --ignored --exclude-standard` files. `remove` already force-removes the worktree, runs `remove_dir_all` and prunes (`base.rs:111-148`). "Skipped when it could tell nothing" belongs in `gate-fix.md:19`, which already leaves out forward accept checks. Extending that rule to failures in tests the milestone added needs `runner::parse_log` and nothing more.
- **(9) `.claude/` writes.** The refusal is one condition, `holders.rs:105-108`, which treats any `.claude/` file with a `.sha256` sidecar as a store only tomlctl writes. The fix is that condition plus refreshing the sidecar in the request copy step.
- **(10) the worker view.** The over-wide set comes from `bind_names` (`view.rs:651-668`): a directory bind reaches every file under it, and a task bind reaches every row that shares any file with it. Its caller is `view.rs:518-528`. Both are local edits.
- **(1) format and lint at the task.** The worker's Checks block (`plan-worker-lite.md:84-88`, a shared block) runs a format check only when the project's `CLAUDE.md` names one. A structured per-file check config can follow the `.claude/generated.toml` precedent (`generated.rs:14`, already read by the worker view, gate-list, plan check and request add), so the view prints the exact command for the task's files. That is an extension in an existing pattern.
- **(2) a task's own test.** The pool runs a `builds` row on an empty pool (`implement-v2-milestone.js:309-317`, `emit.rs:752`). Making every test-writing row `builds` would serialise the milestone, so the planner should place this run under `max_compile_parallel` or in a pre-gate tier instead. Either choice extends the pool or the gate list. The only structural part, recognising the narrow test across stacks, is covered by the runner module.

## Claims and what would refute them

- C1: Future-state (6) forces passed-id parsing for six stacks into `extract.sh` (`verification.md:54-81`), and again in Rust if the record checks proofs. Refuted if the gates already emit a machine-readable report that the record could read without per-runner parsing, or if a test of `extract.sh` exists that would cover the new parser.
- C2: The regex escape exists twice today (`list.rs:470` against `verification.md:84`). Refuted if the two escapes differ on purpose. Their comments say they are the same.
- C3: (2) on non-cargo stacks makes a worker's narrow test a `breach` (`run_report.rs:312`, `:350`, `audit.rs:17-23`). Refuted if `run_report` is not run for projects on those stacks.
- C4: (11) forbids a stored tier or coverage field as the only source, because replayed stores lack one, so recognition from the stored command strings is needed (`list.rs:175-205`, `schema.rs:303-324`). Refuted if the replay step is meant to re-author plans first.
- C5, which applies only to `run-list`: agent turns per gate grow with command count, at about three or more per command (`verification.md:139-188`). Refuted if the gate logs show agent overhead under a few percent of command time across a real milestone. Only a recorded gate run can settle this. I did not measure it.

Coverage: read in full were `claude/agents/verification.md`, `claude/agents/plan-worker-lite.md`, `claude/workflows/implement-v2-milestone.js`, `claude/skills/implement-v2-engine/references/gate.md`, `claude/skills/implement-v2-engine/references/gate-fix.md`, `tomlctl/src/plan/gate/list.rs`, `tomlctl/src/gate/run.rs`, `tomlctl/src/gate/base.rs` and `tomlctl/src/gate/mod.rs`. Read in part were `tomlctl/src/plan/gate/record.rs` (60-220, 985-1030), `tomlctl/src/plan/gate/blocks.rs` (1-30, 225-284), `tomlctl/src/plan/view.rs` (495-834), `tomlctl/src/plan/request.rs` (255-332), `tomlctl/src/plan/holders.rs` (92-137), `tomlctl/src/tasks/schema.rs` (280-470), `tomlctl/src/plan/probes.rs` (1-200), `tomlctl/src/plan/emit.rs` (700-790), `tomlctl/src/plan/run_report.rs` (30-60, 280-380), `tomlctl/src/agents/audit.rs` (1-40) and `tomlctl/src/generated.rs` (1-40).

Alternatives ruled out:

- Adding passed ids to `extract.sh` and a reader in `blocks.rs`. It splits one set of log formats across shell and Rust and leaves the new parser untested.
- Running the gate from the Workflow script. Workflow scripts only call `agent()` (`implement-v2-milestone.js:325`) and run no shell.
- Replacing the parallel per-gate arrays of `MilestoneSpec` with a table per gate. It is not forced if the cheap-or-long class is derived. It would also mean migrating real projects' stores, which works against (11).
- Moving `.claude/` writes or the worker view's decision filter into new modules. Both are single-function edits.
