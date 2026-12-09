# tomlctl — plan progress reference

`tomlctl plan progress` and `tomlctl plan drain`: the progress feed of a running v2 milestone and the
drain request its workers read. The gate run's own feed, which shares the envelope, is in
[gate.md](gate.md#gate-run-list); the other `plan` verbs are [plan.md](plan.md).

## Contents

- [The feed](#the-feed)
- [`plan progress`](#plan-progress)
- [`plan drain`](#plan-drain)

## The feed

The file is `.implement-v2-runs/<slug>/progress.json`, one JSON object, rewritten whole. tomlctl
rewrites it after every task-store write that moves a row's `status` in a v2 flow, after every
`plan run start`, `finish` or `abandon` of an `implement:` step, and after every `plan drain
--request` or `--clear`. A rewrite that fails prints a `warning:` line on stderr and never fails the
write that triggered it.

| Key | Meaning |
|---|---|
| `schema` | Always `1`. |
| `kind` | Always `milestone`; a gate run's feed reads `gate-run-list`. |
| `state` | `draining` while a drain request exists and an `implement:<milestone>` run is open, `running` while one is open without it, `done` when none is open and every row of the milestone is `done`, `stopped` otherwise. |
| `pid` | Always `null`: no process owns the feed. |
| `updated_at` | RFC 3339 UTC, whole seconds. |
| `started_at` | The open `implement:` run's start, or the latest such run's when none is open; `null` with none. |
| `slug` | The flow. |
| `milestone` | The milestone of the open `implement:` run, or of the latest one; `null` with none. A skipped or abandoned run is never taken. |
| `run_id` | The open run's `run_id`, or `null`. |
| `drain` | `{requested, at, by}` while `drain.json` exists, else `null`. |
| `counts` | `{pending, in_progress, done, failed, deferred, parked}` over the milestone's rows. |
| `tasks` | One entry per row of the milestone in store order: `{id, title, status, agent, executor}`, `executor` `null` when the spec names none. |
| `gate` | `{round, scope, run_dir}` from the newest `gate-<milestone>-<n>-<k>` directory, ordered by `n` then `k`, whose `list.toml` carries this milestone's header, else `null`. A `-base-` directory never matches, and a task check's directory under `checks/` is never read. |

The header is the `milestone`, `round` and `scope` keys `plan emit gate-list --run-dir` writes at the
top of `list.toml`: `scope` is `full` or `narrow`, and `round` is the round the run gates, `n + 1`
for `--narrow <n>` and `--after-round <n>`, and with neither the latest round `plan.toml` records for
the milestone, `0` before any.

A consumer polls the file. A milestone is live while `state` is `running` or `draining`.

## `plan progress`

```bash
tomlctl plan progress --slug <slug>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` | slug | The flow whose feed is computed. | required |

Computes the feed fresh from `plan.toml`, `tasks.toml` and the run directory, rewrites
`progress.json` with it, and prints the same object. The read bundle applies. A flow with no
`plan.toml` or no task store is `kind=not_found`.

## `plan drain`

```bash
tomlctl plan drain --slug <slug> --request --by <who>
tomlctl plan drain --slug <slug> --clear
tomlctl plan drain --slug <slug>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` | slug | The flow. | required |
| `--request` | — | Write `.implement-v2-runs/<slug>/drain.json` as `{requested_at, by}`, replacing any earlier request. | off |
| `--clear` | — | Remove `drain.json`; no request is not an error. Conflicts with `--request`. | off |
| `--by` | text | Who asked for the drain. Taken only with `--request`, a `kind=validation` refusal otherwise. | `orchestrator` |

With neither `--request` nor `--clear` it writes nothing. Every form prints
`{requested, requested_at, by}`, the last two `null` when no request is present. A request or clear
rewrites the feed.

A worker reads `drain.json` as its last act and returns `drain: true` when it is present; the
milestone Workflow then starts nothing new, and the tasks already running finish.
