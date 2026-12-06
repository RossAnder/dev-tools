Verdict: Every per-command step of the verification agent (claude/agents/verification.md:139-202) is mechanical and can move into a `tomlctl gate run-list` built on the existing launcher (tomlctl/src/gate/run.rs:30) and `fill_rerun` (tomlctl/src/plan/gate/list.rs:437); what stays outside it is the list's inputs (timeout, transient patterns, held commands), the recording through `plan run gate`, the base-rerun `skip:` judgement, and on POSIX a `gate reap` after a stopped runner.

```toml sources
read_at = "923b8f4ae4f2becf50f0bdd93e4df83dbd17ed36"
dirty = ["docs/flows/v2-verify-early/brief.md"]

[[source]]
path = "claude/agents/verification.md"
line = 49
claim = "Step 0 writes extract.sh, ids_regex.sh and entry.sh into the run dir and resolves the shell path SH"

[[source]]
path = "claude/agents/verification.md"
line = 139
claim = "Steps 1a/1b launch each command under tomlctl gate run, foreground at or under 170 s, else detached and polled"

[[source]]
path = "claude/agents/verification.md"
line = 171
claim = "Step 3 classification order: timeout, flaky, pass, then fail with one transient retry and one narrow rerun"

[[source]]
path = "claude/agents/verification.md"
line = 180
claim = "Reap after a timeout with one --lock per lock: line"

[[source]]
path = "claude/agents/verification.md"
line = 194
claim = "keep_going and the not_run line; Step 6 replies with blocks.txt plus TANGENTIAL flaky lines"

[[source]]
path = "claude/agents/verification.md"
line = 215
claim = "The agent refuses a supplied command that mutates the working tree, by its own judgement"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 40
claim = "The orchestrator copies rerun and locks from gate-list, judges a rerun when none is stored, adds timeout by judgement, transient from CLAUDE.md, always keep_going and run_dir"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 46
claim = "Held commands are kept out and dispatched second, after a Windows tasklist check and a user question"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 57
claim = "The orchestrator records the run with plan run gate --blocks <run_dir>/blocks.txt"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 75
claim = "A stopped gate agent is cleaned up with gate reap; survivors go to needs_human"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 27
claim = "Base rerun dispatch prefixes cd <base> and rebases lock paths; the orchestrator writes skip lines and judges a whole-command rerun that never reached its tests"

[[source]]
path = "tomlctl/src/gate/run.rs"
line = 30
claim = "gate run: one command, pid file before start, timeout poll at 50 ms, EXIT=124 on timeout, 127 when not started, writes <id>.exit as EXIT= DUR="

[[source]]
path = "tomlctl/src/gate/run.rs"
line = 92
claim = "run() maps the code to a process exit and prints its JSON line; it is a CLI leaf, not a reusable function"

[[source]]
path = "tomlctl/src/gate/os_windows.rs"
line = 110
claim = "Windows job created with KILL_ON_JOB_CLOSE, child started suspended then assigned and resumed"

[[source]]
path = "tomlctl/src/gate/os_unix.rs"
line = 56
claim = "POSIX: setsid in pre_exec, the child writes its own pid file; timeout is SIGTERM then SIGKILL after grace"

[[source]]
path = "claude/skills/tomlctl/references/gate.md"
line = 44
claim = "If gate run is killed, Windows closes the job; on POSIX the session keeps running until gate reap"

[[source]]
path = "tomlctl/src/gate/reap.rs"
line = 75
claim = "reap ends every <id>.pid with no .exit or .reaped beside it and removes declared locks whose holder is dead"

[[source]]
path = "tomlctl/src/gate/mod.rs"
line = 1
claim = "The gate group takes no slug and reads or writes no flow store"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 437
claim = "fill_rerun already fills {ids}, {ids_regex} and {ids_each:<flag>} in Rust, None on no ids or an id holding a quote"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 228
claim = "gate-list attaches stored gate_reruns and gate_locks per command; no timeout or transient is stored"

[[source]]
path = "tomlctl/src/plan/gate/blocks.rs"
line = 32
claim = "plan run gate parses pass lines and command/outcome blocks; it reads only outcome, exit, duration_s, log, summary, failed_ids and takes full ids from <log>.ids"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 101
claim = "plan run gate accepts --ndjson rows as an alternative to --blocks"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 164
claim = "plan run gate copies the tail of each non-pass log into the flow's gates/ directory"

[[source]]
path = "docs/flows/v2-verify-early/brief.md"
line = 74
claim = "The agent loop costs 4 to 6 s per command and drifted (duplicated block, BLOCKED return, improvised files)"
```

## Answer

Per command the agent does, in order: write `cN.sh`; run it under `tomlctl gate run` with `<SH>` (foreground if the budget is at most 170 s, otherwise `setsid nohup` detached and polled every 2 s); run `extract.sh` on the log (summary line, `PASSED_ANY`, failed ids into `<log>.ids`, `FLAKY_MARKERS`, a 20-line tail); classify (no exit or 124 = timeout, exit 0 with flaky markers = flaky, 0 = pass, else fail); on fail, retry once as `cNt` if a `transient:` regex matches the log, then a narrow rerun `cNr` from the `rerun:` template when 1 to 10 ids were found (pass with any passed = flaky); `gate reap --lock` after any timeout; `entry.sh` appends the entry to `blocks.txt`; continue under `keep_going` (or write `not_run:`); reply with `blocks.txt` and `TANGENTIAL: flaky-test` lines. None of that needs judgement. The one judged act is refusing a working-tree-mutating command (verification.md:215).

A `gate run-list` would have to take over: reading a list file (command, timeout, rerun, locks, plus a global transient list and keep_going); launching each command in-process through the existing `os::spawn` and `Container` (run.rs needs its leaf split into a reusable function, since `run()` prints JSON and exits through `ExitWith`); writing the same `cN.sh/.log/.pid/.exit` files so `gate reap` and `plan run gate` work unchanged; a Rust port of `extract.sh` (nine runners' summary and id patterns) and writing `<log>.ids`; the classification; the transient retry; the narrow rerun through the existing `fill_rerun` (move it from `plan::gate::list` to a shared place, since the gate group is slug-free); reaping its own timed-out commands and locks; and emitting `blocks.txt` byte-compatible with `blocks.rs` (or NDJSON rows for `plan run gate --ndjson`, record.rs:107), plus the flaky ids as data for the backlog step. On Windows it must still be given the shell to run `cN.sh` (the agent's `SH=` line, verification.md:53), since a bare `bash` can resolve to another shell.

What stays with the orchestrator: building the list from `plan emit gate-list` and the per-command `timeout` (the store holds none) and `transient` patterns (from CLAUDE.md); held commands and the Windows `tasklist` check with its user question (gate.md:46); recording through `plan run gate` (the gate group writes no flow store, mod.rs:1); the base-rerun `cd` prefix, lock rebasing and the `skip:` judgement for a rerun that never reached its tests (gate-fix.md:27-28); minting fix rows from the tails. On POSIX, a stopped runner leaves its session alive, so `gate reap` stays the orchestrator's cleanup; on Windows closing the runner's job handle already ends it. Whether an agent stays at all is a design choice: either a slim agent launches run-list once and waits, or the orchestrator launches it with `run_in_background` and reads a compact result; the second conflicts with gate.md:48 ("Never run a gate in this conversation") as worded, which exists to keep log output out of context, not to forbid a quiet launcher.

## Findings

- **Library/API or file**: claude/agents/verification.md:171 (Step 3) and :49 (Step 0 scripts)
- **Source**: file read in full
- **Evidence-grade**: high
- **Finding**: The whole per-command loop is rule-driven and portable to Rust; only the mutating-command refusal (:215) is a judgement, and the plan's `held` classification plus orchestrator judgement already covers it upstream (gate.md:46).
- **Details**: Classification order is timeout (no `EXIT=` or 124), flaky (exit 0 with `FLAKY_MARKERS`), pass, fail; fail tries transient (one `cNt` rerun, regex over the log) then narrow (`cNr`, only when `FAILED_COUNT` is 1 to 10 and no id holds `'`; exit 0 with `PASSED_ANY: yes` is flaky). The narrow rerun runs after the transient retry using the retry's `.ids` file. `entry.sh` writes pass lines and blocks with fields command, outcome, exit, duration_s, log, summary, failed_ids (capped at 20 plus "(+n more)"), retried, rerun, tail.
- **Counter**: A runner output whose `summary`/ids differ from `extract.sh` on the same log would change recorded rows; a fixture test over saved logs (the postmortem run dirs) would settle parity, and no such test exists today (no tomlctl test references `extract.sh`).
- **Impact on plan / report**: The runner must port `extract.sh` with a log-fixture parity test; the runner-adapters lens owns which runners and patterns.

- **Library/API or file**: tomlctl/src/gate/run.rs:30 `run`, tomlctl/src/gate/os_windows.rs:84 `spawn`, tomlctl/src/gate/os_unix.rs:37 `spawn`
- **Source**: files read
- **Evidence-grade**: high
- **Finding**: The launch, timeout and process-tree containment a list runner needs already exist; `run()` has to be split so a loop can call it without the per-call JSON print and `ExitWith`.
- **Details**: `os::spawn` + `Container::end/finish` give Windows jobs (suspended start, KILL_ON_JOB_CLOSE) and POSIX sessions (setsid, SIGTERM then SIGKILL after 5 s). The runner keeps one `cN` id per command in one run dir so `live_run`, `pending_ids` (reap.rs:75) and the `.exit`/`.reaped` markers keep working. The detached `setsid nohup` dance and 2 s polling (verification.md:154-165) exist only because of the Bash tool's 180 s background cutoff and go away.
- **Counter**: If one process holding several job handles serially on Windows hits a job-name clash on retry ids (`cNt`, `cNr`), the existing per-id naming (run.rs:102) already distinguishes them; a clash would show as the "still running" refusal.
- **Impact on plan / report**: A refactor of run.rs plus a new leaf in the gate group; reap is unchanged.

- **Library/API or file**: claude/skills/tomlctl/references/gate.md:44 (and os_unix.rs session model)
- **Source**: reference read
- **Evidence-grade**: high
- **Finding**: If the runner is killed, Windows ends its current command by closing the job; on POSIX the session survives, so the orchestrator's stopped-gate `gate reap` (gate.md:75-81) must stay.
- **Details**: Reap ends any `cN.pid` without `.exit` or `.reaped`, and removes `--lock` paths whose holder is dead; locks are per command in the list today, so the orchestrator must still pass every lock of the dispatch.
- **Counter**: A runner that installs a SIGTERM/SIGHUP handler to kill its live session would cover a polite stop on POSIX, but not SIGKILL, so reap stays either way.
- **Impact on plan / report**: Keep the stopped-gate reap path in gate.md; the runner can additionally reap its own timeouts inline.

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:437 `fill_rerun`; tomlctl/src/gate/mod.rs:1
- **Source**: files read
- **Evidence-grade**: high
- **Finding**: The narrow-rerun substitution is already in Rust with the same quote rule as the agent; it lives under `plan`, and the gate group is slug-free, so it must move to a shared module rather than the runner depending on plan stores.
- **Details**: `fill_rerun` handles `{ids}`, `{ids_regex}`, `{ids_each:<flag>}` and returns None for no ids or an id holding `'`, matching verification.md:178 and ids_regex.sh. The runner would read the `rerun` and `locks` that `gate-list` already emits (list.rs:228-238) from its input file.
- **Counter**: If the agent's 1-to-10 id bound is meant to stay, the runner must enforce it itself; `fill_rerun` has no bound.
- **Impact on plan / report**: Move `fill_rerun` (and its escape helper) to a shared place; keep the 1..=10 bound in the runner.

- **Library/API or file**: tomlctl/src/plan/gate/blocks.rs:32 `parse`; tomlctl/src/plan/gate/record.rs:101
- **Source**: files read
- **Evidence-grade**: high
- **Finding**: The recording side needs no change if the runner writes `blocks.txt` in today's form; alternatively it can emit rows for `plan run gate --ndjson`, which already exists.
- **Details**: `blocks.rs` reads only outcome, exit, duration_s, log, summary and failed_ids, takes full ids from `<log>.ids`, and ignores `retried:`/`rerun:` lines; `record.rs:164` keeps each non-pass log's tail under the flow's `gates/`. `plan run gate` refuses a command named twice in one batch, which was the agent's drift in the postmortem (brief.md:74-77); a deterministic writer removes that.
- **Counter**: The review-v2 survey baselines (claude/skills/review-v2-engine/references/survey.md:130) read the same agent's pass-line `log:`; if a runner changed the text form those callers would break, so keep the form byte-compatible.
- **Impact on plan / report**: Keep `blocks.txt` format; recording stays an orchestrator call because the gate group writes no flow store.

- **Library/API or file**: claude/skills/implement-v2-engine/references/gate.md:40-46, gate-fix.md:27-28
- **Source**: files read
- **Evidence-grade**: high
- **Finding**: Inputs and judgements that stay with the orchestrator: timeout per command (not stored; gate.md:42), transient patterns (from CLAUDE.md; gate.md:43), a judged rerun template when none is stored (gate.md:41), held commands and the Windows binary-in-use question (gate.md:46), base-rerun `cd` prefix and lock rebasing, and the `skip:` judgement for a whole-command base rerun that never reached its tests (gate-fix.md:28).
- **Details**: The runner could approximate "never reached its tests" as summary `none` with `PASSED_ANY: no`, but gate-fix.md frames it as a reading of the tail; making it mechanical is a design decision. The `TANGENTIAL: flaky-test` lines become structured flaky ids the orchestrator turns into backlog candidates at finish step 8.
- **Counter**: If the plan store gained per-gate timeouts and project transients (a new store shape the brief allows), those two would move to the runner's inputs from `gate-list` instead of orchestrator judgement.
- **Impact on plan / report**: The runner takes a list file the orchestrator writes from `gate-list` plus these judged fields; recording, held handling and base routing are unchanged.

Coverage: read in full claude/agents/verification.md, implement-v2-engine references gate.md and gate-fix.md, tomlctl/src/gate/run.rs, reap.rs, mod.rs, plan/gate/blocks.rs (parser), the gate CLI args (cli/types/cmd.rs:305-356), claude/skills/tomlctl/references/gate.md (gate run), and the relevant parts of os_windows.rs, os_unix.rs, plan/gate/record.rs and list.rs; also the brief and postmortem 01-gates.md G3 and option A. Checks: rg for extract.sh/entry.sh users (no tests), for verification-agent callers (v1 carriers, review-v2 baselines, implement-v2 gate and visual). Ruled out: a Context7 lookup (no outside library fact decides this); Windows Bash-tool background kill semantics on the runner process were not observed and would need a live probe; runner output patterns are left to the runner-adapters lens.
