# tomlctl — tasks write reference

The flag surface of the five `tomlctl tasks` verbs that mutate
`.claude/flows/<slug>/tasks.toml`. The read verbs, the shared `--slug` / `--file` target group,
the output-table conventions and the `check` finding classes are [tasks.md](tasks.md); the
store's own shape is [tasks-store.md](tasks-store.md). What the fields *mean* and which verb a
carrier reaches for are the `flow-contract-task-store` skill's job
(`claude/skills/flow-contract-task-store/SKILL.md`).

## Contents

- [`tasks import-plan`](#tasks-import-plan)
- [`tasks add`](#tasks-add)
- [`tasks add-many`](#tasks-add-many)
- [`tasks update`](#tasks-update)
- [`tasks remove`](#tasks-remove)

Every verb here carries the shared write bundle — `--allow-outside`, `--no-create`,
`--no-write-integrity`, `--strict-integrity`, `--verify-integrity` — and resolves its store
through the [store target](tasks.md#store-target). A `--slug` target lands inside the
`.claude/` containment guard, so none of these needs `--allow-outside`; a `--file` target
outside `.claude/` does. Each prints JSON keyed as its `| Key |` table lists, read by the
[output-field conventions](tasks.md#output-fields).

## `tasks import-plan`

Parses a plan's `## Tasks`, `## Execution Policy` and `## Dependency Graph` sections and
upserts the store keyed on each row's `ref`. Existing rows keep `status`, `agent`, `commit`
and `coupling`; new rows arrive `pending`; **nothing is deleted** — a row the plan no longer
produces stays put and is named in `removed_refs`, unless it is a `minted_refs` row the plan
has not rendered yet.

```bash
tomlctl tasks import-plan --slug <slug> --reconcile-record
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--file` | see [Store target](tasks.md#store-target) | Store to upsert. Both may be omitted under `--dry-run` (plan mode). | — |
| `--plan` | path | Plan markdown to read. Under `--slug`, defaults to the flow context's `plan_path`. A relative value resolves against the repo root when it does not resolve against the cwd. | context's `plan_path` |
| `--reconcile-record` | — | Also read the flow's execution record — the path `context.toml` records under `[artifacts].execution_record`, or `execution-record.toml` beside the store when it records none — mark matched rows `done`, and adopt the record's spelling of a `ref` on a unique normalised match. Requires `--slug`. | off |
| `--dry-run` | — | Report the import without writing. File and sidecar stay byte-identical. | off |

A flow whose directory holds a `plan.toml` is refused outright with `kind=validation`: it has no
plan document to import from. `tasks render` refuses it the same way.

An error-class finding **refuses a real import** before the file is touched; under `--dry-run`
the same finding is reported in the envelope and the exit code stays `0`. A `plan_path` read
from `context.toml` that is absolute, carries a `..` component, resolves outside the repo root,
or does not name a `.md` document is refused with `kind=validation` — the verb is not an
arbitrary-file oracle. An `[artifacts].execution_record` override is held to the same
repo-relative containment; only `plan_path` also has to name a `.md` document. An explicit
`--plan` still reads an absolute or subdirectory-relative argument, but the path the import
**records** goes through that same check — the resolved document is relativised against the
repo root and refused unless it lands under the root as a `.md` path, so what an import records
and what a later render accepts cannot drift apart.

A row `tasks update --unlock-import-fields` hand-patched carries an `[[import_overrides]]`
entry holding the plan values that patch replaced. The import keeps the row's `files` /
`needs` while the plan still states that base — `plan/override-held` — and takes the plan's
value back, dropping the entry, the moment the plan states anything else —
`plan/override-released`. Membership, not order, is the comparison: reordering a `Files` line
states no new value.

A task's `- **Backlog**:` bullet — `B-aaaa1111, refs B-bbbb2222` — is rebuilt into
`[[backlog_links]]` on every import, keyed by the row's final `ref`: a bare id is a `closes`
link, and `refs` qualifies only the entry it opens. When the imported store holds any link the
import reads `.claude/backlog.toml` and adds the [`backlog/*` findings](tasks.md#the-check-finding-classes);
`backlog/unknown-id` is error-class, so it refuses a real import. Plan mode has no slug, so it
never raises `backlog/claimed-elsewhere`.

| Key | Value | Meaning |
|---|---|---|
| `ok` | bool | `false` when a finding is error-class, which only `--dry-run` reports — a real import refuses instead. |
| `added` | count | Plan tasks no stored row matched. `added` + `updated` + `unchanged` counts the *plan's* tasks. |
| `updated` | count | Plan tasks whose stored row the import changed, an adopted `ref` included. |
| `unchanged` | count | Plan tasks whose stored row already matched. |
| `removed_refs` | refs | Stored rows the plan no longer produces, excluding rows in `minted_refs`. Kept, not deleted. |
| `added_refs` | refs | The rows `added` counts. |
| `adopted_refs` | refs | Refs whose spelling came from the execution record rather than the heading. Empty without `--reconcile-record`. |
| `unmatched_refs` | refs | Record `task_ref`s no plan task claimed. Empty without `--reconcile-record`. |
| `cleared_checkpoint_refs` | refs | Retained rows, in `removed_refs` or `minted_refs`, whose `checkpoint` named a group this plan no longer declares: membership is recomputed for every row the plan produces, so a retained row was the one way an undeclared group id stayed in the store. The row survives; the id is blanked. |
| `findings[]` | [findings](tasks.md#finding-shape) | The import's own classes and the store check's. |

## `tasks add`

Appends one row, minting the next id and deriving the `ref` from the title. The next id is `max(id) + 1`,
except on a v2 store, where it is one past the higher of the live maximum and the persisted
`id_high_water`, so a removed id is never reused (see [tasks-store.md](tasks-store.md)). A dangling
dependency target or a cycle is refused before the write, so a rejected add leaves file and
sidecar untouched.

```bash
tomlctl tasks add --slug <slug> --title "Extract the token reader" --effort S --files src/auth/token.rs,src/auth/session.rs --needs 3,4 --coupling 7 --deps-note "4 is what the acceptance exercises" --checkpoint B --action "Move read_token out of session.rs" --acceptance-file <path>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--title` / `--title-file` | text / path | Row title; the `ref` is derived from it. One of the pair is required, and they are mutually exclusive. The file form drops a leading BOM and one trailing newline, as `--set-file` does. Empty, or carrying no slug characters, errors. | — |
| `--effort` | `S` \| `M` \| `L` | Validated after parsing, so an unrecognised value is a `kind=validation` error rather than clap usage prose. Required. | — |
| `--files` | comma-separated paths | Repo-relative paths the task edits. | empty |
| `--needs` | comma-separated ids | Dependency edges. | empty |
| `--coupling` | comma-separated ids | Acceptance-reachability edges. Counted in the in-degree exactly like `--needs`. | empty |
| `--deps-note` | text | Prose remainder of the plan's `Depends on` line, stored verbatim. | empty |
| `--checkpoint` | group id | Checkpoint group. A group id no `[[checkpoints]]` entry declares is refused, naming the ones it does. Omit for a row only the final commit train commits. | empty |
| `--action` / `--action-file` | text / path | Action body, literal or from a file. Mutually exclusive. | empty |
| `--detail` / `--detail-file` | text / path | Detail body. Mutually exclusive. | empty |
| `--acceptance` / `--acceptance-file` | text / path | Acceptance body. Mutually exclusive. | empty |

Agent-written text belongs in the file forms: a backtick or `$(…)` inside a quoted shell
argument executes, and an apostrophe ends the quote. Stage it with the Write tool and pass
`--title-file`, `--action-file` and so on.

A title colliding with a stored `ref` takes the first free `-2` / `-3` suffix rather than
replaying the document-order numbering, which would re-derive a suffix another row holds. A
`ref` held by a live row or by a `[[changes]]` row counts as taken (a `milestone:` key does not),
so a removed task's audited `ref` is never handed to a new row.

On an audited store `tasks add` is refused with `kind=validation`, since it has no `reason`
channel; use `add-many`.

| Key | Value | Meaning |
|---|---|---|
| `ok` | `true` | Success path only; a refusal arrives as a `kind=validation` error. |
| `id` | id | The minted id. |
| `ref` | slug | The derived `ref`, suffixed when the title collided. |
| `batch` | integer | Zero-based Kahn round the row lands in once stored — its index in [`tasks batches`](tasks.md#tasks-batches). |

## `tasks add-many`

The same minting and validation over NDJSON, one row object per line, **all-or-nothing**: a
malformed line, a dangling target or a cycle aborts before the file is mutated. Two rows in
one batch may reference each other; a cycle between them is still refused.

```bash
printf '%s\n' '{"title":"Add the retry guard","effort":"S","files":["src/retry.rs"],"needs":[3]}' | tomlctl tasks add-many --slug <slug> --ndjson -
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--ndjson` | `-`, path, or `@path` | NDJSON source; `-` reads stdin. Required. | — |

Accepted row keys are exactly `title`, `effort`, `files`, `needs`, `coupling`, `deps_note`,
`checkpoint`, `action`, `detail`, `acceptance`, `spec`, `reason`, `actor`, `file_notes`, `closes`,
`refs`, `review_store`, `fixes` and `settles`. **An unknown key is a hard error** naming the
row's 1-based index and listing that set — a mistyped `neds` would otherwise silently discard
an edge. An absent key is the empty value; a wrong JSON type names the key and the type it got.

The last nine keys are the v2 additions; a row without them behaves as before.

| Key | Value | Meaning |
|---|---|---|
| `spec` | table | The row's `[[specs]]` entry: `outcome`, `constraints`, `accept`, `premises`, `means`, `design`, `precedent`, `executor`. `constraints`, `design` and `precedent` are lists of strings; a single string is taken as a one-element list. An unknown key inside `spec`, an `accept` entry, a `premises` entry or a `means` entry is refused, naming the accepted set. An `accept` entry with a `check` needs a `kind` (`forward`, `falsifier` or `guard`); one with an empty `check` may omit it. An `accept` entry may carry `run_by` (`worker`, `gate` or `covered`) and `covered_by`, the exact command of a gate of the row's milestone (see [accept owner](tasks-store.md#accept-owner)); an unknown `run_by`, `covered` without `covered_by`, or `covered_by` without `covered` is refused. A judged acceptance is an entry with `run_by = "look"` and `states`, the milestone's capture states it is judged on: its `behaviour` is the criterion and its `check` stays empty, and `look` without `states`, with a `check`, or `states` without `look` is refused. An `accept` entry may carry `effect = "external"` for a command whose effect reaches outside the working tree, such as a deploy or an install; it is allowed only on an entry the gate runs (`run_by = "gate"`, or no `run_by` with `writes_build` not `false`), an unknown `effect` value is refused naming the vocabulary, and a store holding one is stamped `schema_version = 4`. A supplied `probe` is refused. A `means` entry needs `binding` (`required` or `suggested`). A premise's `at` is `base` or `after:<id>`, the id a row in the store or the batch. `executor` is `tool`, `clerk`, `lite` or `deep`. |
| `file_notes` | object | Path → annotation. Each path must be on the row's `files` and each annotation non-blank; they land in `[[file_notes]]`. |
| `closes`, `refs` | string lists | Backlog ids, landing in the row's `[[backlog_links]]` entry. |
| `review_store` | text | The review store's repo-relative path, landing as `store` in the row's `[[finding_links]]` entry. Alone, with neither list below, it links nothing and is not stored. |
| `fixes`, `settles` | string lists | Finding ids the task resolves (`fixes`) or investigates and proposes a fix for (`settles`), landing in the row's `[[finding_links]]` entry, which raises the store to `schema_version = 2`. A non-empty list needs a non-blank `review_store`, and a blank id is refused. |
| `reason` | text | Required and non-blank on every row of an audited store, which also appends a `[[changes]]` row (`field = "*"`, `new` the title) per added task. |
| `actor` | text | Names the author in that row; `orchestrator` when absent. |

`tasks add` has no `reason` channel, so an audited store refuses it: use `add-many`.

| Key | Value | Meaning |
|---|---|---|
| `ok` | `true` | Success path only; any refusal lands nothing. |
| `added` | count | Rows appended — every row, since the batch is all-or-nothing. |
| `rows[]` | objects | One per NDJSON row, in input order. |
| `advisories` | strings | Present only when a row's `ref` took over an orphan `[[specs]]` entry, which the row discards: one line per such row, naming the `ref`, quoting the outcome and accept behaviours and naming the other fields it held. `tasks add` carries the same key. Echoed to stderr on a terminal. |
| `rows[].id` | id | The minted id, ascending with the input. |
| `rows[].ref` | slug | The derived `ref`, as [`tasks add`](#tasks-add) derives it. |
| `rows[].batch` | integer | Zero-based Kahn round the row lands in once the whole batch is stored. |

## `tasks update`

Patches the mutable fields of one or more rows in one write.

```bash
tomlctl tasks update <id> --slug <slug> --status done --agent implement-deep --commit <sha>
tomlctl tasks update 8,9,14 --slug <slug> --status in-progress
printf '%s\n' '{"ids":[8,9],"status":"done","commit":"<sha>"}' '{"id":14,"status":"failed","set":{"checkpoint":"B"}}' | tomlctl tasks update --slug <slug> --ndjson -
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids, comma- or space-separated | Tasks to patch. At least one; a repeated id is patched once. | — |
| `--status` | text | `pending`, `in-progress`, `done`, `failed`, `deferred`, `parked`. Case-sensitive; validated after parsing. | — |
| `--agent` | text | Agent the row was dispatched to. | — |
| `--commit` | SHA | Commit the row landed in, as a hex sha of 4 to 64 digits: a ref or revision expression such as `HEAD`, a branch name or `HEAD~1` is refused as `kind=validation`, naming the value, since it would name a different commit once it moves. A non-empty value that `git rev-parse --verify <value>^{commit}`, run in the store's directory, does not resolve is refused as `kind=validation`, naming the value, before anything is written; the same holds for `--set commit=` and an `--ndjson` row's `commit`. An empty value clears the stamp and is not checked. | — |
| `--checkpoint` | group id | Checkpoint group; pass an empty value to clear it. An undeclared group id is refused, through this flag and through `--set checkpoint=` alike. | — |
| `--ref` | slug | Rewrite the `ref`. Never inferred from a retitle. Takes a single id: with several it is a `kind=validation` error. | — |
| `--unlock-import-fields` | — | Permit `--set files=` and `--set needs=`, stamping the row with the plan values the patch replaces. Conflicts with `--relock-import-fields`. | off |
| `--relock-import-fields` | — | Drop that stamp: the next import restores whatever the plan states. Values are left as they are. | off |
| `--set` | `KEY=VAL`, repeatable | Any other settable field. | — |
| `--ndjson` | `-`, an NDJSON path, or a `.toml` record file | Batch form: each row patches its own ids with its own values, every row in one write. Conflicts with the positional ids and with `--status`, `--agent`, `--commit`, `--checkpoint`, `--ref` and `--set`. `--unlock-import-fields` and `--relock-import-fields` apply to every row. | — |
| `--dry-run` | — | Preview the call: every check runs as in a real update and the same envelope prints with `dry_run: true` added, but nothing is written and the store and its sidecar stay byte-identical. A missing store is refused, where a real update would create one. A real update's envelope carries no `dry_run` key. | off |

`--ndjson` rows take `ids` (a list, or a string such as `"1,2"`) or `id` (a single task id), plus
optional `status`, `agent`, `commit`, `ref`, `set` (an object of `--set` fields), `spec`,
`file_notes`, `closes`, `refs`, `reason` and `actor`. Every other row field, `files`, `needs`,
`title`, `checkpoint`, `effort`, `action` and `detail` among them, goes inside `set`, never beside
`ids`, as in `{"id":3,"set":{"files":["src/a.rs","src/b.rs"]},"reason":"<why>"}`; a list field
there takes an array or a comma-separated string. One given beside `ids` is refused with a hint
naming `set`. `spec` is the table `add-many` takes, validated the same way; each field it supplies
replaces the stored one and the others stay, a row with no spec gains one only if something moves,
and a re-issued `accept` list keeps the probes of entries it leaves unchanged. `changed[]` names
each moved field as `spec.<field>`. A spec reaches the store only this way: `--set spec=` is refused.
A dotted key such as `spec.outcome`, given beside `ids`, inside `set` or to `--set`, is refused
naming the key and the nested form it takes, `"spec":{"outcome":…}`. `ref` is accepted only on a
single-id row.

A spec printed by `tasks show --with spec` can be passed back as `spec` unstripped. Only
`plan probes --record` writes a probe, so an `accept` or `premises` entry's `probe` is accepted only
as an unchanged echo, equal to the stored probe of an entry identical in every other field; any
other is refused with `cannot be supplied — only plan probes --record writes it`. A `spec.ref` equal
to the row's `ref` is dropped, a differing one is refused (`spec.ref is the row's ref and cannot
change here; retitle the row instead`), and a row naming several ids may not carry one. An
`executor` of `""`, as `tasks show` prints an unset one, leaves the stored value.

`file_notes`, `closes` and `refs` take the shapes `add-many` takes and **replace** what the row
holds: `file_notes` replaces all of the row's `[[file_notes]]`, and `closes` and `refs` each replace
that list in its `[[backlog_links]]` entry while the other stays. An absent or `null` key leaves the
stored value; an empty object or list clears it, and a link left with neither list is dropped. A
note's path must be on the row's `files` as this row's own `set` leaves them, checked against each
task a row names. `changed[]` names them `file_notes`, `closes` and `refs`, and notes compare by
path, so reordering them moves nothing. A write that takes a path off `files` drops that path's
`[[file_notes]]` entry in the same write, reported in `changed[]` as `file_notes` and audited under the
row's reason; notes on paths the write did not drop stay. They have no positional form. On a flow with no `plan.toml`
the next `import-plan` rebuilds both tables from the plan, overwriting what these keys set. `set` keys go through the same allowlist as `--set`, and
`checkpoint` is set as `set.checkpoint`. A key given both as a row key and inside `set`, an unknown
key, and a task named by more than one row are each refused. The batch is all-or-nothing: every id
is resolved and every row validated before anything moves. A `.toml` path is read as a record file
of `[[record]]` rows with the same keys. The output is the id-list envelope below: `results[]` with
one entry per distinct task (a single resulting id prints the single-row form), never `rows`.

`--set` reaches `acceptance`, `action`, `agent`, `checkpoint`, `commit`, `coupling`, `deps_note`,
`detail`, `effort`, `status`, `title`, plus `files` and `needs` under `--unlock-import-fields`.
Three refusals carry their own hint instead of the generic list: `ref` is immutable through
`--set` and must be rewritten with `--ref`; `id` is minted by the store; `files` and `needs` are
owned by `tasks import-plan`, and that hint names the unlock flag. Passing the same field both as
a named flag and as `--set` errors rather than picking one.

`coupling`, `needs` and `files` take a comma-separated list — the same one `tasks add` takes —
and an empty value clears it. A `--set files=` patch carries no per-path annotations; those are
import-owned and are re-derived from the plan for the paths the row still claims. The two edge fields are validated against the whole store rather
than the row alone: a dangling target or an edge that would close a cycle is refused before the
row moves.

An unlocked patch records the value it replaced as the stamp's *base*. The base is the plan's own value, so a second patch keeps
the first one's base rather than overwriting it, and a patch back to the base drops the stamp —
a row that agrees with the plan overrides nothing. `--ref` re-keys the stamp to the new `ref`, together with the row's file notes, backlog links and finding links.
There are three ways out: publish the patch with `tasks render` and re-import, let the plan
change the line, or `--relock-import-fields`. The unlock is not a pin: `tasks render --check`
reports the divergence as `render/drift` from the moment of the patch, and every import that
sees a changed line reports `plan/override-released` and takes the plan's value back.

`--set title=` is refused when the new title derives a different `ref` than the old one did, unless `--ref` rides along in the same invocation; the refusal names the ref the new title
derives to. A retitle deriving the same ref lands on its own. The comparison is old derivation
against new, deliberately not against the stored `ref` — a duplicate title is minted a suffixed
ref and `import-plan --reconcile-record` adopts a record's ref, so a stored ref legitimately
diverges from what its title derives.

`--ref` refuses an empty slug, a slug starting `milestone:`, which keys a milestone's audit trail,
and a slug another row already holds (``ref `<target>` already belongs to another task``). A slug
held only by a removed task's `[[changes]]` trail is refused
too, with ``ref `<target>` holds a removed task's audit trail, so it stays retired`` and nothing
written; on an `--ndjson` row the message is prefixed `line N`. A rename moves the row's trail
with it, so the `ref` it left is free to claim again. It does **not** rewrite the
execution record — a rename orphans the row's `task_ref` there until the next
`import-plan --reconcile-record` re-adopts it.

On a store with `audit = true`, every plan field a call moves needs the row's `reason` and appends
one `[[changes]]` row per field (`old`, `new`, `actor`, `reason`, a timestamp). `file_notes`,
`closes` and `refs` count as plan fields. `old` and `new` hold a plain scalar as it stands and a
structured value (`files`, `needs`, `coupling`, the list-valued `spec.*`, `file_notes`, `closes`,
`refs`) as compact JSON, using the field names `tasks show` emits. The positional form
and `--ndjson` rows without a `reason` are refused for those fields; `status`, `agent` and `commit`
are unaudited. On a v2 flow `--set files=` and `--set needs=` need no `--unlock-import-fields` and
leave no stamp, since there is no import to override.

Several ids apply the same patch to each row under one lock and one sidecar write. Every id is
resolved and every row's patch validated before anything changes, so an unknown id or a refusal
on any row aborts the whole call and writes nothing. One id
prints the single-row envelope; several print `{"ok":true,"results":[…]}`, one entry per
distinct id in the order given, and the output options act on `results` (`--get id` prints one
id per line, `--get ref` one `ref`).

The ids are positional. A hidden `--id` flag (also spelt `--ids`) is accepted for the spelling
agents guess, takes the same comma-separated list, and is appended after the positional ids;
it is not listed in `--help`, so write the ids positionally.

| Key | Value | Meaning |
|---|---|---|
| `ok` | `true` | Success path only; a refusal arrives as a `kind=validation` error and moves nothing. |
| `id` | id | One id only: the patched row, echoing the positional argument. |
| `ref` | slug | One id only: the row's `ref` after the patch — the new one when `--ref` rewrote it. The join key the execution record's `task_ref` holds, so a caller recording the outcome needs no second read. |
| `changed` | field names, ascending | One id only: fields whose value moved. Each assignment is compared against what the row already held, so this is what moved rather than what was passed — a re-issued `--status done` reports `[]`. `import_override` joins the list whenever the call adds the stamp, adds a field to it, or drops it. |
| `results[]` | objects | Several ids only, in place of `id`, `ref` and `changed`: each row's `id`, `ref` and `changed`, as above. |
| `dry_run` | `true` | `--dry-run` only: the envelope reports what the call would change, and nothing was written. |

## `tasks remove`

Hard-deletes one row — the only verb that does. `import-plan` keeps every row it stops
producing, so a task deleted from the plan is retired here or not at all.

```bash
tomlctl tasks remove <id> --slug <slug>
tomlctl tasks remove <id> --slug <slug> --force
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | id | Task to remove. Required; an id no row carries is refused. | — |
| `--force` | — | Remove a row past `pending`, or one other rows depend on. Re-points each dependent's edges at the removed row's own dependencies. | off |
| `--reason` | text | Why the row goes. Required and non-blank on an audited store, where the removal appends a tombstone `[[changes]]` row (`field = "*"`, `old` the title), a `checkpoint` row (`old` the row's milestone, `new` empty) when the row had one, and, under `--force`, one `needs` row per rewired dependent, with `old` and `new` as compact JSON. | — |

Without `--force` two removals are refused, each naming what stands in the way: a row whose
status is not `pending`, named with its `ref` — the execution record's `task_ref` and the commit
train's SHA both join on it — and a row other rows depend on, named with those dependents. A
refusal writes nothing.

On a v2 flow (a `plan.toml` in the flow directory, or a store already holding a v2 key) the removal
also drops the row's `[[file_notes]]`, `[[backlog_links]]` and `[[finding_links]]` entries, since no
import follows to clear them. On a v1 flow the first two stay until the next import rebuilds both
tables; a store holding a finding link is a v2 store, so its link always goes with the row.

Under `--force` the removed id is pruned from every dependent's `needs` and `coupling`, **and
the removed row's own `needs` are spliced into each dependent's `needs`**: a dependent left one
edge short would dispatch ahead of work it still waits on, and one left pointing at the removed
id would make the store `dag/dangling-ref`. There is no `--dry-run`.

A successful removal also drops the row's `[[import_overrides]]` entry, so no stamp outlives the
row it keys on, and its `[[specs]]` entry. On a v2 store a removal raises `id_high_water`, so
`tasks add` never mints the id again; a v1 store gains no bytes.

| Key | Value | Meaning |
|---|---|---|
| `ok` | `true` | Success path only; a refusal arrives as a `kind=validation` error, never as `ok: false`. |
| `id` | id | The removed row, echoing the positional argument. |
| `ref` | slug | The removed row's `ref` — the join key the execution record and the commit train hold. |
| `rewired` | ids, ascending | Rows whose `needs` / `coupling` the removal moved. Empty when nothing depended on the row. |
| `pruned_override_fields` | subset of `files`, `needs`, in that order | Stamped fields the dropped `[[import_overrides]]` entry held — the values the next import takes from the plan instead. Empty when the row carried no stamp. |
| `plan_refs[]` | objects | Records that still name the removed id, each `{kind, id, field}`: a `plan.toml` `decision` (`binds`), `contract` (`tasks`), `handover` (`source_task` or `blocks`, one entry per field) or unapplied `request` (`task`), under the record's own id, then a `premise` of another row's spec whose `at` is `after:<id>` (`premises`), under that row's `ref`. Reported, never repaired: each stays dangling until it is re-pointed by hand, and `plan check` errors on a dangling decision bind or handover. Present only when one is found; a `plan.toml` that does not read reports none. |
