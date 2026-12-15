# Backlog

## The row

`.claude/backlog.toml` is at `schema_version = 2`. A row keeps its present keys except as listed.

| Key | Meaning |
|---|---|
| `id` | Minted once from the first wording. Never changes |
| `fingerprints` | Replaces `dedup_id`. A list of 16-hex digests over `area` and the normalised `summary`; the first is the birth wording, the rest are later corrections and sightings |
| `kind` | What it is: `defect`, `debt`, `direction`, `question` or `unsorted` |
| `need` | What it needs next: `ready`, `decision`, `investigation` or `waiting`. Absent until someone has sorted the item |
| `waits_on` | What a `waiting` item waits for, in words. Present exactly when `need` is `waiting` |
| `problem`, `proposal`, `value`, `settled_by` | Replace `context`. What is wrong or missing, with any workaround; what to do about it; why it is worth doing; what would settle it. Each optional and left out when empty |
| `taken` | The date the user accepted a direction. Cleared by dismiss, park and reopen |
| `status` | Gains `parked`, which owns `parked` (its date) and `park_reason` |

An item is **unsorted** when its `kind` is `unsorted` or it has no `need`. A kind outside the vocabulary is stored as `unsorted` with an advisory, as an unknown kind was stored as `other`.

One table in `fields.rs` describes every row field: its name, its shape (text, list, or one of a vocabulary), who writes it (edit, triage, focus, relate, or minted), whether it is prose searched by default and scanned for credentials, and whether compaction keeps it. Add, edit, the payload check, grep, the evidence audit and compaction read that table rather than listing fields.

## Identity

- A new id is derived from the birth fingerprint as today, so two worktrees capturing the same wording still agree, and widens further while the id is already taken by any live or compacted row.
- A row is known by any of its fingerprints. `add` folds onto it by any of them.
- Correcting `summary` or `area` appends the new fingerprint. When another row already holds it, the edit is refused and names that row.
- `kind` is in no fingerprint.

## Conversion

`convert.rs` is the only code that knows the old format, and can be deleted whole one day. Its core is one pure function from a version 1 document to a version 2 document. A store with no `schema_version` or with 1 is converted when it is read, in memory; a verb that writes then persists the converted document. The same function converts any row still in the old shape inside a version 2 document, which an older binary or a merge with an unconverted branch can leave there; a version 2 document with no such row comes back unchanged. A version above 2 is refused, naming `cargo xtask install tomlctl`. The layout stamp is not touched.

Before the first converted write, the original bytes are copied to `backlog-backup/backlog.v1.<UTC stamp>.toml` under the repository's git common directory, where they are never committed and survive a clean. Outside a git repository, the copy goes to `.claude/backlog-backup/`. When the copy cannot be made, the write is refused and the store is left as it was. To go back to an older tomlctl, which reads a version 2 store without refusing it, first restore that copy over the store and delete its sidecar; items captured since the conversion are not in the copy.

The writing verb's envelope carries `converted: {rows, unsorted, backup}`; a read says nothing.

| Old | New |
|---|---|
| `bug` | `defect` |
| `flaky-test` | `defect`, with the tag `flaky-test` |
| `debt`, `direction`, `question` | the same |
| `annoyance`, `other`, anything else | `unsorted`, with the old kind as a tag |
| `context` | `problem`, whole and unchanged |
| `dedup_id` | `fingerprints`, recomputed |

`need` is never guessed, so every converted live item is unsorted until a triage. Compacted rows convert the same way. Every other key is carried as it is.

## Looking for a known item

`backlog check` answers with one verdict:

| Verdict | When |
|---|---|
| `duplicate-id` | As today |
| `duplicate` | A fingerprint matches, or the normalised summary alone is identical, on an open or resolved row |
| `in-flight` | The same, on a promoted row |
| `parked`, `rejected` | The same, on a parked or a dismissed row, a compacted dismissed row included |
| `previously-resolved` | The same, on a compacted resolved row |
| `read-first` | No exact match, and at least one row scores 0.15 or more by summary trigram |
| `novel` | Nothing scores that high |

`read-first` carries the five best rows by trigram score, best first. A shared area, a shared evidence file and shared tags are shown on a candidate as facts (`shares`), and never decide a verdict or its order. Every candidate carries its `problem`, and the reason it was parked, dismissed or resolved. A probe whose kind is `direction` also gets `directions`: every open, parked and dismissed direction on the same ground, compacted ones included, with its reason, whatever its score.

`backlog seen <id>` records a repeat on the item the caller names: it raises `seen_count`, refreshes `last_seen`, adds evidence and tags, and, given the wording it was met under, adds that fingerprint, so the same wording is found exactly next time. It changes no status.

## Directions

`backlog triage` gains `--take`, which leaves the item open, sets `need = ready` and stamps `taken`, and `--park --reason`. Both work on any kind. `--take` starts from `open` or `parked` and `--park` from `open`; any other status is refused, naming `--reopen`, so a promoted item never loses its flow unnoticed. `--reopen` returns a parked item to open. A parked item is not live: it leaves the queue, is not offered for pickup, and is never compacted.

## Ground

`backlog list --touching <path>` (repeatable) keeps items whose area is the path, contains it or lies under it, or whose evidence names a file that is. An empty area matches nothing. `--need <n>` and `--unsorted` filter on sorting. `backlog next` skips `waiting` items, and its `--fill` adds only items that are `ready` or unsorted.

## Setting fields

`backlog add` and `backlog edit` both take `--set <field>=<value>` and `--set-file <field>=<path>` for any content field, beside `--json` and `--ndjson`. There is no separate flag per new field.

A capture's `capture_kind` in the inputs store is only a hint, so that store goes on accepting the old names beside the new ones, stored as written, for good. Whoever mints the item settles its kind.

## The window between the milestones

Through milestone A, text in other skills, and sessions already running in other repositories, still say `--context`, `--context-file`, a `context` key and the old kind names. `add`, `add-many` and `edit` take each as its new spelling (`context` as `problem`, kinds by the table above) and say so in `advisories`, and `list --kind` reads an old name as its new one, as `list --grep-field` reads `context` as `problem`. The verdicts of `backlog check` do change in milestone A, and that text knows none of `read-first`, `parked` and `rejected`, so through milestone A `check` says on stderr what each asks: read the candidates before adding, or do not add. Milestone B's last code task removes all of these.
