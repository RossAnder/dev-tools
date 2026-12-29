# tomlctl — plan reference

The `tomlctl plan` verbs over a flow's `.claude/flows/<slug>/plan.toml`, `docs/flows/<slug>/brief.md`
and task store: each verb's flags and output. `plan probes`, with its scripts and
verdicts, is [plan-probes.md](plan-probes.md), the `plan check` classes are
[plan-check.md](plan-check.md), `plan run duplicates` and `plan duplicates` are
[plan-duplicates.md](plan-duplicates.md), `plan stage`, `plan drift` and `plan emit` are
[plan-engine.md](plan-engine.md), `plan next` and `plan checkpoint` are [plan-next.md](plan-next.md),
the `plan run` leaves that record a milestone's run are [plan-run.md](plan-run.md), `plan milestone` is
[plan-milestone.md](plan-milestone.md), `plan surface` and `plan page` are
[plan-surface.md](plan-surface.md), `plan critique` is [plan-critique.md](plan-critique.md),
`plan task-check` is [plan-task-check.md](plan-task-check.md), `plan request` is [plan-request.md](plan-request.md)
and `plan progress` and `plan drain` are [plan-progress.md](plan-progress.md). The shape of `plan.toml` and what its fields mean
are [plan-store.md](plan-store.md). The side tables a plan adds to `tasks.toml` (`[[specs]]`,
`[[milestones]]`, `[[changes]]`, `audit`) are [tasks-store.md](tasks-store.md), and the row keys that fill
them are [`tasks add-many`](tasks-write.md#tasks-add-many). Which verb a carrier reaches for at which
step is owned by the [`plan-engine` skill](../../plan-engine/SKILL.md).

## Contents

- [Flow directory](#flow-directory)
- [`plan open`](#plan-open)
- [`plan decide`](#plan-decide)
- [`plan contract`](#plan-contract)
- [`plan handover set`](#plan-handover-set)
- [`plan handover done`](#plan-handover-done) and `reopen`
- [`plan run start`](#plan-run-start)
- [`plan run finish`](#plan-run-finish)
- [`plan run abandon`](#plan-run-abandon)
- [`plan run skip`](#plan-run-skip)
- [Run records](#run-records), the other `plan run` leaves
- [`plan milestone add`](plan-milestone.md#plan-milestone-add)
- [`plan milestone update`](plan-milestone.md#plan-milestone-update)
- [`plan milestone drop`](plan-milestone.md#plan-milestone-drop)
- [`plan check`](#plan-check)
- [`plan view`](#plan-view)
- [`plan task-check`](plan-task-check.md#plan-task-check)
- [`plan probes`](#plan-probes)
- [`plan stage`](#plan-stage)
- [`plan gate`](#plan-gate)
- [`plan approve`](#plan-approve)
- [`plan close`](#plan-close)
- [`plan next`](plan-next.md#plan-next)
- [`plan checkpoint`](plan-next.md#plan-checkpoint)
- [`plan drift`](plan-engine.md#plan-drift)
- [`plan emit`](#plan-emit)
- [`plan surface`](plan-surface.md)
- [`plan page`](plan-surface.md#plan-page)
- [`plan critique`](plan-critique.md)
- [`plan duplicates`](plan-duplicates.md#plan-duplicates)
- [`plan request`](plan-request.md)
- [`plan progress`](plan-progress.md#plan-progress) and [`plan drain`](plan-progress.md#plan-drain)

Every verb takes a required `--slug`, the flow whose plan is used, but `plan critique score` and
`plan emit surface-args --pair`, which read no flow; it is held to the `flow init` slug
rule so that it cannot reach outside `.claude/flows/` or `docs/flows/`. The writers carry the shared write bundle
(`--allow-outside`, `--no-create`, `--no-write-integrity`, `--strict-integrity`,
`--verify-integrity`), and `plan check`, `view`, `task-check`, `stage`, `checkpoint`, `gate`, `drift`, `emit`,
`next`, `surface list`, `critique open` and `read`, `page`, `duplicates`, `progress` and `request list` the read bundle
(`--verify-integrity`, `--strict-read`). Neither is repeated in the tables below. Only `plan open`
creates a `plan.toml`, because its presence is what makes a directory under `.claude/flows/` a planned flow. `plan decide`, `contract`,
`handover set|done|reopen`, every `plan run` leaf, `milestone add|update|drop` and `approve` refuse a flow without
one with `kind=not_found`, naming `tomlctl plan open --slug <slug>`, and write nothing, not even a
directory. `--no-create` is accepted on them but has no effect.

A refused call exits 1, except a clap usage error (a missing required flag such as `--slug`, or the
`plan probes` `--emit`/`--record` rule), which exits 2 with usage prose outside the JSON envelope. The rules that span flags (`--defer` needs `--reason`, `--elaborated` needs
`--reason`, `--for worker` needs `--task`) and the `--for`, `--review` and `--outcome` vocabularies
are `kind=validation` refusals through `--error-format json`, not clap usage errors. Every plan verb on a flow with no `plan.toml` is
`kind=not_found`, with `file` set to the `plan.toml` path and a message naming the flow and
`tomlctl plan open --slug <slug>`; for a mistyped slug, check the spelling with `flow list`.
`plan probes --emit` gives the same message when neither `tasks.toml` nor `plan.toml` exists; a flow with
`tasks.toml` and no `plan.toml` still emits, and a `plan.toml` with no `tasks.toml` keeps
`file does not exist: <path>`. `--record` on a missing store is unchanged.

Commands in `--command` and `--gate` values are single-quoted in the templates below. A command that
itself holds single quotes, such as `cargo nextest run -E 'test(retry_after)'`, breaks that quoting:
wrap it in double quotes, or write each inner quote as `'\''`. These flags have no file form.

## Flow directory

A flow spans two directories, because a Write or Edit under `.claude/` is a protected-path write no
allow rule can pre-approve: verbs write `.claude/flows/<slug>/`, and agents author `docs/flows/<slug>/`.

| Path | Directory | Holds | Written by |
|---|---|---|---|
| `brief.md` | `docs/flows/<slug>/` | Request (the user's own words), Intent, Non-goals, Scope budget, Success criteria, Background, Unknowns | `plan open` writes the skeleton; authored from then on |
| `design/*.md` | `docs/flows/<slug>/` | Prose a task cites as `design/x.md#anchor` | authored |
| `notes/*.md` | `docs/flows/<slug>/` | Evidence; `plan open --from` writes `notes/backlog-<id>.md` | authored |
| `plan.toml` | `.claude/flows/<slug>/` | Binding, decisions, contracts, approvals, runs, handovers | the `plan` verbs only |
| `tasks.toml` | `.claude/flows/<slug>/` | The task rows, their milestones and the side tables | `tasks` verbs, `plan milestone`, `plan surface`, `plan probes --record`, `plan approve` |

`context.toml`'s `plan_path` is `docs/flows/<slug>/brief.md`. `set` and `set-json` refuse `plan.toml` as a verb-owned store.

A required brief section is found by its title, at any heading level, slugged by the
[ref rule](tasks-store.md#ref-derivation). A heading inside Request opens no section: any before
the last Intent heading no deeper than Request's own, or, when there is none, before the last Intent
of any depth. A section counts as filled by anything but blank lines, sub-headings and
HTML comments. The brief's digest is SHA-256 with CRLF folded to LF, so line endings
alone never read as a change to intent, while a lone CR is content.

A citation is `design/<file>.md#<anchor>`, relative to `docs/flows/<slug>/`, the anchor being a
heading slugged by the same ref rule, with repeats numbered in document order. The cited section runs
to the next heading no deeper than its own. A citation with no anchor, or one that leaves `docs/flows/<slug>/design/`
once symlinks are resolved, reads as absent; so does a brief that leaves `docs/flows/<slug>/` once they are.

## `plan open`

Creates `docs/flows/<slug>/`, writes the `brief.md` skeleton there, bootstraps the flow, holds the
given binding in `plan.toml` and removes the flow's registry entry. A draft has no registry entry, branch or scope in `context.toml`,
so automatic flow resolution does not pick it, and `flow list --status draft` still lists it.

```bash
tomlctl plan open --slug <slug> [--from <id>[,<id>...]] [--branch <branch>] [--scope <glob>]...
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--from` | ids, comma-separated or repeated | Backlog rows, compacted ones included, seeding the brief. Each row's summary goes under Intent, its problem, proposal, value and what would settle it under Background, and its evidence pointers into `notes/backlog-<id>.md`. An unknown id is `kind=not_found` before anything is written. | none |
| `--branch` | branch | Replaces the held branch. | keeps the held value |
| `--scope` | glob, repeatable | Replaces the held scope list. | keeps the held value |

Idempotent on its own flow: an existing brief or note is never replaced, and a re-run with no change
leaves `plan.toml`'s bytes alone. On an approved plan it writes nothing and warns about any flag
given. A brief or note that would land outside the repo root once symlinks are resolved is refused with
`kind=validation`; `--allow-outside` governs the stores only and does not lift this.

```json
{"ok":true,"slug":"<slug>","brief":"docs/flows/<slug>/brief.md","created":["<path>"]}
```

`created` lists what this call wrote, which on a re-run is nothing.

## `plan decide`

Adds or updates decisions. A row without `id` mints one and needs `decision` (non-empty),
`provenance` and `door`. A row with `id` updates that record, changing only the keys it names. An
unknown key, an unknown id or a bad vocabulary value refuses the batch, which persists nothing.

```bash
tomlctl plan decide --slug <slug> --ndjson <path> [--new]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--ndjson` | source | One JSON object per line: `-` for stdin, otherwise a file path. A leading `@` is accepted, and a `.toml` path is a [record file](write.md). | required |
| `--new` | — | Every row creates a decision: a row carrying `id` refuses the batch, naming the decision it would overwrite, or saying ids are minted when none exists. Pass it whenever the rows are new decisions. | off |

Prints `{"ok":true,"ids":["D3","D1"],"updated":["D1"]}`: `ids` holds one id per row in order, and
`updated` the ids of rows that updated an existing decision, `[]` when none did.

A row may carry `class`, the kind of call the decision is: `structure`, `look`, `ux`, `cost`,
`vocabulary`, `architecture` or `compromise`. An unknown value refuses the batch, naming the
vocabulary. It is written only when set, and a store holding any classed decision is stamped at least
`schema_version = 4`, so a binary predating the key refuses the store rather than dropping it.
[`plan gate`](#plan-gate) groups the agent-assumed decisions by class, in that order, unclassed last.

## `plan contract`

Adds or updates contracts on the same terms as `plan decide`. A new row needs `kind` and a non-empty
`claim`; `tasks` is an array of integers. `kind` is `interface`, a shape one task `provides` and
another `consumes`, or `invariant`, a fact that must stay true across the tasks. Any other value
refuses the batch, naming those two. A row takes only `id`, `kind`, `claim`, `check`, `tasks`,
`provides` and `consumes` ([fields](plan-store.md#plantoml-store-shape)).

```bash
tomlctl plan contract --slug <slug> --ndjson <path> [--new]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--ndjson` | source | As `plan decide`. | required |
| `--new` | — | As `plan decide --new`, for contracts. | off |

Prints `{"ok":true,"ids":["C2","C1"],"updated":["C1"]}`, as `plan decide`.

## `plan handover set`

A handover is a step only a person can perform, and `reason` says why. Agent work never becomes a
handover: it is a task, a gate or an accept check.

| `reason` | Meaning |
|---|---|
| `restart` | A running process the user owns must be restarted to load the change, and an agent cannot restart the session or pane the user is watching. |
| `permissions` | A permission or elevation the agent must not grant itself: an allow or ask rule, an elevated shell, Developer Mode. |
| `attended` | A check that needs a person at the terminal: an interactive command, a gesture, an `AskUserQuestion` flow. |
| `observe` | A judgement that needs elapsed time or several real sessions. |
| `credentials` | A secret, login or token only the user holds. |
| `external` | A system outside the session's reach: another machine, a web console, a person. |

Adds or updates handovers on the same terms as `plan decide`. A row without `id` mints one and needs
a non-empty `action` and a `source_task`; `reason`, `when` and `done_when` may follow, and
`plan check` reports a handover still missing one. A row with `id` updates that record, changing only
the keys it names. The accepted keys are `id`, `reason`, `action`, `when`, `done_when`, `source_task`,
`blocks`, `ready_check` and `note`. `blocks` is a list of task ids that may not launch until the
handover is done, each naming a row of the task store; `ready_check` is a read-only command the
orchestrator runs that exits 0 once the input is in place; `note` is free text. The key meanings are
in [plan-store.md](plan-store.md). `done` is still not a key: it is set only by `plan handover done`.
A `done` key, an unknown key, an unknown id, an unknown `reason` or a blank `action`
refuses the batch, which persists nothing; mark a step performed with `plan handover done`.

```bash
tomlctl plan handover set --slug <slug> --ndjson <path> [--new]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--ndjson` | source | As `plan decide`. | required |
| `--new` | — | As `plan decide --new`, for handovers. A `done` key is still refused. | off |

Prints `{"ok":true,"ids":["H2","H1"],"updated":["H1"]}`, as `plan decide`.

## `plan handover done`

```bash
tomlctl plan handover done <id> --slug <slug>
tomlctl plan handover reopen <id> --slug <slug> --why <text>
```

`done` marks the handover done, which is repeatable. `reopen` undoes it: it sets `done = false` and
`note` to `reopened: <why>`, and refuses an id that is not done or a blank `--why`. An unknown id is
refused by both. Each prints `{"ok":true,"id":"H1"}`.

## `plan run start`

Appends an open `[[run]]`, stamped with the current time. It is meant to land at launch, so a session
that dies leaves the record behind.

For a Workflow step, call Workflow first, read the run id from its result, then run
`plan run start --run-id <id> --session <id>`. The tool returns immediately, so the record still lands
at launch, and an open row names what a resume needs to find the Workflow's results. A one-agent step
has no run id, and passes none of `--workflow`, `--args-hash` or `--run-id`.

```bash
tomlctl plan run start --slug <slug> --step <step> [--workflow <workflow>] [--args-hash <hash>] [--run-id <id>] [--session <id>] [--tasks <ids>] [--store-digest <digest> --digest-at <timestamp>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--step` | name | The flow step being run. | required |
| `--workflow` | name | The saved Workflow launched. | absent |
| `--args-hash` | hash | Digest of the Workflow's arguments. | absent |
| `--run-id` | id | The run id from the Workflow's result. | `""` |
| `--session` | id | The session launching the step; a carrier passes `CLAUDE_CODE_SESSION_ID`. | absent |
| `--tasks` | ids, comma-separated | The task ids the launch dispatched, stored as the run's `tasks` in the order given with repeats dropped; `plan emit reproduce-units --since-launch` and `plan emit lane-check` read them. | none |
| `--store-digest` | token | The `store_digest` [`plan emit launch-args`](plan-engine.md#plan-emit-launch-args) printed, stored as the run's `store_digest`. Only on an `implement:<id>` step; refused unless it names each of `changes`, `milestones`, `rest`, `rows` and `specs` once as `<section>:<16 lowercase hex>`, comma-joined. Needs `--digest-at`. | absent: taken now |
| `--digest-at` | RFC 3339 timestamp | The `digest_at` printed beside it, stored as the run's `digest_at`. Refused when more than a second later than now. Needs `--store-digest`. | absent |

Prints `{"ok":true}`.

On an `implement:<id>` step it stores the task store's digest as the run's `store_digest`, for
[`plan emit lane-check`](plan-engine.md#plan-emit-lane-check). The engine passes the one
`launch-args` took before the launch, so a store write between the launch and this call still shows.
Without `--store-digest` it takes the digest itself, which absorbs such a write; a task store that
does not read then stores none, and the run is recorded all the same.

## `plan run finish`

Closes the newest unfinished, unskipped run of the step. With none open it is refused.

```bash
tomlctl plan run finish --slug <slug> --step <step> [--run-id <id>] [--outcome ok|errors|stopped|failed]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--step` | name | The flow step that ran. | required |
| `--run-id` | id | The run id, when learned after launch. Replaces the stored one. | keeps the stored value |
| `--outcome` | `ok`, `errors`, `stopped` or `failed` | How the run ended. `failed` means the run returned but its step did not pass, and `plan next` counts it as no pass. Anything else, `abandoned` included, is `kind=validation`. | `ok` |

Prints `{"ok":true}`.

## `plan run abandon`

Closes every open, unskipped row of the step, setting `finished`, `outcome = "abandoned"` and
`reason`. It is for a session that died. A row is open when it has no `finished`, no `skip_reason`
and no `outcome`, and `plan view --for digest`, `plan run finish`, `plan stage` and `plan approve` use the same
definition. Other steps and closed rows are untouched, `run start` never supersedes open rows, and an
abandoned review run does not settle the review stage. It is refused when no row of the step is open.

```bash
tomlctl plan run abandon --slug <slug> --step <step> --reason '<text>'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--step` | name | The flow step whose open runs are dead. | required |
| `--reason` | text | Why they were abandoned; blank is refused. | required |

Prints `{"ok":true,"abandoned":N}`, the number of rows closed.

## `plan run skip`

Appends a `[[run]]` for a step not run, with `skip_reason` set and no Workflow. A skip of step
`review` settles review for `plan stage` and appears under `risks` in `plan gate`.

```bash
tomlctl plan run skip --slug <slug> --step <step> --reason '<text>'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--step` | name | The flow step not run. | required |
| `--reason` | text | Why it was not run; blank is refused. | required |

Prints `{"ok":true}`.

## Run records

The leaves that record in `plan.toml` what a milestone's run did are [plan-run.md](plan-run.md), and
`plan run duplicates` is [plan-duplicates.md](plan-duplicates.md#plan-run-duplicates).

## `plan milestone add`

Writes a milestone's `[[milestones]]` row; its flag table and output are
[plan-milestone.md](plan-milestone.md#plan-milestone-add).

## `plan milestone update`

Changes a milestone's row, with one `[[changes]]` row per changed field on an audited store; its flag
table and output are [plan-milestone.md](plan-milestone.md#plan-milestone-update).

## `plan check`

Runs [`tasks check`](tasks.md#tasks-check) plus the `backlog/*` join and the
[plan classes](plan-check.md#check-classes), sorted by class and ids. Exits 1 on any error-class finding, 0 on
warnings alone. A store that cannot be read, `tasks.toml` included, is a refusal rather than a finding.

```bash
tomlctl plan check --slug <slug> [--milestone <id>]
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--milestone` | id | Report only findings on the rows of this milestone and of every milestone upstream of it, and findings naming no task. A graph, cut or handover class is kept whatever it names. An id naming no milestone is refused with `kind=validation`. | all findings |

A row report with `ok` as its header and one [finding](tasks.md#finding-shape) per row:
`{"ok":false,"findings":[{"class","severity","ids","detail"}]}`. A `files` entry and a `binds` path
compare after folding backslashes and dropping a leading `./`. Read `ok` with `--get ok`, a header
field read as [output options](output-options.md#output-options) says.

## `plan view`

Three read-only projections, printed and never written to disk.

```bash
tomlctl plan view --slug <slug> --for worker --task <id>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--for` | `human` \| `digest` \| `worker` | The audience. Another value is refused. | required |
| `--task` | id | The task a worker projection is for: required with `worker`, refused with the others. An unknown id is `kind=not_found`. | none |

- **`human`**: markdown, the whole plan: the brief, then each of binding, decisions, contracts,
  milestones, tasks with their specs, specs with no task, cited design sections, handovers, runs,
  approvals and changes that has anything to show.
- **`worker`**: markdown, what one task's executor needs: Intent and Non-goals from the brief, the
  decisions whose `binds` reach the task, the contracts whose `tasks` name it, the row and its spec,
  and the sections its spec cites. Under the row's files it prints a **Generators** list, one line per generator whose input the row holds ([generated.md](generated.md#the-readers)), and an **Owners** list, one line per owner entry touching those files ([owners.md](owners.md#writers-and-readers)), each left out when empty. A bind by its id, a path over its file, or the last earlier task
  (milestone order, then id) holding its file prints in full; any other via a shared file is a line
  (id, class, task, file) under `## Decisions reaching this task through earlier work`. A premise
  with a recorded probe ends ``(Probe: <verdict> at `<sha>`)``. An `accept` entry with a check
  follows its `Check:` line with `Writes build: yes` or `Writes build: no`: `no` only when the entry
  sets `writes_build = false`. A `Run by:` line follows with the entry's [effective owner](tasks-store.md#accept-owner):
  `worker`, `gate`, or ``gate (covered by `<command>`)``; what each owner's check runs under is the
  accept owner's table. `human` prints the same accept lines. A last `## Handovers the plan holds` section lists
  every undone handover, the task's own first, and is left out when there is none.
  After the row and its spec, a `lite` or `deep` task gets a `## What you can use` section, each part
  left out when it has nothing and each entry but an owner's cut at 200 characters:
  - its first eight `needs`: status, the summary of the run note, the concerns its `(owns: ...)` file
    notes declare, each `[[provides]]` entry, or up to six files when there is none, and the note's
    path. The note file is read first, then the latest stored attempt, then the row alone;
  - `Planned beside this task`: the five closest `pending`, `in-progress`, `failed` or `parked` rows of
    its milestone that neither wait on it nor are waited on by it, whether started or not, each with
    its title, its outcome and the concerns its file notes own. A last line counts the others and gives
    the `tasks list` command for their titles;
  - `Finished beside this task`: the other `done` rows of its milestone that own a concern or provide
    something and hold a file with the extension of one of its own files, under the same top-level
    folder; a path with no extension, which may be a folder, matches any. A row also counts when a
    file or folder it holds covers one of the task's own, or the other way round. One that shares two
    or more telling words that at most a tenth of the flow's tasks use, or at most two tasks in a
    small flow, lists each concern and `[[provides]]` entry on a line of its own; any other is one
    line, the names it provides by file and the concerns it owns;
  - `Recorded owners nearby`: the concerns that **Owners** does not name, joined by owner file, for the
    five closest files ([what is left out](owners.md#writers-and-readers)). A last line counts the
    others and gives the command that lists them.

  Telling words are those of over three letters, a few common ones left out, in a task's title, outcome
  and file names without their folders, or in an owner entry's concern, symbol and file name. The
  closest is the one with the largest sum of ln(tasks in the flow / tasks using the word) over the
  words it shares with the task; equal sums go to the lower task id, or the later owner entry.
  A note that cannot be read gives one line naming the problem.
  A row whose spec names a `surface` also gets a `## Surface` section, before the cited design sections,
  which it outranks: the job, the grade that holds and why, the states under their captured names, the
  must-haves with the user's first, the parts, the picked direction and its patch, the capture command,
  the folders of the rounds the row opens, the names of the design document's other passages, then in
  full the passages the surface is held to ([which those are](plan-engine.md#plan-emit-surface-args)).
  A row whose add reason opens `look <milestone> round <n>: ` opens `change-<n>`, any other row rounds
  `1` and `2`. A design home or capture config that cannot be read gives a line naming the problem.
- **`digest`**: one JSON object for an orchestrator re-entering a plan. Works with no `tasks.toml`,
  which reads as empty.

| `digest` key | Holds |
|---|---|
| `ok`, `slug` | `true`, and the flow. |
| `stage_inputs.brief` | `exists`, `empty_sections`, `changed_since_approval`. |
| `stage_inputs.tasks_store` / `review_store` | Whether `tasks.toml` and `review.toml` exist. |
| `stage_inputs.audit` | The task store's `audit`. |
| `stage_inputs.approval` | The newest stamp's `commit`, `at` and `review`, or `null`. |
| `stage_inputs.runs[]` | `step`, `state` (`open`, `finished`, `abandoned`, `skipped`), `workflow`, `args_hash` (`""` when unset), `run_id`, `session`, `skip_reason`, `outcome` (a string, or `null`), `reason`. |
| `stage_inputs.check` | `errors`, `warnings` and `classes`, or `null` with no `tasks.toml`. |
| `counts` | Totals for `decisions` (`surfaced`, `vetoed`, `agent_assumed`, `one_way`), `contracts`, `tasks` by status, `specs`, `milestones` (`deferred`, and `dropped` for those dropped and holding no row), `runs`, `handovers` (`undone`), `approvals`, `changes`. |
| `milestones[]` | `id` with `serves` and `support`, each only when recorded. Leaves out a milestone `counts` calls `dropped`; the key is absent when none is left. |
| `open_items` | `unanswered_decisions`, `open_runs`, `undone_handovers` (each with `id`, `reason`, `action`, `when`, `done_when`, `source_task`), `tasks_without_spec`, `failed_tasks`, `parked_tasks`, `deferred_milestones`. `open_runs` lists one step per row still open, so finished, abandoned and skipped rows are excluded. `deferred_milestones` holds `{id, reason}`, plus `serves` and `support` when recorded. |

The human view's run line shows `abandoned (<reason>)`, and `, outcome <value>` on a run finished with
an outcome.

## `plan task-check`

Runs one task's own checks through the list runner and records `task-result.json` under
`.implement-runs/<slug>/checks/task-<id>/`; writes no flow store. Its flags, list and outcomes are
[plan-task-check.md](plan-task-check.md).

## `plan probes`

Emits and records the acceptance and premise probes; its flags, scripts and verdicts are [plan-probes.md](plan-probes.md).

## `plan stage`

Where the plan stands, computed from the stores and never stored: its stages, `next` hints, blockers,
open-run rule and output keys, `review_delta` among them, are
[plan-engine.md](plan-engine.md#plan-stage).

## `plan gate`

The approval screen's data, one object with an array per item, in the order they are shown. `--rows`
only re-roots the row options, so it does not select an array: read one with
`plan gate --slug <slug> --rows stops --lines`, which prints the rest of the object as the first line
(the header) and then one `stops` row per line.

```bash
tomlctl plan gate --slug <slug>
```

| Key | Row fields | Holds |
|---|---|---|
| `assumptions` | `id`, `decision`, `class`, `why`, `binds`, `door`, `surfaced`, `evidence`, `if_false`, `revisit_if` | `agent-assumed` decisions, grouped by `class` in vocabulary order with unclassed ones last, and within a class ranked by how many entries they bind. `class` is `null` when unset. |
| `one_way_doors` | `id`, `decision`, `provenance`, `revisit_if` | Every one-way decision, whatever its provenance. |
| `risks` | `kind`, then `detail`, or `id`, `severity`, `target`, `summary` | `kind = "skip-reason"` for each `[[run]]` of step `review` with a skip reason, then `kind = "review-finding"` for each open critical or major defect and each open re-check finding, then one `kind = "review-delta"` row with `targets`, the records changed since the last finished review run that covered them, when there are any. A missing `severity` or `target` reads `""`. |
| `task_mix` | `files`, `executor`, `tasks` | Row counts by file-count bucket (`1`, `2-3`, `4+`) and spec `executor`. A row with no files counts as `1`, and one with no spec under an empty executor. |
| `review_edits` | `id`, `target`, `tier`, `by`, `summary` | Each plan finding review applied: decisions first, then user, cited and mechanical. |
| `milestones` | `id`, `goal`, `serves`, `support`, `state`, `reason` | Every milestone in store order, with the success criteria it serves and what kind of support work it is, `[]` and `""` when unset. `state` is its `elaboration`: `upfront`, `deferred`, `elaborated` or `dropped`. `reason` is why a deferred one waits, `""` for any other. |
| `deferred_milestones` | `id`, `reason` | Milestones with `elaboration = "deferred"`. |
| `stops` | `kind`, `milestone`, `command` | Each milestone gate (`kind = "gate"`). |
| `handovers` | `id`, `reason`, `action`, `when`, `done_when`, `source_task`, `blocks` | Each undone handover. An unset `reason` reads `null`, and `blocks` reads `[]` when it holds no task back. |
| `gate_lists` | `milestone`, `commands`, `proofs` | Per milestone, how many commands its [gate list](plan-engine.md#plan-emit-gate-list) runs and how many accept checks a suite gate's results prove instead, from that same list. |

`ok` is always `true`. `milestones`, `stops` and `gate_lists` leave out a dropped milestone, unless a
row has joined it since the drop.

## `plan approve`

Checks the preconditions, then stamps the approval and activates the flow.

```bash
tomlctl plan approve --slug <slug> --review skipped-low-risk --reason '<text>'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--review` | `ran` \| `skipped-low-risk` \| `skipped-flag` | How plan review was settled. | required |
| `--reason` | text | Why review was skipped; both skips need it. | `""` |
| `--amend` | — | Append a new approval after a user-agreed change to intent. Needs a prior approval; without it, an approved plan is refused. | off |
| `--waive-review-delta` | text | With `--review ran` on a first approval, approves despite plan records changed since the last finished review run that covered them, and records the reason as the approval's `delta_waiver`. A blank reason is refused. Without it, that delta refuses the approval; `--amend` reports the delta and never refuses it. | none |

Each precondition is a `kind=validation` refusal, and nothing is written until all pass:

- Without `--amend`, no run is open. The refusal names the open steps and the oldest one's
  `relaunch step <s> or plan run abandon --step <s> --reason <why>` choice. `--amend` does not refuse an
  open run, because it runs at the `running` stage, where an open run may be live execution.
- Every surfaced decision is answered, meaning no longer `agent-assumed`.
- No decision is both `door = "one-way"` and `agent-assumed` while unsurfaced. The refusal reads
  `one-way decisions agent-assumed and never surfaced: <ids>; surface each to the user with plan decide`.
  A one-way decision the user stated or confirmed, or one surfaced, does not count here.
- `plan check` reports no error. Under `--amend`, `plan/brief-changed` does not count.
- `--review ran` needs a `[[runs]]` row in `review.toml` with `family = "plan"`, a non-empty
  `finished` and no `recheck_milestone`, since a run on one milestone is not the review of the plan. The refusal reads `` `--review ran` refused: <reasons joined by "; "> `` and names ids for:
  no finished plan-family run, an unfinished plan-family run, an open user-tier or question-tier finding, or an applied
  `spec.accept` edit whose entry has no probe.
- Without `--amend`, the flow's `status` is `draft` or `in-progress`.
- `git status` reports nothing for `.claude/flows/<slug>/tasks.toml` and `plan.toml`, for
  `docs/flows/<slug>/brief.md`, and for everything under `docs/flows/<slug>/design/`, ignored and
  untracked files included, since the stamp names a commit that must hold the plan. An untracked,
  modified or ignored design file is refused like the others. `notes/` is not part of the check, and
  a flow with no `design/` passes. In a clone whose tracking mode is `local` (see `flow tracking`)
  an ignored file does not count, since those files are never committed there, and the stamp names
  the code base the plan was approved against; a modified or untracked one is still refused.

The writes then land in this order, with no transaction across them. The stamp goes last, so a failure
partway leaves a plan with no new approval, which a re-run can still approve.

1. Backlog items the rows' `closes` links name, for rows that exist, are promoted to this flow. Only
   items still open move; the rest are reported under `skipped_stale`.
2. Unless amending, the active-flow registry gains the flow, with the held binding.
3. The task store gets `audit = true`. From here on, plan fields change only through the audited
   verbs, each writing a `[[changes]]` row.
4. Unless amending, `context.toml` moves to `status = "in-progress"`, its `updated` is refreshed, and
   it takes the held branch and scope.
5. `[[approval]]` is appended, with `HEAD` and the brief's digest.

`--amend` leaves `status`, the binding and the registry as they are, and the earlier stamp stays. These
writes land after the commit the stamp names. The verb reports the status transition and appends no
run record.

```json
{"ok":true,"commit":"<sha>","transition":{"from":"draft","to":"in-progress"},"promoted":["B-1"],"skipped_stale":[]}
```

## `plan close`

Marks a flow whose milestones are all done and committed, empty or dropped, `complete` in `context.toml`
(refreshing its `updated`), drops it from the active-flow registry, and warns about review findings
and backlog claims still open on it. Warnings never block the close.

```bash
tomlctl plan close --slug <slug>
```

It takes only `--slug` and the write bundle. It is refused with `kind=validation` when the flow has
no `plan.toml`, or when a milestone is none of `done`, `empty` and `dropped` in `plan emit schedule`'s
reading, naming that milestone, its state and how many rows are not done. A flow already `complete`
closes again without rewriting `context.toml` or gathering backlog warnings, and reports
`already_closed`.

```json
{"ok":true,"slug":"<slug>","status":"complete","already_closed":false,"deregistered":true,"warnings":[{"kind":"findings","status":"open","ids":["F3"]},{"kind":"backlog","bucket":"stalled","ids":["B-0be00001"]}]}
```

`deregistered` is whether the registry held the flow before the close. `warnings` holds one entry
per review-store finding status (`unverified`, `open`, `scheduled`) that has findings, and one per
backlog bucket (`unlinked`, `stalled`, `in-progress`) that holds claims on the flow, each with its
ids.

## `plan drift`

The files changed since the newest approval by commits the plan does not own, against the tasks still
to run, are [plan-engine.md](plan-engine.md#plan-drift).

## `plan emit`

The leaves that build what the execution engine passes on, or check a run against the stores; their
flags and output are [plan-engine.md](plan-engine.md#plan-emit).

The finding classes `plan check` reports are in [plan-check.md](plan-check.md#check-classes).
