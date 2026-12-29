# tomlctl — review apply reference

The `tomlctl review` verbs that fix code and perf findings through a flow: scheduling fix and settle tasks, recording a settle proposal's outcome, reading task state back onto the findings, and the build-free checks a fix task's premises and accept checks ask. The store shape, the shared flag bundles, payload sources and output conventions are [review.md](review.md)'s, under Shared behaviour and Store shape; this file holds only these verbs. Which findings are applied and how the fix milestone runs are the `apply-engine` and `implement-engine` skills' call, not this one's.

## Contents

- [Apply through a flow](#apply-through-a-flow) — the `[[finding_links]]` table and the chain from review store to task store
- [`schedule`](#tomlctl-review-schedule)
- [`settle`](#tomlctl-review-settle)
- [`reconcile`](#tomlctl-review-reconcile)
- [`anchor`](#tomlctl-review-anchor)
- [`reproduce`](#tomlctl-review-reproduce)
- [`reproduce-status`](#tomlctl-review-reproduce-status)

## Apply through a flow

Code and perf findings are fixed inside the flow chain: `schedule` mints fix tasks into a flow's `tasks.toml`, `/implement` runs them, and `reconcile` reads each task's state back onto its findings. A task names its findings through the task store's `[[finding_links]]` table (`ref`, `store`, `fixes`, `settles`; the flag and row keys are in [tasks-write.md](tasks-write.md), the shape in [tasks-store.md](tasks-store.md)), where `store` is the review store's repo-relative path. `anchor` and `reproduce-status` answer by exit code, so a minted task's premises and accept checks can ask them.

### `tomlctl review schedule`

Mints fix tasks in the `--flow` flow's task store from open defect and cleanup findings and marks each finding `scheduled`, with `apply_flow` and `apply_task`. The flow must hold `plan.toml`; a flow without one is refused `kind=validation`, naming the missing plan store.

- **Selection.** The rule runs over the `code` and `perf` families. An explicit id is refused under `refused`, with the first reason that applies, in this order: no such finding in the store; a `plan`-family finding, which merges into the plan instead; an advisory, which is parked or picked for the backlog instead; any status but `open`; a blocked finding ([Blocked findings](review.md#store-shape)), routed as the next bullet says; `effort = large`. Repeated and blank ids are skipped. `--all` passes over every finding that is not an open code or perf defect or cleanup, refuses an open one of `effort = large` under `refused`, and of the rest holds two kinds back under `held`, scheduled only by explicit id: a cleanup whose standing verdict, the audit's counted, is `plausible` (`cleanup verified only plausible`), and a test removal (`test removal`), a cleanup with `direction = "remove"` whose edit target (`target_file`, else `file`) or any `instances` or `fix_files` path matches the `tests` globs under `[routing]` of its run's catalogue. Every other open defect and cleanup it takes, in store order; explicit ids keep the order given. Under `--all` each blocked finding is routed and, when it gets no settle task, listed under `refused`. When every explicit id is refused and no settle task is due, the call fails `kind=validation` and writes nothing.
- **Blocked findings.** An open finding blocked on `evidence` that carries no `proposal` gets one settle task when `--settle-milestone` is given, and is refused naming the flag otherwise; one that already carries a `proposal` is refused, since a finding has one settle round. `measurement` and `alternatives` blocks are refused as waiting for trials, and `decision` and `design` blocks with the selection rule's `blocked on <kind>` reason. A settle task joins `--settle-milestone`, runs on `deep`, holds one new file, `docs/flows/<flow>/notes/settle/<id>.md`, and its outcome and build-free accept check are that the note's first line opens `Proposal:` or `Refuted:`. It is linked under `settles`, and its finding is marked `scheduled` like a fix task's.
- **Answered blocks.** A finding's `decision_answer` binds its fix task as a `Decision: <answer>` constraint (`Decision on <id>: <answer>` on a task holding several findings), and a `fix_sketch` is appended to that finding's part of the `detail`.
- **Owners.** Each finding of a fix task with an `owner` gives the spec one `precedent` entry, `extend <owner>` when the task's `files` hold that path and `call <owner>` when they do not, followed by `: <owner_concern>` when the finding has one, no entry twice. A task whose findings name no owner has no `precedent`. An `owner` adds nothing to `files`, so it changes neither grouping nor executor. On a task with an `extend` entry the constraint `Change no behaviour the finding does not name.` reads `Change no behaviour the finding does not name, except that <owner> may be improved for all its users; name in your note what they will see changed.`, several extended owners comma-separated in place of `<owner>`.
- **Grouping.** A finding's edited paths are `target_file` or `file`, every `instances` path with any trailing position (`:<line>`) dropped, and every `fix_files` path ([Field catalogue](review.md#field-catalogue)). Findings whose edited paths overlap, transitively, share one task, up to `--max-findings` a task. A larger group is split: its findings are taken by edit target, targets in the order the group first names them, and cut into tasks of at most that many, so one file's findings stay together where they fit. Each later piece needs the nearest earlier piece that holds one of its files, unless `depends_on` or the ordering rule below already orders the two, so no two tasks holding one file run together. A reproduce unit is one task's defects, so the cap bounds what one verifier judges too. Each task carries `milestone = --milestone`, which must be a milestone the store declares; `files` from the edited paths, with `file_notes = { <path> = "(new)" }` for each `fix_files` path absent from the working tree (the key is omitted when none is); `needs` from each finding's `depends_on`, mapped to the task holding the target (an id that maps to none lands under `dropped_deps`); effort `M` when any finding's `effort` is `medium`, else `S`; an `action` line per finding (`<id>: <summary>`) and a `detail` built from each finding's implementer projection; and a spec. The spec's `outcome` states each finding gone, its premises check `review anchor <F>` at base, and its accept checks are `review anchor <F> --gone` (build-free, run by the worker) for a `remove` cleanup with `old`. Every other finding gives its row one entry, the same on every row of the milestone and kept once per row: `check = "tomlctl review reproduce-status --flow <flow> --milestone <milestone> <store-flag> --expect gone"`, `behaviour = "every defect this milestone fixes no longer reproduces"`, `kind = "forward"`, `run_by = "gate"` and `writes_build = false` ([accept owner](tasks-store.md#accept-owner)), which the milestone gate runs once through `plan emit gate-list`. Rows already in the task store are not rewritten. The executor is `lite` when the task holds at most two files, `fix_files` paths counted, and every finding is a cleanup or of `trivial` or `small` effort, else `deep`. Each row carries `reason = "apply <store>: <ids>"`, so an audited store accepts it.
- **Ordering.** A finding whose edit target is not executable (a doc or other prose file) needs the task of each chosen finding in another task whose executable edited path its `edit`, `old`, `fix`, `fix_sketch`, `summary` or `failure_scenario` names, in full or by a file name no other chosen finding's executable path shares; evidence, citations and a bare symbol are not read. Executable means the path's kind is `code` under the `[routing]` globs of the finding's run catalogue, loaded once per run and only when the chosen findings fall into two or more tasks. A run whose catalogue cannot be loaded (none recorded, or drifted) orders none of its findings and is listed under `ordering_skipped` as `{run, reason}`; the schedule still runs. Edges collapse per pair of tasks, an edge `depends_on` already gives is not added twice, and one that would close a cycle is left out and listed under `dropped_deps` as `{finding, interacts_with, skipped: "cycle"}`. Each added edge is listed under `ordered` as `{task, needs, finding, names}`, `finding` being the prose finding and `names` the path its text names, and the prose task's spec gains the constraint `Task <n> changes <file>::<symbol>; once it is done, check this edit against that code and return failed if the finding no longer holds.` Tasks are ordered, never merged.
- **Writes.** Rows are minted under the task store's lock through `tasks add-many`'s own parse and refusals, each with its `[[finding_links]]` entry; the review store is written after. A finding already linked to a live task — one with no `commit` and not `deferred` — is placed on that task as `linked` rather than minted again, so a rerun after a failure between the two writes finishes the job. A finding that left `open` before its mark lands under `skipped_stale`.

Prints `{ok, flow, review_store, scheduled: [{finding, task, ref, action}], settle, held, refused, dropped_deps, ordered, ordering_skipped, skipped_stale}`, where `action` is `minted` or `linked`, and `settle` lists the settle tasks in the same shape. Settle rows follow the fix rows, and a finding a live settle task already `settles` is `linked` to it.

- **Dry run.** `--dry-run` runs the same selection, grouping and executor rule and writes neither store. It prints the same object with `dry_run: true`, a `tasks` array and no `skipped_stale`. A finding a real run would mint a task for is `{finding, task, action: "would-mint"}` under `scheduled` or `settle`, `task` being the id the task would take, and each such task is listed once under `tasks` as `{task, kind, title, executor, files, needs, constraints, findings}`, `constraints` being the constraints the row would carry, `--constraint` rules included, where `kind` is `fix` or `settle`; read them with `--rows tasks`. `--flow` and `--milestone` may be left out before the flow exists: ids then count from 1, and nothing is `linked`. An evidence-blocked finding with no `proposal` is listed under `settle` whether or not `--settle-milestone` is given, and a selection refused whole is reported under `refused` with exit 0.

```bash
tomlctl review schedule F3,F7 --scope <scope> --flow <apply-slug> --milestone A
tomlctl review schedule --all --slug <slug> --flow <apply-slug> --milestone A --settle-milestone A
tomlctl review schedule --all --scope <scope> --dry-run
tomlctl review schedule --all --scope <scope> --flow <apply-slug> --milestone A --constraint 'tomlctl/src/**=Run rustfmt on each edited file (CLAUDE.md)'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids | Finding ids, comma- or space-separated. Excludes `--all`. | required without `--all` |
| `--slug` / `--scope` | name | The review store. | required, one of |
| `--all` | bool | Every schedulable open code or perf defect and cleanup in this store. | off |
| `--flow` | slug | The flow whose `tasks.toml` receives the fix tasks. | required without `--dry-run` |
| `--milestone` | id | The milestone every minted task joins. | required without `--dry-run` |
| `--settle-milestone` | id | The milestone a settle task joins; without it an evidence-blocked finding is refused. | none |
| `--max-findings` | integer | The most findings one fix task holds; a larger overlap group is split into tasks ordered by `needs`. `0` lifts the cap. | `10` |
| `--dry-run` | bool | Report what would be scheduled, held and refused; write nothing. | off |
| `--constraint` | `<glob>=<rule>` | Append `<rule>` to the constraints of each task this call mints, fix or settle, that holds a `files` entry `<glob>` matches (`*` stays within a path segment, `**` crosses them). The value is split at its first `=`, and the rule is kept verbatim, so a caller can end it with its source in parentheses. Appended rules follow the constraints the schedule builds, in flag order, each once a row; a `linked` row is not rewritten. A value with no `=`, an empty side or a bad glob fails `kind=validation` and writes nothing. Repeatable. | none |

### `tomlctl review settle`

Records what became of a settle task's proposal for one finding blocked on `evidence`, at `open` or `scheduled`; exactly one outcome per call. Every outcome sets the finding `open` or `refuted` and clears `apply_flow` and `apply_task`.

- **`--accept`** with `--tier` and `--fix-file`: clears the block and records `fix_sketch` (the file's text, at most 800 characters), `settle_tier` and `unblocked_by = "settle"`, and drops any `proposal`; status → `open`, fixable as written.
- **`--refute`** with `--citation`: records an `orchestrator` `refuted` verdict through `verdict`'s checks; status → `refuted`, the block kept. It decides at once on any route, a panel-routed finding included, as an audit verdict does.
- **`--defer`** with `--proposal`: records the note's repo-relative path as `proposal` and the time as `proposal_at`, leaving the finding `open` and blocked, where it ages ([Deferred proposals](review.md#store-shape)). A note that is missing or outside the repository is refused, and a deferral is never renewed: a finding already carrying a `proposal` is refused until it is accepted or refuted.

A finding at another status, or not blocked on `evidence`, is refused with its reasons and nothing is written; an outcome already recorded writes nothing. Prints `{ok, id, from, status, outcome, unchanged}`, where `outcome` is `accepted`, `refuted` or `deferred`.

```bash
tomlctl review settle F5 --slug <slug> --accept --tier cited --fix-file <run-dir>/payloads/F5-fix.txt
tomlctl review settle F6 --slug <slug> --defer --proposal docs/flows/<flow>/notes/settle/F6.md
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | finding id | The finding blocked on evidence. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--accept` | bool | Unblock the finding with the proposal's fix; needs `--tier` and `--fix-file`. | one outcome required |
| `--refute` | bool | Refute the finding; needs `--citation`. | one outcome required |
| `--defer` | bool | Record the proposal note and leave the finding blocked; needs `--proposal`. | one outcome required |
| `--tier` | `mechanical` \| `cited` \| `user` | How the accepted proposal was settled; with `--accept` only. | none |
| `--fix-file` | path | The fix the proposal settled on, recorded as `fix_sketch`; with `--accept` only. | none |
| `--citation` | text | What shows the finding false; with `--refute` only. | none |
| `--proposal` | path | The proposal note, a file in the repository; with `--defer` only. | none |

### `tomlctl review reconcile`

Moves each finding `scheduled` into `--flow` by its task, found by `apply_task`; when no row carries that ref, the row with the finding's `apply_task_id` that a `[[finding_links]]` entry of this store still ties to the finding is the same task renamed, and `apply_task` is rewritten (listed under `retitled`). An earlier, committed task of a finding scheduled twice has another id and is never followed. A finding stored without `apply_task_id` follows the last such link. By the task's state:

| Task | Finding |
|---|---|
| `done` with a `commit`, the finding under `fixes` | `resolved`, with `resolution = "<flow> <ref> <commit>"` and today's `resolved`; the apply link is kept |
| `done` with a `commit`, the finding under `settles` | `open`, as no proposal is recorded |
| `deferred`, or no row left | `open`; the apply link is cleared |
| anything else | still `scheduled`, listed under `in_flight` |

Every move to `open` writes `reopen_reason = "apply: <why>"`, the prefix `stats --apply` counts by. The review store is written only when a finding moved. A store holding a finding scheduled into the flow while the flow has no `tasks.toml` fails `kind=validation`.

Each finding this call resolves that carries an `owner` is then recorded in the project's owner record, `.claude/owners.toml`: the concern is its `owner_concern`, or its `summary` when that is empty; the paths are its `file` and `instances`, without their positions and with glob characters escaped; the source is `<review store> <finding id>`. An entry already holding the concern takes the new owner and source, keeps every path it has and gains the ones it lacks.

Prints `{ok, flow, review_store, resolved: [{finding, task, commit}], reopened: [{finding, task, reason}], in_flight: [{finding, task, status}], retitled: [{finding, from, to}], owners: [{finding, id, action}], owner_errors: [{finding, error}]}`.

- `owners`: the owner entries written, `id` being the entry's id and `action` `added` or `replaced`.
- `owner_errors`: the owner entries refused, each with its message. The finding stays `resolved` and the call exits 0. A later call does not try the entry again, so record it by hand with `owners add`.

```bash
tomlctl review reconcile --slug <slug> --flow <apply-slug>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The review store. | required, one of |
| `--flow` | slug | The flow whose `tasks.toml` holds the scheduled findings' tasks. | required |

### `tomlctl review anchor`

Exits 0 when the finding's anchor holds in the working tree and 1 when it does not, printing `{ok, id, kind, gone, reason}` either way (`reason` is `null` when it holds). Writes nothing.

- **cleanup** with `old`: `old` is found in its edit target (`target_file` when it exists, else `file`) exactly as `review add` matches it, within 20 lines of `line`. Without `old`, the file exists.
- **defect**: `file` exists and, when `symbol` is set, the symbol's last segment (after its last `::`, `.` or `/`) occurs in it as a whole word. A symbol that does not occur still holds when it could never be found that way: a label that contains whitespace, written for a site with no identifier, or the file's own name less its extension, as a single-file component is called. Such a defect is anchored by its file alone.
- **advisory**: refused `kind=validation`, having no anchor.
- **`--gone`**: the opposite check for a `remove` cleanup: `old` occurs nowhere in its edit target, or the target is gone. Any other finding, or one without `old`, is refused `kind=validation`.

An unknown id fails `kind=not_found`.

```bash
tomlctl review anchor F3 --slug <slug>
tomlctl review anchor F9 --scope <scope> --gone
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | finding id | The finding checked. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--gone` | bool | For a `remove` cleanup: exit 0 when `old` occurs nowhere in its edit target. | off |

### `tomlctl review reproduce`

Records reproduce verdicts — what a check found of a finding after its fix landed — in `[[reproductions]]` ([Store shape](review.md#store-shape)), apart from `[[verdicts]]`: no reproduction changes a finding's status, and no verdict reader reads them. Each NDJSON row carries `finding` (in this store), `flow`, `milestone`, `round` (a positive integer), `verdict` (`gone`, `reproduces` or `unsettled`), `by` (`verifier`, `checker` or `orchestrator`; the verb has no `--by` flag, so a checker's rows carry `"by": "checker"` themselves) and `citation`, plus an optional `task`, the apply task's ref; any other key is refused, and `at` is stamped today.

A row is upserted on (finding, `flow`, `milestone`, `round`, `by`): a changed row replaces its predecessor at the end of the array, where a finding's current reproduction — its last row — is read from; an identical one, `at` aside, keeps its place and writes nothing, so replaying an earlier round never makes it current again. Prints `{ok, reproductions: [{finding, flow, milestone, round, by, verdict}], refused: [{line, finding, reasons}], unchanged}`.

```bash
tomlctl review reproduce --slug <slug> --ndjson <run-dir>/payloads/reproduce.ndjson
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--ndjson` | `-` \| path | Reproductions, one JSON object per line. | required |

### `tomlctl review reproduce-status`

Exits 0 when every named finding's current reproduction has the `--expect` verdict and 1 otherwise; a finding with no reproduction does not match. Prints `{ok, expect, findings: [{id, matches, verdict, flow, milestone, round, by}]}`, with `verdict: null` and only `id` and `matches` beside it for a finding with none. An unknown id fails `kind=not_found`, and an `--expect` outside the vocabulary `kind=validation`. Writes nothing.

`--flow <slug> --milestone <id>` selects the findings in place of positional ids: the defects among the `fixes` of every `[[finding_links]]` entry in that flow's `tasks.toml` whose `store` is this review store and whose row's `milestone` is the id, in row order with repeats dropped. The two forms exclude each other, and each of `--flow` and `--milestone` needs the other. A flow with no `tasks.toml` fails `kind=not_found`, and a milestone whose rows link no finding in this store prints `ok: false` with an empty `findings` and exits 1, since its links were lost. One whose links fix cleanups alone prints `ok: true` with an empty `findings` and exits 0. Ids given are all checked, a cleanup's included.

```bash
tomlctl review reproduce-status F3,F7 --slug <slug> --expect gone
tomlctl review reproduce-status --flow <apply-slug> --milestone A --slug <slug> --expect gone
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids | Finding ids, comma- or space-separated. | required without `--flow` |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--flow` | slug | The flow whose milestone's fix rows name the findings; excludes the ids and needs `--milestone`. | none |
| `--milestone` | id | The milestone whose rows' fixed defects are checked; needs `--flow`. | none |
| `--expect` | `gone` \| `reproduces` \| `unsettled` | The verdict every current reproduction must have. | required |
