# tomlctl — backlog get, edit, seen and batch triage

The row-only read, the content-field write, the sighting of a known item, and the row shape of
`backlog triage --ndjson`. The rest of the `backlog` group is in [backlog.md](backlog.md).

## Contents

- [`backlog get`](#backlog-get)
- [`backlog edit`](#backlog-edit)
- [`backlog seen`](#backlog-seen)
- [`backlog triage --ndjson`](#backlog-triage---ndjson)

## `backlog get`

The stored row alone: no `item` wrapper, no `evidence` listing, no `neighbours`. Reach for it
when only the fields matter; `backlog show` is the call that adds the neighbourhood.

```bash
tomlctl backlog get B-a1b2c3d4
tomlctl backlog get B-a1b2c3d4,B-1a2b3c4d --get status
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids, comma- or space-separated | Rows to print. At least one required. | — |
| `--verify-integrity` | — | As on `show`. | off |
| `--strict-read` | — | As on `show`. | off |

One id prints the row object; several print an array in the order given, duplicates dropped.
An unknown id fails the whole call with `kind=not_found` before anything prints.

## `backlog edit`

Corrects what an existing capture says and how it is sorted: `summary`, `area`, `kind`, `need`,
`waits_on`, `problem`, `proposal`, `value`, `settled_by`, `tags`, `evidence`, `origin`, `flow`,
`base_sha` and `tier`. One id with field flags, or `--ndjson` for a row per id. The id never
changes, and the item is still found by its earlier wordings.

```bash
tomlctl backlog edit B-a1b2c3d4 --set-file problem=<staged-file> --add-tag pty --remove-tag wip
tomlctl backlog edit B-a1b2c3d4 --set need=waiting --set waits_on="the vendor's next release"
tomlctl backlog edit B-a1b2c3d4 --set kind=debt --clear proposal
tomlctl backlog edit B-a1b2c3d4 --add-evidence "server/src/pty/spawn.rs:214" --dry-run
printf '%s\n' '{"id":"B-a1b2c3d4","origin":"implement"}' '{"id":"B-1a2b3c4d","tags":["ci","windows"],"need":"decision"}' | tomlctl backlog edit --ndjson -
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | id | Row to edit. Required unless `--ndjson` is given; conflicts with it. | — |
| `--set` | `FIELD=VALUE`, repeatable | Set any field this verb covers. A list field takes a comma-separated list that replaces the stored one. Setting `need` to anything but `waiting` clears `waits_on`. A field given twice in one call, by whichever flags, is refused. | none |
| `--set-file` | `FIELD=PATH`, repeatable | As `--set`, the value read from a file (`-` is stdin); pass agent-written wording this way, since a backtick or `$(…)` inside a quoted shell argument executes. | none |
| `--clear` | field, repeatable | Clear a field: a cleared `kind` is `unsorted`, a cleared `area` is empty, and `summary` cannot be cleared. | none |
| `--tags` | `a,b` | Replace the whole tag set. | none |
| `--add-tag` | text, repeatable | Add a tag. | none |
| `--remove-tag` | text, repeatable | Remove a tag. | none |
| `--evidence` | ref, repeatable | Replace the whole `evidence` list. | none |
| `--add-evidence` | ref, repeatable | Add an evidence ref. | none |
| `--origin` | text | Replace `origin`. | none |
| `--flow` | slug | Replace `flow`. | none |
| `--base-sha` | sha | Replace `base_sha`. | none |
| `--tier` | `lite`, `deep`, `human` | Set the pickup tier ([backlog-queue.md](backlog-queue.md#the-tier-field)). Conflicts with `--clear-tier`. | none |
| `--clear-tier` | — | Remove `tier`. | off |
| `--ndjson` | path, `@<path>` or `-` | One edit per line. Conflicts with the positional id and every field flag above. | — |
| `--dry-run` | — | Emit the envelope with `dry_run: true`; touch neither file nor sidecar. | off |

Each `--ndjson` row is `{id, <content field>?, add_tags?, remove_tags?, add_evidence?}`, where a
content field is any of those above; a `tags` or `evidence` array replaces the stored one, and
`add_tags`, `remove_tags` and `add_evidence` amend it as the matching flags do. A `null` value
clears a field. A row naming nothing but `id`, or an id an earlier row already named, is
refused before the write.

A wording another item holds is refused, naming that item. Any other field is refused with
`kind=validation`, naming the verb that owns it:

| Field | Owner |
|---|---|
| `status` and the triage fields (`taken`, `promoted*`, `parked`, `park_reason`, `dismissed`, `dismiss_reason`, `resolved*`, `resolution`, `reopen_rationale`) | `backlog triage` |
| `related`, `duplicate_of`, `supersedes` | `backlog relate`, whose `--remove` takes an edge off |
| `focus` | `backlog focus` |
| `created`, `last_seen`, `seen_count`, `id`, `fingerprints` | minted; never edited |

The batch is validated whole before the write and is all-or-nothing. `last_updated` is stamped
only when a row changed.

```json
{"ok":true,"path":".claude/backlog.toml","rows":[{"id":"B-a1b2c3d4","changed":true}],"advisories":[]}
```

`advisories` holds one line per written prose, tag or evidence value that reads as a
credential or a machine-local path, led by the row's id and also printed to stderr, as on
`backlog add`; it never blocks the write.

## `backlog seen`

Records that a known item was met again: raises `seen_count`, refreshes `last_seen`, and adds
evidence and tags. Its status, summary and area stay as they are, and a compacted item is
refused. One id with flags, or `--ndjson` for a row per repeat; all rows apply in one write, or
none do.

```bash
tomlctl backlog seen B-a1b2c3d4 --evidence "server/src/pty/spawn.rs:301" --tag pty
tomlctl backlog seen B-a1b2c3d4 --summary-file <staged-file> --area server/src/pty
printf '%s\n' '{"id":"B-a1b2c3d4","summary":"conpty spawn broken on windows"}' | tomlctl backlog seen --ndjson -
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | id | Item met again. Required unless `--ndjson` is given. | — |
| `--summary` / `--summary-file` | text / path | The wording the problem was met under. The item is found by that wording from then on; a wording another item holds is refused, naming that item. | none |
| `--area` | repo path | Where that wording was met; needs `--summary` or `--summary-file`. Omit for the item's own area. | item's area |
| `--evidence` | ref, repeatable | Add an evidence ref. | none |
| `--tag` | text, repeatable | Add a tag. | none |
| `--ndjson` | path, `@<path>` or `-` | One repeat per line, `{id, summary?, area?, evidence?, tags?}`. | — |

```json
{"ok":true,"path":".claude/backlog.toml","rows":[{"id":"B-a1b2c3d4","seen_count":2}],"advisories":[]}
```

Use `seen` when `check` answered `read-first` and one candidate is the same problem; `add
--on-duplicate bump` does the same for a wording that already is the item's.

## `backlog triage --ndjson`

The batch form of `backlog triage`: a transition per row, so one call can resolve some rows,
dismiss others and promote a third. The flag table is in [backlog.md](backlog.md#backlog-triage).

```bash
printf '%s\n' '{"id":"B-a1b2c3d4","resolve":"fixed in the spawn path"}' '{"id":"B-1a2b3c4d","dismiss":"duplicate of B-a1b2c3d4","expect_status":"open"}' | tomlctl backlog triage --ndjson -
```

Each row is `{id, resolve|dismiss|promote|reopen|park: <companion>, expect_status?}` or
`{id, take: true, expect_status?}` with exactly one mode key. The companion is the resolution
text, the dismiss reason, the promote target slug, the reopen rationale or the park reason.
A `take` or `park` row on an item at the wrong status is refused as the flag form is. `reopen` may instead be `true` with a `rationale` key; that form is
refused beside any other mode key. A duplicate id, two mode keys or an unknown key is refused
before the write.

`--expect-status` is each row's default `expect_status`. Rows whose status has moved are left
untouched and reported under `skipped_stale`. All other rows apply in one write, or none do.
`--dry-run` is accepted only with `--ndjson`. Per-row `--external` and `--allow-closed` are
not supported. A flag-form call that names no mode is refused with `kind=validation`.

The envelope is the id-list one (`ok`, `transition`, `ids`, `path`, `advisories`, plus `applied` and
`skipped_stale` when expectations are given), with `transition: "mixed"` when the rows differ
and a `rows` array:

```json
{"ok":true,"transition":"mixed","ids":["B-a1b2c3d4","B-1a2b3c4d"],"path":".claude/backlog.toml",
 "rows":[{"id":"B-a1b2c3d4","transition":"resolve"},{"id":"B-1a2b3c4d","transition":"dismiss"}],"advisories":[]}
```

A `promote` row carries the stored `to` in its `rows` entry.
