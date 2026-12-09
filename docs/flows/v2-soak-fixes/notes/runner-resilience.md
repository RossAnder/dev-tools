Verdict: Rewrite `result.json` and `blocks.txt` atomically after every command, with unrun rows pre-filled as `not_run`/`stopped` (today both are written once at the end, `tomlctl/src/gate/run_list.rs:363`). Add `--resume <prior D>` to credit prior passes only when the working tree digest matches. Retry a transient only when no failed test ids were parsed (`run_list.rs:645`). Ship network defaults behind that same guard. Cap the narrow rerun with `rerun_max_s` and record `rerun.duration_s`. Write one TRX per project into a per-command directory and read all of them (`runner/dotnet.rs:40`). Rerun MTP with `--ignore-exit-code 8` and judge flakiness per test id (`run_list.rs:680`). Publish `<D>/progress.json` on every state change plus a 5 s heartbeat.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = ["docs/flows/v2-soak-fixes/brief.md"]

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 359
claim = "blocks.txt and result.json are written once, after every command has run; nothing is persisted per command"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 1131
claim = "stop::install is a no-op off unix, so a Windows runner that is killed runs no handler and writes nothing"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 645
claim = "a Fail is retried whole whenever any transient regex matches anywhere in the log, whatever failed ids were parsed"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 836
claim = "is_transient matches the list-wide patterns against the whole log text"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 662
claim = "the narrow rerun runs for 1..=10 failed ids with the entry's full timeout and no cost check; RerunResult has no duration"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 680
claim = "a rerun is flaky only on exit 0 and passed_any, never per id"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 775
claim = "a report's ids replace the console log's ids whenever the report parses, so an overwritten TRX wipes log-parsed failures"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 40
claim = "VSTest report args use LogFileName (one fixed file) and MTP uses one fixed --report-xunit-trx-filename"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 548
claim = "default reruns: VSTest adds TreatNoTestsAsError=true; MTP adds --filter-method with no exit-8 handling"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 174
claim = "the report path is <D>/<id>.report, a single file in the shared run directory"

[[source]]
path = "tomlctl/src/plan/gate/run_dir.rs"
line = 144
claim = "transient patterns are written once, list-wide, into list.toml"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 19
claim = "TOP_KEYS and GATE_KEYS refuse unknown keys, so per-gate transient and rerun_max_s need new keys"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 368
claim = "the record turns only not_run reason tier into a row; a stopped or budget row stays owed and check_complete refuses"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 441
claim = "proofs read <dir>/<id>.log.passed and .log.ids from the blocks' own directory, so credited commands need those files copied in"

[[source]]
path = "tomlctl/src/gate/run.rs"
line = 82
claim = "launch polls a stop closure every 50 ms, a hook a progress heartbeat can share"

[[source]]
path = "tomlctl/src/gate/runner/report.rs"
line = 29
claim = "ReportCase carries no duration, so a rerun cost estimate needs a new field"

[[source]]
path = "tomlctl/src/plan/schema.rs"
line = 594
claim = "recorded GateCommand rows keep duration_s, a source for expected_s"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate.md"
line = 64
claim = "a timeout or a stopped runner is handled by writing the same list into the next directory and running it all again"

[[source]]
path = "docs/flows/v2-soak-fixes/brief.md"
claim = "soak rows B-d0011118, B-25e2f830, B-66220885, B-c7670e3d, B-f6ba1fb2, B-2d8f34b4 and B-13ea09d2 state the failures"

[[source]]
url = "https://source.dot.net/Microsoft.VisualStudio.TestPlatform.Extensions.Trx.TestLogger/TrxLogger.cs.html"
claim = "TrxLogger: LogFileName sets shouldOverwrite = true and overwrites with a warning; LogFilePrefix appends _<tfm> and a _yyyyMMddHHmmss timestamp name, with no overwrite"

[[source]]
url = "https://github.com/microsoft/testfx/blob/main/docs/Changelog-Platform.md"
claim = "MTP exit code 8 means zero tests ran; --ignore-exit-code / TESTINGPLATFORM_EXITCODE_IGNORE can ignore it (via Context7 /microsoft/testfx)"

[[source]]
url = "https://learn.microsoft.com/en-us/nuget/reference/errors-and-warnings/nu1301"
claim = "NU1301: restore could not load a source's service index (source unavailable)"
```

## Answer

1. **Incremental writes (B-d0011118).** Before the first launch, write `result.json` and `blocks.txt` with every row `not_run` and reason `stopped`. After each command ends, rewrite both through a temporary file and a rename, using the retrying persist helper in `io.rs` against the Windows os-error-5 lock. A runner killed at any point then leaves files that read as a valid final result. Add `"state": "running"|"done"` and a per-row `tree` (see 2) to `result.json`. On Windows this is the only fix: a TaskStop or kill runs no handler (`run_list.rs:1131`).
2. **Credit and resume.** Add `gate run-list --run-dir <D> --resume <prior D>`. A command is credited when the prior `result.json` holds a row with the same `command`, `runner` and `fix` text and a passing outcome (`pass`, `fixed` or `flaky`), and that row's `tree` equals the current tree. `tree` is sha256 of HEAD plus the `dirty_files()` map (`run_list.rs:896`); a mismatch credits nothing, which is the safe direction. A credited row copies the prior `<id>.log`, `.log.ids` and `.log.passed` under the new id, because the record and proofs read them from the blocks' own directory (`record.rs:441`). It keeps its outcome and `duration_s`, adds `credited_from`, and takes no budget. With this, a timeout or stop reruns only the uncredited commands: the timed-out one and the tiers after it. Two lines change in gate.md (lines 64 and 66): pass `--resume`. A stopped run is not recorded; `record.rs:368` can stay as it is.
3. **Transient scope (B-25e2f830).** Retry only when the attempt's parsed `failed` ids, from the report or the log, are empty. A test-level failure belongs to the narrow rerun, never to the whole-command retry. Optionally add a per-`[[gate]]` `transient` key, a new `GATE_KEYS` entry, emitted per list entry and matched in addition to the list-wide patterns.
4. **Network defaults (B-66220885).** `run_dir::write` prepends built-in patterns to `transient`, and a new top-level `transient_defaults = false` in `gates.toml` opts out. The patterns are DNS (`could not resolve host|temporary failure in name resolution|name or service not known|no such host is known|EAI_AGAIN|getaddrinfo ENOTFOUND`), connection failures (`ETIMEDOUT|ECONNRESET|ESOCKETTIMEDOUT|connection (timed out|reset by peer)`), gateway errors (`502 Bad Gateway|503 Service Unavailable|504 Gateway Time-?out`) and `NU1301`. They are safe only because of rule 3. Leave out `ECONNREFUSED`, which is usually a real local-server bug.
5. **Rerun budget (B-c7670e3d).** Add a per-entry `rerun_max_s`, from `[[gate]]` with a list default proposed at 300 s. Add `duration_s` to `ReportCase`, read from TRX `duration` and JUnit `time`. When the failed cases' summed duration exceeds `rerun_max_s`, skip the rerun and record `rerun.skipped = "long"` and `estimate_s`. Otherwise launch it with a timeout of `min(entry timeout, rerun_max_s)`. Record `rerun.duration_s`, and add `total_s` covering every launch (retry, rerun, fix) to each row.
6. **TRX per project (B-f6ba1fb2).** The report becomes a per-command directory, `<D>/<id>.reports/`, and `attempt` clears it. VSTest uses `--results-directory <dir> --logger 'trx;LogFilePrefix=<id>'`, which writes one timestamped file per project and target framework and never overwrites. For MTP, drop the fixed `--report-xunit-trx-filename`. Read every `*.trx` in the directory and union them. Take failed ids as the report's failed ids plus the log's, so an incomplete report can never erase a failure (`run_list.rs:775`).
7. **MTP exit 8 (B-2d8f34b4).** Append `--ignore-exit-code 8` to the MTP rerun tail (`dotnet.rs:566`). Inject the report arguments into the rerun script too. Judge the rerun per id: `flaky` only when every originally failed id is in the rerun's passed ids. Fall back to today's `passed_any` only when the rerun yields no ids at all. The VSTest `--solution` rerun has the same shape: `TreatNoTestsAsError` fails every project the filter does not match. Drop it for solution or multi-project targets once the per-id check is in place.
8. **Progress file (B-13ea09d2).** Write `<D>/progress.json` with the same atomic replace, on every transition (command start, phase change, command end) and on a heartbeat every 5 s from the launch poll closure (`run.rs:82`). Its shape is in the progress record below. A poller finds the newest `.implement-v2-runs/<slug>/gate-*/progress.json`. The runner is live while `pid` is alive and `updated_at` is under 15 s old. A command is overrunning when its `elapsed_s` exceeds 1.5 × `expected_s`. `plan emit gate-list` writes `expected_s` per entry from the last passing `GateCommand.duration_s` recorded for that command text (`schema.rs:594`), so run-list keeps reading no store.

## Findings

- **Library/API or file**: `tomlctl/src/gate/run_list.rs:359` `run_list`
- **Source**: file read; `run_list.rs:363-365` writes `BLOCKS` and `RESULT` once, after both loops; `run_list.rs:1131` the non-unix `stop::install` is empty
- **Evidence-grade**: high
- **Finding**: A stopped, killed or budget-cut runner leaves no record of what passed. Persist both files after each command, with pending rows pre-written as `not_run`/`stopped`, and add `--resume <prior D>` gated on a tree digest. needs-plan
- **Details**: Credit must copy `<id>.log`, `.log.ids` and `.log.passed` into the new directory, because `RunDir::ids` (`record.rs:441-452`) reads proofs by id from the blocks' own directory, not from the log path. The tree digest reuses `Runner::dirty_files` with the HEAD oid. Prefer `--resume` on run-list over credit in `plan emit gate-list`, because only run-list sees the tree at execution time. Files: `run_list.rs`, `cli` args for `GateRunListArgs`, `claude/skills/tomlctl/references/gate.md`, `claude/skills/implement-v2-engine/references/gate.md` (lines 64 and 66), `tomlctl/tests/gate_run_list.rs`, and a capability name in `cli/types/mod.rs:286-288` for pre-flight.
- **Counter**: If killed runs are always POSIX SIGTERM, the existing `NotRunReason::Stopped` path would already write files. On Windows it cannot (`stop::install` is empty), and the soak repo was Windows .NET.
- **Impact on plan / report**: One milestone covering incremental write, resume and the engine wording, ordered before the progress file, which shares the atomic writer.

- **Library/API or file**: `tomlctl/src/gate/run_list.rs:645` `Runner::run_entry` / `is_transient` (`:836`)
- **Source**: file read; the retry condition is `attempt.outcome() == Outcome::Fail && self.is_transient(&log)`, with no check of `attempt.facts.failed`
- **Evidence-grade**: high
- **Finding**: Gate the retry on `attempt.facts.failed.is_empty()`. Optionally scope patterns per `[[gate]]` through a new `transient` key in `GATE_KEYS` (`gates_config.rs:21`) and a per-entry `transient` in `list.toml`.
- **Details**: `attempt.facts.failed` already holds the report's or the log's ids by the time the retry check runs (`run_list.rs:769-783`). This one-line guard on its own fixes the 48-failure case (11.5 min). Files: `run_list.rs`, plus `gates_config.rs` and `plan/gate/run_dir.rs` for the per-gate key.
- **Counter**: For a runner whose ids cannot be parsed, a real failure whose text matches a pattern still retries once. The cost is one run, never a wrong verdict.
- **Impact on plan / report**: Small apply-sized task; it must land before or with the network defaults.

- **Library/API or file**: `tomlctl/src/plan/gate/run_dir.rs:144` `write`; `tomlctl/src/gates_config.rs:19` `TOP_KEYS`
- **Source**: file read; NU1301 page (learn.microsoft.com, fetched 2026-12-09 via search)
- **Evidence-grade**: medium
- **Finding**: Prepend built-in network patterns to the list's `transient` unless `transient_defaults = false`, and have plan-v2's gates.toml proposal add patterns for network commands.
- **Details**: The patterns are listed in Answer 4. NU1301 also covers auth failures (401/403), which a retry cannot fix; the waste is one run. `run_list.rs:406` compiles the patterns with `multi_line(true)`, while `gates_config.rs:190` uses plain `Regex::new`; keep the defaults anchor-free so both compile them alike.
- **Counter**: A project whose tests assert on these strings would be safe under the no-ids guard, but a script gate with no ids that legitimately prints "503 Service Unavailable" would retry once.
- **Impact on plan / report**: Same milestone as the transient guard.

- **Library/API or file**: `tomlctl/src/gate/run_list.rs:662` narrow rerun; `tomlctl/src/gate/runner/report.rs:29` `ReportCase`
- **Source**: file read; the rerun is launched with `entry.timeout_s` (`launch_script`, `:795`); `RerunResult` (`:129`) has no duration
- **Evidence-grade**: high
- **Finding**: Add `rerun_max_s` (per `[[gate]]`, list default 300 s proposed), a `ReportCase.duration_s` read from TRX and JUnit, skip-when-estimate-exceeds, a rerun timeout of `min(timeout_s, rerun_max_s)`, and record `rerun.duration_s`, `rerun.skipped` and per-row `total_s`.
- **Details**: The soak's 592 s and 479 s tests would be skipped, saving about 10 minutes. Without report durations, the rerun timeout alone bounds the waste. Files: `run_list.rs`, `runner/report.rs`, `gates_config.rs` (`GATE_KEYS`), `plan/gate/run_dir.rs`, `claude/skills/tomlctl/references/gate.md`.
- **Counter**: A long test that is genuinely flaky loses its one free recovery and costs a fix round instead. The 300 s default is a judgement call for the planner, not a measured value.
- **Impact on plan / report**: The default value is a decision to record.

- **Library/API or file**: `tomlctl/src/gate/runner/dotnet.rs:40` `VSTEST_REPORT` / `MTP_REPORT`; `tomlctl/src/plan/gate/run_dir.rs:174`
- **Source**: TrxLogger.cs on source.dot.net (fetched 2026-12-09): with `LogFileName`, `shouldOverwrite = true` and a warning; with `LogFilePrefix`, `_<tfm>` plus a timestamp and no overwrite
- **Evidence-grade**: high (VSTest); medium (MTP collision, inferred from the shared results directory, no source found)
- **Finding**: Use a per-command report directory with `LogFilePrefix` for VSTest and no fixed filename for MTP. Read and union every `.trx` there, and union report-failed ids with log-failed ids (`run_list.rs:775-781`).
- **Details**: `read_report_ids` (`runner/mod.rs:184`) takes one path and needs a directory form. `attempt` (`run_list.rs:770`) must clear the directory, not remove one file. The tests at `dotnet.rs:924-938` and `runner/mod.rs:1406` assert the old argument text and must change. `fill_report_args` already fills `{report_dir}` and `{report_name}`.
- **Counter**: If the dotnet SDK in use ships the vstest change that writes `Results_1.trx` instead of overwriting (seen in a PR mirror, merge unconfirmed), reading every file in the directory still handles it. Only the union-of-files code is load-bearing.
- **Impact on plan / report**: One task in a dotnet milestone. It also unblocks the narrow list and the base rerun, which read the failed ids.

- **Library/API or file**: `tomlctl/src/gate/runner/dotnet.rs:561` `default_rerun`; `tomlctl/src/gate/run_list.rs:680`
- **Source**: Context7 `/microsoft/testfx`: exit code 8 means zero tests ran, and `--ignore-exit-code` / `TESTINGPLATFORM_EXITCODE_IGNORE` ignore it
- **Evidence-grade**: high (exit 8 semantics); medium (the VSTest `--solution` sibling, inferred from the per-project `TreatNoTestsAsError`)
- **Finding**: Append ` --ignore-exit-code 8` to the MTP rerun tail, inject report arguments into the rerun script, and make `flaky` require every failed id among the rerun's passed ids. Then drop `NO_TESTS_IS_ERROR` for VSTest solution-wide reruns.
- **Details**: With exit 8 ignored, today's `code == 0 && passed_any` would accept a rerun whose filter matched none of the failed ids, as long as any one test passed. The per-id check is what makes ignoring exit 8 safe. Rerunning per owning `--project` would need an id-to-module map from the TRX and is the heavier alternative. Instances: `dotnet.rs` MTP tail (complete), VSTest tail (same shape for `--solution` targets). Files: `dotnet.rs`, `run_list.rs`.
- **Counter**: If xUnit v3's MTP `--filter-method` with no match in a module exits something other than 8, the ignore misses it. The soak log showed exit 8 (B-2d8f34b4).
- **Impact on plan / report**: One task, sequenced after the TRX directory change so the rerun can read reports.

- **Library/API or file**: `tomlctl/src/gate/run.rs:82` `launch` stop closure; new `<D>/progress.json`
- **Source**: file read; `run.rs:120` polls `stop()` every 50 ms; glimpse reads no `.implement-v2-runs` file today (Grep: no match)
- **Evidence-grade**: high (hook point); the shape is a design proposal
- **Finding**: Publish `progress.json` with a fixed schema, written atomically on every transition and on a heartbeat every 5 s or more, through a throttled write in the poll closure.
- **Details**: Shape: `{schema:1, kind:"gate-run-list", run_dir, pid, state:"running"|"done", started_at, updated_at, elapsed_s, budget_s, total, finished, counts:{pass,fixed,flaky,fail,timeout,not_run,pending}, current:{id, command, tier, phase:"run"|"retry"|"rerun"|"fix", started_at, elapsed_s, timeout_s, expected_s, overrun, log} | null, commands:[{id, tier, state, duration_s, expected_s, credited_from}]}`. Timestamps are RFC 3339 UTC. `expected_s` comes from `list.toml`, which `plan emit gate-list` fills. The milestone progress lens should share the `schema`, `kind`, `state`, `pid` and `updated_at` envelope so one poller reads both. Files: `run_list.rs`, `plan/gate/run_dir.rs`, `plan/emit.rs`, `claude/skills/tomlctl/references/gate.md`.
- **Counter**: If glimpse or the mod would rather tail `result.json`, the heartbeat and `current` block are still needed, because `result.json` changes only when a command ends.
- **Impact on plan / report**: A task after the incremental writer; it shares its atomic-replace helper.

Coverage: read in full `tomlctl/src/gate/run_list.rs` and `runner/rerun.rs`; read in part `runner/dotnet.rs` (1-730), `runner/mod.rs` (150-530), `plan/gate/run_dir.rs` (120-260), `plan/gate/record.rs` (300-480), `plan/gate/blocks.rs` (1-140), `gates_config.rs` (1-240), `implement-v2-engine/references/gate.md` (1-70), `brief.md` and the seven backlog rows. Checks run: grep for capability names, glimpse readers and test files touching run-list. Ruled out: rerunning per owning `--project` for MTP (needs an id-to-module map; heavier than `--ignore-exit-code 8` with a per-id check); credit computed in `plan emit gate-list` (cannot see the tree at run time); recording stopped partial runs (unneeded once `--resume` exists; `record.rs:368` would refuse the `stopped` rows anyway).
Searched: Context7 `/microsoft/testfx` (exit code 8, `--ignore-exit-code`); Context7 `/websites/learn_microsoft_en-us` twice (trx LogFilePrefix, no decisive hit); web "vstest trx logger LogFilePrefix multiple test projects overwriting"; fetched source.dot.net TrxLogger.cs and microsoft/vstest-docs report.md (no LogFilePrefix there), 2026-12-09; web "MTP --solution --report-trx-filename multiple projects" (no authoritative answer, a dead end); web "NU1301". Newest source seen: testfx changelog (2026). Unreachable: an MTP doc stating per-module TRX naming in `--solution` runs.
