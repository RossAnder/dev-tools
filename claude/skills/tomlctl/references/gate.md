# tomlctl — gate reference

The `gate` group: the machinery a gate run stands on, shared by the orchestrator and the
`verification` agent. It takes no `--slug` and reads or writes no flow store. Each leaf prints one JSON object, which the global output options
shape like any other, save `gate extract` and `gate rerun`, which print text lines and refuse the
shaping options. Which step of a run calls which leaf is owned by the
[`implement-engine`](../../implement-engine/SKILL.md) skill.

## Contents

- [What tomlctl executes](#what-tomlctl-executes)
- [`gate run`](#gate-run)
- [`gate run-list`](#gate-run-list)
- [`gate reap`](#gate-reap)
- [`gate extract`](#gate-extract)
- [`gate rerun`](#gate-rerun)
- [`gate base add`](#gate-base-add)
- [`gate base remove`](#gate-base-remove)

## What tomlctl executes

tomlctl executes a stored command only as a script file in the run directory a gate call is given:
`gate run-list` and `plan task-check` run the `<id>.sh` and `<id>.fix.sh` scripts that
`plan emit gate-list --run-dir` or `plan task-check` wrote there, and the `<id>.rerun.sh` the runner
writes itself. Those scripts are written from the approved plan's stored checks and from the
`files`, `fix`, `rerun` and `extra_args` forms of the project's `.claude/gates.toml`, which a
milestone that changes it reads as last committed. `gate run` runs only the command its caller writes
after `--`, on the caller's own command line. The approved plan is the boundary of what runs, so the
`Bash(tomlctl *)` allow rule covers running a gate's scripts. No verb executes a string from anywhere
else, and [`plan probes`](plan-probes.md) executes nothing: its caller runs the script it prints.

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
session id on a second line. On Linux a third line follows once the command has started: the session
leader's start time, field 22 of `/proc/<sid>/stat`, in clock ticks since boot, which tells the
session apart from a later one whose leader reused its pid. Windows, whose job name is the run's own,
and a POSIX system with no `/proc`, write no third line. A `<id>.exit` or `<id>.reaped` left by an earlier run of the same id is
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

## `gate run-list`

Runs a whole gate in one call: every command of a run directory, in tier order, through the launcher
`gate run` uses, with no agent stepping through the list.

```bash
tomlctl gate run-list --run-dir <dir> [--shell <path>] [--cwd <dir>] [--lock-wait-s <seconds>] [--budget-s <seconds>] [--resume <dir>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--run-dir` | path | The directory holding `list.toml` and one `<id>.sh` per command, as `plan emit gate-list --run-dir` writes it. A relative path is taken from the repo root. | required |
| `--shell` | path | The shell every script runs under. | `bash` from `PATH`; on Windows a `bash.exe` under `System32` or `WindowsApps`, the WSL launcher, is passed over, and Git for Windows' default install is the fallback |
| `--cwd` | path | The working directory every script runs in, such as the base tree of a base rerun. A relative path is taken from the repo root. | the caller's |
| `--lock-wait-s` | integer | Seconds a command may wait for the build lock; past it the command is `not_run` with reason `lock`. | no bound |
| `--budget-s` | integer | Seconds from the call's start past which no command runs: one not yet started is `not_run` with reason `budget`, and one still running is ended, reaped and recorded the same way. | no bound |
| `--resume` | path | A stopped or timed-out run's directory, whose passes on the same tree are credited rather than run (**Resume** below). A relative path is taken from the repo root. It must hold `list.toml` and a readable `result.json`, and must not be `--run-dir`. | none |

It executes only `<dir>/<id>.sh`, `<dir>/<id>.fix.sh` and the `<dir>/<id>.rerun.sh` it writes itself,
and reads no flow store. The top-level keys of `list.toml`, each optional:

| Top-level key | Holds | Acted on by `gate run-list` |
|---|---|---|
| `milestone`, `round`, `scope` | The header `plan emit gate-list --run-dir` writes, naming the milestone gate run the list belongs to: `scope` is `full` or `narrow`, and `round` is the round the run gates, `n + 1` for `--narrow <n>` and `--after-round <n>`, and with neither the latest round `plan.toml` records for the milestone, `0` before any. All three or none. [`plan progress`](plan-progress.md) reads it. | No; a partial header or a wrong type is refused. |
| `keep_going` | Always written `true`. | No; never read. |
| `transient` | An array of transient regexes for every command, as [Transients and retries](gates-config.md#transients-and-retries) applies them. | Yes |
| `transient_defaults` | A boolean, written only when `false`, as [Transients and retries](gates-config.md#transients-and-retries) applies it. | Yes |
| `command` | One `[[command]]` table per command. | Yes |

Each `[[command]]` holds:

| Key | Meaning | Default |
|---|---|---|
| `id` | The command's id, 1 to 64 letters, digits, `-` or `_`, unique in the list. It names the command's files. | required |
| `command` | The command as the gate list stores it, which is what its block names. The script is what runs. | required |
| `source` | Where the command came from, such as `gate` or `task:<id>:<check>`. | `""` |
| `runner` | The runner id its log and report are read as, such as `nextest`. | every format |
| `tier` | `task`, `cheap`, `suite`, `setup` or `cleanup`. A `setup` entry that does not pass leaves every later command `not_run`, and like a `cleanup` entry it writes no block. | `suite` |
| `timeout_s` | Seconds before the command is ended. | `900` |
| `rerun` | The narrow rerun template, with the placeholders `gate rerun` fills. | none |
| `rerun_max_s` | The longest the narrow rerun may take, in seconds: the budget its failed cases' report time is held to and the cap on its timeout. A positive integer. | `300` |
| `transient` | Further transient regexes for this command alone, as [Transients and retries](gates-config.md#transients-and-retries) applies them. | `[]` |
| `retry` | `0` or `1`, the retry of [Transients and retries](gates-config.md#transients-and-retries). | `0` |
| `runners` | The test runners of a wrapper command, each a `{runner, report, format}` table, as [Wrapper gates](gates-config.md#wrapper-gates) reads them. | none |
| `locks` | Lock files a timed-out command's tools may leave, each removed when its holder is dead, as `gate reap --lock` does. | `[]` |
| `build_lock` | Take the repository's build lock for the command's whole run. | `false` |
| `fix` | The command's fix form; its presence lets `<id>.fix.sh` run. | none |
| `skip` | A base list's placeholder: nothing runs. | `false` |
| `continue_on_fail` | Its failure or timeout stops no later tier; it is still recorded as it ended. `plan emit gate-list --run-dir` sets it on a command an earlier gate run of the milestone recorded as a base failure. A `setup` entry ignores it. | `false` |
| `expected_s` | Whole seconds the command is expected to take, shown in `progress.json`. | none |
| `[command.report]` | `path`, relative to `<dir>` unless absolute, and `format` (`junit`, `trx`, `vitest-json` or `console`): the report the script writes, whose ids replace the log's. | none |

**Order.** Commands run in list order. Inside a tier every command runs. Once a command fails or
times out, every later command of another tier is `not_run` with reason `tier`, and
`stopped_after_tier` names the tier, unless the entry carries `continue_on_fail`. Entries of tier `cleanup` run last whatever happened before
them, and their outcome changes no other command's. An entry with `skip = true` runs nothing and is
`not_run` with reason `skip`.

**One command.** With `build_lock`, the command first takes an exclusive lock on
`.implement-runs/build.lock` under the repo root, held until its last retry ends; its timeout
starts once the lock is held, and two runners of one repository never run such commands at once.
The script runs as `<shell> <dir>/<id>.sh`, stdin empty, stdout and stderr to `<dir>/<id>.log`,
leaving the `<id>.pid` and `<id>.exit` files `gate run` leaves. Its outcome is `timeout` when it ran
past `timeout_s` or exited 124, `flaky` when it exited 0 with a flaky marker in its log, `pass` when
it exited 0, and `fail` otherwise, a script that is missing or could not start included. A failure
then goes, each step at most once:

1. **Retry.** When the failure is transient, or the entry sets `retry = 1`, by the rules of
   [Transients and retries](gates-config.md#transients-and-retries), the first log moves to
   `<id>.first.log` and the script runs again; its result stands, a pass by `retry` as `flaky`.
2. **Narrow rerun.** When the entry has a `rerun` and the run failed 1 to 10 ids, none holding a
   `'`, the filled command is written to `<id>.rerun.sh` and run with its log in `<id>.rerun.log`.
   An exit 0 with a passed test counted makes the outcome `flaky`. When the entry has a non-console
   report whose failed cases give durations summing past `rerun_max_s`, the rerun is skipped and
   recorded with `skipped = "long"` and that sum, rounded up, as `estimate_s`; otherwise it runs
   with a timeout of the lesser of `timeout_s` and `rerun_max_s`. Each distinct filled text runs
   at most once per run directory: a later entry whose filled command is identical to one an
   earlier entry ran writes no `<id>.rerun.sh`, gets a copy of that rerun's log as its own
   `<id>.rerun.log`, and is judged on that rerun's exit and ids, its `rerun` row reading as the
   earlier one's while its `total_s` adds nothing for it.
3. **Fix.** When the entry has a `fix` and it still fails, `<id>.fix.sh` runs with its log in
   `<id>.fix.log`, the failed log moves to `<id>.unfixed.log` and the script runs again. A pass makes
   the outcome `fixed`, with `paths` naming the files the fix changed, as git's modified and
   untracked files show them before and after it.

A timed-out command is ended with everything it started, and each of its `locks` whose holder is
dead is removed, before the next command starts.

**Files.** Per command, beside the log, `<id>.log.ids` and `<id>.log.passed` hold the failed and
passed ids after the last attempt, one per line, sorted: an id that failed and then passed on the
narrow rerun is in `.passed` only. They come from the runner module's reading of the log, or for an
entry with a non-console report, from that report mapped by the entry's runner. For the run,
`blocks.txt` holds the entries `plan run gate --blocks` reads: a pass line for `pass` and `fixed`, a
block for `flaky`, `fail` and `timeout`, a `skip: <command>` line in a skipped entry's place, and one
last `not_run:` line naming every other command not run; a cleanup entry writes nothing. So a base
list's blocks answer the round's failing commands one for one. `result.json` holds every command
with its real outcome, `reason`, `exit`, `duration_s` (its last full run), `total_s` (every launch
of it: the run, a retry, the rerun, a fix and the run after it), `summary`, every `failed_id`,
`paths`, `tail`, `retried`, `retried_by` (`transient` for a transient pattern's retry, `retry` for the `retry` key's, `null` when not retried), `rerun`, `log`, `tree` and `credited_from` (`null` unless **Resume**
credited it), and at its top a `state`: `running`, `done`, or
`stopped` when a stop ended the run. `tree` is the sha256 of `HEAD` and of every modified or
untracked file's content as git lists them where the scripts run, taken once the command's outcome
is final, after any fix; the run directory and every root of the flow-store exclude block
(`flow tracking`) are left out whatever the tracking mode, so a store write between two runs keeps
it while a code change does not. It is `null` for a command not run and where git cannot say.
`rerun`, `null` when none was due, holds `command`, `exit` (`null` when skipped), `summary`,
`duration_s`, `estimate_s` when the report gave the failed cases a duration, and `skipped` only
for a skipped rerun.

**Written as it goes.** Before the first command, `result.json` and `blocks.txt` are written with
every command `not_run`, reason `stopped` (`skip` for a placeholder), and `state` `running`; each
is replaced whole, by an atomic rename, as each command ends. A runner killed at any point leaves
files recording each command that ended and the rest `not_run` `stopped`, with `state` still
`running`; on Windows, where a killed runner runs no handler, they are the only record.

**Resume.** With `--resume <prior>`, a command is credited, not run, when the prior `result.json`
holds a row with the same `command`, whose prior `list.toml` entry has the same `runner` and `fix`,
whose outcome is `pass`, `fixed` or `flaky`, and whose `tree` equals the tree the scripts now run
on, taken once before the first command. Both run directories are left out of that digest and of
every digest the resumed run takes. A tree that changed, or one git cannot say, credits nothing; a
`skip` or `cleanup` entry is never credited, and each prior row credits at most one command. A
credited command copies the prior `<id>.log`, `<id>.log.ids` and `<id>.log.passed` under its own
id, keeps the prior row's outcome, `duration_s`, `summary`, ids and `tree`, adds `credited_from`,
the prior directory with `/`, and spends none of the budget. It counts as a pass in its tier. Every
other command runs as above. The stopped run itself is left as it was.

**Progress.** `<dir>/progress.json` is replaced on every transition (a command's start, a phase
change, its end) and every 5 seconds while a command runs or waits for the build lock. It is a
best-effort feed: a failed write never fails the run.

| Key | Meaning |
|---|---|
| `schema` | `1`. |
| `kind` | `gate-run-list`. |
| `state` | `running`, `done` or `stopped`, as in `result.json`. |
| `pid` | The runner's process id. The run is live while that process is and `updated_at` is under 15 seconds old. |
| `updated_at`, `started_at` | RFC 3339 UTC: this write, and the run's start. |
| `run_dir` | The run directory, with `/`. |
| `elapsed_s` | Seconds since `started_at`. |
| `budget_s` | `--budget-s`, or `null`. |
| `total`, `finished` | The number of commands, and of those that have ended. |
| `counts` | One count per outcome, plus `pending` for the commands not yet ended, the running one included. |
| `current` | The running command, or `null`: `id`, `command`, `tier`, `phase` (`lock`, `run`, `retry`, `rerun` or `fix`), `started_at`, `elapsed_s`, `timeout_s`, `expected_s`, `overrun` (`elapsed_s` past 1.5 × `expected_s`) and `log`, the log the phase writes. |
| `commands` | One per command, in list order: `id`, `tier`, `state` (`pending`, `running` or its outcome), `duration_s` once ended, `expected_s` and `credited_from`, the prior run directory a resumed run credited it from, or `null`. |

It prints one object. `commands` holds each command whose outcome is not `pass`, with at most 10
`failed_ids` and a `tail` of at most 20 lines for a `fail` or `timeout`, and `credited_from` when a
resume credited it; no passing command's log is printed. Outcomes are `pass`, `fixed`, `flaky`, `fail`, `timeout` and `not_run`, and `fixed` and
`flaky` count as passes.

```json
{"counts":{"pass":4,"fixed":0,"flaky":1,"fail":1,"timeout":0,"not_run":2},"stopped_after_tier":"cheap","commands":[{"id":"c2","source":"gate","outcome":"fail","summary":"","failed_ids":[],"paths":["src/a.rs"],"tail":"Diff in src/a.rs:3:\n"}]}
```

| Key | Meaning |
|---|---|
| `counts` | The number of commands with each outcome. |
| `stopped_after_tier` | The tier whose failure left a later tier not run, or `null`. |
| `commands` | Each command not passed outright: `id`, `source`, `outcome`, `reason` for a `not_run` (`tier`, `lock`, `budget`, `skip` or `stopped`), `summary`, `failed_ids`, `paths` and `tail`. |

Exit 0 when every command other than a cleanup entry passed, counting `fixed`, `flaky` and a `skip`
placeholder, and 1 otherwise, after the report. A `list.toml` that does not parse, a key of the wrong
type, an id named twice and a transient pattern that does not compile are refused before anything
runs. On POSIX, a `SIGTERM`, `SIGINT` or `SIGHUP` ends the running command, records the rest
`not_run` with reason `stopped` and writes the files with `state` `stopped`; a killed runner leaves
its command to `gate reap`. On Windows, closing the runner ends its command through the job.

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
writing. On POSIX a pid file with a third line names its session only while the live leader's start
time matches it: a leader that started at another time holds a reused pid, and that session is left
running and the pid file unmarked. A leader whose start time cannot be read is still the gate's on
Linux, where a pid that is a live session's id is never handed out again; with no `/proc` it is
skipped. A pid file with no third line, from a `gate run` that predates it or that could not read
the start, is reaped as before. A job or session that no longer exists is not an error. Once one is ended, or found gone,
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
