# tomlctl — gate reference

The `gate` group: the machinery a gate run stands on, shared by the orchestrator and the
`verification` agent. It takes no `--slug` and reads or writes no flow store, so a v1 carrier can
call it as well as a v2 one. Each leaf prints one JSON object, which the global output options
shape like any other, save `gate extract` and `gate rerun`, which print text lines and refuse the
shaping options. Which step of a run calls which leaf is owned by the
[`implement-v2-engine`](../../implement-v2-engine/SKILL.md) skill.

## Contents

- [`gate run`](#gate-run)
- [`gate reap`](#gate-reap)
- [`gate extract`](#gate-extract)
- [`gate rerun`](#gate-rerun)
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

## `gate extract`

Reads a gate command's log with the runner module and prints what the `verification` agent's
`extract.sh` printed for it, byte for byte. It runs no command.

```bash
tomlctl gate extract --log <path> [--runner <id>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--log` | path | The command's log. A relative path is taken from the current directory. A missing log is created empty, as `extract.sh` did. | required |
| `--runner` | runner id | The runner whose format the log is in, one of `nextest`, `libtest`, `vitest`, `jest`, `bun`, `pytest`, `vstest` or `mtp`: only that runner family's lines are read. An id no family owns reads as none given. | every format, plus the Playwright and Go lines |

It prints these lines, then the log's last 20 lines as they are, with no newline added after a last
line that has none:

```text
SUMMARY: <the summary pieces joined with "; ", or none>
PASSED_ANY: <yes or no>
FAILED_COUNT: <n>
FAILED_IDS: <the first 20 failed ids, each followed by one space>
FLAKY_MARKERS: <the count of lines that mark a flaky run or a rerun>
--- tail ---
```

`PASSED_ANY` is `yes` when the summary counts at least one passed test. It writes the failed ids to
`<log>.ids` and the passed ids to `<log>.passed`, one per line, unique and sorted in byte order, the
order `LC_ALL=C sort -u` gives. A file with no ids is written empty. Exit 0.

## `gate rerun`

Fills a rerun template with a run's failed ids and prints the command. It runs no command.

```bash
tomlctl gate rerun --form <template> --ids-file <path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--form` | text | The rerun template: the command with any of the placeholders below. It is not `--template`, which is the global output option. | required |
| `--ids-file` | path | A file of ids, one per line, such as the `<log>.ids` that `gate extract` writes. A relative path is taken from the current directory; blank lines are skipped and a trailing carriage return dropped. | required |

| Placeholder | Filled with |
|---|---|
| `{ids}` | Each id in single quotes, space-separated. |
| `{ids_regex}` | One single-quoted alternation of the ids, each with its ` > ` separators turned to single spaces and every regex metacharacter backslash-escaped. |
| `{ids_each:<flag>}` | `<flag> '<id>'` for each id, space-separated. |
| `{ids_methods}` | Each id's method, less a .NET theory's argument list, single-quoted, space-separated, each named once. |
| `{ids_filter:<property>}` | One single-quoted VSTest filter, `<property>=<method>` per method joined with `\|`, its operator characters escaped and a comma written `%2C`. |

Any other `{…}` is kept as written. It prints the filled command on one line and exits 0. It exits 1
with a message on stderr, printing nothing, when the file holds no id or an id holds a `'`, which the
single quotes cannot carry: the command is then rerun whole, never narrowly.

## `gate base add`

Builds the base tree a base rerun runs in: a detached worktree of a revision, with the main tree's
dependency directories linked in rather than installed, the files the gate list names copied in,
and the ignored files of folders the checkout already holds overlaid.

```bash
tomlctl gate base add [--at <dir>] [--rev <rev>] [--link <path>]... [--copy <path>]... [--overlay <path>]... [--fresh] [--dry-run]
tomlctl gate base add [--name <name>] [--rev <rev>] [--link <path>]... [--copy <path>]... [--overlay <path>]... [--fresh]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--at` | path | Where the tree goes. A relative path is taken from the repo root. It must not exist, or be an empty directory. | the default root |
| `--name` | name | The tree's name under the default root: one path segment of letters, digits, `-`, `_` and `.`. Refused with `--at`. | `base` |
| `--rev` | revision | The commit to check out. | `HEAD` |
| `--link` | repo-relative path, repeatable | A directory of the main tree, such as `node_modules`, that the revision does not hold, linked at the same path inside the tree: a directory junction on Windows, a symlink elsewhere. | none |
| `--copy` | repo-relative path, repeatable | A file of the main tree, such as `.env`, copied to the same path inside the tree. | none |
| `--overlay` | repo-relative path, repeatable | A directory the revision holds, such as `samples`, whose files git ignores in the main tree are brought in: each wholly ignored directory linked like a `--link`, each other ignored file copied. A file that is untracked and not ignored is never taken. | none |
| `--fresh` | flag | Remove a tree already at the path, as `gate base remove` would, and create it again. | off |
| `--dry-run` | flag | Run only the pre-flight below and print what would be made; nothing is created. | off |

**Where the tree goes.** With no `--at`, the tree is `<cache>/tomlctl/base/<h>/<name>`, where
`<cache>` is `$XDG_CACHE_HOME`, else `$HOME/.cache`, and `%LOCALAPPDATA%` on Windows (a relative value
is ignored), and `<h>` is the first 16 hex digits of the sha256 of the main root's canonical path,
so each repository has its own. It sits outside the repository, so node and cargo walking up from
the tree never find the main tree's `node_modules` or workspace. A tree already at that path is
reused: its links are removed, its tracked changes discarded (`git reset --hard`), its untracked
files that git does not ignore removed (`git clean -f -d`), it is moved to the revision detached,
and its links, copies and overlays are made again. What git ignores stays, build output above all,
so a build there is incremental. A directory at that path that is no worktree of this repository is
refused, naming `--fresh`. One run uses a repository's default tree at a time. With `--at`, nothing
is reused and an occupied path is refused, naming `gate base remove`.

**Pre-flight.** Before `git worktree add`, every declaration is checked against the main tree and
against the revision with one `git cat-file --batch-check`, so a refusal leaves nothing behind. A
`--link` whose path the revision holds is refused, naming `--overlay`; an `--overlay` whose path
the revision lacks is refused, naming `--link`, and one naming a file there is refused. An overlay
lists its files with `git ls-files -z --others --ignored --exclude-standard --directory` in the
main tree; a listed directory that `git check-ignore` does not itself ignore is dropped, since its
ignored contents are listed one by one, and a listed path the revision holds is refused. A
`--link` naming a file and a `--copy` naming a directory are refused too, and a path that is
absolute or holds `..` is refused before anything else. A `--link`, `--copy` or `--overlay` path
the main tree lacks is reported under `missing`, not an error. A failure once a new tree exists
removes it; a failure in a reused tree leaves it, and `--fresh` recreates it.

The checkout runs `git -c core.autocrlf=false -c core.longpaths=true worktree add --detach`, so
files keep the line endings they are committed with whatever the system config says, and a tracked
path past 260 characters checks out on Windows; a reuse runs its git steps with the same two
settings. No file symbolic link is made: directories are linked, files are copied. Nothing is
installed: a base test run uses the main tree's dependencies, so a milestone that changed them can
pass or fail differently there than after a clean install.

```json
{"at":"C:/work/base","rev":"3f1c…","reused":false,"linked":["node_modules"],"overlaid":["samples/a/build/","samples/a/run.log"],"copied":[".env"],"missing":[]}
```

| Key | Meaning |
|---|---|
| `at` | The tree's absolute path, with forward slashes; the path `gate base remove --at` takes. |
| `rev` | The full sha checked out. |
| `reused` | `true` when an existing default tree was moved to the revision, `false` when the tree was created. |
| `linked` | Each `--link` made, as given. |
| `overlaid` | Each path an `--overlay` brought in, repo-relative: a linked directory ends in `/`, a copied file does not. |
| `copied` | Each `--copy` made, as given. |
| `missing` | Each `--link`, `--copy` or `--overlay` path the main tree lacks. |

`--dry-run` prints `linked`, `overlaid`, `copied` and `missing` as above, as they would be, and
`refused`, one `{arg, path, reason}` row per refusal, `arg` being `link`, `copy` or `overlay`. It
exits 0 when `refused` is empty and 1 otherwise, so it can stand as a gate probe.

```json
{"linked":[],"overlaid":[],"copied":[],"missing":[],"refused":[{"arg":"link","path":"samples","reason":"`--link samples` is already a path of the checkout at 3f1c…; bring its ignored files in with `--overlay samples`"}]}
```

## `gate base remove`

Takes a base tree away and never touches what its links point at.

```bash
tomlctl gate base remove [--at <dir>]
tomlctl gate base remove [--name <name>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--at` | path | The tree to remove. A relative path is taken from the repo root. | the default root |
| `--name` | name | The tree's name under the default root, resolved as `gate base add` resolves it, so a default tree can be removed without its path having been kept. Refused with `--at`. | `base` |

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
