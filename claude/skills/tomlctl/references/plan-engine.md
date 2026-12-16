# tomlctl — plan stage and emit reference

The read-only `plan` verbs the engines steer by: `plan stage`, where a plan stands, `plan next`,
where a run of an approved plan stands, `plan drift`,
what changed under an approved plan, and the
`plan emit` leaves, what the execution engine passes on to its Workflow, its gate and its reproduce
check, whether a run stayed in its lane, and the paths each of a milestone's commits stages. Both take the required `--slug` and the read bundle (`--verify-integrity`, `--strict-read`)
described in [plan.md](plan.md), which also holds every other `plan` verb and the
[check classes](plan.md#check-classes) `plan stage` reads. Which step of planning or execution reaches
for them is owned by the [`plan-engine`](../../plan-engine/SKILL.md) and
[`implement-engine`](../../implement-engine/SKILL.md) skills.

## Contents

- [`plan stage`](#plan-stage)
- [`plan next`](#plan-next)
- [`plan checkpoint`](#plan-checkpoint)
- [`plan drift`](#plan-drift)
- [`plan emit`](#plan-emit)
- [`plan emit schedule`](#plan-emit-schedule)
- [`plan emit launch-args`](#plan-emit-launch-args)
- [`plan emit gate-list`](#plan-emit-gate-list)
- [`plan emit reproduce-units`](#plan-emit-reproduce-units)
- [`plan emit lane-check`](#plan-emit-lane-check)
- [`plan emit commit-paths`](#plan-emit-commit-paths)
- [`plan emit commit-notes`](#plan-emit-commit-notes)

## `plan stage`

Where the plan stands, computed from what exists on disk and never stored. No verb gates on it.

```bash
tomlctl plan stage --slug <slug>
```

Prints `{"stage":"prove","next":"tasks update --ndjson","blockers":["<class> (<count>): <first finding's detail>"],"open_runs":["<step>"]}`.
`blockers` holds one line per class, plus one naming any unanswered surfaced decisions, and `open_runs` is always present. The first row that applies
wins. `next` is a hint, not a command line: it names a verb that clears the blocker, or `tasks check`
to diagnose a DAG or policy error.

| Stage | Applies when | `next` |
|---|---|---|
| `done` | Approved, with at least one row and every row `done` | `none`, or the brief hint below when `brief.md` has changed or is gone |
| `approved` | Approved, with every row still `pending` | `none`, or the brief hint below when `brief.md` has changed or is gone |
| `running` | Approved, otherwise | `plan drift`, or the brief hint below when `brief.md` has changed or is gone |
| `open` | `plan/brief-missing` or `plan/brief-section-empty` | `plan open` when missing, else `edit docs/flows/<slug>/brief.md` |
| `design` | No milestones or no tasks | `plan milestone add` when no milestones, else `tasks add-many` |
| `write` | `plan/task-no-spec` | `tasks update --ndjson` |
| `prove` | Any error-class finding, `plan/probe-absent`, or a surfaced decision still `agent-assumed` | By class, below |
| `review` | Review is unsettled: no `[[run]]` for step `review` with a skip reason, and none of the [`plan approve --review ran`](plan.md#plan-approve) conditions holds. The blockers include `N open user-tier or question-tier findings to accept, veto or answer` | the `/plan` Review step, or `plan run skip --step review --reason <why>` |
| `ready` | Otherwise | `plan approve` |

At `prove`, `next` is the first row below that has a blocker. Probes come last, because any spec edit
unprobes the entry it changes.

| Classes | `next` |
|---|---|
| `dag/cycle`, `dag/dangling-ref`, `dag/duplicate-number`, `dag/unbuildable`, `milestone/invalid-cut` | `tasks check` |
| `plan/spec-orphan` | `tasks add-many` (the new row replaces the orphan spec and then needs its own) |
| `plan/spec-no-outcome`, `plan/spec-no-accept`, `plan/accept-no-check`, `plan/accept-owner-invalid`, `plan/accept-cover-unknown`, `plan/means-required-no-reason`, `plan/design-anchor-dead`, `plan/premise-task-unknown`, `plan/task-no-files`, `backlog/unknown-id` | `tasks update --ndjson` |
| `plan/contract-no-check`, `plan/contract-task-unknown` | `plan contract` |
| `plan/decision-bind-unknown`, or a surfaced decision still `agent-assumed`, which no class reports but `plan approve` refuses | `plan decide` |
| `plan/handover-task-unknown`, `plan/handover-incomplete` | `plan handover set --ndjson <rows with the handover id and the missing or corrected keys>` |
| `plan/deferred-no-reason` | `plan milestone update --defer --reason <why>` |
| Any other error class | `plan check` |
| `plan/probe-unhealthy` | `tasks update --ndjson, then plan probes --emit` |
| `plan/probe-absent` | `plan probes --emit` |

An open run is one with no `finished`, no `skip_reason` and no `outcome`. At every stage, including
`approved`, `running` and `done`, an open run makes `next` read
`relaunch step <s> or plan run abandon --step <s> --reason <why>`, where `<s>` is the oldest open
row's step, and `stage` does not change. After the abandon, `next` returns to the stage's own hint.
Each open row adds `open run: step <s>, started <at>` to `blockers`, ahead of the class lines, so
stages past approval can show blockers. `open_runs` lists the step of each open row in store order,
with duplicates kept.

After approval, an open run of step `elaborate:<id>` or `cold-read:<id>`, another session's milestone work, or of
step `checkpoint:<id>`, which milestones may run inside, stays in `open_runs`, adds no `open run:` blocker and does not set `next`.

On `approved`, `running` and `done`, when `brief.md` differs from the newest approval's digest, `stage`
keeps its name, adds the blocker ``plan/brief-changed (1): `brief.md` differs from the brief approved at `<commit>` ``
and sets `next` to `plan approve --amend --review <outcome>`. When an unanswered decision or another
`plan check` error would refuse that amend, those join the blockers and `next` names the verb that
clears them first. With an open run, `next` stays the relaunch-or-abandon hint above, and the
`open run: ...` blocker comes before the brief blocker. A matching brief leaves `next` at `none` or
`plan drift` with empty blockers.

A deleted brief on those stages keeps the stage name, adds the `plan/brief-missing` blocker and sets
`next` to `git restore --source <commit> -- docs/flows/<slug>/brief.md`, `<commit>` being the newest
approval's. `plan open` writes nothing on an approved plan and `plan approve --amend` refuses a
missing brief, so restoring the approved bytes is what clears it. An open run outranks this hint too.
In a clone whose tracking mode is `local` the approval commit never held the brief, so `next` is
`none` and a second blocker reads `docs/flows/<slug>/brief.md is unrecoverable: the flow's files are
local, so approval commit <commit> never held it`.

## `plan next`

Where a run stands, for an orchestrator resuming a plan: what to settle first, the milestone to work
and the step inside it. Read-only; it takes `--slug` and the read bundle.

```bash
tomlctl plan next --slug <slug>
```

Prints `{stage, next, settle, checkpoint, milestone, step, round}`:

```json
{"stage": "running", "next": "plan drift", "settle": [{"kind": "parked", "ids": [7]}], "checkpoint": null, "milestone": "B", "step": "gate-fix", "round": 1}
```

| Key | Holds |
|---|---|
| `stage`, `next` | [`plan stage`](#plan-stage)'s `stage` and `next`, on every plan. |
| `settle` | What to settle before the pick, in this order, each `{kind, ids}`: one `open-run` per open run, `ids` its `run_id`, with its `step` and `session` (a run of step `elaborate:<id>` or `cold-read:<id>` belongs to an elaboration and is not listed); one `unstamped` per milestone whose rows are all `done` and some lack a `commit`, other than `milestone`, with its `milestone` and the unstamped row ids; `parked` rows; `request`, the ids of requests not yet `applied`; `failed` rows. A kind with nothing to list is left out. |
| `checkpoint` | The oldest open run of step `checkpoint:<id>`, as `{milestone, step, session}`, or `null`. It is named apart from `settle` and blocks nothing: a checkpoint is scoped to its milestone as an elaboration is. |
| `milestone` | The milestone to work: a committed milestone whose `reconcile` rule still holds, the first in store order; else the pick of [`plan emit schedule`](#plan-emit-schedule); else, when it picks none because a milestone is `unstamped`, the first such in store order; else `null`. |
| `step` | The step inside `milestone`, by the rules below, or `null` with no milestone or once it is past every rule. |
| `round` | For `gate-fix`, the round of the gate run that failed; otherwise `null`. |

On a plan not yet approved, `settle` is empty and `checkpoint`, `milestone`, `step` and `round` are `null`, so `stage`
and `next` say what to do. The verb names no reference: the implement engine's `SKILL.md` maps each
step to the reference it needs.

**Step rules.** The first rule that holds names the step:

| Step | Holds when |
|---|---|
| `premises` | A `pending` row of the milestone has a `base` premise with a check and no recorded verdict. |
| `launch` | A row is `pending`. |
| `drain` | No row is `pending` and a row is neither `done` nor `in-progress`. |
| `drain` or `launch` | Every row not `done` is `in-progress`: `drain` while an `implement:<id>` run of the milestone is open, otherwise `launch`, since the pre-flight sets such rows back to `pending`. |
| `reproduce` | Every row is `done`, the milestone's rows fix findings through `[[finding_links]]`, and a review store they name exists and holds no reproduction for this flow and milestone. |
| `reproduce` | Every row is `done`, a review store the rows name exists, the milestone has rows whose add entry's reason opens `reproduce <id> round ` or `gate <id> round `, and since the latest such add entry no `reproduce:<id>` run that finished, with any outcome but `abandoned`, has started and no gate run of the milestone is recorded: the drain checks again after a reproduce or gate fix round, before any settle or gate. |
| `settle` | A finding the rows fix in a store holding reproductions for the milestone has a latest verdict other than `gone` (or none), and no row whose add entry's reason opens `reproduce <id> round ` fixes it. |
| `visual` | The milestone has rows whose add entry's reason opens `visual <id> round `, it has no `[[visual_accept]]`, and no `visual:<id>` run that finished `ok` started after the latest such add entry: a visual fix round is re-captured before any gate. |
| `gate` | No full gate run exists; the gate's standing owes a run: a held command no pass or `accept` settled, or a proof its passing gate could not judge (`unjudged`), though nothing failed, a narrow run that passed or failed only on base failures a `base` acceptance names and that [the closing-run rule](plan-run.md#narrow-runs) does not let stand, or a run whose only failures are base failures a `base` acceptance names but that left a command unrun; a row of the milestone was added after the latest gate run; or the latest run failed and rows whose add entry's reason opens `gate <id> round <r+1>: ` exist. |
| `gate-fix` | The latest gate run failed or timed out, no `accept` `[[gate_accept]]` names its round, and its failing commands are not all base failures a `base` acceptance of the milestone names. A held command or an unjudged proof never fails a run, so a run that owes only those is never sent here. |
| `visual` | The gate stands passed, the milestone declares `ui_states`, it has no `[[visual_accept]]`, and no `visual:<id>` run that finished `ok` started after the latest gate run; a run that finished `failed`, `errors` or `stopped` never counts as a pass. After a visual fix round it does not hold while a `visual:<id>` run that finished `ok` started after the milestone's latest row add entry, so the one closing full gate leads to `commit`. |
| `commit` | A row has no `commit` stamp. |
| `reconcile` | A finding a row of the milestone fixes or settles is still `scheduled` into this flow on that row, as `review reconcile` leaves it until it runs. |

The latest gate run is the milestone's highest `(round, seq)`, of either scope. `gate` and `gate-fix`
hold only when the milestone's [gate list](#plan-emit-gate-list) is not empty. The gate stands passed when the list is empty, or by [the standing](plan-run.md#narrow-runs) `plan run gate` prints as `gate_passed`: when the latest run is full and passed or failed only on base failures a `base` acceptance names, or is a narrow run the closing-run rule lets stand, and no held command or unjudged proof is owed, so no closing full run is owed; or when an `accept` `[[gate_accept]]` of the latest run's round settles it and names every held command still owed.
A plan-marked external gate is owed like a command held by `--hold`: a full run that passed does not stand until the held run, merged with `--rerun`, passes it or an `accept` names it. A row's add
entry is its `[[changes]]` entry with field `*` and an empty `old`. The `reproduce`, `settle` and
`reconcile` rules read only review stores that exist, so with none they never hold; a finding that
cannot be read counts as reconciled.

## `plan checkpoint`

The facts a checkpoint between milestones rests on, for the orchestrator to judge. Read-only, with `--slug` and the read bundle: `tomlctl plan checkpoint --slug <slug>`. Prints one object:

| Key | Holds |
|---|---|
| `milestone`, `answered` | The newest committed milestone whose `support` is not `settle`, `apply` or `cleanup`, and the state of its `checkpoint:<id>` run: `open`, `finished` or `skipped`, `null` when none or abandoned. |
| `unreviewed`, `base_for` | Done, committed milestones no finished code review of the flow covers, in store order, and per such milestone the unfinished milestones downstream of it. |
| `next`, `next_builds_on` | The schedule's pick (else the first deferred milestone with nothing to wait for), and the unreviewed milestones upstream of it. |
| `raised`, `remaining`, `rough` | `items`, the live backlog items this flow minted since the last finished checkpoint (`id`, `summary`, `kind`, `need`, `tags`), `decisions`, the plan's decisions still unanswered (`id`, `decision`), and `questions`, the flow's input-store questions still pending (`id`, `prompt`). `remaining` lists each unfinished milestone: state, goal, `serves`, `support`. `rough` gives per unreviewed milestone `failed_gate_rounds` (the rounds whose last gate run stands failed, so one that owes only held commands, closes as a narrow run, or an `accept` settled is not counted), `visual_fix_rounds` and the `failed`, `parked` and `respecified` rows. |

A checkpoint is recorded as run step `checkpoint:<id>` ([`plan run`](plan-store.md)): skipped with the reason, started, finished. An open one blocks nothing, and [`plan next`](#plan-next) names it under `checkpoint`.

## `plan emit`

Read-only leaves that build what the execution engine passes on from the stores, or check a
run against them. Each but `schedule` takes `--milestone <id>`, refuses an id the task store does not declare,
prints one JSON object and runs no stored command. None writes anything, save `gate-list --run-dir`, which
writes the [run directory](#run-directories) `tomlctl gate run-list` executes.

```bash
tomlctl plan emit launch-args --slug <slug> --milestone <id> [--max-compile-parallel <n>]
tomlctl plan emit gate-list --slug <slug> --milestone <id> [--after-round <n>]
tomlctl plan emit gate-list --slug <slug> --milestone <id> --narrow <n>
tomlctl plan emit gate-list --slug <slug> --milestone <id> [--after-round <n>] --run-dir <dir> [--timeout-s <n>] [--hold <command>] [--held]
tomlctl plan emit gate-list --slug <slug> --milestone <id> --narrow <n> --run-dir <dir> [--timeout-s <n>] [--hold <command>] [--held]
tomlctl plan emit gate-list --slug <slug> --milestone <id> --narrow <n> --run-dir <dir> --base [--hold <command>]
tomlctl plan emit reproduce-units --slug <slug> --milestone <id> [--since-launch] [--relaunch <n> --round <r> --task <refs>]
tomlctl plan emit lane-check --slug <slug> --milestone <id> [--preflight]
tomlctl plan emit commit-paths --slug <slug> --milestone <id> --for <commit>
tomlctl plan emit commit-notes --slug <slug> --milestone <id>
tomlctl plan emit schedule --slug <slug>
```

## `plan emit schedule`

Each milestone's state and the milestone `/implement` runs next. It takes no flag beyond `--slug` and
the read bundle, reads `tasks.toml` and the open `elaborate:<id>` runs of `plan.toml`, and writes nothing.

Milestone N is upstream of milestone M when a row of M reaches a row of N through `needs` or `coupling`
(the edges `tasks closure --milestone <M>` walks), N not being M, or when M's `after` names N. Each
milestone in `[[milestones]]` order gets the first state below that fits. A row is **started** when
its `agent` is `plan-worker-lite` or `plan-worker-deep` and its `commit` is empty.

| State | When | `on` |
|---|---|---|
| `dropped` | `plan milestone drop` removed the milestone and no row has joined it since | — |
| `elaborating` | `elaboration` is `deferred` and `plan.toml` holds an open run of step `elaborate:<id>` | the upstream milestones not `done`, `empty` or `dropped`, in store order |
| `deferred` | `elaboration` is `deferred` | the upstream milestones not `done`, `empty` or `dropped`, in store order |
| `empty` | The milestone has no rows | — |
| `done` | Every row is `done` with a non-empty `commit` | — |
| `unstamped` | Every row is `done` and at least one has an empty `commit` | — |
| `started` | A row is started and not every row is `done` | — |
| `parked` | No row is started, and a row is `parked` or every row not `done` is `deferred` | — |
| `waiting` | An upstream milestone is not `done`, `empty` or `dropped` | the upstream milestones not `done`, `empty` or `dropped`, in store order |
| `runnable` | None of the above | — |

The pick: when any milestone is `unstamped` it is empty, and every `started` and `runnable` milestone is
reported `held`, `on` naming the unstamped ones. Otherwise, when any milestone is `started`, it is the
first `started` one in store order, and every other `started` or `runnable` milestone is `held`, `on`
naming the pick. Otherwise it is the first `runnable` milestone in store order, or empty. `held` replaces
the state it overrides; the other states are never overridden. A `parked` milestone is never picked, and a milestone downstream of it stays `waiting`.

Prints `{pick, milestones}`:

```json
{"pick": "C", "milestones": [{"id": "A", "state": "done", "on": [], "left": 0}, {"id": "B", "state": "elaborating", "on": [], "left": 6}, {"id": "C", "state": "runnable", "on": [], "left": 12}, {"id": "D", "state": "waiting", "on": ["B", "C"], "left": 5}]}
```

| Key | Holds |
|---|---|
| `pick` | The milestone id, or `""` when nothing can run. Read it with `--get pick`. |
| `milestones` | One object per milestone in `[[milestones]]` order, read with `--rows milestones`: `id`, `state`, `on` and `left`, the count of its rows not `done`. A `deferred` milestone with an empty `on` is ready to elaborate. |

## `plan emit launch-args`

The `implement-milestone` Workflow's input for one milestone, with the rows it leaves out and why.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone to launch. | required |
| `--max-compile-parallel` | 1 or more | The running tasks whose `files` hold a `.rs` path or a `Cargo.toml`. | absent: not capped |

Prints `{args, args_sha256, store_digest, digest_at, after_checks, dropped}`.

| Key | Holds |
|---|---|
| `args` | The Workflow's input: `slug`, `milestone`, `root`, `max_compile_parallel` when given, and `tasks[]` of `id`, `executor`, `needs`, `after`, `files`, plus `builds = true` on a task holding an accept entry with `run_by = "worker"` and `writes_build = true`. The key is absent on every other task. |
| `args_sha256` | The SHA-256 of `args` as compact JSON, `max_compile_parallel` included, for `plan run start --args-hash`. |
| `store_digest` | The task store's digest for the tasks in `args`, as one token, `<section>:<hex>` per section joined by commas, for `plan run start --store-digest`. |
| `digest_at` | When the digest was taken, an RFC 3339 timestamp to the second, for `plan run start --digest-at`. It is the second after the newest `[[changes]]` row when that row carries the current second, so a replan written just before the emit stays outside the window. |
| `after_checks` | One row per `after:<m>` premise whose task `m` is dispatched in this launch: `task`, `premise`, `after`, `check`. The task stays in `args` with `m` in its `after`. |
| `dropped` | Each row left out, with `reason`: `not-pending`, `withheld:<task>:<premise>:<verdict>`, `handover:<id>`, `needs-withheld:<task>`, `executor:<value>`, `no-files`, `need-not-done:<task>:<status>` or `need-not-committed:<task>`. |

A task named in the `blocks` of a `[[handover]]` in `plan.toml` whose `done` is `false` is withheld as
`handover:<id>`, naming the first such handover in store order, and its dependents drop as
`needs-withheld:<task>`, as for a withheld premise. A flow with no `plan.toml` withholds nothing this way.

A `base` premise, or an `after:<m>` one whose task `m` is `done`, needs a probe at `HEAD`, or the call
fails naming `plan probes --emit --premises --milestone <id>`.

## `plan emit gate-list`

The commands the milestone gate runs, in order.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose gate is listed. | required |
| `--after-round` | n | Narrow the list to what round `n` did not pass when the milestone's files changed only in whitespace since it ran. | absent: the full list, with no `carried` or `narrowed` |
| `--narrow` | n | Print the narrow list of the fix round after round `n` failed instead; see [Narrow lists](#narrow-lists). Conflicts with `--after-round`. | absent: the full list |
| `--run-dir` | dir | Also write the list's commands as a [run directory](#run-directories): a new or empty directory inside the repository, a relative path taken from the repo root. | absent: nothing is written |
| `--timeout-s` | n ≥ 1 | The budget of a run-directory command whose `[[gate]]` entry sets no `timeout_s`. Needs `--run-dir`. | `900` |
| `--hold` | command | Move a listed command, equal to its printed `command` byte for byte, into `held`, so the directory leaves it out. Repeatable; a command that is not listed refuses the call. Needs `--run-dir`. | none |
| `--held` | — | Write the `held` rows, after any `--hold`, as the directory's commands instead of `commands`. Needs `--run-dir`; conflicts with `--base`. | absent |
| `--base` | — | Write the base rerun's list for round `n` of `--narrow` instead; see [Run directories](#run-directories). Needs `--run-dir` and `--narrow`. | absent |

Without `--narrow`, prints `{commands, skipped}`, plus `held` when any command is marked external, `proofs` when any accept check is proved, `gates_config` when the config is read at `HEAD`, `base` when the milestone has `base_links`, `base_copies`, `base_overlays` or `base_cleanup`, `visual` when the milestone has `ui_states`, and `narrowed`, with `carried` when it is `true`, under `--after-round`. A milestone with none of the gate metadata and no command the runner module recognises prints exactly as before they existed, but for each entry's `tier`.

| Key | Holds |
|---|---|
| `commands` | The milestone's `gates` in stored order (`source = "gate"`), then each accept check whose effective owner is `gate`, in row then entry order (`source = "accept:<task>:<index>"`), then the `check` of each generator in [`.claude/generated.toml`](generated.md) with an input held by any row of the milestone (`source = "generated:<id>"`), skipping a command already listed and every check under `proofs`. That list is then ordered by `tier`, `task`, then `cheap`, then `suite`, keeping its order inside a tier, and the [pending task checks](#pending-task-checks) go before it all. A malformed generator or gates config refuses the verb. |
| `held` | Present only when not empty. `{command, source}` rows, in the order they would have had in `commands`, for each gate listed in the milestone's `external_gates` and each gate-owned accept check whose `effect` is `external`. A command marked anywhere is held and never also listed under `commands`. Then, after any `--hold`, one row per proof the milestone's latest gate run holds `unjudged`, with `"unjudged":true`: its accept check as `command`, run whole, its `source`, its `expected_s` and runner facts; `--held` writes it so the held run, merged with `--rerun`, settles it ([Proofs](plan-run.md#run-directories)). |
| `rerun`, `locks` | Keys of a `commands`, `held` or `carried` entry. `locks` is present when the milestone's `gate_locks` names the entry's `command`: every repo-relative lock file it names for the command, in stored order. `rerun` is the template that reruns only the failed tests (`{ids}`, `{ids_regex}` and `{ids_each:<flag>}` left unfilled): the one `gate_reruns` stores for the command; else, for a command a `[[gate]]` entry of the [gates config](gates-config.md) matches, that entry's `rerun`, or without one its runner's rerun arguments filled into its `extra_args`; else, for a recognised suite, its runner's default, such as `<command> -- --exact {ids}` for nextest. Absent when none applies. |
| `tier`, `report`, `timeout_s`, `build_lock` | Keys of every `commands` and `held` entry, from the runner module and the gates config. `tier` is `cheap` for a format, lint or type-check tool, `suite` for a test runner and for any command the module does not recognise; `task` marks a [pending task check](#pending-task-checks). `report` is `{args, format}`, the arguments that make the runner write its ids to a report, present when its console log does not list them. `timeout_s` is the matching `[[gate]]` entry's, when it sets one. `build_lock` is `true` when the command shares a build lock, as cargo's runners, `cargo clippy` and `cargo check` do, and absent otherwise. A gate-owned accept check's entry also carries its own `expected_s` when the check declares one. |
| `proofs` | Present only when not empty. `{task, accept, gate, pattern}` for each accept check, gate-owned or `covered`, not marked external, that the runner module reads as a narrowed run of a suite gate of the milestone not held: `pattern` is the filterset over test ids its selection means, and `gate` the gate whose results prove it, the one a `covered` check names tried first. A check holding a shell operator after any leading `cd <dir> &&` (`&&`, `\|\|`, `;`, a pipe, or a redirect other than `2>&1`) is never proved. A proved check is in neither `commands` nor `skipped`. |
| `gates_config` | `"head"` when a row of the milestone holds `.claude/gates.toml` among its `files`, or is granted it on a request in `plan.toml`, so the config is read as committed at `HEAD` (when `HEAD` has none, the working tree's if git ignores the file, and empty otherwise); absent when the working tree's is read. |
| `skipped` | Rows of `task`, `accept` and `reason`: `duplicate` for a command already listed, `covered_by <command>` for a `covered` entry the runner module cannot prove. |
| `base` | Present only when the milestone has `base_links`, `base_copies`, `base_overlays` or `base_cleanup`: `{links, copies}`, each the stored list (`[]` when empty), the directories the base tree links from the main tree and the files it copies in, plus `overlays`, the directories whose git-ignored files the base tree takes in, when `base_overlays` is not empty, and `cleanup`, the command run after a base rerun, when `base_cleanup` is set. |
| `visual` | Present only when the milestone has `ui_states`. `states` holds the milestone's `ui_states`, `controls` its `ui_controls` (`[]` when none), and `looks` each `run_by = "look"` entry of its rows as `{task, accept, behaviour, states}`, in row then entry order, `accept` being the entry's index. `describe`, present when one is stored, maps each state or control `ui_describe` describes to its text. A look entry never enters `commands` or `skipped`. |

### Pending task checks

The full list, with or without `--after-round` or `--run-dir`, opens with tier `task`: for each row of
the milestone in id order, each check [`plan task-check`](plan-task-check.md) would run for it (its
`--list`) that the row's `.implement-runs/<slug>/checks/task-<id>/task-result.json` does not hold as
passed. A check is passed when the file's `digest` equals the digest of the row's `files` as they are
now, taken by the same function `plan task-check` uses, and a check of the same `kind` and `command`
there has the outcome `pass`, `fixed` or `flaky`. So a check that is missing, failed, timed out, `noise`
or `not_run` is listed, and every check of a row whose files changed since the call, or whose worker
never made it, or whose file does not parse. An entry carries `source = "task:<id>:c<n>"`, `c<n>` the
check's place in the task's list, `kind` (`format`, `lint`, `narrow`, `accept` or `test`) and the `fix`,
`rerun`, `locks`, `timeout_s` and `build_lock` its task-check entry carries; a `fix` reaches the run
directory as `<id>.fix.sh`. A check whose command the list already names is not added again, so a
gate-owned check the list keeps as a command runs once, in its own tier. A `test` entry runs a narrowed
test the suite also runs, the backstop for a row with no fresh passed result. A milestone whose rows have
no checks prints as before this tier existed. `--narrow`, `--base` and the commands `plan run gate`
holds a full record to leave this tier out.

With `--after-round <n>`, the verb compares every path in the `files` of the milestone's rows now with
the `tree` of round `n`'s latest run in `plan.toml`, by the digests `plan run gate` records. A path whose
bytes digest as stored is unchanged; one whose bytes differ but whose bytes less every ASCII whitespace
byte digest as stored is whitespace-only, unless it is whitespace-significant (`.py`, `.yaml`, `.yml`,
`.md`, `.sh`, `.toml`, `.json`, or a file named `Makefile`). When every path is unchanged or
whitespace-only and has a tree entry, `commands` keeps only the entries round `n` did not record as `pass`
or `flaky`, `carried` holds those it did, and `narrowed` is `true`. Otherwise, a path with no tree entry,
a round with no tree, a missing round or a flow with no `plan.toml` included, `commands` is the full list
and `narrowed` is `false`. `held` and `skipped` are as without the flag. A spacing change inside a string
literal, or one that merges two tokens, reads as whitespace-only, and a formatter edit that adds a token,
such as a trailing comma, reads as a change.

The `held` rows are always held. An unmarked command that installs, links or deploys is still held by the orchestrator's judgement, and the `timeout:` and `transient:` options, and a `rerun:` for an entry carrying no `rerun`, stay the orchestrator's to add.

### Narrow lists

A fix round gates a narrow list, recorded with [`plan run gate --narrow`](plan-run.md#plan-run-gate);
the full list runs once, after the last narrow round passes, built with `--after-round` and recorded
without `--narrow` in the same round. `--narrow <n>` prints `{commands, scope}`, `scope` being
`"narrow"`, plus `dropped` when it is not empty, and no other key but those `--run-dir` adds ([Run directories](#run-directories)). It is refused with `kind=validation` when round `n` has no recorded run.

`commands` holds, first, one entry for each command whose latest run of round `n`, of either scope,
recorded it as `fail` or `timeout`, in that run's order:

- When the run is a narrow one, its command is first mapped back to the full commands it narrowed, through
  `narrows` in the narrow list of round `n - 1`, its reruns filled whatever the tree now holds, and each of them is listed in turn.
- `command` is the full command's `rerun` template, as the full list carries it, with that run's `failed_ids` filled in, or the full command itself when it has no template, the run recorded no failed ids, an id holds `'`, or a failed test's name is gone from the tree.
  That name is the id's last segment less its parameter list, judged only when a plain identifier, and is gone when no tracked or unignored file outside `.claude/` and `docs/flows/` holds it as a whole word; when git cannot search, the rerun stays filled.
- `{ids}` is filled with each id single-quoted, space-separated; `{ids_regex}` with one single-quoted
  argument, each id with its ` > ` separators turned to single spaces and every regex metacharacter
  (`[].*^$+?(){}|` and the backslash) backslash-escaped, the ids joined with `|`; `{ids_each:<flag>}` with
  each id single-quoted after its own `<flag>`, so `dotnet test {ids_each:--filter-method}` fills to
  `dotnet test --filter-method 'A' --filter-method 'B'`.
- `source` is the full list's `source` for the command; `narrows` is the full command; `rerun` and
  `locks` are copied as in the full list.
- Two full commands whose `command` fills to the identical text share the first one's entry: its
  `narrows` becomes an array naming every full command it stands for, in list order, and its `locks`
  take the second's too. A later narrow round, a base rerun, `plan run gate --base` and `--accept`
  map that text back to every command in the array; a `base` acceptance naming the text records a
  waiver for each of them.

Then, for each fix row of round `n` in id order, each accept check whose effective owner is `gate`, not
marked `effect = "external"` and not already listed as a `command` or a `narrows`, as
`{command, source: "accept:<task>:<index>", narrows}`, `narrows` being the check itself; a check
`narrows` already names in an array counts as listed. A fix row of
round `n` is a row of the milestone whose add entry in the task store's `[[changes]]` (field `"*"`,
`old` empty) has a `reason` opening `gate <milestone> round <n+1>: `, or opening `base <milestone>: `
with an `at` later than round `n`'s latest run.

The list keeps only the full commands the milestone still owns: one its full list names under
`commands` or `held`, the check of one of its `proofs`, or a check [`plan task-check`](plan-task-check.md)
builds for one of its current rows. A full command it no longer owns, such as a gate the user moved
out of the milestone, is taken out of its entry's `narrows`, and the entry goes when it names no other;
each one appears under `dropped` as `{command, source, reason}`, `command` being the full command,
`source` its entry's and `reason` `"unowned"`. The mapping back a later narrow round, `plan run gate`
and `--base` make reads the list before this filter.

Last, each build gate an entry's full commands need, by
[Build carry-over](gates-config.md#build-carry-over), goes first, once, in the milestone's `gates`
order: an entry already listing it moves there, and any other is added as
`{command, source, narrows}`, the gate's full-list `source`, `narrows` the gate, with its `rerun` and
`locks`. So a `dotnet test --no-build` is never rerun without the `dotnet build` before it.

### Run directories

`--run-dir <dir>` writes the list it prints to `<dir>`, which must resolve inside the repository, through
neither `..` nor a link out of it, and be new or empty; it is created when absent. The call prints what it
prints without the flag, plus `run_dir`, the directory's absolute path, and an `id` (`c1`, `c2`, ... in
order) on each entry it wrote. `tomlctl gate run-list --run-dir <dir>` then runs it
([gate.md](gate.md)).

- `<dir>/list.toml` holds `keep_going = true`, `transient` (the gates config's patterns) and one
  `[[command]]` per entry: `id`, `command` exactly as stored, `source`, `runner` when the runner module
  recognises one, `tier` when the entry has one, `timeout_s` (the `[[gate]]` entry's, else
  `--timeout-s`, never less than twice an accept check's declared `expected_s`), `expected_s` (the
  `duration_s` of the latest passing run of the same command text the plan store records, else the
  accept check's declared figure, absent when neither is known), `rerun` when the entry carries one, `locks`, `build_lock`, and `[command.report]`
  (`path`, absolute, and `format`) when the script writes a report. `skip = true` marks a base list's
  placeholder.
- `<dir>/<id>.sh` is the only place a stored check becomes something executable. It is the stored
  command, plus, for a recognised suite that stops early as written, its runner's run-everything
  arguments (`--no-fail-fast` for nextest, a named `--profile` included), then its report arguments
  with the report path `<dir>/<id>.report` filled in absolute, so neither a `cd` prefix nor
  `gate run-list --cwd` moves it. Both are inserted before any ` -- `, else after the command's words. A
  path the shell cannot take quoted gets no report. For a command a `[[gate]]` entry matches, both
  reach the command only as the entry's `extra_args` with `{args}` filled, and nothing is added when
  the entry has no `extra_args`. The stored and the printed command never change.
- A skip entry gets no script, and an entry carrying a fix gets `<dir>/<id>.fix.sh`; a gate's own
  command never carries one.

The directory never holds a held row. Without `--narrow` it holds `commands`, after `--after-round`
moved any to `carried`; with `--narrow <n>` it holds the narrow list less each entry whose `narrows`
names a command in the full list's `held`, which the call prints under `held`, each entry taking the
`tier` and runner of the first full command it narrows that the full list names, the longest budget of
those it names, and the build lock when any of them takes it. `--hold` moves a listed command into `held` first, and
`--held` writes `held` instead of `commands`.

With `--base` and `--narrow <n>`, the directory holds the base rerun's list for round `n`, its blocks
answering the round's failing commands one for one as [`plan run gate --base`](plan-run.md#base-reruns)
reads them, and the call prints `{commands, scope, base, run_dir}`. Each command whose latest run of
round `n` is `fail` keeps its place, in that run's order, as its narrow-list entry with no `tier`, so
every one runs. A command the record marks `base = "skip"`, a held one (in the full list's `held`, or
named by `--hold` as its narrow-list or recorded text) and a forward accept check (`kind = "forward"`)
is written instead as `skip = true` naming the command as the run holds it, which `gate run-list`
answers with a `skip:` block. A `timeout` is not among them, since the base record answers `fail`
commands only. A failing command the narrow list dropped is a `skip` entry too. The build gates the
running entries need go before them all in tier `setup`, which writes no block, so the blocks still
line up one for one; when one does not pass, every later entry is left `not_run`. The milestone's `base_cleanup`, when set, follows as a last entry of tier `cleanup`
with `source = "base-cleanup"`, which runs whatever happened before it and writes no block.

## `plan emit reproduce-units`

The reproduce-check launches for the findings the milestone's rows fix, one per review store the
milestone's `[[finding_links]]` name.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose findings are reproduced. | required |
| `--since-launch` | — | Keep a unit only when one of its findings' latest reproduction for this flow and milestone is not `gone` (none counts as not `gone`), or its `files` share a path with a row named in the `tasks` of the latest `implement:<id>` run. | off |
| `--relaunch` | n, from 1 | Relaunch round `--round` for the units `--task` names. Needs both. | off |
| `--round` | r | The round relaunched. Refused without `--relaunch`. | the store's highest for this flow and milestone, plus one |
| `--task` | refs, comma-separated | The units kept, by row `ref`. Refused without `--relaunch`; a ref naming no unit is refused. | all |

Prints `{launches}`, each with:

| Key | Holds |
|---|---|
| `mode` | `"reproduce"`. |
| `store` | `{"slug"}` or `{"scope"}`. |
| `flow`, `milestone`, `round` | The flow, the milestone and the round. |
| `run_dir` | `.review-runs/apply-<slug>-<milestone>-<round>`, then `-<s>` or `-<scope>` when more than one store has units, then `-r<n>` under `--relaunch <n>`. |
| `units` | `task` ref, `files`, `findings` and `route`. A finding several rows fix goes to the highest-id row. `route` is `checker` only when every finding is stored `route = "checker"` with no `direction = "add"`, `instances`, `fix_files` or `target_file`; otherwise `verifier`. |

## `plan emit lane-check`

Whether the latest `implement:<id>` run, skipped rows aside, stayed in its lane: the working tree's
edits against the files the run could touch, and the task store against the `status` and `agent`
a worker may write on its own row. It reads the task ids the run recorded through `plan run start
--tasks`, so it answers for an abandoned run as well as a finished one.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone whose latest run is checked; under `--preflight`, the milestone the store is loaded for. | required |
| `--preflight` | flag | Check the tree before a run, reading no run: see below. | off |

Refused `not_found` when the plan store records no such run, and `validation` when the run
recorded no task ids.

Prints `{clean, run_id, out_of_lane, other_flows, elaborating, store_writes, digest}`. A clean run
prints
`{"clean":true,"run_id":"<id>","out_of_lane":[],"other_flows":[],"elaborating":[],"store_writes":[],"digest":"matched"}`.

A `files` entry owns the path equal to it and every path beneath it, so a folder entry such as
`packages` or `packages/` puts `packages/a/b.ts` in its row's lane and leaves `packagesX/a.ts` out.

| Key | Holds |
|---|---|
| `clean` | `true` only when `out_of_lane` and `store_writes` are empty and `digest` is `matched`. |
| `run_id` | The run's id, for the report. |
| `out_of_lane` | `{path, rows}` per uncommitted path that is in no lane: not owned by the `files` of a row the run dispatched or of a row a worker started (`agent` `plan-worker-lite` or `plan-worker-deep`, empty `commit`), not `.claude/backlog.toml`, `.claude/inputs.toml`, the flow's `review.toml` or a review store a `[[finding_links]]` entry names, nor any of their `.sha256`. `rows` are the ids of every row of the store whose `files` own it, empty when none does. Paths under `.claude/flows/<slug>/` and `docs/flows/<slug>/notes/run/` are never listed; a path under the rest of `docs/flows/<slug>/`, such as the brief, the design or a planning note, is listed here unless it goes to `elaborating`. A path ruled `granted` on an unapplied request of a row in the lane counts as in lane too, since the drain has not yet written the grant into that row's `files`; once the request is `applied` the row's `files` carry it. |
| `other_flows` | Each uncommitted path under another flow's `.claude/flows/<x>/` or `docs/flows/<x>/` that no row's `files` names: that flow's own records, which `clean` ignores. A path some row's `files` names stays in `out_of_lane`. |
| `elaborating` | Each uncommitted path under `docs/flows/<slug>/`, outside `notes/run/`, that no row's `files` owns, while a plan session overlaps the run: an `elaborate:<id>` or `review` run of `plan.toml`, skipped rows aside, or a plan-family run of `.claude/flows/<slug>/review.toml`, that started before the implement run finished and did not finish before it started. Such a session may write the brief, design and notes beside the run, so `clean` ignores these. |
| `store_writes` | `{source: "trail", ref, task, field, old, new, actor, at}` per `[[changes]]` row written in the run's window, where `task` is the id of the row carrying `ref`, `null` for a milestone or a removed row. Then `{source: "digest", section}` per section of the store whose digest moved since it was taken: `rows`, `specs`, `milestones`, `changes` (the rows written before the window) or `rest`. |
| `digest` | `matched`, `changed`, or `unrecorded` for a run whose `plan run start` took no digest, which leaves only the trail to answer. |

The window opens at the run's `digest_at`, or at its `started` when it has none, and closes at its
`finished`, or now while it is open. The rows, specs, file notes, backlog and finding links and trail
rows of a milestone deferred at the window's open are left out, and so are those of a row removed
from it, which the removal's `milestone` trail row names.

The run's `store_digest` is one 16-hex SHA-256 prefix per section, taken over the task store with
`last_updated` and every dispatched row's `status` and `agent` left out. `launch-args` takes it
before the launch and `plan run start --store-digest` stores it with its `digest_at`, so a write
landing after the Workflow starts and before `plan run start` is still reported; a run started
without the flag carries the digest `plan run start` took, from its `started`. A trail row names
its field, its old value and its
new one; a `digest` entry alone means a write no audited verb made, found by comparing the
section with the store's last commit. Any store write of the drain other than resetting a
dispatched row's `status` moves the digest, so the check runs before the replan.

`--preflight` checks the tree before a run and reads none, so it is never refused for a missing
run. The lane is every row of the flow whose `agent` is `plan-worker-lite` or `plan-worker-deep`
and whose `commit` is empty, whatever its milestone, plus the paths granted on those rows'
unapplied requests. A path under `docs/flows/<slug>/` outside `notes/run/` that no row owns goes
to `elaborating` while a plan session is open (started, not finished), and to `out_of_lane`
otherwise. It prints `{ok, out_of_lane, other_flows, elaborating, clean}`, `clean` being `true`
when `out_of_lane` is empty; `run_id`, `store_writes` and `digest` are left out.

## `plan emit commit-paths`

The paths one of the drain's two commits stages, called once before each, since the stamp, the
backlog reconcile and the report write more stores between them. Each call makes its own
`git status` read (porcelain v1, `-z`, `--no-renames`, every untracked file) that skips no
directory, so a row file under `docs/flows/<slug>/` is found; `plan drift` and `lane-check` keep
their skip.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone being committed. | required |
| `--for` | `work` or `flow` | The milestone's work commit, or the flow-store commit after it. Any other value is refused `validation`. | required |

`--for work` prints `{stage, paths, gone, ignored, unmatched, untracked_by_folder}`; `--for flow`
prints `{paths, ignored}`. Every key is an array, so `--get paths` prints one unquoted path per line.
In a clone whose tracking mode is `local` there is no flow-store commit, so `--for flow` prints
`{"paths": [], "ignored": [], "mode": "local"}`; `mode` appears in no other case.

The work commit stages the stage list and commits with the paths list as its pathspec, each through
`git --literal-pathspecs ... --pathspec-from-file`. The two differ because the status read runs with
`--no-renames`: a rename staged in an earlier session reads as a staged deletion of the old path,
which `git add` refuses but the commit pathspec needs, and a file staged and then deleted within the
milestone (status `AD`) needs `git add` to drop its index entry but is then in neither the index nor
`HEAD`, so the commit pathspec would refuse it.

A folder entry in a row's `files` owns every file beneath it: `packages`, `packages/` and
`./packages` all own `packages/a/b.ts`, and none owns `packagesX/a.ts`. A file entry owns only
itself.

| Key | Holds |
|---|---|
| `stage` | `work` only: the stage list, each owned changed path `git add` accepts: one on disk, or one the index holds that is gone from disk, whose index entry the add removes. A staged deletion is not in it. |
| `paths` | `work`: the commit pathspec, each changed path, deletions included and spelled as git prints it, that an entry in the `files` of a row of the milestone owns and that is in the index or `HEAD` once `stage` is added, less `gone`; a new untracked file is in both `stage` and `paths`, and a staged deletion only here. Owned paths are matched with `./`, `\` and repeated or trailing `/` folded. `flow`: every changed path under `.claude/flows/<slug>/` or `docs/flows/<slug>/notes/run/`, `.claude/backlog.toml`, `.claude/inputs.toml`, each review store a `[[finding_links]]` entry of a row of the milestone names outside `.claude/flows/<slug>/`, and, only when the flow's `context.toml` reads `complete`, the registry `.claude/active-flow.toml`, each of those four with its `.sha256`, less any path `--for work` prints. |
| `ignored` | `{path, rule}` per path the ignore rules hide, which no plain status read shows and so no list above holds; `rule` is `<source>:<line>:<pattern>` as `git check-ignore -v` prints it. `work`: the row files of the milestone an ignore rule hides. `flow`: the paths a second status read with `--ignored=matching` over the same directories and stores reports ignored, such as a gate log under the flow's store directory. A tracked path is never hidden. |
| `gone` | `work` only: the owned changed paths dropped from `paths` because they are on neither disk nor `HEAD`, such as a file created, staged and deleted again within the milestone; one the index still holds stays in `stage`. |
| `unmatched` | `work` only: the row files, normalised, that own no changed path and match no ignore rule. A folder entry is matched when any path beneath it changed. |
| `untracked_by_folder` | `work` only: the untracked paths in `paths` that no file entry names and only a folder entry owns, such as a stray `.env` or scratch file; look at each before staging. |

## `plan emit commit-notes`

What each row of a milestone recorded for the work commit's message, read from the
`[[attempt]]` records `plan run notes` writes to `plan.toml`, so the body claims only what the
attempts record. Each row's newest attempt is its last `[[attempt]]` in store order.

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | The milestone being committed. | required |

It prints `{"tasks": [{"id", "title", "summary", "not_run"}]}`, one entry per row of the
milestone in store order. A flow with no `plan.toml` lists every row with empty keys.

| Key | Holds |
|---|---|
| `id`, `title` | The row's id and title in the task store. |
| `summary` | The newest attempt's summary; `""` for a row no attempt records. |
| `not_run` | The `command` of each check the newest attempt records as `not-run`, in note order; `[]` when every check ran or no attempt is recorded. A check stores only its command and result, so why it did not run stays in the run note. |

## `plan drift`

Files changed since the newest approval by commits the plan does not own, against the tasks still to
run. It warns and exits 0; a plan with no approval, or one whose newest approved commit no longer
resolves (rebase plus gc, shallow clone), is refused with `kind=validation`.
`plan approve --amend --review <outcome>` stamps a new approval at HEAD and moves the baseline there;
in a shallow clone, deepening the history keeps the original baseline.

```bash
tomlctl plan drift --slug <slug> [--uncommitted]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--uncommitted` | — | Also report the working tree's modified and untracked paths. | off |

```json
{"ok":true,"approved_commit":"<sha>","changed_files":["src/a.rs"],"affected":[{"id":1,"ref":"<ref>","files":["src/a.rs"],"premises":[{"claim":"…","check":"…","at":"base"}]}],"affected_decisions":[{"id":"D1","binds_hit":["src/a.rs"],"commits":["<sha>"]}],"stale_stamps":[]}
```

`affected_decisions` lists each decision whose path `binds` meet `changed_files`: its `id`, the
`binds_hit` entries that changed, and the unowned `commits` that touched them, newest first.

`stale_stamps` lists each stamp that resolves but is not an ancestor of HEAD
(`git merge-base --is-ancestor`), as a rebase leaves them: the newest approval's commit and each row's
`commit`, one entry per commit. `ok` is `false` while any is listed, and the command still exits 0.

```json
{"commit":"<full sha>","approval":false,"tasks":[4,5],"replacement":"<sha>"}
```

| Key | Holds |
|---|---|
| `commit` | The stamped commit's full sha, an abbreviated stamp resolved. |
| `approval` | `true` when it is the newest approval's commit. |
| `tasks` | The ids of the rows whose `commit` names it, in store order; `[]` for the approval alone. |
| `replacement` | The one commit on HEAD's first-parent history since the stamp forked from it whose `git patch-id --stable` matches the stamp's; absent when none does, when more than one does, or when the stamp has no patch (a merge or an empty commit). |

Re-stamp the approval with `plan approve --amend` and each row's `commit` with its replacement; until
then the rebased copies of the run's commits are unowned, so `changed_files` overstates the drift. A
row stamp that does not resolve is not listed; an approval that does not resolve is refused as above.

With `--uncommitted` the object gains `uncommitted_files`, the modified, staged, deleted and untracked
paths from `git status`, a rename read as its source and its new path. Paths under
`.claude/flows/<slug>/` and `docs/flows/<slug>/` are never listed. An uncommitted path affects a
`pending` row naming it, unless a `done`, `in-progress`, `failed` or `parked` row with an empty
`commit` also names it, since that edit is the run's own work. Such an entry lists the path in `files`
and again in its own `uncommitted` array, which is absent when no uncommitted path hits the row.
Without the flag the output is unchanged.

A commit is owned when a row's `commit` holds it, either side being allowed to be an abbreviation of
the other. A commit that no row records counts as drift even when it only touched flow files.
`affected` lists `pending` and `in-progress` rows whose `files` intersect `changed_files`, with `files`
narrowed to the intersection and `premises` carrying the spec's premises to re-check. Renames count
as a delete plus an add. `changed_files` holds git's paths verbatim, read with `-z`, so they are never
C-quoted. Paths are matched after folding backslashes and dropping a leading `./`, with `files`
reported as written.
