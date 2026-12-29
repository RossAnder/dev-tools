# tomlctl — plan task-check reference

`tomlctl plan task-check`, the one call a plan worker makes to check its own task: it builds the task's
check list, runs it through the list runner [`gate run-list`](gate.md#gate-run-list) uses, classes
noise, and records the outcomes in the flow's run directory. The other `plan` verbs are
[plan.md](plan.md); the gates config it reads is [gates-config.md](gates-config.md).

## Contents

- [`plan task-check`](#plan-task-check)
- [The list](#the-list)
- [Outcomes and exit](#outcomes-and-exit)
- [`task-result.json`](#task-resultjson)

## `plan task-check`

```bash
tomlctl plan task-check --slug <slug> --task <id>
tomlctl plan task-check --slug <slug> --task <id> --list
tomlctl plan task-check --slug <slug> --task <id> --lock-wait-s <seconds> --budget-s <seconds>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--task` | id | The task whose checks run. An id no row carries is `kind=not_found`. | required |
| `--list` | — | Print `{task, checks}`, each check's `id`, `kind`, `accept`, `command`, `build_lock` and any `fix`, and run nothing. The `id` is the one the call's run gives the check; a check the call would leave to the gate has `deferred_to_gate: true` and no `id`. | off |
| `--lock-wait-s` | integer | Seconds a check may wait for the build lock before it is `not_run` with reason `lock`. | `240` |
| `--budget-s` | integer | Seconds from the call's start past which no check runs; one still running is stopped and recorded `not_run` with reason `budget`. | `570` |
| `--shell` | path | The shell every check runs under. | as `gate run-list` finds it |

The defaults return inside a 600 second tool timeout. The verb carries the read bundle and writes no
flow store, so a worker may call it. It clears and rewrites
`.implement-runs/<slug>/checks/task-<id>/`, a run directory as
[`plan emit gate-list --run-dir`](plan-engine.md#plan-emit-gate-list) writes one, and changes no other
file save what a fix form changes in the task's own files. Every script runs from the repo root.

## The list

The gates config is the one the milestone's gate list reads, so a task of a milestone that holds
`.claude/gates.toml` is checked against the file as committed at `HEAD`. Every entry carries tier
`task`, so no check's failure leaves another `not_run`.

On this page the task's files are the row's `files` and each path and writes target granted to the task
on a [request](plan-request.md) not yet `applied`. A denied, `open` or `needs-user` item adds nothing.
The drain writes each grant into the row's `files`, so the digest recorded here still matches the gate
list's afterwards.

The task's accept checks are its spec's, save that a correction granted on such a request whose item
[names its entry](plan-request.md#naming-an-accept-entry) puts its `check` in place of that entry's
command, in items 2 and 3 below. Nothing is written to the spec: the drain does that, and the gate
list then credits what was recorded here for the corrected command.

In order:

1. The `files` form of each of the milestone's gates whose `[[gate]]` entry has one, over the task's
   files its `paths` match, a directory entry standing for the files under it git does not ignore.
   `{files}` takes them all, `{file}` makes one check per file, and a form with neither runs once when
   any file matches. Kind `format` when the entry has a `fix` form, `lint` when the gate is tier
   `cheap`, `narrow` otherwise. The `fix` form is filled with those same files, and one with neither
   placeholder is left off, so a fix form is never given a file the task does not hold. The check
   takes the build lock when the entry sets `build_lock = true` or the runner module gives the form's
   own command `parallel_safe = false`. After these forms, when one of the milestone's gates is a
   `dotnet test`, comes the first such gate run over the test classes the task's own test files
   declare, one check per test project, without the gate's own selection or `--no-build`: kind
   `narrow`, taking the build lock unless its runner is `parallel_safe`.
2. Each accept check the task owns as `worker`, kind `accept`, taking the build lock when its runner is
   not `parallel_safe`.
3. Each accept check of the task the gate list turns into a proof, in its stored narrow form, and each
   gate-owned accept check of the task it keeps as a command, in its stored form: kind `test`, by entry,
   taking the build lock when its runner is unknown or not `parallel_safe`. The milestone-wide
   `tomlctl review reproduce-status` check is left out of this list: the verdicts it reads are
   recorded only after every worker has returned, so it would fail every fix task, and the gate
   still runs it.

A task with no check of any kind exits `0` with an empty list.

An accept check whose entry sets [`expected_s`](tasks-store.md#accept-expected) above `--budget-s` is
not run: it is recorded `deferred_to_gate`, with no `id` since it gets no script, and the gate's
[pending tier](plan-engine.md#pending-task-checks) runs it first with a timeout of at least twice its
`expected_s`. An entry that a granted correction names without a `check` is left to the gate the same
way: its `summary` names the request, and the gate runs the entry once the drain has written the
correction.

## Outcomes and exit

Each check's outcome is the list runner's (`pass`, `fixed`, `flaky`, `fail`, `timeout`, `not_run`),
or `deferred_to_gate` for a check left to the gate as [The list](#the-list) says, save that a `fail`
is `noise` when its log names repo paths, none of them among the task's files once
each is resolved against the check's scope (its `cd` or `--cwd` directory, or the workspace root of
its `--manifest-path`), and it shows no failed test id. When a rustc or clippy error in the log is
located in a repo path, the only rustc locations that count are the errors' own `-->` lines: a
`note:`, a `help:`, a `:::` line or a `warning:` pointing into the task's files does not make the
failure the task's. With no such error, every path the log names counts.

Standard output is one compact object: `task`, `counts` with one key per outcome, `noise` and
`deferred_to_gate`,
`stopped_after_tier`, `commands` holding each check that did not pass outright (`id`, `kind`,
`accept`, `outcome`, `reason` when not run, `summary`, at most 10 `failed_ids`, `paths`, `tail`), and
`run_dir`. The call exits `0` when every check is `pass`, `fixed`, `flaky`, `noise`,
`deferred_to_gate`, or `not_run` with reason `lock` or `budget`, and `1` otherwise. A check left `not_run` is picked up by the gate's tier
before the long run.

When the task's list is empty the object also carries `message`, saying no check ran and that a
gate's `files` form, with its `paths`, is declared in [`.claude/gates.toml`](gates-config.md); the
call still exits `0`, and `task-result.json` records the outcome `no_checks`. `plan check` warns
`plan/gate-no-files-form` on a cheap milestone gate with no `files` form, before approval.

## `task-result.json`

Written to the run directory after the list has run, beside the list runner's own `result.json`,
which it never overwrites:

```json
{"task": 7, "digest": "<sha256 over the task's files>", "outcome": "pass", "checks": [
  {"id": "c1", "kind": "format", "accept": null, "command": "...", "outcome": "pass",
   "summary": "", "failed_ids": [], "paths": [], "tail": ""}]}
```

The top-level `outcome` is `pass` when the call exits `0` over at least one check, `fail` when it
exits `1`, and `no_checks` when the task's list is empty: the call then runs nothing and exits `0`,
and the gate list and `plan run notes` read the record as holding no checks, nothing to credit and
nothing failed. `accept` is the accept entry's index, `null` for a files form; a `not_run` check also
carries `reason`. `digest` is taken over the files as any fix form left them: a sha256, lowercase hex, over each
of the task's files in sorted order, its repo-relative path, a NUL, its bytes and a NUL, where a
directory entry stands for every file under it git does not ignore and a missing file contributes its
path and a NUL alone. The gate list's pending tier computes the same digest to tell a stale result.
