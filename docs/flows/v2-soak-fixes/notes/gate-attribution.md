Verdict: Six code changes fix attribution, centred on `apply_base` (tomlctl/src/plan/gate/record.rs:942), `Staged::mark` (record.rs:413), `narrow_list`/`base_list` (tomlctl/src/plan/gate/list.rs:568, 691), `check_accept` (record.rs:1163) and `gate base add` (tomlctl/src/gate/base.rs:512). Skip the closing full run only when the latest run is a narrow pass of round F+1 directly after a failed full run F that left nothing `not_run`, no gate was added since F, and the only rows added since F are F's fix rows.

```toml sources
read_at = "cad29023c8a9b96f822aac007d7d1fd84a8fbf44"
dirty = ["docs/flows/v2-soak-fixes/brief.md"]

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 942
claim = "apply_base: a base Fail with no parsed ids copies every milestone failed id into base_failed_ids and sets base_whole_failed for a gate"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 960
claim = "is_base_failure: true when base ids equal the run's ids or base_whole_failed"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 413
claim = "mark sets base = skip only from repo paths the failing log names; it never looks at the command's own target paths"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 448
claim = "dotnet recognise puts the --project/positional target paths in scope.paths; its log facts carry no paths, which a test asserts (dotnet.rs:694)"

[[source]]
path = "tomlctl/src/gate/runner/dotnet.rs"
line = 454
claim = "--no-build marks a dotnet test command parallel_safe and nothing records that it needs a build first"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 568
claim = "narrow_list replays every Fail/Timeout command of the round's latest run, and a command no longer in gate_sets gets source round:N rather than being dropped"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 691
claim = "base_list: one entry per failing command, plus only a trailing cleanup entry; no build entry"

[[source]]
path = "tomlctl/src/plan/gate/list.rs"
line = 555
claim = "gate_passed: a passing narrow run never passes the gate"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 175
claim = "plan run gate --narrow holds a narrow record to narrow_list(round-1) exactly, so filtering inside narrow_list keeps emit and record consistent"

[[source]]
path = "tomlctl/src/plan/gate/record.rs"
line = 1163
claim = "check_accept refuses kind accept on any narrow run"

[[source]]
path = "tomlctl/src/plan/next.rs"
line = 293
claim = "plan next routes a passing narrow run, or one left red only by routed base failures, to 'gate' (the full list), and passed needs a full pass or an accept"

[[source]]
path = "tomlctl/src/gate/run_list.rs"
line = 643
claim = "run-list retries a failed attempt only when a transient regex matches its log; there is no per-command retry and the list runs sequentially"

[[source]]
path = "tomlctl/src/gates_config.rs"
line = 21
claim = "the [[gate]] keys are match, runner, tier, extra_args, timeout_s, rerun, files, fix, paths, build_lock; no retry, needs or close key"

[[source]]
path = "tomlctl/src/gate/base.rs"
line = 512
claim = "provision links a --link directory whole (a junction on Windows), so the symlinks inside a linked node_modules resolve into the main tree"

[[source]]
path = "claude/skills/implement-v2-engine/references/gate-fix.md"
line = 110
claim = "the engine always runs the full --after-round list after a passing narrow round"

[[source]]
path = "claude/skills/tomlctl/references/plan-run.md"
line = 106
claim = "a not_run command is never in a narrow list, and the full list after the round runs it again"

[[source]]
url = "https://bun.com/docs/pm/isolated-installs"
claim = "Bun symlinks workspace packages straight to their source directories, not into the store (Context7 /websites/bun, fetched 2026-12-09)"
```

## Answer

1. **Base failure with no ids or a missing target (B-994ab6a1).** In `apply_base` (record.rs:942), a base `Fail` with no parsed ids, where the round's run did have failed ids, should leave the command unchecked (`base_checked = false`, with the base summary kept) instead of copying every id into `base_failed_ids`. Only a command that also failed whole in the milestone run counts as `base_whole_failed`. Separately, in `Staged::mark` (record.rs:413), mark a failure `base = "skip"` when a target path of the recognised command (`scope.paths`, `manifest_path`, `cd`) exists in the working tree but not at `HEAD`. Today only paths named in the log are checked, and the dotnet runner's log yields none.
2. **`--no-build` commands (B-dcc492c8).** The runner should report that a command needs a build first. For dotnet, `--no-build` means the milestone's `dotnet build`/`msbuild` gates that come before it in `gates[]`; other stacks would declare it with a new `[[gate]] needs` key. `narrow_list` should then put those build gates ahead of the dependent command as ordinary entries (the narrow record checks them like any other entry). `base_list` should put them first in a new tier that writes no block, as cleanup does (run_list.rs:965), so the base rows still line up one for one. If the build fails at base, the later tiers are recorded `not_run`, which leaves the commands unchecked rather than wrongly blamed on the base.
3. **Narrow list after `plan milestone update` (B-4bb877d1).** `narrow_list` should drop any entry whose full command is not among the commands the milestone still owns, and print the dropped ones under `dropped`. "Still owns" means: in `gate_sets` (`commands`, `held`, or a proof's check), or a task check that `task_check::build` still produces for a current row. `stands_for` must keep reading the unfiltered list.
4. **Accepting a narrow run (B-10963959).** Allow kind `accept` on a narrow run when the coverage rule below holds (everything except the pass itself), so every command outside the narrow run had passed in F. `plan next`'s `accepted` check (next.rs:280) already keys on the round.
5. **Timing-sensitive non-test command (B-0afeeedc).** Add a `[[gate]] retry = 1` key, passed through `list.toml`. In `run_entry` (run_list.rs:643), a failing attempt of a command with that key is retried once whatever its log says, and a pass on the retry is recorded `flaky`, which never goes to the base rerun and mints nothing. Today the only option is a global `transient` regex matched against the log.
6. **Bun workspace base tree (B-7f7e9e62).** `gate base add` should treat a linked `node_modules` (and the overlaid `packages/*/node_modules`) differently. It should make a real directory and link each entry from the main tree, except entries that are links resolving inside the main worktree (workspace packages), which are re-pointed to the same path in the base tree. The fallback is a documented `bun install --frozen-lockfile` step in gate-fix.md, but the manual says `gate base add` installs nothing (gate-fix.md:21), so that route needs a new `base_setup` hook alongside `base_cleanup`.

**Rule for skipping the closing full run.** Call the latest run R and the latest full run F. The closing full run is skipped when all of these hold:

- (a) R is narrow, R.round = F.round + 1, and F is the latest run of its round.
- (b) R passed, or its only failures are routed base failures.
- (c) F holds no `not_run` command, and every command F failed or timed out appears, by full command, in R's list (for held entries, recorded through the held `--rerun`).
- (d) Every command `gate_sets` lists now is among F's commands, so no gate or accept check was added since F.
- (e) Every row added after F.at is one of `fix_rows(F.round)`, and no row was added after R.at.

After a failing narrow round, the full run is still needed. `gate_passed` (list.rs:555) and `next.rs:293` must both use this one predicate.

There is a remaining risk: a filled rerun only re-checks the ids that failed, not the ids that passed in F, which a fix row could break. Whether to skip by default (as the brief asks) or let a project opt out with a `close = "full"` setting is a risk call for the user.

## Findings

- **Library/API or file**: tomlctl/src/plan/gate/record.rs:942 `apply_base`, with `Staged::mark` at record.rs:413
- **Source**: record.rs:931 doc comment "A failure listing no ids stands for every id the command failed with"; record.rs:433 `!paths.is_empty() && paths.iter().all(new)`; dotnet.rs:694 `assert!(facts.paths.is_empty())`
- **Evidence-grade**: high
- **Finding**: A narrowed base rerun that fails whole (missing project, no matching test) is stored as a full base failure, so the milestone's own failure is sent to the user as predating it. Fix it by leaving that case unchecked and by marking `base = "skip"` from the command's own target paths.
- **Details**: `apply_base` treats `Fail` with empty `failed_ids` as `base_failed_ids = command.failed_ids` and `base_whole_failed = is_gate`, so `is_base_failure` returns true. `mark` reads only `parse_log(...).paths`, which the dotnet adapter never fills; `recognise(...).scope.paths` already holds `--project` and positional targets (dotnet.rs:448). The docs to update are plan-run.md, Base reruns, and plan-store.md for `base_checked`.
- **Counter**: A base run that fails whole because the base itself is broken (for example a compile error at HEAD) would then be recorded as unchecked rather than as a base failure. That is the intended trade, since such a run cannot say which ids predate the milestone.
- **Impact on plan / report**: One task covering record.rs plus plan-run.md, and a test for "base fails with no ids while the run failed with ids, gives unchecked".

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:568 `narrow_list`, list.rs:691 `base_list`; tomlctl/src/gate/runner/dotnet.rs:454
- **Source**: list.rs:585-622 (only Fail/Timeout commands of the run are listed); list.rs:742-755 (cleanup is the only extra base entry); dotnet.rs:454 (`--no-build` only sets `parallel_safe`)
- **Evidence-grade**: high
- **Finding**: Narrow and base lists leave out the build a `--no-build` test command depends on, so they test stale binaries, or no binaries at the base. needs-plan: this needs a runner "needs build" fact, a `[[gate]] needs` key, a no-block setup tier in the run directory and run-list, and narrow and base list changes, landed together.
- **Details**: In `run_list.rs:965`, blocks skip only `CLEANUP_TIER`, and `record_base` (record.rs:842) refuses a row count that differs from the number of failing commands, so a base build entry must write no block. Narrow build entries can be ordinary entries, because `check_exact` reads the same `narrow_list`.
- **Counter**: The finding is void if dotnet `test --no-build` rebuilt missing outputs. It does not, by the flag's meaning and by the soak report; this was not re-checked against dotnet docs here.
- **Impact on plan / report**: A milestone touching gates_config.rs, runner/dotnet.rs and runner/mod.rs, list.rs, run_dir.rs, run_list.rs and plan-engine.md.

- **Library/API or file**: tomlctl/src/plan/gate/list.rs:597-606 `narrow_list`
- **Source**: list.rs:603 `known.map_or_else(|| format!("round:{round}"), ...)`; backlog note pointer list.rs:382
- **Evidence-grade**: high
- **Finding**: A command the milestone no longer owns is still replayed in the narrow list with source `round:N`. Filter such commands out and report them under `dropped`.
- **Details**: `known` is `None` both for a dropped gate and for a pending `task:` check, which `gate_sets` (list.rs:581) does not include, so the filter must also build the task-check set the way `add_pending` (list.rs:451) does. `stands_for` (list.rs:784) calls `narrow_list`, so it needs the unfiltered variant.
- **Counter**: The finding is wrong if `plan milestone update` also rewrote the recorded run's commands. It does not touch `gate_rounds`.
- **Impact on plan / report**: One task covering list.rs, plus the Narrow lists section of plan-engine.md.

- **Library/API or file**: tomlctl/src/plan/gate/record.rs:1163 `check_accept`; tomlctl/src/plan/next.rs:293-319; tomlctl/src/plan/gate/list.rs:555 `gate_passed`
- **Source**: record.rs:1163-1169 refusal text; next.rs:296-303 sends `Narrow && Pass` to "gate"; gate-fix.md:110 and :132
- **Evidence-grade**: high
- **Finding**: A narrow pass always triggers a full rerun, and a narrow run cannot be accepted. Add one `narrow_closes(plan, tasks, milestone)` predicate implementing rules (a) to (e) above, and use it in `gate_passed`, in next.rs's `gate`/`passed` branches, and to allow `accept` on a narrow run. needs-plan: the store predicate, next.rs, the record, gate-fix.md, plan-run.md and plan-engine.md must move together, and the default (skip, or opt-out with `close = "full"`) is the user's call.
- **Details**: Rule (c) reads `GateCommand.outcome == NotRun` on F. Rule (e) reuses `fix_rows` (list.rs:819) and `added_after` (next.rs:392). Rule (d) compares `gate_sets(...).commands`, `held` and the proof checks against F's commands.
- **Counter**: Skipping the full run is unsafe when a fix row changed code that ids passing in F depend on, and a narrowed rerun would not catch that. That is the stated remaining risk, which an opt-out setting addresses.
- **Impact on plan / report**: Shapes the "skip closing full run" milestone and its question to the user.

- **Library/API or file**: tomlctl/src/gate/run_list.rs:643 `Runner::run_entry`; tomlctl/src/gates_config.rs:21 `GATE_KEYS`
- **Source**: run_list.rs:645 `attempt.outcome() == Outcome::Fail && self.is_transient(&log)`
- **Evidence-grade**: medium (the code is read; that a retry clears the soak's bench failure is inferred from its passing alone at base)
- **Finding**: A load-sensitive non-test command has no retry of its own, so a failure caused by load is blamed on the milestone and passes at base. Add a `[[gate]] retry = 1` key carried into `list.toml`, which retries once and records `flaky`.
- **Details**: The list runs sequentially (run_list.rs:333), so the retry runs with no other gate command alongside it. The flaky outcome already never goes to the base rerun (gate-fix.md:7).
- **Counter**: If the bench fails because of load from the whole list rather than its own run, an immediate retry may fail again, and the retry would then need to run at the end of the list.
- **Impact on plan / report**: Touches gates_config.rs, run_dir.rs, run_list.rs, and the plan-v2 gates proposal (B-6931cd21, a sibling lens).

- **Library/API or file**: tomlctl/src/gate/base.rs:512 `provision`
- **Source**: base.rs:542-549 links each `--link` and wholly ignored overlay directory with one `link_dir`; Context7 /websites/bun, isolated-installs page: "Workspace packages — Symlinked directly to their source directories"
- **Evidence-grade**: medium (the base.rs behaviour is high; the double load is inferred from Bun's layout and the soak report)
- **Finding**: A linked `node_modules` resolves workspace packages into the main tree, so the base tree loads them twice. Rebuild `node_modules` as a real directory, linking each entry from the main tree and re-pointing links that resolve inside the main worktree to the matching base-tree path. A `base_setup` hook running `bun install --frozen-lockfile` is the alternative.
- **Details**: `remove_tree`/`unlink_all` (base.rs:762) already unlinks per entry without descending, so a per-entry layout is removed cleanly. Scoped `@x/*` entries and `.bin` need the same treatment.
- **Counter**: If Node or Bun resolved through the base path with `--preserve-symlinks`, there would be no double load. Bun's default resolution follows the real path, and this was not run here.
- **Impact on plan / report**: Touches base.rs and gate-fix.md's base tree step.

Coverage: read in full tomlctl/src/plan/gate/list.rs and claude/skills/implement-v2-engine/references/gate-fix.md. Read in part plan/gate/record.rs (150-300, 380-545, 760-1000, 1146-1250), gate/run_list.rs (1-850), gate/base.rs (1-60, 505-560), runner/dotnet.rs (280-460), gates_config.rs (1-180), plan/emit.rs (255-455), plan/next.rs (255-335), the brief, and plan-run.md and plan-engine.md by grep. Ruled out: proof de-duplication (B-66c5bb86) and proof coverage, which belong to the proof-coverage lens; dotnet trx overwrite (B-f6ba1fb2), a runner parsing defect rather than attribution; and a generic "rerun every failed non-test command", rejected because it would double the cost of failing builds and lints.
Searched: Context7 resolve-library-id "Bun", then query-docs /websites/bun on workspace symlinks, isolated layout and backends (2026-12-09). Newest source seen: bun.com isolated-installs docs (undated). No dead ends.
