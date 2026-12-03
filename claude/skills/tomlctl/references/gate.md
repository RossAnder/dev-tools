# tomlctl — gate reference

The `gate` group: the machinery a gate run stands on, shared by the orchestrator and the
`verification` agent. It takes no `--slug` and reads or writes no flow store, so a v1 carrier can
call it as well as a v2 one. Each leaf prints one JSON object, which the global output options
shape like any other. Which step of a run calls which leaf is owned by the
[`implement-v2-engine`](../../implement-v2-engine/SKILL.md) skill.

## Contents

- [`gate run`](#gate-run)
- [`gate reap`](#gate-reap)
- [`gate base add`](#gate-base-add)
- [`gate base remove`](#gate-base-remove)

## `gate run`

The launcher every gate command runs under, so a stop can end everything the command started.

```bash
tomlctl gate run --run-dir <dir> --id <id> --timeout-s <seconds> -- <command> [<arg>...]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--run-dir` | path | The gate's run directory, made when absent. A relative path is taken from the repo root. | required |
| `--id` | id | The command's id, such as `c3`: 1 to 64 letters, digits, `-` or `_`. It names the `<id>.pid` and `<id>.exit` files. | required |
| `--timeout-s` | integer, at least 1 | Seconds the command may run before it is ended. | required |
| `--` | command and arguments | The command to run, started from the caller's working directory with its stdin, stdout and stderr. | required |

On Windows the command runs in a Job Object named `tomlctl-gate-<first 16 hex of the sha256 of the
canonical run directory>-<id>`, created with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. The command is
started suspended, assigned to the job and only then resumed, so every process it starts, MSYS forks
and native grandchildren alike, joins the job whatever its parent chain. A job of that name that
already exists is refused: a command with that run directory and id is still running. Elsewhere the
command runs as the leader of a new session (`setsid`), whose id is its pid.

`<dir>/<id>.pid` is written before the command runs: this process's pid, then the job name or the
session id on a second line. A `<id>.exit` or `<id>.reaped` left by an earlier run of the same id is
removed first. When the command ends, `<dir>/<id>.exit` gets one line, `EXIT=<code> DUR=<seconds>`,
the form the `verification` agent's poll and `entry.sh` read. When `--timeout-s` passes, the job is
ended (on POSIX the session gets `SIGTERM`, then `SIGKILL` five seconds later) and the line reads
`EXIT=124`. A command that cannot be started is recorded as `EXIT=127` and the run fails. Whatever the
command leaves running when it exits is ended with it: closing the job does that on Windows, a
`SIGKILL` to the session elsewhere. If `gate run` itself is killed on Windows, closing the job ends
the command's processes; on POSIX they keep running until `gate reap` ends them.

The command's own output passes through unchanged, and the report follows it as the last line. The
exit status is the command's: 124 on a timeout, and 1 for a Windows status past 255.

```json
{"id":"c3","exit":0,"duration_s":42,"timed_out":false}
```

| Key | Meaning |
|---|---|
| `id` | The `--id` given. |
| `exit` | The command's exit code, as written to `<id>.exit`: unsigned on Windows, `128 + signal` for a POSIX command a signal ended. |
| `duration_s` | Whole seconds from start to end. |
| `timed_out` | `true` when `--timeout-s` passed and the command was ended. |

## `gate reap`

Ends what `gate run` started in a run directory, then clears the declared locks whose holder is dead.

```bash
tomlctl gate reap --run-dir <dir> [--lock <path>]... [--grace-ms <ms>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--run-dir` | path | The run directory. A relative path is taken from the repo root. A missing directory has nothing to reap. | required |
| `--lock` | path, repeatable | A lock file a gate's tool may leave behind. A relative path is taken from the repo root. | none |
| `--grace-ms` | integer | Milliseconds a POSIX session gets between `SIGTERM` and `SIGKILL`, and the longest wait for an ended job or session to empty. | `5000` |

It reads each `<dir>/<id>.pid` with no `<id>.exit` or `<id>.reaped` beside it. On Windows it opens
the job the pid file names and terminates it, which ends every process in it at once; there is no
graceful step, because a console process ignores the message a non-forced `taskkill` sends. On POSIX
it sends `SIGTERM` to the session's process group and, on Linux, to every other process `/proc`
places in the session, waits up to `--grace-ms`, then sends `SIGKILL`. It ends nothing but the
recorded job or session: a pid file whose second line names no `tomlctl-gate-` job (on POSIX, no
session other than init's or its own) is left unread, and so is one `gate run` has not finished
writing. A job or session that no longer exists is not an error. Once one is ended, or found gone,
with nothing surviving, it writes `<dir>/<id>.reaped`, so a later reap never reads that pid file
again.

It then reads each `--lock`. A lock is removed only when its first integer, read as a pid, names no
running process. A lock whose holder runs, one holding no integer, and one that is absent are left
and reported. It removes no file it was not given.

```json
{"reaped":[{"id":"c3","job":"tomlctl-gate-1f0c…-c3","forced":true}],"survivors":[],"locks":[{"path":"build/server.lock","removed":true,"reason":"holder-dead"}]}
```

| Key | Meaning |
|---|---|
| `reaped` | One row per job or session ended: its `id`, the `job` name or session id from the pid file, and `forced`, `true` when it took a terminate or `SIGKILL`. |
| `survivors` | The pids still in an ended job or session once the wait is over. |
| `locks` | One row per `--lock`: its `path` as given, `removed`, and `reason`: `holder-dead` (removed), `holder-alive`, `no-pid` or `absent`. |

Exit 0 when no survivor remains, 1 otherwise, after the report.

## `gate base add`

Builds the base tree a base rerun runs in: a detached worktree of a revision, with the main tree's
dependency directories linked in rather than installed, and the files the gate list names copied in.

```bash
tomlctl gate base add --at <dir> [--rev <rev>] [--link <path>]... [--copy <path>]...
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--at` | path | Where the tree goes. A relative path is taken from the repo root. It must not exist, or be an empty directory. | required |
| `--rev` | revision | The commit to check out. | `HEAD` |
| `--link` | repo-relative path, repeatable | A directory of the main tree, such as `node_modules`, linked at the same path inside the tree: a directory junction on Windows, a symlink elsewhere. | none |
| `--copy` | repo-relative path, repeatable | A file of the main tree, such as `.env`, copied to the same path inside the tree. | none |

The checkout runs `git -c core.autocrlf=false -c core.longpaths=true worktree add --detach`, so
files keep the line endings they are committed with whatever the system config says, and a tracked
path past 260 characters checks out on Windows. Nothing walks the main tree's ignored paths and
nothing is installed: a base test run uses the main tree's dependencies, so a milestone that changed
them can pass or fail differently there than after a clean install.

A `--link` or `--copy` path the main tree lacks is reported under `missing`, not an error. A path
that is absolute or holds `..` is refused, as is a `--link` naming a file, a `--copy` naming a
directory, and a `--link` whose path the checkout already holds. A refusal after the checkout leaves
the tree in place; `gate base remove` takes it away.

```json
{"at":"C:/work/base","rev":"3f1c…","linked":["node_modules"],"copied":[".env"],"missing":[]}
```

| Key | Meaning |
|---|---|
| `at` | The tree's absolute path, with forward slashes. |
| `rev` | The full sha checked out. |
| `linked` | Each `--link` made, as given. |
| `copied` | Each `--copy` made, as given. |
| `missing` | Each `--link` or `--copy` path the main tree lacks. |

## `gate base remove`

Takes a base tree away and never touches what its links point at.

```bash
tomlctl gate base remove --at <dir>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--at` | path | The tree to remove. A relative path is taken from the repo root. | required |

It records nothing from `add`: it walks `<dir>` without following links and removes every symlink or
junction it meets as a link, so a link `add` did not make goes too. It then runs
`git -c core.longpaths=true worktree remove --force` on the tree, deletes whatever is left at
`<dir>`, and runs `git worktree prune`, which also drops a registration git could not remove. Removing a tree that does not exist succeeds, so a stop can
always run it. A `--at` that is the repo root, holds it, or holds a `.git` directory of its own is
refused.

```json
{"at":"C:/work/base","removed":true}
```

| Key | Meaning |
|---|---|
| `at` | The tree's absolute path, with forward slashes. |
| `removed` | `true` when a tree was there and is now gone, `false` when there was none. |
