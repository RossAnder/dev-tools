# Gate a milestone

The drain's step 7: the gate's command list, the `verification` dispatch, recording the run, and where a failed run goes: its fix rounds are [gate-fix.md](gate-fix.md), read only when a gate run holds a `fail`. It is entered from [drain.md](drain.md), step 6, when every row of the milestone is `done`, and goes on to [finish.md](finish.md).

`<slug>`, `<id>`, `<scratch>` and `<round>` mean what they mean in [run-milestone.md](run-milestone.md): the flow, the milestone, the session scratchpad, and the launch count of this milestone in the session. `<runs>` is the flow's run directory, `.implement-v2-runs/<slug>` under the repository root, written as an absolute path: the root `git rev-parse --show-toplevel` prints, joined with it. It is git-ignored and kept until the flow completes, so a `/clear` or a scratchpad wipe loses no gate log. Gate run directories and the base rerun's blocks file live there; every other payload for `tomlctl` is a `.toml` record file staged in `<scratch>` with the Write tool, a `[[record]]` table per row; no heredocs, no pipes out of `tomlctl`. Every question this step puts to the user follows the `v2-dialogue` skill's rule: a pick through `AskUserQuestion`, the recommended option first, and the picked label, or the option's description where the label is too short to hold the reason, written as the `why` of the record it settles, unless the user's note overrides it.

## 7. Gate

Every row of the milestone is `done` by now. Round 0, the milestone's first gate run, gates the full list; a fix round gates a narrow list and the full list once more at its end, by "Gate again" in [gate-fix.md](gate-fix.md). Build the full list in one call:

```bash
tomlctl plan emit gate-list --slug <slug> --milestone <id>
```

It prints `{commands: [{command, source}], skipped: [{task, accept, reason}]}`, plus `held: [{command, source}]` when the plan marks any command external, `base: {links, copies}` when the milestone declares what its base tree links and copies, and `visual` when the milestone has `ui_states`. `commands` holds the milestone's `gates` in stored order, `source` `gate`, then every accept check whose owner is the gate, in row order and within a row in `accept` order, `source` `accept:<task>:<index>`. A command entry, in `commands` or `held`, also carries `rerun`, the stored template that reruns only its failed tests, and `locks`, the list of lock files its tool may leave behind, when the milestone declares them for that gate. A check a worker ran is not there, and neither is a command byte-identical to one already listed, which is `skipped` with reason `duplicate`. An accept check its plan marked as covered by one of the milestone's gates is `skipped` with reason `covered_by <command>`: it is not run, and the gate summary in the closing report names each such check, its task and the gate that covered it. A gate the milestone's `external_gates` lists, or a gate-owned accept check whose `effect` is `external`, is printed under `held` and never also under `commands`, in the order it would have had there.

There is nothing to run only when `commands` and `held` are both empty: go to [finish.md](finish.md), step 8, by way of [visual.md](visual.md) when the milestone has `ui_states`, and say in the closing report that the milestone had no gate.

Otherwise dispatch the `verification` agent once, one-shot, with no `name:` and no `model:`:

```
Agent({subagent_type: "verification", description: "gate milestone <id>", prompt: "<the input below>"})
```

The prompt is each `commands[].command` in the order printed, as `verification.md` reads its input, less any command you hold by judgement below; the `held` rows are never in it. Never reorder, filter or de-duplicate the list by hand: the verb already has. A failing accept check is a gate failure like any other: it mints a fix task and costs a round.

```
commands:
- cargo build --manifest-path tomlctl/Cargo.toml
- cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast
  timeout: 1500
  rerun: cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -j 1 -- --exact {ids}
  lock: build/server.lock
run_dir: <runs>/gate-<id>-<n>-1
transient:
- rust-lld: failed to write output.*[Pp]ermission denied
keep_going: true
```

- Each command is one `- ` item, byte for byte as printed.
- An entry's `rerun` becomes its `rerun:` line and each path in its `locks` one `lock:` line, byte for byte and in the order printed. Only when an entry carries no `rerun` do you judge one: under a test command whose runner accepts a list of test ids, add a `rerun:` with `{ids}`, `{ids_regex}` or `{ids_each:<flag>}` where they go, in the form [verification.md](../../../agents/verification.md) documents for that runner (nextest, `bun test`, vitest, `dotnet test` under Microsoft.Testing.Platform), so a test that timed out under load and passes alone is reported `flaky` rather than minted. A runner with no narrow form gets none.
- `timeout:` (seconds, default 540) is yours to add, under a gate the project documents as slow.
- `transient:` carries the project's known environmental failure patterns, from its `CLAUDE.md`, or from its `AGENTS.md` where the directory has no `CLAUDE.md`; omit it when there are none.
- `keep_going: true` is always passed, so one gate run reports every failing command and one fix round can answer all of them.
- `run_dir:` is always passed, on every gate dispatch of this step, the base rerun's and the held commands' included: `<runs>/gate-<id>-<n>-<k>`, `<k>` counting this round's dispatches from 1, so no two share one. Every command runs there under `tomlctl gate run`, which keeps each command's `cN.log`, `cN.exit` and `cN.pid` in it, where `gate reap` finds them if the agent is stopped.
- **Held commands.** The `held` rows are the commands the plan marked as reaching outside the working tree, and they are always held out of this dispatch: under `keep_going` an install or deploy would run from a tree another command just failed. A command the plan did not mark that still changes something outside the build, such as `cargo install` or a script that links or deploys, is held by your judgement, exactly as a marked one: `held` adds to that judgement and never replaces it. When every block of the first call comes back `pass` or `flaky`, or `commands` was empty, dispatch the held commands in a second `verification` call, the `held` rows in the order printed and then the ones you held in their `commands` order, with no question to the user before it: the plan's approval covers them. When a block of the first call fails, they wait for the gate after the fix round. On Windows a held command that installs over a binary, such as `cargo install --path <crate>` or a link script, fails with `os error 5` while that binary runs. Before the held dispatch, check each such binary with `tasklist //FI "IMAGENAME eq <bin>.exe" //NH`, which exits 0 either way and prints the image name only when it is running. When it is running, ask the user through `AskUserQuestion` to close it, with the options "Closed it, install now" and "Leave as a handover", the second the leave-it option. Never stop it yourself, and dispatch only after the answer. A held block that still fails with `os error 5` or `Access is denied` is settled the same way, then dispatched once more and recorded with `--rerun`.

Never run a gate in this conversation, to corroborate a result or for any other reason. The agent returns one block per command it ran, each with an `outcome:`:

| Outcome | Means |
|---|---|
| `pass` | Passed |
| `flaky` | Failed, then passed on a narrow rerun or a runner retry. **A pass**, and never rerun at base. Its `TANGENTIAL: flaky-test` lines go through [finish.md](finish.md), step 8 |
| `fail` | Failed; the agent went on to the commands after it |
| `timeout` | Ran past its budget; says nothing about the code. The agent has already reaped what it started |

**Record the gate run** as soon as the agent returns, before you act on it. The verification agent writes its own blocks file, `<run_dir>/blocks.txt`, copying each command and exit from the run directory; pass that file as `--blocks` and never copy the agent's reply text or retype a block into a record file. A blocks file the verb refuses names its line: send it back to the verification agent, never to a hand edit.

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <run_dir>/blocks.txt
```

A narrow run, the first dispatch of a fix round's gate ([gate-fix.md](gate-fix.md), "Gate again"), adds `--narrow`; the verb checks it against exactly that round's narrow list. The verb parses each pass line and each block into one row: a pass stores exit `0`, and a block's full failed ids come from the `<log>.ids` file beside its log when the agent left one, so an id past the twentieth or one holding a space is kept. Text that yields no row is refused with `kind=validation`; the format it reads is in [plan-run.md](../../tomlctl/references/plan-run.md), section "Reading the verification agent's text".

`<n>` is `0` for the milestone's first gate run and, for every later run, the number of the fix round it gates: the highest `<n>` the round count of [gate-fix.md](gate-fix.md), "Two rounds at most", prints, or `0` when it prints none. The verb copies the tail of each non-pass command's log into `.claude/flows/<slug>/gates/`, which the flow-store commit of [finish.md](finish.md), step 10, stages; a log it could not read is listed in `unread` and stored as `""`, and never fails the record. A second dispatch within the same drain, for the held commands or after a timeout, records under the same round and passes `--rerun`, with `--narrow` when the run it merges into is narrow; it merges into the run just recorded and replaces the commands it reran:

```bash
tomlctl plan run gate --slug <slug> --milestone <id> --round <n> --blocks <run_dir>/blocks.txt --rerun
```

Every other gate call passes no `--rerun` and records a new run of its round, so a gate run again at a later invocation keeps the earlier results. This record counts nothing: the rounds already spent still come from the `gate <id> round` reasons, counted in [gate-fix.md](gate-fix.md).

A full run whose every block is `pass` or `flaky`, the held commands' included, passes the gate, as does a full run whose only failures are routed base failures ([gate-fix.md](gate-fix.md)): go to the commit, by way of the visual pass in [visual.md](visual.md) when the milestone has `ui_states`. That pass may mint fix tasks and come back through run-milestone step 3, but not through this gate: once a visual fix round's rows are `done`, the drain re-captures in place of the gate ([drain.md](drain.md), step 6, "When every row is done"), and the full list runs once, after the captured states pass, as [visual.md](visual.md), section "The closing gate", asks. A full run that closing gate asked for goes back to it: on a pass, to the commit, and after fix rounds of its own, once their full run passes, to [visual.md](visual.md), step 1, under the same visual round. A narrow run never passes the gate: when it passes, the full list runs next, by "Gate again" in [gate-fix.md](gate-fix.md). A `timeout` costs no fix round: dispatch once more with a larger `timeout:` on that command, after the fix round when another block is a `fail`. A second `timeout` mints nothing: go on from [finish.md](finish.md), step 8, without the commit, leave the milestone uncommitted, and report it in `needs_human` with the command and its budget.

**A stopped gate agent** returns no blocks, and a command it launched detached can outlive it and hold the project's resources. End what is left in its run directory, with one `--lock` for each path in the `locks` of every entry of that dispatch, repeated once per path, and none when no entry carried one:

```bash
tomlctl gate reap --run-dir <run_dir> --lock <path>
```

It ends each launch with a `cN.pid` and no `cN.exit` or `cN.reaped` beside it, the whole Windows job or POSIX session `gate run` held it in, and removes a declared lock only when the pid it holds is dead. It prints `{reaped, survivors, locks}`. When the stopped dispatch was the base rerun, run its `gate base remove` ([gate-fix.md](gate-fix.md), "Rerun at base") after the reap. Add one `reconcile` entry to the report naming the round, the commands it reaped, and each lock left in place with its `reason`; a lock left `holder-alive` or `no-pid` stays the project's. Then re-dispatch the stopped dispatch under the next `<k>` and record it as that dispatch would have been. A reap that exits 1, its `survivors` not empty, goes in `needs_human` with those pids, and the round is not re-dispatched.

### Fix rounds

A gate run that holds a `fail`, full or narrow, goes on in [gate-fix.md](gate-fix.md): the rerun at base, routing base failures to the user, minting the milestone's own failures, gating again, and the cap of two rounds with what follows the last. Read it only then; a gate whose every block is `pass` or `flaky` never needs it.
