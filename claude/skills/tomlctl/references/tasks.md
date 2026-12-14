# tomlctl — tasks reference

The flag surface of the `tomlctl tasks` group, which reads and writes
`.claude/flows/<slug>/tasks.toml`: a per-flow task DAG with its milestones, specs and audit trail
beside it. The store is canonical — there is no plan document behind it — and every byte of it is
written by a verb. Every verb resolves its store through one shared target group
(`--slug` or `--file`) and emits JSON on stdout. What the fields *mean*, which verb an engine
reaches for, and the rules binding the plan, implement, review and apply engines are the
`flow-contract-task-store` skill's job (`claude/skills/flow-contract-task-store/SKILL.md`); this
file is the flag and output surface of the read verbs, and of what every verb shares.

## Contents

- [`tasks show`](#tasks-show)
- [`tasks list`](#tasks-list)
- [`tasks edges`](#tasks-edges)
- [`tasks ready`](#tasks-ready)
- [`tasks closure`](#tasks-closure)
- [`tasks check`](#tasks-check)
- [`tasks snapshot`](#tasks-snapshot)
- [Store target](#store-target)
- [The `check` finding classes](#the-check-finding-classes)

The four mutating verbs — `add`, `add-many`, `update`, `remove` — are
[tasks-write.md](tasks-write.md). The store's own half — its keys and `[[items]]` fields, `ref`
derivation, the graph products recomputed on every read, the 512-node cap, the snapshot
envelope and the frozen contracts — is [tasks-store.md](tasks-store.md).

Every mutating verb carries the shared write bundle — `--allow-outside`, `--no-create`,
`--no-write-integrity`, `--strict-integrity`, `--verify-integrity` — and every read verb
(`show`, `list`, `edges`, `ready`, `closure`, `check`, `snapshot`) the read
bundle, `--verify-integrity` and `--strict-read`. A missing store is `kind=not_found` either
way; `--strict-read` makes that hold under `--verify-integrity` too, by checking before the
sidecar does.
A `--slug` target lands inside the `.claude/` containment guard, so none of these needs
`--allow-outside`; a `--file` target outside `.claude/` does, on the write verbs.
Every verb also takes the global
`--error-format text|json`; see [flow.md](flow.md#error-format---error-format-json) for the
JSON envelope and its `kind` taxonomy. The global output options — `--select`, `--limit`,
`--lines`, `--get`, `--template`, `-q`, `--rows`, `--header`, `--where*`, `--omit`,
`--max-chars` — shape any verb's stdout; see
[Output options](../SKILL.md#output-options).

## Output fields

Each verb's `| Key |` table names the keys of the JSON it prints on stdout: `a[].b` is key `b`
of each element of array `a`, and `[].b` the same for an array printed bare. A key listed with
no condition is always present, an empty list as `[]`. The tables are not closed schemas — keys
may be added without changing existing ones — so select the keys you need and branch on `ok`
or a documented count. `check` reports findings in one [shape](#finding-shape).

## `tasks show`

```bash
tomlctl tasks show <id-or-ref> --slug <slug> --with body,files,deps
tomlctl tasks show 3,7,12 --slug <slug> --get status
tomlctl tasks show 3,7 --slug <slug> --with absent --select id,absent --lines
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids or refs, comma- or space-separated | Tasks to print. At least one. An all-digit value is an id; any other is a ref, also taken as `task:<ref>` or `task:<ref>.acceptance`. | — |
| `--with` | comma-separated, repeatable | `summary`, `body`, `files`, `spec`, `deps`, `dependents`, `absent`. A clap `value_enum`: an unknown part exits `2` with usage prose naming it and listing the valid set, **outside** the `--error-format json` envelope — not the exit-`1` `kind=validation` error `--effort` and `--status` raise. | `summary` |

One id prints that row's object. Several print an array of those objects in the order given,
with `--with` applied to each, so the global `--get`, `--select` and `--lines` work per row;
a row named twice, by id or by ref, prints once, at its first position.
An unknown id or ref errors with `kind=not_found` and fails the whole call, whichever position
it holds. Only `dependents` builds the graph, so a store with a cycle or a dangling edge still
shows its rows under every other part.

`--with` only sets the shape when nothing is projected. Each path a `--select`, `--get`,
`--template` or `--rows` names adds the part that prints its first segment, and adds `summary`
too when `--with` was not given: `--select id,detail` prints `detail` with no `--with body`,
and `--with body --select status` prints `status`. An `--omit` path naming a part
(`--omit body`), or a key of a part the call does not print, has nothing to drop and is
accepted rather than refused; a key the row does carry is dropped as usual. With no
projection flag the output is unchanged.

The ids are positional. A hidden `--id` flag (also spelt `--ids`) is accepted for the
spelling agents guess, takes the same comma-separated list, and is appended after the
positional ids; it is not listed in `--help`, so write the ids positionally. Every other
`tasks` verb takes numeric ids only.

| Key | Value | Meaning |
|---|---|---|
| `spec` | object | The `spec` part: the row's `[[specs]]` entry (`outcome`, `constraints`, `accept`, `premises`, `means`, `design`, `precedent`, `executor`); the key is absent when the row has no spec. |
| `id` | id | Always emitted, whatever `--with` selects, so a fetched row can be matched back to the id that was asked for. |
| `ref`, `title`, `effort`, `status`, `checkpoint`, `needs`, `coupling` | row fields | The `summary` part; field meanings are the [store's](tasks-store.md#store-shape). |
| `files` | paths | Under `summary` or `files`. |
| `file_notes` | object | The `files` part: each claimed path carrying a `[[file_notes]]` entry, mapped to its note; `{}` when none does. |
| `new_files`, `deleted_files` | paths | The `files` part: the paths whose note marks a created or a removed file, in `files` order; always present, possibly empty. |
| `action`, `detail`, `acceptance` | text | The `body` part. |
| `deps[]` | summaries | The `deps` part: the `summary` keys of each direct `needs` ∪ `coupling` target, ascending by id. |
| `dependents[]` | summaries | The `dependents` part: the `summary` keys of each transitive successor, excluding the row itself. |
| `absent` | paths | The `absent` part: the row's `files` that do not exist under the repo root (`TOMLCTL_ROOT`, else the git top level), in `files` order; `[]` when every one exists. A path the task declares `(new)` is expected here before it runs. |
| `backlog.closes`, `backlog.refs` | backlog ids | The row's `[[backlog_links]]` entry. Ungated by `--with`; absent from an unlinked row. |

The change kind is derived from the note on read, never stored; the rule is the
`flow-contract-task-store` skill's (`tasks show` in its verb semantics).

`backlog` follows the selected parts, and never appears on a summary nested under `deps` /
`dependents`: it belongs to the row that was asked for.

## `tasks list`

Task rows through the generic query engine — the whole `items list` surface applies, because
the store's array *is* `items`. See [query.md](query.md) for that half: `--where-*` predicates,
`--grep` / `--grep-field`, `--select` / `--exclude` / `--pluck`, `--sort-by` / `--limit` / `--offset`, `--count-by` /
`--group-by`, `--raw` / `--ndjson`, plus the global `--lines`.

```bash
tomlctl tasks list --slug <slug> --where status=pending --select id,ref,files --ndjson
tomlctl tasks list --slug <slug> --count
tomlctl tasks list --slug <slug> --count-by status
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--count` | — | Emit `{"count":N}` instead of the rows. | off |
| `--with` | comma-separated, repeatable | Print each matching row as [`tasks show --with`](#tasks-show) prints it, with the same parts, always as an array. Conflicts with `--count`, `--count-by`, `--group-by`, `--pluck`, `--count-distinct`, `--exclude`, `--distinct`, `--ndjson` and `--raw`. | off |

`--count` joins `--count-by`, `--group-by`, `--pluck` and `--count-distinct` in a
mutually-exclusive group, so a mismatched pair is a parse-time error rather than a silent
collapse to one shape. `[tasks].total` in a flow's `context.toml` is this verb under `--count`.

Without `--with` the rows carry the store keys and no spec. With it, the `--where-*`
predicates, `--grep`, `--sort-by` and `--offset` pick the rows and each is printed in the
`show` shape, so bodies or specs of a filtered set need no id round trip:

```bash
tomlctl tasks list --slug <slug> --where status=pending --with body,spec
```

There `--select`, `--get`, `--template`, `--limit` and `--lines` shape the printed rows, not
the stored ones. A requested path does not add its part as it does on `show`: name the part
in `--with`.

The store carries none of the legacy shortcut flags `items list` accepts. In particular
**`--file` here is the store target, not `--where file=…`** — the one flag whose meaning
differs between the two groups.

| Key | Value | Meaning |
|---|---|---|
| `[]` | rows | The default shape: the matching `[[items]]` rows, keyed as the [store shape](tasks-store.md#store-shape) lists and narrowed by `--select` / `--exclude`; under `--with`, the [`tasks show`](#tasks-show) shape instead. Every other shape is [query.md](query.md)'s. |
| `count` | integer | Under `--count`, the whole output: the number of matching rows. |

## `tasks edges`

```bash
tomlctl tasks edges --slug <slug> --kind overlap
tomlctl tasks edges --slug <slug> --dot
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--kind` | `needs` \| `coupling` \| `overlap` | Restrict to one kind. Omit for all three. A clap `value_enum`, failing exactly as `tasks show --with` does: an unknown kind exits `2` with usage prose, **outside** the `--error-format json` envelope. | all |
| `--dot` | — | Emit Graphviz DOT source on stdout instead of the JSON edge list. Text output, so the global output options other than `-q` are refused with it. | off |

Under `--dot` every task is a node whatever `--kind` selects, so a filtered graph still renders
the whole plan; `coupling` arrows are dashed and `overlap` dotted and undirected.

| Key | Value | Meaning |
|---|---|---|
| `[]` | edges | Grouped by kind in the order below and ascending within each. Replaced by DOT source under `--dot`. |
| `[].kind` | `needs` \| `coupling` \| `overlap` | `needs` and `coupling` come straight off the rows; `overlap` — two rows sharing a file with no directed path either way — is computed, and is the one kind that needs a graph, so it is also the one kind a malformed store cannot answer. |
| `[].from` | id | The prerequisite, so a JSON edge and its DOT arrow read the same way round. For `overlap`, the pair's earlier row in store order. |
| `[].to` | id | The row that waits on `from`; for `overlap`, the pair's later row. |

## `tasks ready`

```bash
tomlctl tasks ready --slug <slug> --in-flight 3,4
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--in-flight` | comma-separated ids | Tasks currently dispatched. A ready row sharing a file with one of them is reported as held, and a row waiting on one stays in `next` rather than `blocked`. | empty |
| `--checkpoint` | checkpoint id | Keeps in `ready`, `held`, `next` and `blocked` only the rows whose `checkpoint` is the id; dependencies outside it still gate. An empty id, or one that neither a `[[checkpoints]]` entry nor any row's `checkpoint` carries, is refused (`kind=validation`). | all rows |

An `--in-flight` id no row carries is refused, as is a cyclic store: Kahn strands a cycle's
members and a stranded task reads in a frontier exactly like one that is merely waiting.

| Key | Value | Meaning |
|---|---|---|
| `ready` | ids, ascending | `pending` rows whose every dependency is `done`, less what `held` names — directly dispatchable. |
| `held[]` | objects, ascending by `id` | Rows otherwise ready that share a file with an in-flight row. |
| `held[].id` | id | The held row. |
| `held[].blocked_on_file` | path | The file it shares. |
| `held[].holder` | id | The in-flight row claiming that file. |
| `next` | ids, ascending | `pending` rows that become ready once the current round — `ready`, `held` and `--in-flight` — lands. |
| `blocked[]` | objects, ascending by `id` | `pending` rows no later wave can reach. |
| `blocked[].id` | id | The stranded row. |
| `blocked[].blocker` | id | The nearest **ancestor** stranding it: one that is neither `done`, nor `pending`, nor named in `--in-flight`. The walk climbs through intervening `pending` rows, so this is the stall itself rather than a pending row between it and the blocked row. |
| `blocked[].blocker_status` | status | The blocker's `status` — `in-progress`, `failed`, `deferred` or `parked`. |

## `tasks closure`

```bash
tomlctl tasks closure --slug <slug> --checkpoint A
tomlctl tasks closure --slug <slug> --task <id> --up
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--checkpoint` | group id | Print a checkpoint group. Conflicts with `--task`. | — |
| `--task` | id | Print one task's walk. Conflicts with `--checkpoint`. | — |
| `--up` | — | Transitive dependencies (ancestors), inclusive. Conflicts with `--down`. | — |
| `--down` | — | Transitive dependents (successors), inclusive. Conflicts with `--up`. | — |

Exactly one mode is required, and `--task` requires a direction. Three shapes clap's pairwise
conflicts cannot catch are refused with `kind=validation`: no mode at all, `--task` with no
direction, and a direction alongside `--checkpoint` — the last is refused rather than ignored.
An unknown checkpoint id errors and names the ids `[[checkpoints]]` does hold.

The two modes print disjoint key sets:

| Key | Value | Meaning |
|---|---|---|
| `checkpoint` | group id | `--checkpoint` mode: the group asked for. |
| `members` | ids, ascending | The rows whose `checkpoint` is the group. |
| `maximal` | ids, ascending | The group's maximal elements — the antichain whose closure is the group. |
| `dependency_closure` | ids, ascending | Everything the group reaches upward. It coincides with `members` exactly when every dependency already sits in an earlier group, which is the case a reader cannot use to tell them apart — so both are reported. |
| `valid_cut` | bool | Whether the union of the group with every earlier one is downward-closed: "committable here", not "self-contained". |
| `task` | id | `--task` mode: the row walked from. |
| `direction` | `up` \| `down` | The direction flag given. |
| `ids` | ids, ascending | The walk, `task` included. |

## `tasks check`

```bash
tomlctl tasks check --slug <slug>
tomlctl tasks check --slug <slug> --in-flight 3,4
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--in-flight` | comma-separated ids | Tasks currently dispatched. A row waiting on one of them is not reported as `dag/stalled-dependency`. Unlike [`ready`](#tasks-ready)'s, an id no row carries is dropped rather than refused — a typo must not empty a class. | empty |

**Exit `1` when any finding is error-class, `0` otherwise** — warnings alone exit `0`. See
[the check finding classes](#the-check-finding-classes) for the full list.

A store holding any `[[backlog_links]]` entry is also joined against `.claude/backlog.toml` for
the `backlog/*` classes; a link-free store never reads it. Under `--file` there is no slug, so
`backlog/claimed-elsewhere` is not raised.

| Key | Value | Meaning |
|---|---|---|
| `ok` | bool | `false` exactly when a finding is error-class — the exit-`1` case. |
| `findings[]` | [findings](#finding-shape) | The store's classes, then the `backlog/*` join, each sorted by `(class, ids)`. |

## `tasks snapshot`

One read of everything a flow viewer renders: the rows, their graph products, the flow's
`plan.toml`, and the hook-written agent records.

```bash
tomlctl tasks snapshot --slug <slug>
tomlctl tasks snapshot --file <path> --verify-integrity
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--file` | see [Store target](#store-target) | The store to read. Its companions `agents.toml` and `plan.toml` are read from the same directory under either flag, and each reads as empty when absent. | — |
| `--verify-integrity` | — | Check `tasks.toml`, and each companion that exists, against its own sidecar before reading. | off |
| `--strict-read` | — | A missing store is `kind=not_found` even under `--verify-integrity`. Companions stay optional. | off |

`tasks` is the row set the global output options act on: under `--lines`, a header line of every
other key, then one task row per line. The verb writes nothing and seeds no absent companion. A cycle, a dangling edge or a store past
the node cap refuses the whole snapshot, as it does `ready`.

| Key | Value | Meaning |
|---|---|---|
| `schema`, `revision`, `slug`, `running_milestone`, `tasks`, `layers`, `frontier`, `edges`, `checkpoints`, `agents`, `milestones`, `changes`, `plan` | envelope | Emitted in this order. Each key's contents, and the `revision` fingerprint a poller compares, are [tasks-store.md](tasks-store.md#the-snapshot-read)'s. |

## Store target

Every verb takes a mutually-exclusive target group:

| Flag | Value | Meaning |
|---|---|---|
| `--slug` | flow slug | Resolves `<root>/.claude/flows/<slug>/tasks.toml`. Must match `^[a-z0-9][a-z0-9-]{0,63}$` — the same rule every flow slug follows, and the only thing keeping the join inside `.claude/flows/`. |
| `--file` | path | Explicit store path, bypassing slug resolution. Still under the write guard on the write verbs unless `--allow-outside`. |

A verb given neither refuses in post-parse validation, so the refusal arrives as a tagged
`kind=validation` error — machine-readable under `--error-format json` — rather than clap usage
prose on stderr.

The root is `TOMLCTL_ROOT` or the git top level.

## The `check` finding classes

| Class | Severity | Raised by |
|---|---|---|
| `dag/cycle` | error | `check` — suppresses every class needing reachability |
| `dag/dangling-ref` | error | `check` |
| `dag/duplicate-number` | error | `check` — `ids` carries the number alone, so the `detail` names the `ref` of every row on it, and rows sharing the `ref` too by 0-based `[[items]]` position and title (hand-edit one row's `id`) |
| `dag/unbuildable` | error | `check` — the graph engine refuses the store for a reason no row scan named; past the [node cap](tasks-store.md#the-512-node-cap) is the live case |
| `dag/unreachable-claim` | warning | `check` — shared file, no directed path either way |
| `dag/stalled-dependency` | warning | `check` — an `in-progress`, `failed`, `deferred` or `parked` row with pending rows behind it; one finding per blocker, `ids` naming the blocker and `detail` its dependents. A blocker named in `--in-flight` raises nothing; never changes the exit code |
| `dag/symbol-without-edge` | warning | `check` — a symbol one row's `Action` introduces (`Add`/`Create`/`export` within three words of a backticked identifier) that another row's body names, with no directed path either way; one finding per pair, `ids` naming both. The edge `coupling` exists for and nothing populates. A markdown-only row introduces nothing, and a name two rows introduce raises nothing against a row already reaching one of them |
| `checkpoint/orphan-task` | warning | `check` — `checkpoint = ""`, or a group id no `[[checkpoints]]` entry declares; one finding per case |
| `checkpoint/invalid-cut` | error | `check` — prefix union not downward-closed; `ids` are the dependencies that must move earlier |
| `files/closure` | info | `check` — backticked paths under `packages/`, `apps/`, `docs/` or `scripts/` that a row's `Action` or `Detail` names and its `files` does not claim; one finding per row. A line carrying `read-only`, `model of`, `pattern` or `cite` is skipped. **Never moves the exit code** |
| `policy/max-parallel-range` | error | `check` |
| `policy/checkpoints-value` | error | `check` — `policy.checkpoints` outside its vocabulary |
| `policy/commit-granularity-value` | error | `check` — `policy.commit_granularity` outside its vocabulary |
| `policy/origin-value` | error | `check` — `policy.origin` neither `plan` nor `default`; only a hand-edited store reaches it |
| `plan/orphan-row` | warning, or **error** when the row's status is not `pending` | `check` — the `detail` names every orphaned `ref`, which `ids` cannot: two orphaned rows sharing a task number collapse to one id |
| `backlog/unknown-id` | error | `check` — a linked id in neither the `backlog` nor the `compacted` array of `.claude/backlog.toml`, through a `closes` or a `refs` link; `ids` names every linking task. A missing backlog reads as empty |
| `backlog/unpromoted` | warning | `check` — a `closes` id whose item is still `open`; `ids` names the closing tasks, and a `refs` link raises nothing |
| `backlog/claimed-elsewhere` | warning | `check --slug` — a `closes` id whose item is `promoted` to neither the slug nor the store's `plan_path`, `\` and `/` compared alike; `ids` names the closing tasks. Never raised under `--file` or in plan mode |
| `backlog/closed` | info | `check` — a linked id whose item is `resolved`, `dismissed` or compacted; `ids` names every linking task. Silent for the expected end state: an item `resolved` with `resolved_flow` naming this flow (the slug, or the store's `plan_path` without `--slug`) and a `closes` task in `resolved_tasks` that is `done` with a `commit`. A compacted item keeps no `resolved_tasks`, so any `closes` task `done` with a `commit` counts |

The four `backlog/*` classes are joined from the store's `[[backlog_links]]` and
`.claude/backlog.toml`, read only when the store holds a link — a backlog that does not parse
then fails the verb. Each linked id raises at most one of them. A link keyed on a `ref` no row
carries — `tasks remove` drops a row's links and `tasks update --ref` re-keys them, so only a
hand edit leaves one — contributes no id to `ids`; its `detail` names the `ref`.

A duplicate id and an edge to an absent task are scanned for *before* any graph is built, which
is what lets one run report every defect instead of dying on the first, and is why either of
them suppresses `dag/unbuildable` rather than doubling it.

`plan/orphan-row` fires only on a store that records a last import, so a store the verbs alone
have written never raises it.

`files/closure` and `dag/symbol-without-edge` are heuristics over a row's prose, and both are
scoped by what an earlier attempt measured. `files/closure` as a gate flagged 80 of 117 path
tokens across 28 tasks — a 68% false-flag rate — because a read-only reference stays off a
task's `files`. What ships is that check narrowed to four path roots, skipping the lines whose
prose marks a reference as read-only, and emitted at `info` so it can never gate.
`dag/symbol-without-edge` reads only spans an introducing verb covers, for the same reason — a
bare path- or identifier-token scan is what measured unusable.

### Finding shape

| Key | Value | Meaning |
|---|---|---|
| `class` | class name | A row of the table above. |
| `severity` | `error` \| `warning` \| `info` | Only `error` moves the exit code; `info` is reserved for a list a reader judges, and `files/closure` and `backlog/closed` are its members here; `plan check` adds `plan/file-only-chain` and `plan/milestone-width`. |
| `ids` | ids | The tasks concerned. Empty for the whole-store classes — `dag/unbuildable` and the four `policy/*`. |
| `detail` | text | The diagnostic, naming what `ids` cannot, such as a `ref`. |
