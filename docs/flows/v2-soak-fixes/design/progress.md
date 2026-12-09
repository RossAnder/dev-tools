# Progress feed

Both feeds are JSON files written atomically: the writer writes a temporary file, then renames it over the target using the retrying persist helper in `io.rs`. A consumer always reads a whole file.

## Envelope

Both files share this envelope:

| Key | Meaning |
|---|---|
| `schema` | Always `1`. |
| `kind` | `gate-run-list` or `milestone`. |
| `state` | `running`, `done`, `stopped` or `draining`. |
| `pid` | The writer's process id, or `null` for the milestone feed. |
| `updated_at` | RFC 3339 UTC. |
| `started_at` | RFC 3339 UTC. |

**Liveness:**
- A gate run is live while `pid` is alive and `updated_at` is less than 15 s old.
- A milestone is live while `state` is `running` or `draining`.

## Gate run

The file is `<run dir>/progress.json`. The runner writes it on every transition (command start, phase change, command end) and on a heartbeat every 5 s from the launch poll closure and from the build-lock wait loop, where `current.phase` reads `lock`.

It also carries these keys:

| Key | Meaning |
|---|---|
| `run_dir` | The run directory. |
| `elapsed_s` | Seconds since `started_at`. |
| `budget_s` | The run's time budget. |
| `total` | Number of commands in the list. |
| `finished` | Number of commands that have ended. |
| `counts` | `{pass, fixed, flaky, fail, timeout, not_run, pending}`. |
| `current` | The running command, or `null`. See below. |
| `commands` | One entry per command: `{id, tier, state, duration_s, expected_s, credited_from}`; `state` is `pending`, `running`, or the command's final outcome (`pass`, `fixed`, `flaky`, `fail`, `timeout`, `not_run`). |

`current` holds:

| Key | Meaning |
|---|---|
| `id`, `command`, `tier` | The command and its tier. |
| `phase` | `lock`, `run`, `retry`, `rerun` or `fix`. |
| `started_at`, `elapsed_s` | When it started and how long it has run. |
| `timeout_s` | Its timeout. |
| `expected_s` | Its expected duration. |
| `overrun` | Whether it has overrun. |
| `log` | Its log path. |

`plan emit gate-list` writes `expected_s` per entry into `list.toml`. It is the `duration_s` of the most recent passing run of that same command text that the plan store holds, skipping a proof's row (`source` `accept:<task>:<n>`, `duration_s` 0), or absent when there is none. `overrun` is true when `elapsed_s` exceeds 1.5 × `expected_s`.

## Milestone

The file is `.implement-v2-runs/<slug>/progress.json`. tomlctl rewrites it as a side effect of every task-store write that changes a row's `status`, every `plan run start` or `finish` of an `implement:` step, and every drain request. A failure to write it never fails the write that triggered it; it prints a warning on stderr.

It also carries these keys:

| Key | Meaning |
|---|---|
| `slug` | The flow. |
| `milestone` | The milestone being run. |
| `run_id` | From the open `implement:` run row, or `null`. |
| `drain` | `{requested, at, by}`, or `null`. |
| `counts` | `{pending, in_progress, done, failed, deferred, parked}`, over the milestone's rows. |
| `tasks` | One entry per row: `{id, title, status, agent, executor}`. |
| `gate` | `{round, scope, run_dir}` from the newest `list.toml` in one of this milestone's gate run directories, `gate-<milestone>-<n>-<k>`, never a `-base-` one and never a task-check directory under `checks/`, read from the `milestone`, `round` and `scope` keys `plan emit gate-list --run-dir` writes at its top; `null` when there is none for this milestone. |

`tomlctl plan progress --slug <slug>` prints the same object, computed fresh, and refreshes the file.

## Drain request

`tomlctl plan drain --slug <slug> --request` writes `.implement-v2-runs/<slug>/drain.json` as `{requested_at, by}`. `--clear` removes it. With neither flag, the verb prints whether a request is present.

A worker reads that file as its last act and returns `drain: true` when it is present. The milestone Workflow then starts nothing new.
