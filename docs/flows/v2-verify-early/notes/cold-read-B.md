Verdict: not carryable as written. Four unactionable points and one false premise would stop a worker in tasks 13, 14/16, 15 and 17. Tasks 18 and 19 are actionable.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = []

[[source]]
path = "tomlctl/src/plan/dispatch.rs"
line = 55
claim = "`plan gate` dispatches to approve::gate, not to stage.rs"

[[source]]
path = "tomlctl/src/plan/approve.rs"
line = 60
claim = "gate_report builds the plan gate screen, including stops at line 131"

[[source]]
path = "tomlctl/src/plan/stage.rs"
line = 1
claim = "stage.rs is `plan stage`, where a plan stands, and not the gate screen"

[[source]]
path = "docs/flows/v2-verify-early/design/verify.md"
line = 118
claim = "the list runner runs `<id>.fix.sh` for a command that carries `fix`, and no list.toml key for fix is shown"

[[source]]
path = "tomlctl/src/gate/mod.rs"
line = 14
claim = "gate submodules are private (`mod run;`), so a new run_list module is private unless task 14 exports it"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 552
claim = "GateRound and GateCommand, with their parse (1536, 1567) and serialise (1655) code, live in schema.rs"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 196
claim = "CheckResult holds only pass, fail and not-run"

[[source]]
path = "tomlctl/src/plan/run_notes.rs"
line = 168
claim = "attempt.checks is taken from the note as CheckRun rows"

[[source]]
path = "tomlctl/src/plan/gate/blocks.rs"
line = 240
claim = "the record already reads `<log>.ids` beside a block's log"

[[source]]
path = "tomlctl/src/plan/probes.rs"
line = 11
claim = "the old stance sentence 'never runs a stored command' is present at base"

[[source]]
path = "tomlctl/src/gate/run.rs"
line = 53
claim = "gate run launches through os::spawn"
```

## Unactionable

1. **Task 13 and 16 (and 14), the fix script has no owner.** Task 14 runs `<D>/<id>.fix.sh` for a command that "carries a `fix`" (design/verify.md#list-runner, verify.md:118). Task 16 says the task-check list carries "the gate's fix form over those same files" and must be written "with the run-directory writer". Task 17 says a task-tier entry "carries the same fix". But task 13, the only task holding `tomlctl/src/plan/gate/run_dir.rs`, is told to write only `list.toml` and "one `<D>/<id>.sh` per command". The design's list.toml example has no `fix` key, and no task says what the key holds (a command string? a flag?) or that the writer emits `<id>.fix.sh`. Tasks 16 and 17 do not hold run_dir.rs, so they cannot add it. Missing: an instruction in task 13 to write `fix` into list.toml (with its shape) and to emit `<id>.fix.sh`, which task 14 then reads.

2. **Task 16, the list runner's library entry is not settled.** Task 16 says "call the list runner as a library, never as a child process". Task 14's spec only adds the verb `gate run-list`. It says to split run.rs's launch into a shared function, but it names no crate-visible function that takes a run directory and returns the compact result. Today every gate submodule is private (`mod run;` at tomlctl/src/gate/mod.rs:14). Task 16's files exclude tomlctl/src/gate/mod.rs and tomlctl/src/gate/run_list.rs, so if task 14 leaves the module private, task 16 cannot reach it without touching files it does not hold. Missing: task 14 should name the `pub(crate)` entry (signature and return type) that task 16 calls.

3. **Task 15, schema.rs is needed but not in the file list.** The task adds `pre_gate = true` to the round row and `base = "skip"` to a failed command. Both are store keys of GateRound and GateCommand, which are defined, parsed and serialised in tomlctl/src/plan/schema.rs (structs at 552/579, parse at 1536/1567, serialise at 1655). The proof outcome may also need a field there. Task 15's files are record.rs, blocks.rs, the test and plan-run.md, and its constraints forbid touching any other file. A worker cannot store the keys without schema.rs. Missing: tomlctl/src/plan/schema.rs in task 15's files.

4. **Task 17, the check outcomes have no mapping onto attempt results.** "make plan run notes take an attempt's check outcomes from the task's result.json." An attempt's checks are `CheckRun { command, result: CheckResult }` (schema.rs:524), and CheckResult has only pass, fail and not-run (schema.rs:196). result.json outcomes include fixed, flaky, noise and timeout. The task does not say how each one maps (is noise a pass? a fail? not-run?), and schema.rs is not in its files, so it cannot extend the vocabulary either. Missing: the mapping, or schema.rs plus the new values.

## False premises

1. **Task 13: "find where plan gate builds its output (plan/stage.rs holds the gate screen's inputs)".** stage.rs is `plan stage` (its header, stage.rs:1: "where a plan stands, computed from what exists on disk"). `plan gate` dispatches to approve::gate (dispatch.rs:55), and the screen is built by `gate_report` in tomlctl/src/plan/approve.rs:60 (its `stops` at approve.rs:131). approve.rs is not in task 13's files and stage.rs is not needed. The task does say to ask for a file if it is elsewhere, so a worker would stop and ask. The file list should name approve.rs in place of stage.rs.

## Soft point (not counted)

- Task 13: "D must resolve inside the repository or the cache root." No "cache root" exists in the code at base (no match in tomlctl/src), and the view does not define it. It probably means milestone A's user-cache base-tree root (D11, task 7), which I could not check because A has not landed. A worker would have to find that function after A lands. The task should name it.

## Premises and check commands

- Task 13 premise (after:2) `grep -q 'fn narrows' tomlctl/src/gate/runner/mod.rs && ...`: exit 2 at base, because the runner module is absent. That is expected, since milestone A creates it.
- Task 14 premise (base) `grep -q 'os::spawn' tomlctl/src/gate/run.rs`: exit 0, holds (run.rs:53). The after:2 premise exits 2 for the same reason as task 13's.
- Task 15 premise (after:13) `grep -q 'proofs' tomlctl/src/plan/gate/list.rs`: exit 1 at base, expected.
- Task 16 premises `test -f` run_list.rs / run_dir.rs: both absent at base, expected.
- Task 17 premise `test -f tomlctl/src/plan/task_check.rs`: absent, expected.
- Task 18 premise `grep -q 'task:' tomlctl/src/plan/gate/list.rs`: exit 1 at base, expected.
- Task 19 premise (base) `grep -q 'never runs a stored command' tomlctl/src/plan/probes.rs`: exit 0, holds (probes.rs:11).
- Task 19 accept `! grep -q 'never runs a stored command' tomlctl/src/plan/probes.rs`: exit 1 on the present tree, so it discriminates.
- Task 19 accept `grep -q '"plan_task_check"' ... && grep -q '"gate_run_list"' tomlctl/src/cli/types/mod.rs`: exit 1 on the present tree, so it discriminates. It checks only two of the nine names; the capabilities test is what covers the rest.
- C2 check `grep -q list.toml tomlctl/src/plan/gate/run_dir.rs`: exit 2, the file is absent, expected.
- I did not run any nextest accept (tasks 13 to 19). Each one builds the whole crate, which is the orchestrator's job. All of them name test prefixes that do not exist yet, under `--no-tests=fail` (cargo-nextest 0.9.133 is installed), so on the present tree they fail because the tests are missing, which discriminates.

## Actionable

- Task 14 is carryable once its library export is settled (point 2). Its files exist, `GateOp`/`GateReapArgs` are in cli/types/cmd.rs, tests/gate_reap.rs exists, and the verification agent's `SH=` line is at claude/agents/verification.md:53.
- Task 18 is actionable. The accept prefixes map onto the seven numbered tests: gate_list_ for 1 and 2, early_ for 3 to 5, suite_ for 6 and base_ for 7.
- Task 19 is actionable. FEATURES is at cli/types/mod.rs:40, the pinned list is in tests/capabilities.rs, the README sample block is at README.md:424, and the version is 0.29.0.
- Every task cites `design/direction.md#milestone-b`, and task 19 also cites `#overarching`. None is a UI task.

Coverage: I read the worker views and file lists of tasks 13 to 19. I checked all of their named files for existence, and inspected plan/gate/list.rs, record.rs, blocks.rs, schema.rs (gate and check types), run_notes.rs, approve.rs, stage.rs, dispatch.rs, gate/mod.rs, gate/run.rs, cli/types/cmd.rs and plan.rs, view.rs, probes.rs, cli/types/mod.rs, tests/it.rs and README.md, and grepped design/verify.md for the fix shape. I could not check milestone A's runner module, gates config or cache-root code, which do not exist at base.
