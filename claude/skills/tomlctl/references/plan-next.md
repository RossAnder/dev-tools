# tomlctl — plan next and checkpoint reference

The read-only `plan` verbs an orchestrator resumes a run of an approved plan by: `plan next`, where
the run stands and the step to take, and `plan checkpoint`, the facts a checkpoint between
milestones rests on. Both take the required `--slug` and the read bundle (`--verify-integrity`,
`--strict-read`) described in [plan.md](plan.md). `plan stage` and the `plan emit` leaves they
read from are in [plan-engine.md](plan-engine.md). Which step of execution reaches for them is
owned by the [`implement-engine`](../../implement-engine/SKILL.md) skill.

## Contents

- [`plan next`](#plan-next)
- [`plan checkpoint`](#plan-checkpoint)

## `plan next`

Where a run stands, for an orchestrator resuming a plan: what to settle first, the milestone to work
and the step inside it. Read-only; it takes `--slug` and the read bundle.

```bash
tomlctl plan next --slug <slug>
```

Prints `{stage, next, settle, checkpoint, milestone, step, round, beside, surfaces}`:

```json
{"stage": "running", "next": "plan drift", "settle": [{"kind": "parked", "ids": [7]}], "checkpoint": null, "milestone": "B", "step": "gate-fix", "round": 1, "beside": [], "surfaces": [{"surface": "library", "landed": "2", "other_version": "1", "judged": "after-0"}]}
```

| Key | Holds |
|---|---|
| `stage`, `next` | [`plan stage`](plan-engine.md#plan-stage)'s `stage` and `next`, on every plan. |
| `settle` | What to settle before the pick, in this order, each `{kind, ids}`: one `open-run` per open run, `ids` its `run_id`, with its `step` and `session` (a run of step `elaborate:<id>`, `cold-read:<id>` or `directions:<id>` belongs to an elaboration, and one of step `survey:<folder>` is a survey of one folder that holds up no milestone, so neither is listed); one `unstamped` per milestone whose rows are all `done` and some lack a `commit`, other than `milestone`, with its `milestone` and the unstamped row ids; `parked` rows; `request`, the ids of requests not yet `applied`; `failed` rows. A kind with nothing to list is left out. |
| `checkpoint` | The oldest open run of step `checkpoint:<id>`, as `{milestone, step, session}`, or `null`. It is named apart from `settle` and blocks nothing: a checkpoint is scoped to its milestone as an elaboration is. |
| `milestone` | The milestone to work: a committed milestone whose `reconcile` rule still holds, the first in store order; else the pick of [`plan emit schedule`](plan-engine.md#plan-emit-schedule); else, when it picks none because a milestone is `unstamped`, the first such in store order; else `null`. |
| `step` | The step inside `milestone`, by the rules below, or `null` with no milestone or once it is past every rule. |
| `round` | For `gate-fix`, the round of the gate run that failed; otherwise `null`. |
| `beside` | The checks to settle together with `step`: `["duplicates"]` when `step` is `reproduce` or `settle` and the milestone owes its duplicate check too, by the `duplicates` rule's conditions; otherwise `[]`. An open `duplicates:<id>` run is also listed under `settle`. |
| `surfaces` | For each surface of `milestone` with a version saved, `{surface, landed, other_version, judged}`, by the rules under [The version that landed](#the-version-that-landed); otherwise `[]`. |

On a plan not yet approved, `settle`, `beside` and `surfaces` are empty and `checkpoint`, `milestone`, `step` and `round` are `null`, so `stage`
and `next` say what to do. The verb names no reference: the implement engine's `SKILL.md` maps each
step to the reference it needs.

**Step rules.** The first rule that holds names the step:

| Step | Holds when |
|---|---|
| `premises` | A premise of a `pending` row of the milestone [needs a run](plan-probes.md#when-a-premise-verdict-stands): its verdict is missing, or a file its digest covers has changed since it was recorded. An `after:<id>` premise counts once task `<id>` is `done`. |
| `before` | A row is `pending`, a surface of the milestone has `replaces`, and no `before:<id>` run finished `ok` or was skipped; an open, failed or abandoned one leaves it owed. One run captures every surface that replaces a screen, on the tree as it is before the first launch. |
| `launch` | A row is `pending`. |
| `drain` | No row is `pending` and a row is neither `done` nor `in-progress`. |
| `drain` or `launch` | Every row not `done` is `in-progress`: `drain` while an `implement:<id>` run of the milestone is open, otherwise `launch`, since the pre-flight sets such rows back to `pending`. |
| `reproduce` | Every row is `done`, the milestone's rows fix defects through `[[finding_links]]`, and a review store holding one of them has no reproduction for this flow and milestone. |
| `reproduce` | Every row is `done`, the rows fix a defect in a review store that exists, the milestone has rows whose add entry's reason opens `reproduce <id> round `, `gate <id> round ` or `duplicates <id>: `, and since the latest such add entry no `reproduce:<id>` run that finished, with any outcome but `abandoned`, has started and no gate run of the milestone is recorded: the drain checks again after a reproduce or gate fix round, or the duplicate check's fix rows, before any settle or gate. |
| `settle` | A defect the rows fix in a store holding reproductions for the milestone has a latest verdict other than `gone` (or none), and no row whose add entry's reason opens `reproduce <id> round ` fixes it. |
| `visual` | The milestone has rows whose add entry's reason opens `visual <id> round `, it has no `[[visual_accept]]`, and no `visual:<id>` run that finished `ok` started after the latest such add entry: a visual fix round is re-captured before any gate. |
| `duplicates` | The `gate` rule below holds, no gate run of the milestone is recorded, the milestone has more than one row besides those that repair its work, whose add entry's reason opens `gate <id> round `, `gate <id> stopped: `, `reproduce <id> round `, `visual <id> round `, `look <id> round `, `base <id>: ` or `duplicates <id>: ` (the rows of a cleanup milestone, opening `cleanup: `, are its work and count), and no `duplicates:<id>` run of it is finished, with any outcome but `abandoned`, or skipped. Such a run ends the step for good: the rows the check mints, whose reason opens `duplicates <id>: `, are ordinary rows the gate covers. An open or abandoned run leaves the step owed, the open one listed under `settle` first. |
| `gate` | No full gate run exists; the gate's standing owes a run: a held command no pass or `accept` settled, or a proof its passing gate could not judge (`unjudged`), though nothing failed, a narrow run that passed or failed only on base failures a `base` acceptance names and that [the closing-run rule](plan-run.md#narrow-runs) does not let stand, or a run whose only failures are base failures a `base` acceptance names but that left a command unrun; a row of the milestone was added after the latest gate run; or the latest run failed and rows whose add entry's reason opens `gate <id> round <r+1>: ` exist. |
| `gate-fix` | The latest gate run failed or timed out, and its failing commands are neither all named by an `accept` of its round (a failing row a later `--rerun` merged into an accepted run still sends it here) nor all base failures a `base` acceptance of the milestone names. A held command or an unjudged proof never fails a run, so a run that owes only those is never sent here. |
| `visual` | The gate stands passed, the milestone declares `ui_states`, it has no `[[visual_accept]]`, and no `visual:<id>` run that finished `ok` started after the latest gate run; a run that finished `failed`, `errors` or `stopped` never counts as a pass. After a visual fix round it does not hold while a `visual:<id>` run that finished `ok` started after the milestone's latest row add entry, so the one closing full gate leads to `commit`. |
| `change` | The gate stands passed, the milestone has surfaces, its newest `[[look]]` row answers `change`, and no row whose add entry's reason opens `look <id> round ` was added at or after that look: the rows it asked for are still to be minted, and the user is not asked again. |
| `look` | The gate stands passed, the milestone has surfaces, and it has no `[[look]]` row; or the newest answers `land` but is no newer than the latest gate run, or a row was added after it; or the newest answers `change`, its rows are minted, and a surface in it was answered `change`. Where its surfaces were answered only `land`, `keep-old` or `other-version`, the gate that passes after its rows leads to `commit` with no second look. |
| `commit` | A row has no `commit` stamp. |
| `reconcile` | A finding a row of the milestone fixes or settles is still `scheduled` into this flow on that row, as `review reconcile` leaves it until it runs. |

The latest gate run is the milestone's highest `(round, seq)`, of either scope. `duplicates`, `gate` and `gate-fix`
hold only when the milestone's [gate list](plan-engine.md#plan-emit-gate-list) is not empty. The gate stands passed when the list is empty, or by [the standing](plan-run.md#narrow-runs) `plan run gate` prints as `gate_passed`.
A plan-marked external gate is owed like a command held by `--hold`: a full run that passed does not stand until the held run, merged with `--rerun`, passes it or an `accept` names it. A row's add
entry is its `[[changes]]` entry with field `*` and an empty `old`. The `reproduce`, `settle` and
`reconcile` rules read only review stores that exist, so with none they never hold. `reproduce` and
`settle` pass over cleanups, and count a finding its store does not hold as a defect; `reconcile`
counts a finding that cannot be read as reconciled.

### The version that landed

A version is a build saved as the `changes.patch` of its [round](plan-critique.md#rounds): `1`, `2` or a
`change-<n>`. An `after-<n>` is a capture of a version and never one itself.

| `surfaces` key | Holds |
|---|---|
| `landed` | The newest `change-<n>` saved. Before any change, round `2` when it is saved and not read, else the one the `keep` of the newer of the two rounds read names, with the two swapped once for each look that answered `other-version`. No other answer moves it, so a `land` after a pick keeps the picked version. |
| `other_version` | The one of rounds `1` and `2` that did not land. `null` unless both are saved and read, no blocker stands in either or in the newest `after-<n>` that judged it, and the surface was never answered `change` nor last answered `keep-old`. |
| `judged` | The round that judged `landed` last, which a new capture is compared with: the newest `after-<n>` whose `previous`, followed back through any earlier `after-<n>`, is `landed`, else `landed` itself. `null` when no critic read it. |

An `other-version` counts from the moment it is recorded. Until the row it mints is done, the tree still
holds what is printed as `other_version`.

## `plan checkpoint`

The facts a checkpoint between milestones rests on, for the orchestrator to judge. Read-only, with `--slug` and the read bundle: `tomlctl plan checkpoint --slug <slug>`. Prints one object:

| Key | Holds |
|---|---|
| `milestone`, `answered` | The newest committed milestone whose `support` is not `settle`, `apply` or `cleanup`, and the state of its `checkpoint:<id>` run: `open`, `finished` or `skipped`, `null` when none or abandoned. |
| `unreviewed`, `base_for` | Done, committed milestones no finished code review of the flow covers, in store order, and per such milestone the unfinished milestones downstream of it. |
| `next`, `next_builds_on` | The schedule's pick (else the first deferred milestone with nothing to wait for), and the unreviewed milestones upstream of it. |
| `raised`, `remaining`, `rough` | `items`, the live backlog items this flow minted since the last finished checkpoint (`id`, `summary`, `kind`, `need`, `tags`), `decisions`, the plan's decisions still unanswered (`id`, `decision`), and `questions`, the flow's input-store questions still pending (`id`, `prompt`). `remaining` lists each unfinished milestone: state, goal, `serves`, `support`. `rough` gives per unreviewed milestone `failed_gate_rounds` (the rounds whose last gate run stands failed, so one that owes only held commands, closes as a narrow run, or an `accept` settled is not counted), `visual_fix_rounds`, on a milestone with surfaces only `surface_rounds` (the rounds the critic's notes show, summed over its surfaces, each once however often it was read, the `directions` round left out), and the `failed`, `parked` and `respecified` rows. |
| `direction` | When the user last agreed the direction of the work left, what has changed since, and which milestones are left: `{agreed, changed, elsewhere, left}`, below. |

**`direction`.** `agreed` is when the newest finished run of step `direction` finished. It is `null` when the direction was never agreed; `changed` is then empty and both counts are 0. The list gives facts and no recommendation: whether an entry bears on the work left is for its reader to judge.

`left` lists the ids of the milestones left on which nothing has begun, in store order, whether or not the direction was ever agreed: unfinished, every row `pending` or `deferred`, no open `elaborate:<id>` run, and `support` not `settle`, `apply` or `cleanup`.

`changed` covers those milestones. It also covers a milestone dropped, or emptied of its rows, since `agreed`, unless it was added since or has such a `support`. Its entries come in this order:

| `kind` | Listed when | Keys |
|---|---|---|
| `departure` | A worker's attempt has deviations, its run finished after `agreed`, and a row left needs its task or shares a file with it, or a milestone left holds no row yet | `milestone`, `task`, `what` (each deviation's words, a list) |
| `item` | A live backlog item of the flow, minted since, touches a file of a row left, or a milestone left holds no row yet | `id`, `summary` |
| `goal` | The milestone was added, dropped or emptied, or its goal, `serves` or `support` changed | `milestone`, `how` (`added`, `changed`, `dropped`, `emptied`), `fields` |
| `row` | A row was added to the milestone, moved into it or taken out of it, or its action, detail or spec changed | `milestone`, `task` (`null` once the row is removed), `ref`, `how` (`added`, `moved`, `removed`, `changed`), `fields` |
| `brief` | The plan was approved again, which is how a changed brief is stamped | `at` |

`goal` and `row` are read from the task store's `[[changes]]`, which an approved plan keeps. A milestone that landed as planned is no entry. Neither is an edit to `needs`, `after`, files or gates, nor a change to a milestone or its rows made while its own `elaborate:<id>` run was open; an abandoned run hides none. `elsewhere` counts the `departures` (attempts) and `items` since `agreed` that touch nothing left; both are 0 while a milestone left holds no row, since what it will touch is not known.

A checkpoint is recorded as run step `checkpoint:<id>` ([`plan run`](plan-store.md)): skipped with the reason, started, finished. An open one blocks nothing, and [`plan next`](#plan-next) names it under `checkpoint`.
