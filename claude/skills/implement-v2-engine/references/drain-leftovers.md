# Drain leftovers: attempts to read, failed checks, required checks, rows in progress

The conditional parts of [drain.md](drain.md), steps 3 and 4. Each section is read only when the stub that keeps its heading in drain.md says its trigger fired; a clean run reads none of it. `<slug>`, `<id>`, `<scratch>`, `<runs>`, `<round>` and `<run_id>` mean what they mean there.

## The attempts

Read when a row `plan run notes` printed has a non-empty `problem`, or counts a deviation, a tangential entry or a handover, or when the command refused.

`plan run notes` reads `docs/flows/<slug>/notes/run/task-<n>.md` for each task the latest `implement:<id>` run dispatched and upserts one `[[attempt]]` per task, keyed on the task and the run, so running it again over the same notes changes nothing. A run that recorded no tasks is refused with `kind=validation`: it dispatched nothing, so there is nothing to record. It prints `{milestone, run_id, rows}`, one row per dispatched task:

| Key | Meaning |
|---|---|
| `task` | The task id |
| `status` | The note's `Status:` word, or the row's status when the note is missing or has none |
| `block` | `present`, `absent` or `malformed`: whether the note's structured block was read. A note without one still has its `TANGENTIAL:` lines recorded |
| `deviations`, `tangential` | How many deviations and tangential entries the note lists |
| `handover` | Whether the note proposes a handover |
| `problem` | `""`, or one line: the note is missing, its block is malformed and why, the task has no row, or its `Status:` word differs from the row's status |

Every non-empty `problem` goes under `reconcile:` in the report ([report.md](report.md)), and a disagreeing or malformed note is read in full. The entries themselves are read from the attempts this run recorded, with `<run_id>` as printed:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where run_id=<run_id> --select task,status,deviations,tangential,handover,files_touched
```

A task with deviations or a handover proposal is still read by drain step 2's rule; the attempt gives what step 6 and [finish.md](finish.md), steps 8 and 9, work from.

An attempt's `checks` are the tool's, not the worker's, whenever the worker made its one check call, `tomlctl plan task-check`: `plan run notes` takes them from the `task-result.json` that call left in `<runs>/checks/task-<n>/`, reading `pass`, `fixed` and `flaky` as `pass`, `fail` and `timeout` as `fail`, and `noise` and `not_run` as `not-run`, and falls back to the note's block only for a task with no such file. Every other key of the attempt still comes from the note.

## Done rows whose check failed

Read when the list in drain.md's stub of this name shows a `done` attempt holding a check whose `result` is `fail`.

A worker returns `done` only when its check call passed, so a `done` row whose attempt holds a check `fail`, a check the tool recorded as failed or timed out, was reported wrongly. For each attempt holding a check whose `result` is `fail`, set its row failed, where `<agent>` is `plan-worker-lite` or `plan-worker-deep` by the row's `executor`:

```bash
tomlctl tasks update <n> --slug <slug> --status failed --agent <agent>
```

It then goes to the replan (drain step 6) as any `failed` row does, and the report gets one `reconcile` line naming the check, `task <n>: returned done with a failed check: <command>`. A check recorded `not-run`, the tool's `noise` and `not_run` both, is no reason to fail the row: the gate list's task tier, which runs before the long gate run, reruns every check of a task's call that is missing, not passed, or stale against the task's files.

## Required checks left not run

Read when a row `plan emit commit-notes` printed has a non-empty `not_run`, or when the repository's `CLAUDE.md`, or its `AGENTS.md` when it has no `CLAUDE.md`, tells an agent to run a check after a kind of edit some row's `files` hold.

A check the project requires, which the repository's `CLAUDE.md`, or its `AGENTS.md` when it has no `CLAUDE.md`, tells an agent to run after a kind of edit and which is not one of the milestone's gate commands, is a proof the gate will not supply. A worker that records it `not-run` leaves the milestone without it, and a commit body may claim only what the attempts record ([finish.md](finish.md), step 10). Find each one once the attempts are recorded:

```bash
tomlctl plan emit commit-notes --slug <slug> --milestone <id>
tomlctl plan emit gate-list --slug <slug> --milestone <id>
```

The first prints each row with its newest attempt's `summary` and `not_run`, the commands that attempt records as not run. For each command in a `not_run`, decide whether the project requires it for that row's edits: the project file names it, or a narrower form of it, for a kind of file the row's `files` hold, such as a test subset to run after editing a documentation file. A command the gate list prints, under `commands` or `held`, is the gate's and needs nothing here, its task tier, the checks of each task's call left missing, not passed or stale, included; neither does a command no project rule names, nor one `.claude/gates.toml` declares, since the gate list's task tier carries it.

A row whose worker made its check call has a `task-result.json` in `<runs>/checks/task-<n>/`, and its attempt's checks are that call's list. A command the project file requires for such a row's edits counts as not run when the attempt's `checks` hold no check with that command, though `not_run` cannot name it: the call never listed it. Read the row's checks from its attempt:

```bash
tomlctl items list .claude/flows/<slug>/plan.toml --array attempt --where run_id=<run_id> --where task=<n> --select task,checks
```

For each required one, read the line of the row's note that says why it was not run, or, for a command the call never listed, take that as the reason:

- **A reason only a person can lift**, such as a live system or credentials the run may not use: list it in `needs_human` with the row and the command, and mint nothing.
- **Any other reason**, such as a sibling's in-flight edit breaking the build or a check the worker skipped: mint one fix task in this milestone before the gate, by "New tasks" in [replan.md](replan.md). It holds the row's `files`, needs the row, and its `outcome` is that the command passes over that row's edits, fixing what it reports in those files. Its one `accept` entry is the command, `kind = "forward"`, with `run_by = "worker"` and `writes_build = true` when the command builds, which makes it the row's reproducer, or `writes_build = false` when it builds nothing. Its `reason` names the row, the command and the project file that requires it.

A row whose newest attempt records the command as not run in an earlier round and as `pass` in a later one needs nothing: `not_run` reads only the newest attempt.

## 4. Rows left in progress

Read when either list in drain.md's step 4 prints a row.

A row whose index entry is `done` but which reads anything else belongs to a worker that returned without writing its final status. Settle these first, before the reset below, which would otherwise treat one left `in-progress` as a `no-return`. They are the rows the first list printed:

```bash
tomlctl tasks list --slug <slug> --where-in id=<done-ids> --where-not status=done --select id,status,agent --lines
```

When the task's note opens `Status: done` and records no `fail` check, write the row yourself, where `<agent>` is `plan-worker-lite` or `plan-worker-deep` by the row's `executor`, and add one `reconcile` entry to the report naming the task:

```bash
tomlctl tasks update <n> --slug <slug> --status done --agent <agent>
```

Otherwise reset it to `pending` with the same `--agent`, so its edits stay the flow's own, and treat it as `no-return`.

A worker whose `agent()` call returned nothing, or whose run was stopped, can leave its row `in-progress`, and `tasks ready` reads an `in-progress` row as stalled, so it never dispatches again. Those are the rows the second list printed, run again after the settling above:

```bash
tomlctl tasks list --slug <slug> --where checkpoint=<id> --where status=in-progress --select id,files --lines
```

Reset them, leaving their edits in place for the next worker's own-diff step:

```bash
tomlctl tasks update <N1,N2> --slug <slug> --status pending
```

The reset keeps each row's `agent`, so the next pre-flight still counts it as started and its partial edits as the flow's own. `status` is not a plan field, so this needs no `reason`.
