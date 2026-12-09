# Gate rules

The rules milestone B implements. Detail and evidence are in `notes/gate-attribution.md`, `notes/proof-coverage.md` and `notes/runner-resilience.md`.

## Closing run

Let R be the milestone's latest gate run and F its latest full run. A narrow R stands as a passing gate, so no closing full run is owed, when all of these hold:

- **(a) Order.** R is narrow, `R.round == F.round + 1`, and F is the latest run of its round.
- **(b) Outcome.** R passed, or R's only failures are base failures that are already routed: waived by a `kind = base` acceptance, or backlogged.
- **(c) Coverage.** F holds no `not_run` command. Every command F failed or timed out appears in R's list, matched by the full command it narrows. A held entry counts when it was recorded through `--rerun`.
- **(d) No new commands.** Every command `gate_sets` lists now was among F's commands. No gate or accept check was added after F.
- **(e) No new rows.** Every task row added after `F.at` is one of F's fix rows. No row was added after `R.at`.

- **(f) Not the last milestone.** Another milestone of the flow follows this one in schedule order, deferred milestones counted. The flow's last milestone always runs the closing full run, since no later gate would catch a regression a fix row brought in.

A project sets `close = "full"` at the top level of `.claude/gates.toml` to keep the closing full run whatever the predicate says.

The predicate is one function. `gate_passed` (`plan/gate/list.rs`), `plan next` and glimpse's `gate_standing` (`glimpse/src/model/plan.rs`, through the snapshot tomlctl's library gives it) all use it, so they cannot disagree.

**Accepting a narrow run.** `plan run gate --accept` of kind `accept` is accepted on a narrow run when (a), (c), (d) and (e) hold.

## Base attribution

When the base rerun of a command fails with no parsed ids, but the milestone run of that command did fail with ids, the command is left unchecked at base: `base_checked = false`, and the base summary is kept. Today all of the milestone run's ids are copied into `base_failed_ids` instead. `base_whole_failed` stays true only when the milestone run also failed whole.

`mark` sets `base = "skip"` on a failing command when the recognised command has at least one target path and every one of them exists in the working tree but not at `HEAD`, or, as today, when the log names paths and every one of them is new. Target paths are the scope's paths, the manifest path and `cd`, all resolved through `runner::path_scope`. This applies even when the log names no paths at all.

## Narrow ownership

`narrow_list` keeps an entry only when the milestone still owns its full command. A command is owned when it appears in any of:

- `gate_sets` `commands`
- `gate_sets` `held`
- a proof's check
- a task check that `task_check::build` produces for a current row

Each dropped entry is printed under `dropped`, as `{command, source, reason}`. `stands_for` keeps reading the unfiltered run.

## Build carry-over

A recognised command reports `needs_build`:

- **dotnet `test --no-build`:** the milestone's dotnet `build` or `msbuild` gates that come before it in `gates[]`.
- **Any other stack:** the `[[gate]]` key `needs = ["<gate command>", ...]`.

In a narrow list, those build gates go first as ordinary entries.

In a base list, they go first in a `setup` tier that writes no block, so the base rows still line up one for one. When a setup entry fails, every later entry is recorded `not_run`, which leaves its command unchecked.

## Retry key

`[[gate]] retry = 1` makes run-list retry a failing attempt of that command once, alone, whatever its log says. A pass on the retry is recorded `flaky`.

## Dotnet proofs

A dotnet accept check is proved from fully qualified names (FQNs) read from TRX `UnitTest/TestMethod/@className` and `@name`. The FQNs are joined to `UnitTestResult/@testId` and stored beside `.log.passed` as `.log.passed.fqn`, and for the failed ids beside `.log.ids` as `.log.ids.fqn`. A failed id with no FQN, one only the console log named, leaves every dotnet proof of that gate `not_run`: it never lets a proof pass and never blames the check.

| Filter form | Match on the FQN |
|---|---|
| VSTest `FullyQualifiedName=` | case-insensitive equality |
| VSTest `FullyQualifiedName~`, or a bare value | case-insensitive contains, after unescaping `\x` and `%2C` |
| MTP `--filter-class` | the class part |
| MTP `--filter-method` | the whole FQN, theory arguments dropped |

A leading or trailing `*` is a wildcard. Several values are OR-ed together. Any other form yields no pattern.

The check's platform, `cd` and `other` must equal the gate's, and so must its `paths`, with one exception: a `--project P` check under a `--solution S` gate, whose paths always differ, is governed by the next paragraph instead. Neither may be doubtful, and the gate must carry no selection.

A `--project P` check under a `--solution S` gate is provable only when P's assembly appears in a TRX `storage` of the gate's reports. A gate that runs several projects proves only from a report directory that holds every project's report.

## Wrapper gates

A `[[gate]]` entry may declare `runners = [{ runner = "<id>", report = "<path or glob>", match = "<regex over the inner command>" }, ...]` instead of a single `runner`.

- The run-list reads each inner runner's report.
- Ids are written per runner, as `<id>.<runner>.log.passed` and `<id>.<runner>.log.ids`.
- An accept check is proved only by the inner runner whose `match` recognises the check.

A wrapper with a single `runner` keeps today's path.

## Rerun de-duplication

Within one run directory, `gate run-list` runs each distinct filled rerun text once. A later entry whose filled rerun text is identical reuses the first entry's rerun log and facts.

`narrow_list` emits one entry per distinct filled text. That entry's `narrows` lists every full command it stands for.

## Resume

`gate run-list --resume <prior dir>` credits a command when all of these hold:

- the prior `result.json` holds a row with the same `command`, `runner` and `fix`;
- that row's outcome is `pass`, `fixed` or `flaky`;
- that row's `tree` equals the current tree, where `tree` is the sha256 of `HEAD` plus the dirty-files map. The map leaves out every path under the roots the exclude block in [tracking.md](tracking.md) lists, whatever the tracking mode, so a store write between the two runs, such as recording the timed-out run, keeps the credit while a code change voids it.

A credited row:
- copies the prior log and id files under its new id;
- keeps its outcome and `duration_s`;
- adds `credited_from`;
- spends no budget.

## Transients

A transient pattern is applied only when the failing attempt parsed no failed test ids.

These built-in network patterns are prepended unless `transient_defaults = false`:
- DNS: `could not resolve host`, `temporary failure in name resolution`, `name or service not known`, `no such host is known`, `EAI_AGAIN`, `getaddrinfo ENOTFOUND`
- connection: `ETIMEDOUT`, `ECONNRESET`, `ESOCKETTIMEDOUT`, `connection (timed out|reset by peer)`
- gateway: `502 Bad Gateway`, `503 Service Unavailable`, `504 Gateway Time-?out`
- NuGet: `NU1301`

## Rerun budget

`rerun_max_s` is set per entry from `[[gate]]`, with a list default of 300.

- When the summed report duration of the failed cases exceeds it, the rerun is skipped and recorded as `rerun.skipped = "long"` with `estimate_s`.
- Otherwise the rerun's timeout is `min(timeout, rerun_max_s)`.
- `rerun.duration_s` is recorded on every rerun.
- `total_s` on each row covers every launch of that command.

## Dotnet reports

Each command gets its own report directory, `<D>/<id>.reports/`, cleared at each attempt.

- **VSTest:** gets `--results-directory <dir> --logger "trx;LogFilePrefix=<id>"`.
- **MTP:** gets no fixed report filename.

Every `*.trx` in the directory is read and the results are unioned. Failed ids are the report's failed ids plus the log's.

**MTP reruns** append `--ignore-exit-code 8`. A rerun is `flaky` only when every originally failed id is among the rerun's passed ids; `passed_any` is the fallback when the rerun yields no ids.

**VSTest solution reruns** drop `TreatNoTestsAsError` for solution and multi-project targets.
