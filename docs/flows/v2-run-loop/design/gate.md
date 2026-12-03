# Gate plumbing

## Module layout

The gate code moves out of `tomlctl/src/plan/emit.rs` into `tomlctl/src/plan/gate/`, declared from `tomlctl/src/plan/mod.rs`:

- `gate/mod.rs`: the module declarations and nothing else.
- `gate/list.rs`: `gate_sets`, `whitespace_round`, `split_carried` and `owed_commands`, moved from `emit.rs`, plus the narrow list below. `emit.rs` keeps the `gate-list` leaf and calls into `gate::list`.
- `gate/record.rs`: today's `run_gate.rs`, moved whole, its `#[cfg(test)]` module with it.
- `gate/blocks.rs`: today's `gate_blocks.rs`, moved whole.

The move changes no behaviour and no output. Later tasks add to these files.

## Milestone gate metadata

Four optional fields on a `[[milestones]]` row in `tasks.toml`, each written only when it holds something, read as empty when absent, and set by `plan milestone add` and `update` beside `--gate-probe`:

| Flag | Stored as | Meaning |
|---|---|---|
| `--gate-rerun '<gate> :: <template>'` | `gate_reruns = [{ gate, rerun }]` | the command that reruns only the named failed tests of `<gate>`; `{ids}` in the template is replaced by the failed ids, each single-quoted and space-separated |
| `--gate-lock '<gate> :: <path>'` | `gate_locks = [{ gate, lock }]` | a repo-relative lock file the project's `<gate>` takes, which `tomlctl gate reap` may remove |
| `--base-link <path>` (repeatable) | `base_links = ["<path>"]` | a repo-relative directory the base tree links from the main tree instead of installing, such as `node_modules` or `packages/core/node_modules` |
| `--base-copy <path>` (repeatable) | `base_copies = ["<path>"]` | a repo-relative untracked or ignored file the base tree copies from the main tree, such as `.env` |

A rerun template takes three placeholders, the same the `verification` agent fills: `{ids}`, the ids single-quoted and space-separated; `{ids_regex}`, each id with its ` > ` separators turned to single spaces and every regex metacharacter backslash-escaped, the ids joined with `|` and single-quoted as one argument, as `ids_regex.sh` in verification.md fills it; and `{ids_each:<flag>}`, each id single-quoted after its own `<flag>`, as in `dotnet test {ids_each:--filter-method}`, which `--filter-method 'A' --filter-method 'B'` fills.

Schema version: a `tasks.toml` whose milestones hold any of the four fields is stamped one version above today's highest, by a `holds_v6_keys` predicate beside `holds_v5_keys`, so an older binary refuses the store instead of reading it without them. The same rule stamps a `plan.toml` holding a `scope = "narrow"` gate run or a request `writes` item one version above its highest, through `write_version`. Both stamps are written only when such a key is present.

`<gate>` must equal one of the milestone's `gates` exactly, as `--gate-probe` requires; `plan check` refuses a dangling one with the class `plan/gate-meta-unknown`. `plan emit gate-list` copies `rerun` and `lock` onto each command entry whose `command` they name, and prints `base: {links, copies}` when either is non-empty.

## Narrow rounds

A fix round gates a narrow list; the full list runs once, after the last narrow round passes.

**Numbering.** The first gate run is round 0, full. When round `<n>` fails, the fix rows minted from it carry the reason `gate <milestone> round <n+1>: `, and once they are `done` the orchestrator builds `plan emit gate-list --narrow <n>` and records the run as `plan run gate --round <n+1> --narrow`. When that narrow run fails, the next fix rows carry `round <n+2>`, the list is `--narrow <n+1>`, and so on; the round cap counts these fix rounds as today. When a narrow run passes, the final full gate is built with `plan emit gate-list --after-round <n>` (the whitespace carry applies, read from the round before, as `owed_commands` reads it for a round `<n+1>` record) and recorded in the same round, `plan run gate --round <n+1>` without `--narrow`, as that round's next `seq`. A failed final full run opens round `<n+2>` like any failed round.

- `plan emit gate-list --narrow <n>` prints the list for the round after fix round `<n>`'s failure: for each command whose latest run of round `<n>` failed or timed out, its stored `rerun` template with that run's failed ids filled in, or the command itself when it has no template, no failed ids, or an id holding `'`; then the accept checks the gate owns of the round's fix rows. A round's fix rows are the milestone's rows whose add entry in the task store's `[[changes]]` (field `"*"`, `old` empty) has a `reason` opening `gate <milestone> round <n+1>: ` (the rows minted from round `<n>`'s failure), plus rows whose add entry's `reason` opens `base <milestone>: ` with an `at` later than round `<n>`'s latest run. Each entry carries `source` as the full list does, plus `narrows: "<the full command>"`. Its output carries `scope: "narrow"`. `--narrow` and `--after-round` are mutually exclusive.
- `plan run gate --narrow` records a run with `scope = "narrow"` and checks the record against exactly the narrow list for that round, refusing a missing or extra command the way a full record is checked today.
- A `GateRound` gains `scope`, `full` or `narrow`; an absent `scope` reads as `full`, so every existing row stays valid, and `full` is never written.
- Anything that asks "did the milestone's gate pass" reads only `scope = full` runs: a passing narrow run never makes the gate pass.
- `plan run gate --accept` of kind `accept` is refused while the round's latest run is narrow, naming `--after-round`: past the last round the full list runs first, in that round, and the user accepts that full run's failures. `extra-round` and `base` acceptances are unchanged.
- The whitespace carry stays and applies only to full runs. `owed_commands` reads the carry for every round after the first, round 1 included: rounds count from 0, so the gate after fix round 1 is round 1 and its carry comes from round 0.

## The gate family

A new top-level `tomlctl gate` group, slug-free, so the `verification` agent can call it for v1 carriers as well. It lives in `tomlctl/src/gate/` (`mod.rs`, `reap.rs`, `base.rs`), registered as `mod gate;` in `tomlctl/src/lib.rs`, a `Cmd::Gate { op: GateOp }` variant in `tomlctl/src/cli/types/cmd.rs` and its arm in `tomlctl/src/cli/dispatch.rs`. Each leaf prints one JSON object.

### `gate run`

`tomlctl gate run --run-dir <D> --id <cN> --timeout-s <n> -- <command> [<arg>...]`

The launcher every gate command runs under, so a stop can end everything the command started. On Windows it creates a Job Object named `tomlctl-gate-<sha256 of the canonical <D>, first 16 hex>-<cN>` with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, starts the command suspended, assigns it to the job, and resumes it; every process the command starts, MSYS forks and native grandchildren alike, joins the job whatever its parent chain, so no tree walk is needed (the `windows-sys` features `Win32_System_JobObjects` and `Win32_System_Threading`). On POSIX it starts the command in a new session (`setsid`) and records the session id. It writes `<D>/<cN>.pid` (its own pid, then the job name or session id on a second line) before the command starts, waits, and writes `<D>/<cN>.exit` as one line `EXIT=<code> DUR=<seconds>`, the form the `verification` agent's poll and `entry.sh` already read, so the agent writes neither `<cN>.pid` nor `<cN>.exit` itself. When `--timeout-s` elapses it ends the job or session and writes `EXIT=124`. Its own exit code is the command's, 124 on timeout. If `gate run` itself is killed, closing the job ends the command's processes on Windows.

### `gate reap`

`tomlctl gate reap --run-dir <D> [--lock <path>]... [--grace-ms <n>]`

For each `<D>/c<N>.pid` without a matching `<D>/c<N>.exit` or `<D>/c<N>.reaped`, it ends what `gate run` started. On Windows it opens the named job and terminates it, which ends every process in it at once; there is no graceful step on Windows, because a console process ignores the window message a non-forced `taskkill` sends. On POSIX it sends `SIGTERM` to every process of the recorded session, waits up to `--grace-ms` (default 5000), then `SIGKILL`. A job or session that no longer exists is not an error. After ending one it writes `<D>/c<N>.reaped`, so a later reap never reads that pid file again. It then removes each `--lock` path whose holder is dead: the file's first integer, read as a pid, names no running process. A lock with a live holder, or holding no integer, is left and reported.

Output: `{"reaped": [{"id", "job", "forced"}], "survivors": [<pid>], "locks": [{"path", "removed", "reason"}]}`. Exit 0 when no survivor remains, 1 otherwise.

### `gate base`

`tomlctl gate base add --at <dir> [--rev <rev>] [--link <path>]... [--copy <path>]...`

Creates a detached worktree of `<rev>` (default `HEAD`) at `<dir>` with `git -c core.autocrlf=false -c core.longpaths=true worktree add --detach`, then, for each `--link`, creates a directory junction on Windows (`mklink /J`) or a symlink on POSIX at the same relative path inside the tree, pointing at the main tree's directory, and for each `--copy`, copies the main tree's file. It never walks ignored paths of the main tree. A `--link` or `--copy` path the main tree lacks is reported under `missing`, not an error. Output: `{"at", "rev", "linked": [...], "copied": [...], "missing": [...]}`.

`tomlctl gate base remove --at <dir>`

Walks `<dir>` without following links and removes every symlink or junction it finds as a link, never by recursing into its target (so a link `add` did not make goes too), then runs `git -c core.longpaths=true worktree remove --force <dir>` and `git worktree prune`, then deletes `<dir>` if anything is left. Removing a tree that does not exist succeeds. Output: `{"at", "removed": true|false}`.

## How the harness uses it

- The `verification` agent launches every command, foreground ones included, through `tomlctl gate run`, which enforces the command's `timeout:` and writes the pid and exit files, and calls `tomlctl gate reap --run-dir <D>` (with each `lock:` the command's entry carries) after any `timeout`.
- The orchestrator calls `tomlctl gate reap` on a stopped gate dispatch's run directory instead of the hand recipe.
- A base rerun is `gate base add` with the milestone's `base_links` and `base_copies`, the narrow list run inside the tree, then `gate base remove`, whose call is never skipped.
- A failure that passed on the `verification` agent's narrow rerun is `flaky` and gets no base rerun.
- Gate run directories live under `.implement-v2-runs/<slug>/`, git-ignored, and are kept until the flow completes.
