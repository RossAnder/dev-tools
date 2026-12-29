# Gate a milestone

The drain's step 7: the gate's run directory, the list runner's background launch, recording the run, and where a failed run goes: its fix rounds are [gate-fix.md](gate-fix.md), read only when a gate run holds a `fail`. It is entered from [drain.md](drain.md), step 6, when every row of the milestone is `done`, and goes on to [finish.md](finish.md).

`<slug>`, `<id>`, `<scratch>` and `<round>` mean what they mean in [run-milestone.md](run-milestone.md): the flow, the milestone, the session scratchpad, and the launch count of this milestone in the session. `<runs>` is the flow's run directory, `.implement-runs/<slug>` under the repository root, written as an absolute path: the root `git rev-parse --show-toplevel` prints, joined with it. It is git-ignored and kept until the flow completes, so a `/clear` or a scratchpad wipe loses no gate log. Every gate run directory lives there; every other payload for `tomlctl` is a `.toml` record file staged in `<scratch>` with the Write tool, a `[[record]]` table per row; no heredocs, no pipes out of `tomlctl`. Every question this step puts to the user follows the `dialogue` skill's rule: a pick through `AskUserQuestion`, the recommended option first, and the picked label, or the option's description where the label is too short to hold the reason, written as the `why` of the record it settles, unless the user's note overrides it.

**You run no build or suite in this conversation except through the list runner**, whose standard output is the compact result: never to corroborate a result, and never a command the list holds by hand. No agent runs a gate.

## 7. Gate

Every row of the milestone is `done` by now. Round 0, the milestone's first gate run, gates the full list; a fix round gates a narrow list and the full list once more at its end, by "Gate again" in [gate-fix.md](gate-fix.md). The gate is three calls and a wait: write the run directory, run it in the background, record its blocks.

**1. Write the run directory.** `<D>` is `<runs>/gate-<id>-<n>-<k>`, `<n>` the round recorded below and `<k>` counting this round's run directories from 1, so no two runs share one; the verb refuses a directory that already holds files.

```bash
tomlctl plan emit gate-list --slug <slug> --milestone <id> --run-dir <D>
```

It writes `<D>/list.toml` and one `<id>.sh` per command, and prints what it wrote: `{commands, skipped, run_dir}`, each command with its `id`, `command`, `source` and `tier`, plus `held` when the plan marks any command external, `proofs` when an accept check is proved from a suite gate's results, `base` when the milestone declares its base tree, and `visual` when the milestone has `ui_states`. The list opens with the task checks the workers' `plan task-check` calls did not leave passed (tier `task`), then the format, lint and type-check commands (tier `cheap`), then the suites (tier `suite`). Each entry already carries its `rerun` template, its `locks`, its budget and its build lock, from the plan and `.claude/gates.toml`; the transient patterns come from that file too. Never reorder, filter or de-duplicate the list, and never write or edit a file in `<D>`: the verb already has. A failing accept check is a gate failure like any other: it mints a fix task and costs a round. The flag table, the `skipped` reasons and the narrow and base forms are in [plan-engine.md](../../tomlctl/references/plan-engine.md), section "`plan emit gate-list`".

- **The budget.** A command whose `.claude/gates.toml` entry sets no `timeout_s` gets the call's `--timeout-s <seconds>`, 900 by default. Pass a larger one only for a gate the project documents as slow, or for the rerun after a `timeout` below.
- **Held commands.** The `held` rows are the commands the plan marked as reaching outside the working tree, and the directory never holds them: an install or deploy must not run from a tree another command just failed. A listed command the plan did not mark that still changes something outside the build, such as `cargo install` or a script that links or deploys, is held by your judgement: name it, byte for byte as the list prints it, with one `--hold <command>` on the call, and repeat the same `--hold` flags on every later gate-list call of this round. Neither kind runs in the first run, and neither counts against its `outcome`: the record stores each command you named with `--hold` as `not_run`, `not run: held out of this run`, marked `held = "judgement"`, and stores no row for a plan-marked one, so a run whose only unrun commands are held records `outcome` `pass`. Both kinds are owed by the gate's standing: until a passing row merged with `--rerun`, or an `accept` naming the command, settles it, the record prints `gate_passed` `false` and lists the command under `owes`, its `held` reading `plan` or `judgement`, and `plan next` names step `gate` for the milestone, never `gate-fix`. A run that owes only held commands is no failure and opens no fix round. When the first run passes and its record prints `owes`, write the held rows into a second directory, `<k>` raised by one, with the same flags and `--held` (after a narrow run, gate-fix.md, "A held command not yet run"), then run and record it as below with `--rerun`, with no question to the user before it: the plan's approval covers them. Each row of the held run replaces the command's held row, or stands as its first row for a plan-marked command. When `commands` was empty, every listed command held by the plan or by your `--hold`, there is no first run to merge into, and `--rerun` refuses a round with no recorded run: write the held rows into the next directory with the same flags and `--held`, run it, and record it as the round's run, without `--rerun`; it holds every command the round owes. When the first run fails, its held commands stay owed through the fix rounds, a judgement hold by its marked row and a plan-marked one by the plan, and run after them, by gate-fix.md, "A held command not yet run".
- **Unjudged proofs.** A proof whose covering gate passed or was flaky but could not judge it, such as a gate that left no fresh report of the inner runner the check narrows through, is recorded `not_run` and marked `"unjudged":true`, and the record lists it under `owes` with its `source`. Like a held command it never counts against the run's `outcome` and keeps `gate_passed` `false`, and a narrow run never settles it. `--held` writes it too, beside the held commands, as its accept check run whole, so the held run above settles it: when the first run passes and its `owes` lists only unjudged proofs, still write the `--held` directory, run it and record it with `--rerun`. A passing row settles the proof; a failing one fails the merged run, and only then does the round go to the fix rounds, where the failed check mints a fix row as any failed accept check does.
- **Windows installs.** On Windows a held command that copies over a binary, such as `cargo install --path <crate>` or a link script, fails with `os error 5` while that binary runs. An installer that moves the running binary aside first, such as dev-tools' `cargo xtask install <crate>`, never fails this way: it runs with no check and no question, and a running copy finishes on its old build. For any other installer, before the held run, check each such binary with `tasklist //FI "IMAGENAME eq <bin>.exe" //NH`, which exits 0 either way and prints the image name only when it is running. When it is running, ask the user through `AskUserQuestion` to close it, with the options "Closed it, install now" and "Leave it unrun", the second the leave-it option, its description reading "Accepted unrun; the install is followed up in the backlog." Never stop it yourself, and run the held directory only after the answer. An unsettled held command keeps `plan next` at the gate step and the milestone from committing, so "Leave it unrun" records an acceptance of the round naming that command. Capture one backlog item first, of kind `debt`, its `summary` naming the held command and its `problem` saying it was left unrun because its binary was running, checked and minted as [finish-reentry.md](finish-reentry.md), "Sort what the run raised", says, but not raised, since the user has just ruled on it; when the check finds an open item for the same command, record the repeat on it with `backlog seen` and take its id. Then stage the payload with the Write tool as `<scratch>/implement-<id>-<n>-held-accept.json`, in the shape of [gate-fix.md](gate-fix.md)'s acceptances, `why` being the picked option's description, or the user's note when they wrote one, and record it against the round's latest run, `<n>` its round:

  ```json
  {"kind": "accept", "why": "<the picked option's description, or the user's note>", "backlog": "<the captured item id>", "commands": [{"command": "<the held command, as the list prints it>"}]}
  ```

  ```bash
  tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --accept --json @<scratch>/implement-<id>-<n>-held-accept.json
  ```

  When `commands` was empty and no run of the round is recorded, there is no run to accept against yet, and `--accept` refuses: run the held directory anyway, the left command among its rows, and record it as the round's run, without `--rerun`, as "Held commands" says; when its only failures are the left commands, failing with `os error 5`, record the acceptance against that run, naming each failed command as the run holds it, and when anything else failed, the run is a failed round for the fix rounds. Otherwise, an acceptance settles every failure of the run it names, so record it before the held run only when the round owes nothing else: the record's `owes` lists only the commands the user left unrun. When it also lists another held command or an unjudged proof, run the held directory first, the left command among its rows, and record it with `--rerun`; when the merged run's only failures are the left commands, record the acceptance then, naming each of them, and when anything else failed, the merged run is a failed round for the fix rounds, and each left command stays owed until it passes after them, once the binary is closed, or an acceptance names it. A held command that still fails with `os error 5` or `Access is denied` is settled the same way: ask again, and on "Closed it, install now" write it into a fresh directory, run it once more and record it with `--rerun`; on "Leave it unrun" record the acceptance above, naming the failed command as the merged run holds it, when it is that run's only failure.

There is nothing to run only when `commands` and `held` are both empty: write no directory, go on as after a passed gate, by "After a passed gate" below, and say in the closing report that the milestone had no gate.

**2. Run it in the background.** Launch the runner through the Bash tool with `run_in_background: true`, then end the turn and resume on the task's notification:

```bash
tomlctl gate run-list --run-dir <D>
```

It runs each command's script in list order through the `gate run` launcher. Every command of a tier runs; when a tier ends with a failure, every command of a later tier is `not_run` with reason `tier`, so a suite never runs over a tree a format or lint failure is about to change. The exception is an entry the list marks `continue_on_fail`, a command an earlier run of the milestone recorded as a base failure: its failure is recorded but stops no tier ([gate-fix.md](gate-fix.md), "Routed base failures at the commit"). A failure is retried once when a transient pattern matches its log, rerun narrowly once from its `rerun` template when it failed 1 to 10 tests, and fixed once by its `fix` form when it has one. It writes each command's log and ids, `<D>/blocks.txt` and `<D>/result.json`, and prints one compact object, `{counts, stopped_after_tier, commands}`, the last holding only the commands not passed outright, each with at most 10 `failed_ids` and a tail of at most 20 lines. Read that object, from the notification's output file, and nothing more: a passing command's log is never read. Its outcomes:

| Outcome | Means |
|---|---|
| `pass` | Passed |
| `fixed` | Failed, then passed after its `fix` form ran. **A pass**; `paths` names the files the fix changed, which belong to the milestone's work |
| `flaky` | Failed, then passed on a narrow rerun or a runner retry. **A pass**, and never rerun at base. It goes to [finish.md](finish.md), step 8, as a `defect` candidate tagged `flaky-test` |
| `fail` | Failed; the commands after it in its tier still ran |
| `timeout` | Ran past its budget; says nothing about the code. The runner has already reaped what it started |
| `not_run` | Not run: `reason` `tier` after an earlier tier failed, `skip` for a base list's placeholder, or `stopped` when the runner was stopped |

The runner exits 0 when every command other than a cleanup entry passed, and 1 otherwise; either way it has written its files.

**Its progress.** While it runs, the runner rewrites `<D>/progress.json` on each command's start, phase change and end, and every 5 seconds while a command runs or waits for the build lock: `state`, `elapsed_s`, `total`, `finished`, `counts`, and `current`, the running command with its `id`, `command`, `phase`, `elapsed_s`, `expected_s` and `overrun`, true once `elapsed_s` passes 1.5 × `expected_s`. Its keys are in the tomlctl skill's [gate reference](../../tomlctl/references/gate.md), "Progress". Right after the launch, arm a `Monitor` on that file that prints one line the first time each command overruns, and ends when the run does:

```bash
P=<D>/progress.json; seen=; n=0; until [ -f "$P" ] || [ $n -ge 60 ]; do sleep 5; n=$((n+1)); done
[ -f "$P" ] || exit 0
while [ "$(tomlctl json get --raw "$P" state)" = running ] && [ $(( $(date +%s) - $(date -d "$(tomlctl json get --raw "$P" updated_at)" +%s) )) -lt 60 ]; do
  if [ "$(tomlctl json get --raw "$P" current)" != null ] && [ "$(tomlctl json get --raw "$P" current.overrun)" = true ]; then
    c=$(tomlctl json get --raw "$P" current.id)
    case " $seen " in *" $c "*) ;; *) seen="$seen $c"; echo "overrun $c: $(tomlctl json get --raw "$P" current.elapsed_s)s of $(tomlctl json get --raw "$P" current.expected_s)s expected";; esac
  fi
  sleep 30
done
```

The watch ends when `updated_at` is more than 60 s old, since a killed runner leaves `state` at `running`, and gives up after 5 minutes when the file never appears. An overrun line is news, not a verdict: tell the user which command overran and by how much, and let the runner go on to its own budget unless they ask you to stop it, by "Stop to fix" below. A command with no `expected_s`, one no passing run has timed yet, never overruns. When the user asks how the gate is going, read the file once with `tomlctl json get <D>/progress.json current` and `tomlctl json get <D>/progress.json counts` and answer with the current command, its elapsed time, its expected time when it has one, and how many commands have finished of `total`; never open a log for it. A session without the `Monitor` tool skips the watch and still answers from the file.

**3. Record the gate run** as soon as the runner ends, before you act on it, from the blocks file the runner wrote; never retype a block or write a blocks file by hand:

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <D>/blocks.txt
```

The record reads the run directory beside the blocks file too: it stores each command's tier, evaluates the milestone's proofs against the suite gate's passed and failed ids, marks the round `pre_gate` when every failed command has tier `task` or `cheap`, and marks a failed command `base = "skip"` by the rule in [plan-run.md](../../tomlctl/references/plan-run.md#run-directories), "Run directories". A narrow run, the first run of a fix round's gate ([gate-fix.md](gate-fix.md), "Gate again"), adds `--narrow`; the verb checks it against exactly that round's narrow list. The format it reads and the rules it applies are in [plan-run.md](../../tomlctl/references/plan-run.md), section "`plan run gate`".

`<n>` is `0` for the milestone's first gate run and, for every later run, the fix round it gates, `<h+1>`: `<h>` is the highest round among the milestone's failed `[[gate_round]]` runs that opened a round (runs failing only on routed base failures open none), as the round count of [gate-fix.md](gate-fix.md), "Two rounds at most", prints it, or the `round` `plan next` prints for a `gate-fix` step plus one; `0` when no run failed. The verb copies the tail of each non-pass command's log into `.claude/flows/<slug>/gates/`, which the flow-store commit of [finish.md](finish.md), step 10, stages; a log it could not read is listed in `unread` and stored as `""`, and never fails the record. A second run of the round, for the held commands and the unjudged proofs, records under the same round and passes `--rerun`, with `--narrow` when the run it merges into is narrow; it merges into the round's latest run and replaces the commands it reran, the `held` row of each command held by `--hold` and the `unjudged` row of each proof among them, and the gate stands passed when the merged run passes and the record prints no `owes`. A held directory written because `commands` was empty has no run to merge into and records without `--rerun`, as "Held commands" above says:

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <D>/blocks.txt --rerun
```

Every other gate call passes no `--rerun` and records a new run of its round, so a gate run again at a later invocation keeps the earlier results. The rounds already spent are counted from the milestone's recorded `[[gate_round]]` rows, the highest round holding a failed full or narrow run, by [gate-fix.md](gate-fix.md), never from the `reason` of a fix row; so a run left unrecorded, as "Stop to fix" below leaves one, adds no `gate_round` row and spends no round.

The record's `gate_passed` says whether the gate stands passed; never judge it from the runner's result. A full run whose every command passed passes the gate once nothing is owed, its held commands settled by the held run or an acceptance naming them, and its unjudged proofs by the held run alone, as does a full run whose only failures are routed base failures ([gate-fix.md](gate-fix.md)) and that left nothing unrun but held commands and proofs. A passing narrow run passes the gate only when the closing-run rule lets it stand, as `gate_passed` and `plan next` report; otherwise the full list runs next, by "A passing narrow run" in [gate-fix.md](gate-fix.md).

**After a passed gate**, or with no gate to run, `tomlctl plan next --slug <slug>` says what follows. Go to the step it names:

| `step` | Go to |
|---|---|
| `commit` | [finish.md](finish.md), step 8; for a milestone with surfaces by way of [finished-look.md](finished-look.md), "New patterns, before the commit" |
| `visual` | [visual.md](visual.md): the milestone has `ui_states` |
| `look` or `change` | [finished-look.md](finished-look.md): the milestone has surfaces |

**A finished look that asks for a change, keeps an old screen, or takes the other version**, mints rows and comes back to this step once they are `done`. They are ordinary rows and no fix round: write the full list, and record the run under `<n>` as counted above, which a passed run never raises.

**The visual pass** may mint fix tasks and come back through run-milestone step 3, but not through this gate: once a visual fix round's rows are `done`, the drain re-captures in place of the gate ([drain.md](drain.md), step 6, "When every row is done"), and the full list runs once, after the captured states pass, as [visual.md](visual.md), section "The closing gate", asks. A full run that closing gate asked for goes back to it: on a pass, to the commit, and after fix rounds of its own, once their full run passes, to [visual.md](visual.md), step 1, under the same visual round.

**A `timeout`** costs no fix round. Write the same list again into the next directory with a larger `--timeout-s`, after the fix round when another command is a `fail`, and run and record it as a new run of its round. When no other command failed, launch that run as a resume of the timed-out one, `<D>` the timed-out run's directory and `<D2>` the new one, rather than the whole list:

```bash
tomlctl gate run-list --run-dir <D2> --resume <D>
```

It credits each command the prior run passed, `fixed` or `flaky` included, whose `command`, `runner` and `fix` are unchanged and whose recorded tree equals the tree now: it copies the prior log under the new id, keeps the prior outcome and `duration_s`, adds `credited_from`, and spends none of the budget; every other command runs. A store write between the two runs, such as recording the timed-out run, keeps the credit; any code change voids it, so after a fix round the resume credits nothing and costs nothing. Record the resumed run as above: its blocks hold every command, the credited ones with their prior outcomes. The flag is in the tomlctl skill's [gate reference](../../tomlctl/references/gate.md), "Resume". `--timeout-s` reaches only a command whose `.claude/gates.toml` entry sets no `timeout_s`. A second `timeout` mints nothing: on a cleanup milestone, one whose `support` is `cleanup`, take its rows out instead, by [area-cleanup.md](area-cleanup.md), section 6; otherwise go on from [finish.md](finish.md), step 8, without the commit, leave the milestone uncommitted, and report it in `needs_human` with the command and its budget.

**A stopped runner** has written its files as it went; stop the gate's `Monitor` with `TaskStop` alongside it: each command that ended holds its outcome, the rest read `not_run` `stopped`, and `state` stays `running`. On POSIX a command it launched outlives it and holds the project's resources; on Windows closing the runner ends its command through the job. On POSIX, end what is left in its run directory, with one `--lock` for each path in the `locks` of every entry of its `list.toml`, repeated once per path, and none when no entry carries one; for a base rerun, each lock path is the base tree's, `<tree>/<lock>`:

```bash
tomlctl gate reap --run-dir <D> --lock <path>
```

It ends each launch with a `<id>.pid` and no `<id>.exit` or `<id>.reaped` beside it, the whole POSIX session `gate run` held it in, and removes a declared lock only when the pid it holds is dead. It prints `{reaped, survivors, locks}`. Add one `reconcile` entry to the report naming the round, the commands it reaped, and each lock left in place with its `reason`; a lock left `holder-alive` or `no-pid` stays the project's. Leave the stopped run unrecorded: never pass its blocks to `plan run gate`, so it adds no `gate_round` row. Then write the same list into the next directory, launch it with `--resume <D>`, `<D>` the stopped run's directory, as "A `timeout`" above does, and record the resumed run as the stopped run would have been. A reap that exits 1, its `survivors` not empty, goes in `needs_human` with those pids, and the round is not run again.

### An owing run at re-entry

A session can end between a run that owes and the held run that settles it. `plan next` then names step `gate` for the milestone, never `gate-fix`, so resume at this step rather than running the list again. Read the milestone's runs:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array gate_round --where milestone=<id> --select round,seq,at,scope,outcome,commands --lines
```

The latest run is the last by `round`, then `seq`. Then list the rows added to the plan after it, `<at>` its `at`, and the milestone's own refs:

```bash
tomlctl items list .claude/flows/<slug>/tasks.toml --array changes --where "field=*" --where old= --where-gt at=@datetime:<at> --select ref,at --lines
tomlctl tasks list --slug <slug> --where milestone=<id> --pluck ref --raw --lines
```

When a ref is in both lists, a row of the milestone was added after the run: the run does not cover that row's work and is not an owing run, accepted or not, so run the list as step 7 says. Otherwise, when the run records `outcome` `pass`, and it is full, or narrow with every other condition of [gate-fix.md](gate-fix.md), "A passing narrow run", met, it owes its held commands or unjudged proofs: a row of the milestone's latest full run, or of a later run, marked `held = "judgement"` names a command held by judgement that no later row passed, a row of the latest run marked `unjudged` a proof, and the plan-marked commands are the full list's `held`. A latest run, of any outcome, whose round has a `[[gate_accept]]` of kind `accept` and after which no row of the milestone was added owes the same way, when the accept settled its failures but left a held command or an unjudged proof owed, such as an accept past the cap that named only the failing commands: `plan next` names `gate` for it, and the record's `owes` lists what is left. In either case, write the held directory into that round's next unused `<k>`, with one `--hold` for each such judgement-held command and `--held`, run it, and record it with `--rerun` under that round, adding `--narrow` when the owing run is narrow, so it merges into the owing run; the held directory is written without `--narrow` either way, as gate-fix.md says. Once each held command and proof passes, the gate stands, accepted when an accept settled the run's failures; a held row that fails goes to the fix rounds, or past the cap to the user, by gate-fix.md, "Accept and commit". Only a latest run that failed with no `accept` of its round is a fix round's, by `plan next`'s `gate-fix`; any other `gate` step runs the list as step 7 says.

### Stop to fix

A running gate is sometimes better stopped than finished: an overrun or an early log shows a cause the rest of the run cannot pass, or the user asks for a fix now. Stop it on purpose this way, never by minting a row beside a live runner:

1. **Stop the runner.** Stop its background task with `TaskStop` and the launch's `taskId`, and stop the gate's `Monitor` the same way. On Windows that ends its command through the job; on POSIX, end what it left with `gate reap`, its locks and its report entry, as "A stopped runner" above says.
2. **Leave the run unrecorded.** Never pass its blocks to `plan run gate`: it adds no `gate_round` row, so it spends no round and opens no fix round.
3. **Mint the fix row** through `tasks add-many`, in the row shape of [replan.md](replan.md), "New tasks", with a `reason` reading `gate <id> stopped: <why>`, `<why>` the cause in one line. That prefix is not `gate <id> round `, and the row sits outside the round count, since no recorded run failed.
4. **Run it**, by [run-milestone.md](run-milestone.md), step 3, like any fix row. When every row is `done` again, the drain comes back to this step: write the same list into the round's next directory, the same `<n>`, `<k>` raised by one, and launch it with `--resume <D>`, `<D>` the stopped run's directory. A fix that changed code voids every credit, as "A `timeout`" says, so after a fix that edited any file the resumed run runs every command; record it as the round's run.

### Fix rounds

A gate run that holds a `fail`, full or narrow, goes on in [gate-fix.md](gate-fix.md): the pre-gate rounds, the rerun at base, routing base failures to the user, minting the milestone's own failures, gating again, and the cap of two rounds with what follows the last. Read it only then; a gate whose every command passed never needs it.
