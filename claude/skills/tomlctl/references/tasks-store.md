# tomlctl — tasks store reference

The on-disk shape of `.claude/flows/<slug>/tasks.toml`, the `ref` rule that keys it, what the
graph engine recomputes on every read, the node cap that bounds it, and the behaviours the
engines are entitled to rely on. The store is canonical: it is the plan's only copy, and every
byte of it is written by a `tasks` or `plan` verb. The flag surface of the verbs that read it is
[tasks.md](tasks.md), and of those that write it [tasks-write.md](tasks-write.md); what the fields *mean* and which verb a carrier reaches for is the
`flow-contract-task-store` skill's job (`claude/skills/flow-contract-task-store/SKILL.md`).

## Contents

- [Store shape](#store-shape)
- [Ref derivation](#ref-derivation)
- [Derived graph products](#derived-graph-products)
- [The 512-node cap](#the-512-node-cap)
- [The snapshot read](#the-snapshot-read)
- [Frozen contracts](#frozen-contracts)

## Store shape

`.claude/flows/<slug>/tasks.toml` carries the top-level keys below, optional `[[file_notes]]`,
`[[backlog_links]]`, `[[finding_links]]`, `[[specs]]`, `[[milestones]]` and `[[changes]]` arrays,
and an `[[items]]` array. Keys are written in that order and the order is stable across writes, so
a write moves only the bytes it changes.

| Key | Set by |
|---|---|
| `schema_version` | always `8`, the one version this binary reads and writes; a write to a missing store creates it at `8`. A store at a newer version is refused as needing a newer tomlctl, and one at any other version, or with none, is refused as a shape this tomlctl no longer reads, naming `cargo xtask migrate`. A version-8 store still holding a `[[checkpoints]]` table or a row `checkpoint` key is refused the same way. |
| `last_updated` | a bare TOML date, restamped on every mutation |
| `audit` | `true` once the plan is approved; omitted otherwise. A non-boolean value is an error. |
| `id_high_water` | `tasks remove` and `plan milestone drop`: the highest id a removal retired. `tasks add` and `add-many` mint past it, so an id never names a second task. A bare integer, omitted while `0`; anything but a non-negative integer is an error. Written after `audit`. |

`[[file_notes]]`: `ref`, `file` and `note` — the annotation a row carries against one of its
`files` (`(new)` and the like), so `files` itself stays a list of bare paths for the file-claim
comparisons to read. A note may hold several `\n`-separated lines. Written from a row's
`file_notes` key by `tasks add-many` and `tasks update --ndjson`. `tasks remove` drops the row's
notes, `tasks add` and `tasks update --ref` drop any already keyed on the `ref` they claim (a
`ref` with no `[[changes]]` row; one with a trail cannot be claimed), and a `tasks update` taking
a path off `files` drops that path's note in the same write. Omitted while empty.

A note of the form `(owns: <concern>)`, alone or after one leading parenthetical, as in
`(new) (owns: ISO date parsing)`, declares that its file will hold the one implementation of that
concern. The `(new)` or `(delete)` before it reads as it would alone. `tasks update --slug` records
the owner in `.claude/owners.toml` when it stamps the commit of the row, once the row is `done`,
with the files its `paths` name taken from this row and the rows that need it
([tasks-write.md](tasks-write.md#tasks-update)). The form anywhere else in a note is prose.

`[[backlog_links]]`: `ref`, `closes` and `refs` — the `.claude/backlog.toml` ids a row links,
written from its `closes` and `refs` keys by `tasks add-many` and `tasks update --ndjson`. A
`closes` link says the task delivers the item; a `refs` link records the relation and gates
nothing. `tasks update --ref` re-keys the row's entry, as it does its `[[file_notes]]`;
`tasks remove` drops it; and `tasks add` and `tasks update --ref` drop any entry already keyed on
the `ref` they claim, which is never a `ref` holding a `[[changes]]` trail. An entry with no `ref`
or no id is dropped on read and on write, and the table is omitted while empty.

`[[finding_links]]`: `ref`, `store`, `fixes` and `settles` — the review findings a task answers,
shaped like `[[backlog_links]]` and keyed the same way. `store` is the review store's repo-relative
path; `fixes` holds the findings the task's work resolves, `settles` the ones it investigates and
proposes a fix for. Both lists are always written, an empty one as `[]`:

```toml
[[finding_links]]
ref = "fix-the-retry-bound"
store = ".claude/review/auth.toml"
fixes = ["F3", "F7"]
settles = []
```

It is the one link from a task to its findings. `tasks add-many` writes it from a row's
`review_store`, `fixes` and `settles` keys. `tasks remove` drops the row's entry, `tasks update --ref` re-keys
it, and `tasks add` and `tasks update --ref` drop any entry already keyed on the `ref` they claim.
An entry with no `ref`, or with neither `fixes` nor `settles`, is not stored: it is dropped on read
and on write, and the table is omitted while empty.

`[[specs]]`: one entry per row, keyed on `ref` — `outcome`, `constraints`, `accept`, `premises`,
`means`, `design`, `precedent`, `executor` and `surface`, the id of the milestone's surface the row
builds, written only when set. `accept` entries carry `behaviour`, `check`, `kind`,
`positive`, `writes_build` (absent reads `true`), the optional `run_by` and `covered_by` below, the
optional `expected_s` below, and a `probe` only `plan probes --record` writes; `kind` is absent while `check` is empty. A `premises` entry carries `claim`, `check`, `at` and the same
optional `probe`, written only by `plan probes --record --premises`, which may also hold `tree`, the
[content digest](plan-probes.md#when-a-premise-verdict-stands) the premise was checked on; an accept entry's probe never does. Only those two verbs write a
probe: `tasks add-many` refuses any supplied `probe`, and `tasks update` accepts one only as an
unchanged echo, equal to the stored probe of an entry identical in every other field, refusing any
other. A re-issued entry, accept or premise, matching in its other fields keeps its stored probe. A row's `status` is
`pending`, `in-progress`, `done`, `failed`, `deferred` or `parked`. An entry with no `ref` is dropped on read and on write.
`tasks remove` drops the spec keyed on the row, and `tasks add` and `tasks update --ref` drop any
already keyed on the `ref` they claim, which is never a `ref` holding a `[[changes]]` trail.

<a id="accept-owner"></a>**Accept owner.** `run_by` says who runs an `accept` check: `worker`, `gate`,
`covered` or `look`. `covered_by` is the exact command of one gate of the row's milestone, set
only with `run_by = "covered"`. Each key is written only when set, so an entry with neither keeps its
bytes. The effective owner is `run_by`, else `worker` for `writes_build = false` and `gate`
otherwise; `writes_build` keeps its one meaning, whether running the check builds, tests or writes.

| Owner | Who runs the check |
|---|---|
| `worker` | The task's worker, through [`plan task-check`](plan-task-check.md), which runs it as kind `accept` whether or not it builds. [`plan emit gate-list`](plan-engine.md#plan-emit-gate-list) lists it only as a [pending task check](plan-engine.md#pending-task-checks), when the row's task-check result does not hold it passed. Probes skip a building one. |
| `gate` | The milestone's gate. `gate-list` turns it into a proof, under `proofs`, when the runner module reads it as a narrowed run of a suite gate of the milestone, so the suite's results prove it and it is not run again; otherwise it stays a command. Either way `plan task-check` runs it too, in its stored form, as kind `test`; one marked `effect = "external"` is held, never proved, and only the gate runs it. |
| `covered` | Nobody separately: the gate `covered_by` names runs it. `gate-list` proves it as for `gate` when the runner module reads it, and `plan task-check` then runs it as kind `test`; otherwise `gate-list` skips it, trusted unproved, and neither runs it. |
| `look` | The visual inspector, never a command: the entry carries `states`, the milestone's capture states it is judged on, its `behaviour` is the criterion and its `check` stays empty. Probes skip it, and it never counts as discriminating beside a guard. |

`states` is allowed only with `run_by = "look"`, which needs a non-empty `states` and an empty `check`.

`effect = "external"` marks a check whose command has an effect outside the working tree, such as a
deploy or an install. It is allowed only on an entry whose effective owner is `gate`, so no probe
ever runs it; `external` is the one value, and the key is written only when set.

<a id="accept-expected"></a>`expected_s` is the whole number of seconds the check is expected to
run, written only when set; a negative or non-integer value is refused on read. [`plan
task-check`](plan-task-check.md#the-list) does not run a check whose `expected_s` exceeds its
`--budget-s` and records it `deferred_to_gate`, so the gate's pending tier runs it first. [`plan emit
gate-list`](plan-engine.md#plan-emit-gate-list) carries it as the entry's `expected_s`, and `--run-dir`
writes that entry's `timeout_s` as at least twice it.

`tasks add`, `add-many` and `update` refuse an unknown `run_by`,
`covered` without `covered_by`, `covered_by` without `covered`, an unknown `effect` and `effect` on
an entry the gate does not run; `plan check` reports the same as
`plan/accept-owner-invalid`, and a `covered_by` matching no gate of the milestone as
`plan/accept-cover-unknown`. `plan view` prints the owner as a `Run by:` line under each check.

`[[milestones]]`: one row per milestone, in milestone order: `id`, `rationale` (the milestone's
goal), `gates`, `gate_probes`, `elaboration` (`upfront`
when absent, `deferred`, `elaborated` once a deferred milestone's tasks exist, or `dropped`) and
`defer_reason`, `serves` (the brief's success criteria ids it works towards) and `support` (one line on what kind of support work it is when it serves none), both set by `plan milestone add|update` and omitted while empty, and `after`, the earlier milestone ids this one runs after, set by
`plan milestone add|update --after` and omitted while empty. A `dropped` milestone, written by `plan milestone drop`, keeps its row with `drop_reason`, `dropped_rows` (the removed task ids) and `dropped_files`, each omitted while empty; it holds no task, is never scheduled, and its id is never reused. `ui_states` lists the capture states the milestone's visual pass judges and `ui_controls` the planted-defect states the inspector must fail; each is omitted while empty. `ui_describe` is a table from a state or control name to what it shows, with its route and fixture, written by `--ui-describe` and omitted while empty; nothing in it marks a control. `surfaces` holds the screens, panels or pages the milestone builds or reshapes, in place of those three keys and never beside them: written as `[[milestones.surfaces]]` by [`plan surface set`](plan-surface.md), whose page lists its keys, and omitted while empty. `external_gates` lists the gates, each the exact command of one of `gates`, whose effect reaches outside the working tree; it is omitted while empty. `gate_probes` is a list of `{gate, probe, verdict, at}` tables written as
`[[milestones.gate_probes]]` and omitted while empty: `gate` is one of the milestone's `gates`,
`probe` a cheap command that fails where that gate cannot pass here, and `verdict` (`holds`, `fails`
or `broken`) and `at` (the capture's head) are written only by `plan probes --record --gates`
([plan-probes.md](plan-probes.md#gate-probes)).

Four gate metadata fields sit beside `gate_probes`, each set by `plan milestone add|update`
([plan.md](plan.md#plan-milestone-add)) and omitted while empty. `gate_reruns` is a list of `{gate, rerun}` tables written as
`[[milestones.gate_reruns]]`, at most one per gate: `rerun` reruns only the named failed tests of
`gate`, with the placeholders [`gate rerun`](gate.md#gate-rerun) lists standing for the failed ids. `gate_locks`
is a list of `{gate, lock}` tables written as `[[milestones.gate_locks]]`: `lock` is a repo-relative
lock file `gate` takes, which `tomlctl gate reap` may remove. `base_links` lists the repo-relative
directories the base tree links from the main tree instead of installing, such as `node_modules`,
and `base_copies` the repo-relative untracked or ignored files it copies in, such as `.env`. In all
four, `gate` is one of the milestone's `gates` and a path is repo-relative.

Two base keys follow them, set the same way and omitted while empty. `base_overlays` lists the repo-relative directories whose git-ignored files
the base tree takes from the main tree, for a folder that also holds tracked files, which a
`base_links` entry cannot name. `base_cleanup` is one command, a string, run after a base rerun to
clean up what it left behind.

`[[changes]]`: the audit trail an audited store appends — `at`, `ref` (or `milestone:<id>`), `field`,
`old`, `new`, `actor` and `reason`. `field` is a row field, `*` for an added or removed row,
`spec.<field>` for a spec field, or `file_notes`, `closes` or `refs`. `old` and `new` hold a plain
scalar as it stands and a structured value as compact JSON, so a reader can parse them. The trail
outlives the row it records, so a removal stays as a tombstone, with a `milestone` row naming the
milestone the row left, and its `ref` (a `milestone:` key
excepted) stays retired: `tasks add` suffixes past it and `tasks update --ref` refuses it. A rename
moves the row's trail to the new `ref`, freeing the old key.

`[[finding_links]]`, `[[specs]]`, `[[milestones]]` and `[[changes]]` follow `[[backlog_links]]`, in
that order, and are omitted while empty.

`[[items]]`: `id`, `ref`, `title`, `effort`, `status`, `milestone`, `files`, `needs`,
`coupling`, `action`, `detail`, `agent`, `commit`. A row's `milestone` is the id of the
`[[milestones]]` row holding it, empty for a row no milestone holds. Per-path
annotations are not on the row — they are `[[file_notes]]` entries keyed by `ref`, as backlog
links are `[[backlog_links]]` entries.

Unknown keys are dropped — the store is tool-owned and every write re-emits it from this shape.
Bodies are LF-normalised on both read and write, and a body containing a backslash serialises as
a `'''` literal string, which golden fixtures must expect.

The array is named `items` so the generic `tomlctl items` read machinery (`list`, `get`)
applies to task rows unchanged.

## Ref derivation

A row's `ref` is the title `tasks add` or `add-many` is given, lowercased, with runs of
whitespace and hyphens collapsed to a single hyphen, underscores kept, and every other character
dropped. The precedent is the GitHub heading-anchor rule; collapsing runs is the divergence that
keeps `Setup & Config` from slugging to `setup--config`, and keeping underscores the one that
keeps a `ref` stable for a title that holds them.

A title whose ref is already taken, by a live row or by a removed row's `[[changes]]` trail,
takes the first *free* `-2` / `-3` suffix. A title carrying no slug characters is refused rather
than keyed to an empty string.

## Derived graph products

Only `needs`, `coupling` and each row's `milestone` are stored. Everything else is recomputed
on every read: the ready frontier and its file-claim holds, Kahn layers, `closure_up` /
`closure_down`, `overlap` pairs, and each group's maximal elements and `valid_cut`. A
milestone group is committable exactly when the union of it with every earlier group is a
**lower set** under the dependency order; its **antichain of maximal elements** is enough to
name it, because the closure of those elements is the group.

Determinism is total: ascending id tie-breaks everywhere, layers sorted ascending, groups in
`[[milestones]]` order, edges grouped by kind in declaration order.

## The 512-node cap

The engine's reachability bitsets are fixed-width, so a store past **512 rows** fails graph
construction with `graph exceeds 512 tasks`. `ready`, `closure`, `snapshot`,
`edges --kind overlap` and `add`'s cycle check all surface that as a refusal.

`tasks check` answers differently: it reports its non-graph classes
(`dag/duplicate-number`, `dag/dangling-ref`, `milestone/orphan-task`) and
raises `dag/unbuildable` in place of the graph-derived ones, so a store above the cap exits `1`
instead of reading as a clean bill. A duplicate id or a dangling edge already accounts for a
refusal, and those findings then stand on their own.

## The snapshot read

`tasks snapshot` is one consistent read of everything a flow viewer renders: the store, its
graph products, the flow's `plan.toml`, and the hook-written agent records.

```bash
tomlctl tasks snapshot --slug <slug>
```

It reads three files from one directory. `tasks.toml` is the target and must exist; its two
companions — `agents.toml` and `plan.toml` — are resolved as siblings of the store path, under
`--file` as under `--slug`, and each reads as empty when absent. Under `--file` the envelope's
`slug` is the store's parent directory name, the value a `--slug` read of the same store would
carry.

The envelope's keys, in emission order:

| Key | Holds |
|---|---|
| `schema` | the envelope's own version, `1` |
| `revision` | the input fingerprint, below |
| `slug` | the flow slug |
| `running_milestone` | the `<id>` of the oldest open run in `plan.toml` whose `step` is `implement:<id>`, `""` with no such run or no `plan.toml` |
| `tasks` | one object per row in store order: `id`, `ref`, `title`, `effort`, `status`, `milestone`, `files`, `needs`, `coupling`, `action`, `detail`, `agent`, `commit`, then the keys below |
| task `spec` | the row's spec, absent when the store holds none for its `ref`: `outcome`, `constraints`, `means`, `executor`, `design`, `precedent`, `accept`, `premises`, and `surface` only when set; each accept and premise entry carries `probeable`, `false` when the probe emitter would skip it, and `probe` once recorded, and an accept entry `expected_s` when it declares one |
| task `file_notes` | object of path to note for the row's `ref`, `{}` when none |
| task `closes`, `refs` | the backlog ids of the row's backlog link, `[]` when none |
| task `finding` | `{store, fixes, settles}` from the row's finding link, absent when none |
| `layers` | the Kahn layers of the graph in dependency order, each ascending; every row lands in exactly one |
| `frontier` | the `tasks ready` shape, with every `in-progress` row passed as in flight |
| `edges` | the `tasks edges` list, every kind |
| `milestone_groups` | per `[[milestones]]` row: `id`, `rationale`, `members`, `maximal`, `valid_cut` |
| `agents` | every `[[agents]]` row of `agents.toml` verbatim, unknown keys included |
| `milestones` | one object per `[[milestones]]` row recording more than its id and rationale, holding only `id`, `gates`, `elaboration`, `defer_reason`, `after`, `serves` and `support`, each absent while empty, `gate_probes` (`gate`, `probe`, `verdict`, `at`) and `gate_passed`, `true` while the milestone's gate stands passed and absent otherwise; the other milestone keys, such as `external_gates`, `surfaces`, the `ui_*` and `baseline_*` lists, `ui` and the gate metadata, are read with `tomlctl items list .claude/flows/<slug>/tasks.toml --array milestones` |
| `changes` | the `[[changes]]` trail in stored order: `at`, `ref`, `field`, `old`, `new`, `actor`, `reason` |
| `plan` | the `plan.toml` store as JSON in its own shape, `null` when the flow has no `plan.toml` |

**`revision`** is the first 16 hex characters of a SHA-256 over the three files in the order
`tasks.toml`, `agents.toml`, `plan.toml`, each contributing its byte
length as a little-endian `u64` and then its bytes; an absent file contributes a zero length. It
is computed from the raw bytes **before** any file is parsed, so a write landing mid-read leaves
a stale revision over fresh content — which the next poll corrects — and never a fresh revision
over stale content, which a poller comparing revisions would skip. Two snapshots with equal
revisions read identical inputs.

**It is read-only.** A plain read creates nothing: no absent companion is seeded, no sidecar is
written. `--verify-integrity` checks each file that exists against its own sidecar and may leave
a lock file under `.claude/.locks/`; nothing else is written. A cycle, a dangling edge or a
store past the 512-node cap refuses the whole snapshot, as it does `ready`.

## Frozen contracts

Behaviours the engines and glimpse depend on. Changing any of these is a breaking change, not a
refactor.

- **`ref` is the primary key.** Every side table joins on it, and it moves only through
  `tasks update <id> --ref <new-ref>`, which re-keys the row's side-table entries with it.
- **Only `tasks remove` and `plan milestone drop` delete rows**, and never implicitly; each drops
  a row's side-table entries with it and raises `id_high_water`, so the id is never minted again.
- **The store is the only copy of the plan.** No verb rebuilds it from another document, so a
  damaged store is restored from git, as the `flow-contract-task-store` skill's recovery section
  says.
- **A cyclic store is refused, never partially answered**, by `ready`, `closure` and
  `snapshot`.
