# tomlctl — backlog pickup queue

The `tier` field, the focus queue, the two verbs that read and maintain it, and `backlog cluster`
and `backlog compact` with the duration grammar. The rest of the
`backlog` group is in [backlog.md](backlog.md); `tier` is set with `backlog edit` ([backlog-edit.md](backlog-edit.md)).

## Contents

- [The `tier` field](#the-tier-field)
- [Queue semantics](#queue-semantics)
- [`backlog next`](#backlog-next)
- [`backlog focus`](#backlog-focus)
- [`backlog cluster`](#backlog-cluster)
- [`backlog compact`](#backlog-compact)
- [Duration grammar](#duration-grammar)

## The `tier` field

`tier` says who may pick a row up: `lite`, `deep` or `human`. Any other value is refused with
`kind=validation`. It is optional, survives every status transition, and is set with
`backlog edit --tier` (or in a `backlog add` payload) and removed with `--clear-tier`.

The strict filter is the global `--where tier=<T>`, which keeps only rows tiered `T`. `backlog next --tier T` is the lenient form: it also keeps untiered rows.

Captures stamp `created` and `last_seen` as UTC `Z` datetimes, so same-day rows order. A bare-date `--where created=<date>` matches every row stamped that day on the query-engine verbs (`backlog list`, `items list`). It does not apply to `backlog next`, whose output is a JSON row report where a date stays a plain string.

## Queue semantics

The queue is the live (`open` or `promoted`) rows carrying `focus`, ordered by `(focus, id)`. A row's position (1..N) is its index in that order, computed at read time and never stored; gaps in `focus` are allowed. `focus` is a TOML integer of at least 1, and is refused on a `parked`, `dismissed` or `resolved` row. Parking, resolving or dismissing a row drops its `focus`; promoting keeps it.

`focus` is owned by `backlog focus`: `backlog add` drops it from a payload and `backlog edit` refuses it.

## `backlog next`

Prints the rows an agent should pick up next.

```bash
tomlctl backlog next --tier lite --fill
tomlctl backlog next --tier deep
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--tier` | `lite`, `deep`, `human` | Drop rows whose `tier` is set to another tier; untiered rows pass. | all tiers |
| `--fill` | — | Append every unqueued `open` row whose `need` is `ready` or unset, oldest first by `created`. | off |
| `--verify-integrity` | — | As on `show`. | off |
| `--strict-read` | — | As on `show`. | off |

The output is a bare array of full stored rows. First come the `open` queued rows in queue order, each with an added `position` (its position in the whole live queue); then, with `--fill`, the unqueued `open` rows with no `position`. `promoted` and `parked` rows never appear, and neither does a row whose `need` is `waiting`, queued or not.

## `backlog focus`

Maintains the queue in one write under the store lock.

```bash
tomlctl backlog focus B-a1b2c3d4,B-1a2b3c4d
tomlctl backlog focus B-a1b2c3d4 --at 1
tomlctl backlog focus B-a1b2c3d4 --remove --dry-run
tomlctl backlog focus B-a1b2c3d4 --up
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids, comma- or space-separated | Rows to act on. `--up` and `--down` take exactly one. | — |
| `--at` | K | Queue position (1-based) the new rows enter at; later rows shift down. Past the end clamps to the bottom; 0 is refused. | bottom |
| `--remove` | — | Drop the rows from the queue. The gap stays; nothing renumbers. | off |
| `--up` | — | Swap the one row with its upper neighbour. | off |
| `--down` | — | Swap the one row with its lower neighbour. | off |
| `--dry-run` | — | Emit the envelope with `dry_run: true`; touch neither file nor sidecar. | off |

At most one of `--at`, `--remove`, `--up`, `--down` per call. Adding an already queued row is refused (move it instead). An id no item ever had is refused with `kind=not_found`, and a compacted one with `kind=validation`. When the queue holds a duplicate `focus` value it is first renumbered 1..N, and those rows appear in `changed`.

```json
{"ok":true,"applied":["B-a1b2c3d4"],"skipped_stale":[],"changed":[{"id":"B-a1b2c3d4","before":null,"after":3}],"queue":["B-1a2b3c4d","B-a1b2c3d4"]}
```

`changed` lists every row whose `focus` moved, shifted neighbours included; `queue` is the resulting queue's ids in order.

## `backlog cluster`

Read-only. Groups items into candidate work scopes across three independent views, never
blended into one score.

```bash
tomlctl backlog cluster --by area --min-size 2 --min-shared-tags 2
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--by` | `area` \| `tags` \| `relations` \| `all` | Which views to emit. | `all` |
| `--min-size` | integer | Smallest group the area view will emit; a smaller group collapses upward to a shorter path prefix. | `2` |
| `--min-shared-tags` | integer | Tags two items must share before the tags view groups them; groups then merge transitively. | `2` |
| `--per-tag` | — | Emit one tags-view group per individual tag instead of merging shared-tag groups transitively; an item carrying two tags appears in both. Ignores `--min-shared-tags`. | off |
| `--all-statuses` | — | Cluster every item rather than only `open` ones. | off |

The `relations` view is connected components over the typed edge set and consults neither
threshold. Output carries one key per requested view; a view not requested is absent, not
empty:

```json
{"area":[{"key":"server/src/pty","reason":"shared path prefix server/src/pty","size":3,
          "item_ids":["B-a1b2c3d4","B-1a2b3c4d","B-9f8e7d6c"],
          "kinds":["defect","debt"],"areas":["server/src/pty"]}],
 "tags":[],"relations":[]}
```

`reason` is prose for a reader, not an enum: `shared path prefix <key>` or `no area recorded`
(area view), `share tags <key>` (tags view), `share tag <key>` (`--per-tag`), and
`linked by relates-to/duplicates/supersedes edges` (relations view). Branch on the view key
and `key`, never on `reason`.

The default tags view merges transitively, so it cannot answer "which items carry `ci`";
`backlog cluster --by tags --per-tag` does — one group per tag, still dropping groups of fewer
than two. Both forms emit under `tags`, but the default `key` is a `+`-joined tag *set*
(`"ci+windows"`) and the `--per-tag` one a single tag (`"ci"`). `--rows tags` reads either as rows.

## `backlog compact`

Folds terminal rows — `resolved` and `dismissed` — out of `[[backlog]]` into `[[compacted]]`.
Live rows, `open` and `promoted`, and `parked` rows are never folded regardless of age: a
`promoted` row is a claim on a flow that is still owed, and folding it would make `check` answer
`previously-resolved` for undelivered work. A dead item should therefore be dismissed, and a
dead claim reopened or dismissed, rather than left to rot.

```bash
tomlctl backlog compact --older-than 90d --dry-run
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--older-than` | duration | Whole days between a row's terminal date and today. See [Duration grammar](#duration-grammar). | `90d` |
| `--dry-run` | — | Emit the plan; touch neither file nor sidecar. | off |

The comparison is **strict**: a row dated exactly `today - threshold` stays. A terminal row
whose date is missing or unreadable is left in place with a stderr note — the sweep runs
unattended, where one bad row must neither vanish nor stop the run. A sweep that folds nothing
skips the write entirely, leaving the store and its sidecar byte-identical, and a sweep that
finds no store leaves none behind.

A folded row keeps `promoted_to` and `resolved_flow` when it carried them, and its
`fingerprints` and `problem`, so `check` still answers from it. Nothing here touches an
evidence directory: a folded row keeps its id and id resolution reads both arrays, so the
drop-box stays reachable.

```json
{"ok":true,"compacted":4,"remaining":37,"path":".claude/backlog.toml"}
{"ok":true,"dry_run":true,"would_change":{"kind":"compact","compacted":4,"remaining":37,"ids":["B-a1b2c3d4"]}}
```

### Duration grammar

`--older-than` takes `<n>{s|m|h|d|w}`: seconds, minutes, hours, days or weeks. A bare
number and an unknown suffix are both rejected with `kind=validation`.
