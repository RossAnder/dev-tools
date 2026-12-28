# tomlctl — backlog reference

The flag surface of the `tomlctl backlog` group and the shape of the store it writes:
`.claude/backlog.toml`, a repo-scoped capture log with a git-ignored evidence drop-box beside
it. Every op resolves the store itself — there is no file argument anywhere in the group, and
no `--json` output flag either, because every op already emits JSON on stdout. When to mint a
row and when not to is the `backlog-capture` skill's job
(`claude/skills/backlog-capture/SKILL.md`); this file is the flag table.

## Contents

- [Reading, searching and editing rows](backlog-recipes.md): output shapes, and printing fields with `--template` instead of a Python pipe
- [`backlog get`, `backlog edit`, `backlog seen` and `triage --ndjson` rows](backlog-edit.md)
- [`backlog add`](#backlog-add)
- [`backlog add-many`](#backlog-add-many)
- [`backlog check`](#backlog-check)
- [`backlog list`](#backlog-list)
- [`backlog show`](#backlog-show)
- [`backlog relate`](#backlog-relate)
- [`backlog triage`](#backlog-triage) — including `--take` and `--park`
- [`backlog reconcile`](backlog-reconcile.md) — joins `promoted` rows to the tasks that close them
- [`backlog next` and `backlog focus`](backlog-queue.md), then [`backlog cluster` and `backlog compact`](backlog-queue.md#backlog-cluster) with the duration grammar
- [`backlog evidence dir`](#backlog-evidence-dir)
- [`backlog evidence audit`](#backlog-evidence-audit)
- [Store shape](#store-shape)
- [Id derivation](#id-derivation)
- [The `check` verdict ladder](#the-check-verdict-ladder)
- [Evidence directories](#evidence-directories)
- [Frozen contracts](#frozen-contracts)

Every mutating op (`add`, `add-many`, `edit`, `seen`, `relate`, `triage`, `focus`, `reconcile`, `compact`) carries the shared write
bundle — `--allow-outside`, `--no-create`, `--no-write-integrity`, `--strict-integrity`,
`--verify-integrity` — `reconcile` included, although it writes only under `--adopt` or
`--apply`. Every read op (`check`, `list`, `show`, `get`, `next`, `cluster`, `evidence audit`,
`evidence dir`) carries the read bundle, `--verify-integrity` and `--strict-read`.
The store lives inside the `.claude/` containment guard, so none of these needs
`--allow-outside`. `backlog evidence dir` carries the read bundle but not the write one: it
reads the store to resolve the id, and the one file it writes is a non-TOML marker, so there
is no sidecar to refresh. Every op also takes the global `--error-format text|json`; see
[flow.md](flow.md#error-format---error-format-json) for the JSON envelope and its `kind`
taxonomy. The global output options ([query.md](query.md)) act on each op's report: the rows
of `add-many` (`rows`), `check` (`candidates`, or `results` under `--ndjson`) and `list`;
`--header` for a row report's header, and `--rows <field>` to read a single object's array as
rows (`backlog show <id> --rows neighbours`).

## `backlog add`

```bash
tomlctl backlog add --summary "conpty spawn intermittently fails with CreateProcessW error 5" --kind defect --area server/src/pty --tag pty --set problem="Empty PATH entry in HKLM; set APP_CHILD_BIN to an absolute path to work around it." --set need=ready --evidence "server/src/pty/spawn.rs:214" --related B-1a2b3c4d --origin implement --flow pty-hardening
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--summary` | text | Hashed, after normalisation, with `area` into the item's first fingerprint. Required unless `--json` is given. | — |
| `--kind` | text | `defect`, `debt`, `direction`, `question` or `unsorted`. Free-form at the parser: any other value, an old name such as `bug` included, is stored as `unsorted` with the given name kept as a tag and an advisory in the envelope's `advisories` (echoed to stderr on a terminal). Only the conversion of an old store maps `bug` to `defect`. | `unsorted` |
| `--area` | repo-relative path | File or directory prefix the discovery sits under. Hashed verbatim. | empty |
| `--tag` | text, repeatable | Free-form tag. | none |
| `--evidence` | ref, repeatable | A `path:line` pointer into tracked source, or a bare filename inside the item's own evidence directory. Nothing else. | none |
| `--related` | id, repeatable | Existing backlog id this item relates to. | none |
| `--set` | `FIELD=VALUE`, repeatable | Any content field: `problem`, `proposal`, `value`, `settled_by`, `need`, `waits_on`, and those with a flag of their own. A list field takes a comma-separated list. Each field once. | none |
| `--set-file` | `FIELD=PATH`, repeatable | As `--set`, the value read from a file (`-` is stdin). Pass agent-written prose this way. | none |
| `--origin` | text | Command or agent that minted the row — a bare command or agent name, no leading slash. | none |
| `--flow` | slug | Flow in force at mint time. | none |
| `--base-sha` | sha | Commit the capture was made against. Conflicts with `--json`, which should carry the value in its payload. | none |
| `--auto-base-sha` | flag | Resolve `base_sha` from `git rev-parse HEAD`, run in the current folder when that belongs to the store's repository, a linked worktree of it included, and at the store's root otherwise. Composes with `--json` — it supplies no content — and a payload's own `base_sha` wins. Silently records nothing outside a repo, on an unborn HEAD, or with no git on PATH: a capture is worth more than its provenance. | off |
| `--on-duplicate` | `bump` \| `skip` \| `fail` | Behaviour when an item already carries the computed fingerprint. | `bump` |
| `--json` | payload or `-` | Whole-item JSON instead of the field flags; `-` reads stdin. Mutually exclusive with every field flag above — passing both errors with `kind=validation`. A key no stored row carries is refused with `kind=validation` naming it. A field of the wrong type is refused with `kind=validation`, and a `related`, `duplicate_of` or `supersedes` id no item holds with `kind=not_found`. | — |
| `--dry-run` | — | Emit the mutation plan plus the would-be envelope keys; touch neither file nor sidecar. | off |

`--on-duplicate bump` increments `seen_count`, refreshes `last_seen`, and unions `tags`,
`evidence` and `related`, leaving `summary` and `status` alone. `skip` reports the incumbent
and writes nothing — including no sidecar rewrite. `fail` errors with `kind=validation`, naming
the incumbent. No value appends a second row: one id maps to one row.

`id`, `fingerprints`, `created`, `last_seen` and `seen_count` are minted from content or from the
clock, so a `--json` payload replayed out of a `show` has those five overwritten rather than
honoured.

A store written by an older tomlctl is converted when the next write lands: `dedup_id` becomes
`fingerprints`, `context` becomes `problem`, and an old kind becomes a current one (`bug` and
`flaky-test` become `defect`, the latter keeping a `flaky-test` tag; any other becomes
`unsorted`, keeping its old name as a tag). The original bytes are copied first to
`backlog-backup/` under the git directory. A converting write adds
`"converted":{"rows":N,"unsorted":N,"backup":"<path>"}` to its envelope; reads convert in memory
and leave the file as it is.

Envelope — one of three actions. `--dry-run` adds the would-be `action`, `id`, `fingerprint` or
`seen_count`, and `advisories` beside `"dry_run":true` and `would_change`:

```json
{"ok":true,"action":"added","id":"B-a1b2c3d4","fingerprint":"<16 hex>","created":false,"path":".claude/backlog.toml","advisories":[]}
{"ok":true,"action":"bumped","id":"B-a1b2c3d4","seen_count":3}
{"ok":true,"action":"skipped","id":"B-a1b2c3d4"}
```

## `backlog add-many`

The batch form of `add`: one `add --json` payload per NDJSON line, captured under one lock, one
read and one write. Reach for it whenever more than one row is being minted.

```bash
printf '%s\n' '{"summary":"…","kind":"defect","area":"src/a","need":"ready"}' '{"summary":"…","kind":"debt","area":"src/b","problem":"…"}' | tomlctl backlog add-many --ndjson - --auto-base-sha --template '{line} {action} {id}'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--ndjson` | path, `@<path>` or `-` | One JSON object per line; `-` reads stdin. Blank lines are skipped but still counted. | — |
| `--auto-base-sha` | flag | As on `add`, the same choice of folder included, for every row whose payload carries no `base_sha`. | off |
| `--on-duplicate` | `bump` \| `skip` \| `fail` | As on `add`, per row, on a row's fingerprint. A line colliding with a row an earlier line minted bumps it, as two `add` calls in sequence would. | `bump` |
| `--dry-run` | — | Emit the mutation plan plus `rows`; touch neither file nor sidecar. | off |

Each row runs exactly as `add --json` would — same id derivation, same advisories, same
refusal of an unknown key — and a `related` id may name a row an earlier line minted. The
batch is all-or-nothing. A malformed line, an unknown key (both `kind=validation`) or any row
`add` would refuse aborts it before the write, the error naming the 1-based line; an all-`skip`
batch writes nothing.

```json
{"ok":true,"path":".claude/backlog.toml","created":false,"added":["B-a1b2c3d4"],"bumped":["B-1a2b3c4d"],"skipped":[],
 "rows":[{"line":1,"action":"added","id":"B-a1b2c3d4","fingerprint":"<16 hex>","advisories":[]},
         {"line":2,"action":"bumped","id":"B-1a2b3c4d","seen_count":3,"advisories":[]}]}
```

Each `rows` entry carries `add`'s keys for that row, so only an `added` one holds `fingerprint`
and only a `bumped` one `seen_count`. A top-level
`advisories`, each entry prefixed `line N:`, appears only when some row raised one, and a
converting write adds `converted` as `add` does.

## `backlog check`

Read-only. A missing store answers `novel`, so the first capture in a repo needs no setup.

```bash
tomlctl backlog check --summary "conpty spawn intermittently fails with CreateProcessW error 5" --kind defect --area server/src/pty --tag pty --header --get verdict
# A summary somebody else wrote, staged to a file with the Write tool:
tomlctl backlog check --summary - --kind defect --area server/src/pty --tag pty < <staged-file>
# Several probes against one store read — one JSON object per line, staged the same way:
tomlctl backlog check --ndjson <staged-file> --template '{line} {verdict} {summary:60}'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--summary` | text or `-` | The discovery being weighed. Required unless `--ndjson` is given. `-` reads the whole of stdin as the summary, less one trailing newline — the path text somebody else wrote takes to the gate without being tokenised by a shell. Empty stdin is a `kind=validation` error, as is an `@<path>` naming an existing file (stage it and pass `-`); an `@mention` naming no file is probed as text. | — |
| `--ndjson` | path, `@<path>` or `-` | A batch of probes, one `{summary, kind, area, evidence, tags}` object per line, `evidence` and `tags` as arrays; only `summary` is required. Conflicts with every flag above and below but `--limit`. | — |
| `--kind` | text | Decides no verdict. `direction` adds `directions`, below. | none |
| `--area` | repo-relative path | Pass the one the following `add` will use: it is hashed into the fingerprint, and `kind` is not. Also the probe's ground for `shares` and `directions`. | empty |
| `--evidence` | `path` or `path:line`, repeatable | Compared with each row's evidence by file, without the line number, for `shares` and `directions`. | none |
| `--tag` | text, repeatable | Compared for `shares` only. | none |
| `--limit` | integer | The global flag: return at most N candidates. Under `--ndjson` it cuts result rows instead, and each row keeps at most 5 candidates. `verdict` sits in the header, so read it with `--header --get verdict`. | `5` |

```json
{"verdict":"read-first","fingerprint":"<16 hex>","thresholds":{"read_first":0.15},
 "candidates":[{"id":"B-a1b2c3d4","summary":"…","score":0.41,"reason":"trigram",
                "shares":["area"],"status":"parked","park_reason":"…","seen_count":2,
                "evidence_files":1}]}
```

A candidate's `reason` is the rule that matched it. Why its row was decided is printed under
the stored field name: `park_reason`, `dismiss_reason`, `resolution`, or `terminal_reason` on a
compacted row. A near wording (`reason` `trigram`) leaves out the row's `problem`, and prints
that field only when the row is parked or dismissed; `backlog show <ids>` prints the rest. Any
other candidate carries both. `shares` lists which of `area`, `evidence` and `tags` it has in common with the
probe; an area is shared when one path is the other or contains it. `evidence_files` is counted
off the filesystem at read time. `promoted_to` appears when the row holds one. When the default
cap of 5 cut candidates, the header adds `limited: {"shown":5,"total":N}`.

A `direction` probe also returns `directions`, uncapped and whatever the score: every open,
parked and dismissed direction, compacted ones included, whose area or an evidence file is,
contains or lies under the probe's. Each row has `id`, `summary`, `status`, `problem` and the
same decision field.

Under `--ndjson` every line is parsed before the store is read once; a malformed line, a
missing `summary` or any other key is `kind=validation` naming the line. `results` are already
the rows: filter them directly (`--where verdict=read-first`, `--template '{line} {verdict}
{candidates.0.id}'`). Each result row carries what the single form answers for that probe:

```json
{"thresholds":{"read_first":0.15},
 "results":[{"line":1,"summary":"…","verdict":"novel","fingerprint":"<16 hex>","candidates":[]}]}
```

## `backlog list`

`--live`, `--tag`, `--area-prefix`, `--has-evidence`, `--touching`, `--need`, `--unsorted` and
`--flow` narrow the `backlog` array before the generic query engine sees it, so the whole
`items list` surface — `--where-*`, `--grep`, `--select` / `--exclude` / `--pluck`, `--sort-by` /
`--limit` / `--offset`, `--count-by` / `--group-by`, `--raw` / `--lines` / `--ndjson` — applies on
top. See [query.md](query.md).

```bash
tomlctl backlog list --open --area-prefix server --has-evidence --sort-by seen_count:desc
# The compact survey shape — one projected object per line, a bare array otherwise:
tomlctl backlog list --open --select id,kind,area,tags,summary --ndjson
# Everything still asking for work, promotion claims included:
tomlctl backlog list --live --area-prefix server --select id,status,promoted_to,summary --ndjson
# The ground a change touches, and what still needs sorting:
tomlctl backlog list --live --touching server/src/pty --need ready --template '{id} {kind} {summary:100}'
tomlctl backlog list --live --unsorted --select id,kind,area,summary --ndjson
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--status` | text | Exact match on `status`. | none |
| `--open` | — | Shorthand for `--status open`. | off |
| `--live` | — | Keep only live rows, `open` or `promoted`. An OR over statuses, which `--where` cannot express because its predicates AND. Conflicts with `--open` and `--status`. | off |
| `--kind` | text | Exact match on `kind`. | none |
| `--need` | `ready` \| `decision` \| `investigation` \| `waiting` | Exact match on `need`. | none |
| `--unsorted` | — | Keep only items with no `need` set. | off |
| `--touching` | repo path, repeatable | Keep items whose `area` or an evidence file is, contains or lies under the path. An absolute path inside the repo is taken relative to its root; one outside it, one holding `..`, and one naming no component, such as `.`, are refused. Whole path components, so `src/gate` does not match `src/gateway`; a row matching any given path is kept, once. | none |
| `--tag` | text, repeatable | Item carries TAG; repeats are ANDed. | none |
| `--area-prefix` | repo path | Matches on path-component boundaries, so `server` selects `server/pty/x.rs` but not `server-extras/y.rs`. Repeatable; a row matching any prefix is kept, once. | none |
| `--has-evidence` | — | Keep only items whose evidence directory holds files. Reads the filesystem. | off |
| `--flow` | slug | Exact match on `flow`, the flow that minted the row. | none |
| `--count` | — | Emit `{"count":N}` instead of the rows. | off |

Output is the query engine's: an array of item objects, `{"count":N}` under `--count`, or a bucket map under `--count-by`.

## `backlog show`

```bash
tomlctl backlog show B-a1b2c3d4
tomlctl backlog show B-a1b2c3d4,B-1a2b3c4d --get item.status
```

Takes ids comma- or space-separated; one prints the object below, several an array of them in
order, and an unknown id fails the whole call before anything prints. Each object holds the
stored row, its evidence listing, and its one-hop typed-edge neighbourhood in both directions:

```json
{"item":{"id":"B-a1b2c3d4","summary":"…"},
 "evidence":{"dir":".claude/backlog-evidence/B-a1b2c3d4","files":[{"name":"spawn-error-5.png","bytes":48210}]},
 "neighbours":[{"id":"B-1a2b3c4d","relation":"related","direction":"out",
                "summary":"…","status":"open","evidence":null}]}
```

`evidence` is `null` when no directory was ever created, `files: []` when a directory exists
but its contents are not in this clone, and a populated list when they are. `relation` is one
of `related`, `duplicate_of`, `supersedes`; `direction` is `out` when the subject carries the
edge and `in` when a peer points at it.

## `backlog relate`

```bash
tomlctl backlog relate B-a1b2c3d4 --to B-1a2b3c4d --as relates-to
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | id | Subject of the edge — the item that gains the field. | required |
| `--to` | id | Object of the edge. | required |
| `--as` | `relates-to` \| `duplicates` \| `supersedes` | Edge kind. | required |
| `--remove` | — | Take the named edge off instead of writing it. | off |

`relates-to` is symmetric: both items gain the other in `related`. `duplicates` sets the
subject's `duplicate_of` and dismisses the **subject**. `supersedes` sets the subject's
`supersedes` and dismisses the **object**. The asymmetry is easy to get backwards — in each
case the item that loses is the redundant one. `--as related` is accepted as `relates-to`.

```json
{"ok":true,"relation":"relates-to","a":"B-a1b2c3d4","b":"B-1a2b3c4d","changed":true,"path":".claude/backlog.toml"}
```

`changed` is `false` when the edge was already present.

`duplicate_of` and `supersedes` hold one id each, so a second edge of the same kind from one
subject is refused; to record that one item replaces several, relate each of the others to it
`--as duplicates`. When one of the pair is already dismissed in favour of the other, an edge that
would dismiss that other is refused too, naming the `triage --reopen` to run first.

The same holds through other items. A dismissed item is stood for by the item its `duplicate_of`
names and by any item whose `supersedes` names it. When following the surviving item that way, over
any number of dismissed items, leads to the item the edge would dismiss, the edge is refused with
`kind=validation` and nothing is written; the message lists the items on the way. A live item on
the way ends the walk and the edge is allowed. A stored circle, or an id the store no longer holds,
ends the walk too and is no error.

`--remove` takes `relates-to` off both items, and `duplicates` or `supersedes` off the subject when
its field names `--to`. It changes no status: reopen a dismissed item with `backlog triage`. The
subject must be a live row, but `--to` may be compacted or gone. `changed` is `false` when there was
no such edge.

## `backlog triage`

```bash
tomlctl backlog triage B-a1b2c3d4 --promote --to <flow-slug>
tomlctl backlog triage B-a1b2c3d4 B-1a2b3c4d --promote --to GH-412 --external
tomlctl backlog triage B-a1b2c3d4 --reopen --rationale "flow <flow-slug> closed without it"
tomlctl backlog triage B-1a2b3c4d --take
tomlctl backlog triage B-1a2b3c4d --park --reason-file <staged-file>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids, comma- or space-separated | Items to transition. At least one required. | — |
| `--promote` | — | Status → `promoted`; takes `--to`. | — |
| `--dismiss` | — | Status → `dismissed`; takes `--reason` or `--reason-file`. | — |
| `--resolve` | — | Status → `resolved`; takes `--resolution` or `--resolution-file`. | — |
| `--reopen` | — | Status → `open`; **requires** `--rationale` or `--rationale-file`. | — |
| `--take` | — | The user accepted the item: status → `open`, `need` → `ready`, dated in `taken`. Starts from an `open` or `parked` item only. | — |
| `--park` | — | The user set the item aside: status → `parked`, dated in `parked`; takes `--reason` or `--reason-file`. Starts from an `open` item only. | — |
| `--to` | slug or `external:<REF>` | The promotion target. Must name an existing flow unless external — see below. | none |
| `--external` | — | Store `--to` as `external:<REF>` without resolving it. Requires `--promote`. | off |
| `--allow-closed` | — | Accept a `--to` flow at `complete`. Requires `--promote`. | off |
| `--reason` / `--reason-file` | text / path | Companion to `--dismiss` and `--park`. Mutually exclusive. Each `-file` form drops a leading BOM and one trailing newline, as `--set-file` does; pass agent-written or user-supplied wording that way, staged with the Write tool, since a backtick or `$(…)` inside a quoted shell argument executes. A fixed literal can stay inline. | none |
| `--resolution` / `--resolution-file` | text / path | Companion to `--resolve`. Mutually exclusive. | none |
| `--rationale` / `--rationale-file` | text / path | Companion to `--reopen`. Mutually exclusive. | none |
| `--expect-status` | status | Move only ids still at this status; stale ids are left untouched and reported under `skipped_stale`. With `--ndjson`, each row's default. | none |
| `--ndjson` | path, `@<path>` or `-` | One transition per row, applied in one write; row shape in [backlog-edit.md](backlog-edit.md#backlog-triage---ndjson). Conflicts with the ids, the mode flags, `--to` and the companions. | — |
| `--dry-run` | — | Preview the `--ndjson` batch; accepted only with `--ndjson`. | off |

The six mode flags are a required, mutually-exclusive group: exactly one per invocation, unless `--ndjson` carries the modes.
`--rationale` (or its file form) is enforced at the parser rather than the validator because `reopen_rationale`
is the only companion an `open` item may carry, so a bare `--reopen` would write a row the
validator then rejects. A companion that belongs to another mode, such as `--reason` beside
`--take`, is refused. `--take` and `--park` check the row's status: an item at any other
status is refused, naming `--reopen`, so a take never cuts a promoted row loose from the flow
holding it. The other modes ignore a row's current status unless `--expect-status` guards
them, and re-promoting a `promoted` row moves its claim.

Each transition clears every managed field its target status does not own — see
[Store shape](#store-shape). `--resolve` and `--dismiss` keep the promotion claim
(`promoted` + `promoted_to`) as the history of where the item was sent; `--reopen` drops it,
so name the flow in the rationale. `--dismiss`, `--park` and `--reopen` clear `taken`. `--reopen`,
like every mode but `--dismiss`, also drops `duplicate_of`. Every triage transition drops the `resolved_flow` /
`resolved_tasks` / `resolved_commits` link, which only `reconcile --apply` writes.

The envelope's `advisories` holds one line per moved row whose reason, resolution or rationale
reads as a credential or a machine-local path, led by the row's id and also printed to stderr, as
on `add` and `edit`; it never blocks the write.

`--to` resolves, in order, to:

1. an `external:<text>` value — stored verbatim; `--external` is not needed and does not
   prefix it twice;
2. a slug with a `.claude/flows/<slug>/context.toml` — stored as the slug;
3. anything else, a plan path included.

A flow whose `context.toml` does not parse is skipped with a stderr note, so its slug falls
through to the last case. That case is refused with `kind=not_found` unless `--external` is
given; the remedy is to leave the item open and plan it with `/plan --from <ids>`, whose
approval promotes it, or to promote as external. A flow at `complete` is refused with `kind=validation`
unless `--allow-closed` is given. `--external` stores every `--to` as `external:<REF>`, even
one that would have resolved. Both refusals come before the write, so they leave the store and
its sidecar untouched.

Under `--error-format json` both refusals carry `"arg":"to"` in the error envelope. An unknown
or compacted item id is also `kind=not_found`, but carries `"arg":"ids"`, so branch on `arg`
rather than on the message to tell a bad target from a stale id.

```json
{"ok":true,"transition":"promote","ids":["B-a1b2c3d4"],"path":".claude/backlog.toml","to":"pty-hardening"}
```

`to` appears on `--promote` only, and is the value stored — the slug, or `external:<REF>`
under `--external`.

With `--expect-status` the envelope adds `applied` and `skipped_stale`, each stale entry naming
its mismatched `status` (or a missing `id`); when no id passes the guard nothing is written.

## `backlog evidence dir`

Resolves an id against the store and prints its drop-box, creating the directory and its
`.evidence` marker when absent.

```bash
tomlctl backlog evidence dir B-a1b2c3d4
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | id | Item whose directory to resolve. | required |
| `--no-create` | — | Report the directory without creating it; error if absent. | off |

Resolving rather than deriving is the whole job — see [Evidence directories](#evidence-directories).

```json
{"ok":true,"id":"B-a1b2c3d4","dir":".claude/backlog-evidence/B-a1b2c3d4","created":true,"files":[]}
```

Copy into exactly the path it printed.

## `backlog evidence audit`

Walks `.claude/backlog-evidence/` and reports every directory the store does not own, plus policy and stale-reference findings.

```bash
tomlctl backlog evidence audit --strict --max-bytes 2097152
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--strict` | — | Exit 1 on the seven failing classes below. | off |
| `--max-bytes` | integer | Oversize threshold in bytes. | `2097152` (2 MiB) |

Eleven finding classes, seven of them strict:

| Class | Meaning | `--strict` fails |
|---|---|---|
| `unowned` | A directory no stored id resolves to — usually a hand-derived path. | yes |
| `no-marker` | A drop-box holding files but no `.evidence` file, so it will not survive a fresh clone. | yes |
| `oversize` | A file past `--max-bytes`. | yes |
| `disallowed-extension` | An extension outside `png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`, `txt`, `log`, `json`, `har`, `csv`, `md`, `patch`, `diff`, compared lowercased. An extensionless file lands here too. | yes |
| `referenced-missing` | A filename named in any of the item's prose fields (`problem`, `proposal`, `value`, `settled_by`) or its `evidence` list is not in the populated directory. | yes |
| `stray` | A file sitting at the evidence root rather than in an item's drop-box, where no per-item ignore rule covers it. | yes |
| `sensitive-published` | A published file whose format routinely carries an `Authorization` header, a cookie or a token — `har`, `json`, `log`, `patch`, `diff`. | yes |
| `tracked` | A published file — committed or staged rather than ignored. A sensitive extension promotes it to `sensitive-published`, which is emitted instead of this class rather than alongside it. | no |
| `nested` | A subdirectory inside a drop-box. Its contents stay ignored but are not sized, classified, or matched against the item's citations. | no |
| `empty` | A drop-box holding only its marker. | no |
| `git-unavailable` | `git check-ignore` did not run, so nothing could be classified as published. | no |

`tracked`, `nested` and `empty` are advisory deliberately: a tracked file is a considered
`git add -f`, a subdirectory is a reporting gap rather than an exposure, and an empty directory
is the normal state in a fresh clone. The extension lists and the size threshold are advisory
constants that only `audit` consults — no write path enforces any of them, so the audit is the
only thing standing between a stray `.pem` and a reviewer.

```json
{"root":".claude/backlog-evidence",
 "findings":[{"class":"unowned","dir":".claude/backlog-evidence/B-deadbeef","detail":"…"},
             {"class":"oversize","dir":".claude/backlog-evidence/B-a1b2c3d4","file":"trace.log","detail":"…"}],
 "counts":{"unowned":1,"no-marker":0,"oversize":1,"disallowed-extension":0,
           "referenced-missing":0,"stray":0,"sensitive-published":0,"tracked":0,
           "nested":0,"empty":0,"git-unavailable":0}}
```

`file` is present only on file-scoped findings. Every class appears under `counts` with a zero,
so a consumer can index the map without a presence check.

## Store shape

`.claude/backlog.toml` carries `schema_version` (an integer, `2`), `last_updated` (a
TOML date, refreshed on every write) and two arrays of tables.

`[[backlog]]` — the live captures:

| Field | Set by |
|---|---|
| `id` | minted — `B-` plus the leading hex of the first fingerprint; never changes |
| `fingerprints` | minted — 16-hex digests of `area` and the normalised `summary`: the birth wording first, then each later correction or sighting (`edit`, `seen`) |
| `summary`, `area` | the caller, at mint; `edit` corrects them |
| `kind` | `defect`, `debt`, `direction`, `question` or `unsorted`; the caller, at mint; `edit` rewrites it |
| `need` | `ready`, `decision`, `investigation` or `waiting`; absent until someone has sorted the item. `edit`, and `triage --take` sets `ready` |
| `waits_on` | what a `waiting` item waits for, in words; present exactly when `need` is `waiting` |
| `problem`, `proposal`, `value`, `settled_by` | what is wrong, what to do about it, why it is worth doing, what would settle it; each optional, left out when empty; `add --set` and `edit` |
| `status` | `open` at mint, then `triage`, `reconcile --apply`, and the dismissal half of `relate` |
| `created`, `last_seen`, `seen_count` | minted from the clock; a `bump` or `seen` refreshes the last two |
| `tags`, `origin`, `flow` | the caller, at mint; `edit` rewrites them, and a `bump` or `seen` adds tags |
| `base_sha` | the caller, at mint, via `--base-sha` or `--auto-base-sha`, and `edit`; absent on rows minted before it existed |
| `evidence` | the caller, at mint and via `edit`, and added to by a `bump` or `seen` — `path:line` pointers and bare filenames, never a directory listing |
| `related`, `duplicate_of`, `supersedes` | `add --related` and `relate` |
| `promoted`, `promoted_to` | `triage --promote` — the promotion claim |
| `taken` | `triage --take` — the date the user accepted the item; cleared by dismiss, park and reopen |
| `parked`, `park_reason` | `triage --park` |
| `dismissed`, `dismiss_reason` | `triage --dismiss`, and `relate --as duplicates` / `supersedes` |
| `resolved`, `resolution`, `reopen_rationale` | `triage --resolve` and `reconcile --apply`; `triage --reopen` for `reopen_rationale` |
| `tier`, `focus` | optional pickup tier and queue rank — see [backlog-queue.md](backlog-queue.md) |
| `resolved_flow`, `resolved_tasks`, `resolved_commits` | `reconcile --apply` only — the flow slug, the task refs, and the commit SHAs (an array, possibly empty) that delivered the item |

The statuses split into **live** — `open` and `promoted`, rows still asking for work —
**parked** — set aside by the user, neither live nor folded — and **terminal** — `resolved` and
`dismissed`. `backlog list --live` selects the live pair, and `compact` folds only the terminal
pair.

Each non-`open` status requires its own date/companion pair: `promoted` needs `promoted` +
`promoted_to`, `parked` needs `parked` + `park_reason`, `dismissed` needs `dismissed` + `dismiss_reason`, `resolved` needs `resolved` +
`resolution`. `open` requires nothing and may carry `reopen_rationale`. No row may carry
another status's pair, with one exception: `resolved` and `dismissed` may keep the promotion
claim, `promoted` + `promoted_to`, as the history of where the item was sent — both halves or
neither. `open` carries no claim. The resolution link, `resolved_flow` / `resolved_tasks` /
`resolved_commits`, is allowed on `resolved` alone. Every half of that invariant is checked on
write.

`[[compacted]]` — the aged-out rows, a narrower shape: `id`, `fingerprints`, `summary`, `kind`,
`area`, `status`, `terminal_date`, `terminal_reason`, `compacted_on`, plus `problem`,
`promoted_to` and `resolved_flow` when the live row carried them non-empty. The terminal
date/companion pair collapses into the single `terminal_date` / `terminal_reason` pair.
`fingerprints` and `problem` are load-bearing rather than archival — `check`'s
`previously-resolved` verdict keys on the first and reports the second, so folding a row away
never loses the "we already decided this" answer.

Ids are unique across the **union** of the two arrays.

`evidence` holds pointers only; evidence-directory files are not listed in the store. The live
array is named `backlog`, not `items`, and only the `backlog` verbs write it, so nothing
overwrites the content-derived `fingerprints`.

## Id derivation

An item's id is `B-` plus the leading hex of its first fingerprint, and never changes. A
fingerprint is `sha256(area | normalise(summary))`, 16 hex — `area` hashed verbatim, `summary`
through the normaliser; `kind` is not part of it. Widths widen 8 → 10 → 12 → 14 → 16 hex on collision,
and which row widens is decided by a **total order on the birth fingerprints**: of those
sharing a prefix the lexicographically smallest keeps the shorter id and the rest widen.
Ordering by fingerprint rather than by insertion order is what makes two worktrees resolve the
same collision the same way. Compacted rows count as incumbents — their ids are still taken.

Two consequences worth stating outright:

- **`check` and `add` must be given the same `--area`.** Change it between the two calls and
  the gate probed a different fingerprint than the mint writes: `check` answers `novel` and
  `add` lands a second row for a known issue.
- Because the derivation is content-only, the same discovery minted from another worktree,
  branch or machine lands on the same id. Ids are stable, not allocated.

A row is found by every wording it has held. `edit --set summary=…` and `seen --summary …`
append the new wording's fingerprint, so the item is still found by its earlier wordings; one
another item holds is refused, naming that item. A rephrased summary otherwise is a different
fingerprint unless the rephrasing folds away under normalisation. Reuse the wording the store
already has rather than improving it.

## The `check` verdict ladder

Only an identical wording names the same item: a fingerprint the row holds (`reason`
`fingerprint`) or, under any area, its normalised summary (`reason` `summary`). The first
verdict in this order that any candidate earns is the answer:

| `verdict` | When | What it asks |
|---|---|---|
| `duplicate` | Identical wording on an `open` or `resolved` row | Do not add; use the row |
| `in-flight` | The same on a `promoted` row, claimed by the flow `promoted_to` names | Do not add |
| `parked` | The same on a `parked` row | Do not add; read `park_reason` |
| `rejected` | The same on a `dismissed` row, live or compacted | Do not add; read the recorded reason |
| `previously-resolved` | The same on a compacted `resolved` row | Read `terminal_reason` first |
| `duplicate-id` | No identical wording, and two stored rows share one id | Tell the user |
| `read-first` | No identical wording, and a summary scores 0.15 or more | Read the summaries, open those that could be the same; add only when none is |
| `novel` | Nothing scores that high | Add |

`score` is the char-trigram Jaccard of the two normalised summaries, to four decimals, and
orders the `read-first` candidates (`reason` `trigram`), best first. `shares` changes neither
the verdict nor the order.

## Evidence directories

Each item may have a drop-box at `.claude/backlog-evidence/<item-id>/`. Three `.gitignore` rules
govern it — `/.claude/backlog-evidence/**` ignores everything beneath it,
`!/.claude/backlog-evidence/*/` re-includes the per-item directories, and
`!/.claude/backlog-evidence/*/.evidence` negates the marker back in — so the
directory survives into a fresh clone once its files have been left behind, and a screenshot
cannot be published by reflex. The directory re-include must precede the marker negation: git
will not re-include a file inside a directory that is itself still excluded, so the `**`
exclusion has to be lifted for the directory before the marker rule can take effect. Publishing
a file is a deliberate `git add -f <file>`, taken after reading it for credentials, personal
data and session tokens.

**Never hand-derive the path.** Ids widen on collision, so a directory built from an eyeballed
8-hex prefix is owned by nothing: `audit` reports it `unowned`, and it is invisible to `show`
and to `list --has-evidence`. Ask `evidence dir` for the path and copy into exactly what it
printed.

**The directory is the record.** Nothing in the store enumerates its files, and that is a
constraint rather than an omission: files arrive by a plain `cp` and leave by `rm`, with no
verb in between, so a stored count is wrong the moment one lands, a stored boolean wrong the
moment the last one is deleted, and a stored path a second copy of a name the filesystem
already owns. `show` and `list --has-evidence` read the directory live instead, which is also
what keeps "no directory" (`null`) distinguishable from "directory present, contents not in
this clone" (`files: []`).

Name a file for what it shows — a manual `cp` carries no caption, so the filename is the only
one it will ever have. Where a filename clarifies a sentence, reference it by that bare name in
any of the item's prose fields (`problem`, `proposal`, `value`, `settled_by`): `audit` follows
those references and reports `referenced-missing` when the file is gone. A token is read as a
filename only when it has a 2-to-8-character extension containing a letter and no path
separator, so `spawn.rs:214` reads as a source pointer and `e.g` as prose rather than as
missing files.

## Frozen contracts

**The normaliser is frozen.** It folds a summary by lowercasing ASCII bytes, replacing every
non-alphanumeric byte with a space, and dropping a fixed stopword list; negations, modals
and verbs are deliberately kept, so "flakes" and "does not flake" cannot fold together. Every
fingerprint on disk is keyed on exactly that pipeline. Changing the byte folding or editing the
stopword list re-partitions the whole store: rows that used to collide stop colliding, ids
shift under the widening order, and `check` stops finding what it used to find. Treat any such
change as a `schema_version` bump requiring a rehash pass over both arrays — and note that no
such pass exists yet.

**A normaliser change cannot orphan an evidence directory**, because directory names derive
from the item id, which `evidence dir` resolves against the store rather than recomputing from
text. A rehash that moved ids would still have to rename the directories, but nothing silently
detaches in the meantime.
