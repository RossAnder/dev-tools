---
name: flow-contract-task-store
description: "Contract for a flow's task DAG at `.claude/flows/<slug>/tasks.toml` and the `tomlctl tasks` verbs — row fields and side tables, the `ref` key rule, statuses, edges and graph products, `check` classes, the writer rule and recovery. Consult before reading or writing tasks.toml."
---

## Task-store contract

`.claude/flows/<slug>/tasks.toml` is a flow's task DAG: one row per task, the two stored edge sets, the milestones the rows belong to, each row's spec, and the audit trail of an approved plan. It is canonical. There is no plan document behind it: the store is the plan's only copy, every byte of it is written by a `tomlctl tasks` or `tomlctl plan` verb, and a reader views it through `plan view` rather than a rendered markdown file. Everything a carrier would otherwise re-derive in prose (the frontier, file-claim intersections, milestone closures) is a verb.

The flag tables for every verb live in [`claude/skills/tomlctl/references/tasks.md`](../tomlctl/references/tasks.md) (the read verbs) and [`tasks-write.md`](../tomlctl/references/tasks-write.md) (the mutating verbs), and the on-disk shape in [`tasks-store.md`](../tomlctl/references/tasks-store.md); the `plan` verbs that write the side tables are in [`plan.md`](../tomlctl/references/plan.md). This document is the contract: what the fields mean, which verb an engine reaches for, and the rules that bind the plan, implement, review and apply engines.

### 1. Store schema

```toml
schema_version = 8
last_updated = 2026-09-07
audit = true
id_high_water = 12

[[file_notes]]
ref = "add-the-retry-guard"
file = "src/retry.rs"
note = "(new)"

[[backlog_links]]
ref = "add-the-retry-guard"
closes = ["B-aaaa1111"]
refs = ["B-bbbb2222"]

[[finding_links]]
ref = "add-the-retry-guard"
store = ".claude/review/auth.toml"
fixes = ["F3"]
settles = []

[[specs]]
ref = "add-the-retry-guard"
outcome = "what must be true afterwards"
constraints = ["must not change the public signature"]
accept = [{ behaviour = "a retry after 429 waits the header's delay", check = "cargo nextest run -E 'test(retry_after)'", kind = "forward", positive = "", writes_build = true }]
premises = [{ claim = "fn parse exists in src/a.rs", check = "grep -q 'fn parse' src/a.rs", at = "base" }]
means = [{ text = "use the backoff helper", binding = "required", detail = "why this is required" }]
design = ["design/store.md#locking"]
precedent = ["call src/b.rs::backoff"]
executor = "lite"

[[milestones]]
id = "A"
rationale = "store, schema and graph engine — buildable alone"
gates = ["cargo nextest run --manifest-path x/Cargo.toml"]
elaboration = "upfront"
defer_reason = ""
after = []

[[changes]]
at = 2026-11-05T12:00:00Z
ref = "add-the-retry-guard"
field = "spec.outcome"
old = "..."
new = "..."
actor = "orchestrator"
reason = "..."

[[items]]
id = 12
ref = "add-the-retry-guard"
title = "Add the retry guard"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/retry.rs"]
needs = [10]
coupling = []
action = "…"
detail = "…"
agent = ""
commit = ""
```

| Field | Owner | Meaning |
|---|---|---|
| `schema_version` | the tool | Always `8`, the one version this binary reads and writes; seeded by the auto-create write path ([`tasks-store.md`](../tomlctl/references/tasks-store.md#store-shape)). A store at a newer version is refused as needing a newer tomlctl, and one at any other version, or with none, as a shape this tomlctl no longer reads, naming `cargo xtask migrate`. A version-8 store still holding a `[[checkpoints]]` table or a row `checkpoint` key is refused the same way. |
| `last_updated` | the tool | Bare TOML date, restamped on every mutation. Nothing else writes it. |
| `audit` | `plan approve` | `true` once the plan is approved, absent otherwise. Read strictly: a non-boolean is an error, not `false`. |
| `id_high_water` | `remove`, `plan milestone drop` | The highest id a removal retired, absent while none has. Read strictly: anything but a non-negative integer is an error. |
| `[[milestones]]` | `plan milestone` and `plan surface` verbs | One row per milestone: its `id`, its goal as `rationale`, and its execution facts (below). Group *membership* is not here — it is on each row. |
| `[[file_notes]].ref` / `.file` / `.note` | an `add-many` / `update --ndjson` row | The annotation a row carries against one of its `files` — `(new)` and the like. A row's `files` holds bare paths because every file-claim comparison reads them, so this is where the annotation lives. |
| `[[backlog_links]].ref` / `.closes` / `.refs` | an `add-many` / `update --ndjson` row | The `.claude/backlog.toml` ids a row links, split by link strength (below). |
| `[[finding_links]].ref` / `.store` / `.fixes` / `.settles` | an `add-many` row | The review findings a row answers: `fixes` it resolves, `settles` it investigates and proposes a fix for, in the review store `store` names. |
| `[[specs]]` | `add-many` / `update --ndjson` | The row's spec, keyed on `ref` (below). |
| `[[changes]]` | the tool, on an audited store | The audit trail (below). |
| `id` | `add` / `add-many` | The task number, minted one past the highest of `max(id)` and `id_high_water`. |
| `ref` | derived (§2) | Primary key. |
| `title`, `effort`, `files`, `needs`, `milestone`, `action`, `detail` | the plan, through `add-many` and `update` | The row's plan fields. On an audited store each change needs a reason and appends a `[[changes]]` row. |
| `status`, `agent`, `commit` | the execution | Unaudited. `status` is §3's vocabulary; `commit` is the SHA the orchestrator stamps after the milestone commit. |
| `coupling` | `add` / `update` | Acceptance-reachability edges (§4). |

`milestone` is a row's milestone, or `""` for a row no milestone holds. `add` and `update` refuse a milestone id no `[[milestones]]` entry declares, naming the ones it does; `""` is the "no group" spelling and stays legal.

`[[items]]` is the array name on purpose: the whole `items list` predicate, projection and aggregation surface applies to task rows unchanged. The store sits under `.claude/`, so the write-path containment guard, the exclusive lock, the `.sha256` sidecar and the auto-create-from-seed all apply without special-casing.

Fields not in the table above are dropped on write. The store is tool-owned; a hand-added key does not survive the next mutation. Every side table is omitted while empty.

**Backlog links.** A row links `.claude/backlog.toml` items through the `closes` and `refs` keys of its `add-many` or `update --ndjson` row. A `closes` link says the task delivers the item; a `refs` link records the relation and gates nothing. Each linked row gets one `[[backlog_links]]` entry keyed by its `ref`, and an entry with no `ref` or no id is dropped on read and on write. `tasks remove` drops the row's entry, and `tasks update --ref` re-keys it to the new `ref`.

**Specs.**

- **`[[specs]]`** is one entry per row, keyed on `ref`, a side table rather than row fields. An entry with no `ref` is dropped on read and write. `tasks remove` and a `ref` another row claims drop the spec keyed on it; `tasks update --ref` re-keys it with the row.
- **`accept`** entries take `behaviour`, `check`, `kind` (`forward` \| `falsifier` \| `guard`), `positive` and `writes_build`, plus the owner keys [`tasks-store.md`](../tomlctl/references/tasks-store.md#accept-owner) lists. `kind` may be absent only while `check` is empty, so a deferred milestone's row can state a behaviour before anything exists to label; a `check` without a `kind` is refused. `writes_build` absent reads as `true`; only an explicit `false` is probed. Only `plan probes --record` writes `probe`; [`tasks-store.md`](../tomlctl/references/tasks-store.md#store-shape) says when a supplied one is accepted. A re-issued `accept` list keeps the stored `probe` of every entry that matches in all its other fields, so it moves nothing, and any difference leaves that entry unprobed.
- **`premises`** entries take `claim`, `check` and `at`, where `at` is `base` or `after:<id>`. The id must be written canonically (`after:3`, not `after:03` or `after:+3`) and name a row in the store or the same batch. An entry may also carry a `probe` verdict, which only `plan probes --record --premises` writes; a supplied one is accepted on the same terms as on an `accept` entry.
- **`means`** entries take `text`, `binding` (`required` \| `suggested`, mandatory) and `detail`.
- **`precedent`** entries open with their use word, `call`, `extend` or `follow`, or read `none found: <search>` ([what each means](../tomlctl/references/tasks-write.md#tasks-add-many)). An entry with no use word is the old form: it is stored as given and means extends or follows.
- **`executor`** is `tool`, `clerk`, `lite` or `deep`.
- **`surface`** is the id of the surface of the row's milestone that the row builds, absent on every other row.
- **Unknown keys are refused** inside `spec`, `accept`, `premises` and `means`, each refusal naming the row's line and the accepted set. The store's own reader still drops unknown keys, as for every table.

**Milestones and the audit trail.**

- **`[[milestones]]`** hold each milestone's `id` and `rationale` with its execution facts: `gates`, `elaboration` (`upfront` when absent, `deferred`, or `elaborated` once a deferred milestone's tasks exist, or `dropped` once `plan milestone drop` has removed its rows and kept the milestone as a record with `drop_reason`, `dropped_rows` and `dropped_files`), `defer_reason`, `serves` and `support` (the success criteria it serves, or what support work it is; `plan milestone add|update --serves|--support`) and `after` (earlier milestone ids this one runs after; set by `plan milestone add|update --after`), with the capture, probe and gate metadata keys `tasks-store.md` lists. A `plan milestone` verb writes them. The one key it does not write is `surfaces`, the screens, panels or pages the milestone builds or reshapes, each with its job, states, must-haves and parts: [`plan surface`](../tomlctl/references/plan-surface.md) does, and a milestone holds `surfaces` or `ui_states`, never both.
- **`audit`** is set by `plan approve`. From then on a plan field changes only with a reason, and each change appends a `[[changes]]` row (§5). `[[changes]]` outlives the row it records, so a removal remains as a tombstone (`field = "*"`, `old` the removed title, `new` empty), followed by a `milestone` row whose `old` names the milestone the row left. `actor` defaults to `orchestrator`. A milestone's rows use `ref = "milestone:<id>"`. `old` and `new` hold a plain scalar as it stands and a structured value as compact JSON, using the field names `tasks show` emits, so a reader can parse them.
- **`id_high_water`** keeps an id from naming a second task, because plan records (`Decision.binds`, `Contract.tasks`, `Handover.source_task`) and a premise's `after:<id>` name tasks by id. `tasks remove` and `plan milestone drop` raise it to the highest id removed, and `add` and `add-many` mint past it, so a record naming a removed task stays a dangling `plan check` finding instead of silently binding the new one.

### 2. The `ref` rule

A row's `ref` is derived from the title `add` or `add-many` is given, or that a retitle under `update --ref` sets. The rule is the GitHub heading-anchor rule with two deliberate divergences: runs of whitespace and hyphens collapse to a **single** hyphen (`Setup & Config` → `setup-config`, not `setup--config`), and underscores are kept rather than stripped. Everything else outside `[a-z0-9_]` is dropped after lowercasing. A title carrying no slug characters at all is refused rather than keyed to an empty string.

A title colliding with a `ref` already taken — by a live row, or by a removed row's `[[changes]]` trail — takes the first free `-2` / `-3` suffix.

`ref` is the store's primary key, and the key every side table joins on. That is why it is immutable through `--set` and reachable only through an explicit `tasks update <id> --ref <slug>`, which re-keys the row's side-table entries with it. A `--set title=` deriving a different ref is refused unless `--ref` rides along, so a retitle moves the key deliberately or not at all.

### 3. Status vocabulary

`pending` · `in-progress` · `done` · `failed` · `deferred` · `parked`. Case-sensitive — `Done` is not `done`. `failed` means the task was tried and missed its accept checks; `parked` means only a human can unblock it. Either stalls its dependents.

A new row arrives `pending`.

### 4. Edge kinds, and what is derived

Two edge sets are **stored**:

- `needs` — what the task waits on.
- `coupling` — acceptance-reachability edges: ids whose work this row's acceptance command exercises. Counted in the in-degree exactly like `needs`, so a coupling edge pushes its dependent a layer back.

Everything else about the graph is **computed on every read and never persisted**: the ready frontier, the Kahn layers, `closure_up` / `closure_down`, `overlap` (two rows claiming a file with no directed path either way), and each milestone group's maximal elements and `valid_cut`. The one group fact that *is* stored is a row's `milestone`.

**Lower set and antichain** are the terms for the milestone cut rule. A group is committable exactly when the union of it with every earlier group is a **lower set** (downward-closed) under the dependency order — nothing in the prefix depends on anything outside it. The group's **antichain of maximal elements** — the tasks with no dependents inside the group — is enough to name it, because the closure of those elements *is* the group.

### 5. Verb semantics

Read verbs take `--verify-integrity`; write verbs take the write-integrity bundle. Every verb emits JSON on stdout.

**`add`** — append one row, minting its id and `ref`. Dangling dependency targets and cycles are refused before anything is written. Returns `{ok, id, ref, batch}`, where `batch` is the zero-based Kahn round the row lands in, plus `advisories` when the row's `ref` took over an orphan `[[specs]]` entry and discarded it. On an audited store it is refused, having no reason channel; use `add-many`.

```bash
tomlctl tasks add --slug <slug> --title "Extract the token reader" --effort S --files src/auth/token.rs --needs 3,4 --milestone B --action "Move read_token out of session.rs"
```

**`add-many`** — the same validation over NDJSON, one row object per line, all-or-nothing: a malformed line, a dangling target or a cycle aborts before the file is touched. Two rows in one batch may reference each other. An **unknown input key is a hard error** naming the row's 1-based index and listing the accepted key set — a mistyped `neds` would otherwise silently discard an edge. `spec` is the row's spec table (§1); `file_notes` maps a path on the row's own `files` to its non-blank annotation; `closes` and `refs` are backlog id lists; `review_store`, `fixes` and `settles` form its finding link. They land in `[[specs]]`, `[[file_notes]]`, `[[backlog_links]]` and `[[finding_links]]`. On an audited store every row needs a non-blank `reason` and appends a `[[changes]]` row with `field = "*"`; `actor` names the author. Returns `{ok, added, rows}` with per-row `id`, `ref` and `batch`, plus `advisories` on the same terms as `add`, one line per such row.

```bash
printf '%s\n' '{"title":"Add the retry guard","effort":"S","files":["src/retry.rs"],"needs":[3]}' | tomlctl tasks add-many --slug <slug> --ndjson -
```

**`update`** — patch the mutable fields of one row, or of several given as an id list (`8,9,14` or `8 9 14`). Several ids take the same patch under one lock and one write; every id is resolved and every row's patch validated first, so an unknown id or one refused row writes nothing. One id prints `{"ok":true,"id":…,"ref":…,"changed":[…]}`; several print `{"ok":true,"results":[{"id":…,"ref":…,"changed":[…]},…]}`. `ref` is the row's key as the write left it — the new one after `--ref`. `--ref` names one row's key and so takes a single id. `--ndjson <SRC>` is the batch form: each row (`ids` or `id`, plus optional `status`, `agent`, `commit`, `ref`, `set`, `spec`, `file_notes`, `closes`, `refs`, `reason` and `actor`) carries its own patch, every row lands in one write, and the batch is all-or-nothing; it conflicts with the positional ids and the value flags, and prints the same `results[]` envelope. `changed[]` reports what actually moved, not what was passed, so a re-issued `--status done` reports no change. `--set` reaches `title`, `effort`, `status`, `milestone`, `agent`, `commit`, `files`, `needs`, `action`, `detail` and `coupling`. A row's spec changes only through an `--ndjson` row carrying a `spec` table beside its id (`--set spec=` is refused); each supplied spec field replaces the stored one and the rest stay, and `changed[]` reports `spec.outcome`, `spec.accept` and so on. `file_notes`, `closes` and `refs` take the shapes `add-many` takes, each replacing what the row holds: an absent key leaves it and an empty value clears it, and a note's path must be on the row's `files` as the same row leaves them. On an audited store every moved plan field needs the row's `reason` and writes a `[[changes]]` row per field; the positional form has no reason channel and is refused for those fields. `status`, `agent` and `commit` are unaudited. A patch taking a path off `files` drops the row's note on that path in the same write, so a path added back later regains no stale annotation; `changed[]` reports it as `file_notes` and an audited store records it under the row's `reason`. Refusal on any row persists nothing.

```bash
tomlctl tasks update <id> --slug <slug> --status in-progress --agent plan-worker-deep
tomlctl tasks update 8,9,14 --slug <slug> --status done
printf '%s\n' '{"ids":[8,9],"status":"done","commit":"<sha>"}' '{"id":14,"status":"failed"}' | tomlctl tasks update --slug <slug> --ndjson -
```

`needs` and `coupling` are validated against the whole store — a dangling target or an edge closing a cycle is refused before the row moves. `--ref` re-keys the row's file notes, backlog links, finding links, spec and audit trail to the new `ref`.

**`remove`** — hard-delete one row. Only `remove` and `plan milestone drop`, which removes a milestone's rows whole, take a row out of the store. Two removals are refused unless `--force`: a row past `pending`, named with its `ref`, and a row other rows depend on, named with its dependents. Under `--force` the removed id is pruned from every dependent's `needs` and `coupling` **and the removed row's own `needs` are spliced into each dependent's** — a dependent left one edge short would dispatch ahead of work it still waits on. `rewired[]` names the rows whose edges moved. There is no `--dry-run`, and a refusal writes nothing.

A successful removal drops the row's `[[specs]]`, `[[file_notes]]`, `[[backlog_links]]` and `[[finding_links]]` entries and raises `id_high_water` to the removed id (§1). On an audited store `--reason <text>` is required: the removal writes a tombstone `[[changes]]` row, and a forced one also writes a `needs` row for each dependent it rewires. `plan_refs[]` names the plan records still pointing at the removed id; they are reported, never repaired.

```bash
tomlctl tasks remove <id> --slug <slug> --force --reason "<why>"
```

**`show`** — one row's object, or for an id list an array of row objects in the order given, `--with` applied to each; an unknown id fails the whole call. Without `--with` the output is the summary shape (`id`, `ref`, `title`, `effort`, `status`, `milestone`, `files`, `needs`, `coupling`). `id` is always emitted whatever `--with` selects, so a fetched row can be matched back to the id that was asked for. `deps` is the row's own direct targets; `dependents` is the transitive successor set. `absent` lists the row's `files` that do not exist under the repo root, in `files` order and `[]` when all exist.

The `spec` part adds the row's `[[specs]]` entry under `spec`, and no key when the row has none.

The `files` part adds three keys after `files`, always present when it is selected. `file_notes` maps each path the row claims that carries a `[[file_notes]]` entry to its note, `{}` when none does. `new_files` and `deleted_files` list the paths whose note marks a created or a removed file, in the row's `files` order and possibly empty. The kind is derived from the note on read, never stored: a note counts only when it opens with a parenthetical whose first word — after optional whitespace, case-insensitive — is `new`, `create` or `created` (a new file) or `delete`, `deleted`, `remove` or `removed` (a removed one), followed by optional whitespace and one of `)`, `,`, `;`, `:` or `—`. So `(NEW)`, `( created )` and `(new, generated)` mark a new file, while `(new thread)` describes an addition to an existing one and `(remove the call)` an edit.

A linked row (§1) carries `backlog` after the selected parts: `{"closes": [...], "refs": [...]}` holding backlog ids, ungated by `--with`, absent from an unlinked row, and never on a summary nested under `deps` / `dependents`.

```bash
tomlctl tasks show <id> --slug <slug> --with spec,files,deps
```

**`list`** — task rows through the shared query surface: `--where` / `--where-in` / `--where-prefix` and the rest, `--grep` / `--grep-field`, `--select` / `--pluck`, `--sort-by` / `--limit`, `--count` / `--count-by` / `--group-by`, `--ndjson` / `--raw` / `--lines`.

```bash
tomlctl tasks list --slug <slug> --where status=pending --select id,ref,files --ndjson
```

**`edges`** — the edge list as `{kind, from, to}`, `from` being the prerequisite. `--kind needs|coupling|overlap` narrows it; `--dot` emits Graphviz source instead.

```bash
tomlctl tasks edges --slug <slug> --kind overlap
```

**`ready`** — the dispatchable frontier: `{ready[], held[{id, blocked_on_file, holder}], next[], blocked[{id, blocker, blocker_status}]}`. `ready` excludes what `held` names, so it is directly dispatchable. `held` is the file-claim exclusion against the ids passed to `--in-flight`, `next` is what becomes ready once the current round lands, and `blocked` names the rows no later wave can reach — each with the **nearest ancestor** stranding it and that ancestor's status. The walk climbs through intervening `pending` rows, so the id named is the stall itself and never a pending row between, which is what makes `blocker` directly the row to resume. An ancestor stalls when it is neither `done`, nor `pending`, nor declared in flight, so a task genuinely being worked keeps its dependents in `next` while one a crashed run left behind puts every pending row behind it in `blocked`, and an empty frontier still separates a finished graph from a stalled one.

The four buckets do not partition the pending set. `next` is one wave deep by design, so a healthy row two or more waves out is enumerated by none of them; only `blocked` reaches arbitrarily far back, because a stall strands everything behind it.

```bash
tomlctl tasks ready --slug <slug> --in-flight 3,4
```

**`closure`** — a milestone group as `{milestone, members[], maximal[], dependency_closure[], valid_cut}`, or one task's walk as `{task, direction, ids[]}`. `valid_cut` covers the union of the group with every earlier one, so it reads as "committable here", not "self-contained". `members` is the group and `dependency_closure` everything it reaches upward. Both are reported because they coincide exactly when every dependency already sits in an earlier group, which is the case a reader cannot use to tell them apart.

```bash
tomlctl tasks closure --slug <slug> --milestone A
tomlctl tasks closure --slug <slug> --task <id> --up
```

**`check`** — the invariant checks (§7).

```bash
tomlctl tasks check --slug <slug>
```

**`snapshot`** — one read of everything a flow viewer renders: the rows, `layers`, the `ready` frontier with every `in-progress` row counted as in flight, the edge list, each milestone group, the `agents.toml` rows verbatim, the milestones, the audit trail and the flow's `plan.toml`. `agents.toml` and `plan.toml` are read as siblings of the store and each reads as empty when absent. `revision` fingerprints the files' raw bytes, hashed before anything is parsed, so a poller that sees an unchanged revision can skip the snapshot. The verb writes nothing and seeds no absent file; the envelope's key order and the `revision` formula are in `references/tasks-store.md` of the `tomlctl` skill, its flags in `references/tasks.md`.

```bash
tomlctl tasks snapshot --slug <slug>
```

`ready` and `closure` **refuse a cyclic store** rather than answering. Kahn strands a cycle's members, and a stranded task reads in a frontier exactly like one that is merely waiting — a partial answer would be indistinguishable from a clean bill. Run `tasks check` to get the cycle's members named.

`closure --milestone <id> --up` (or `--down`) is likewise refused with `kind=validation`: a direction walks one task, and silently ignoring it on a milestone would answer a question nobody asked.

### 6. The target group

Every `tasks` verb takes a mutually-exclusive `--slug <slug>` **or** `--file <path>` target. `--slug` resolves `<root>/.claude/flows/<slug>/tasks.toml`; `--file` passes a path through verbatim, still under the write guard unless `--allow-outside`. A verb given neither refuses in post-parse validation, so the refusal arrives as a tagged `kind=validation` error — a machine-readable envelope under `--error-format json` — rather than clap usage prose on stderr.

### 7. `check` classes and exit policy

`plan check` reports these classes plus the plan classes, which [`plan-check.md`](../tomlctl/references/plan-check.md#check-classes) lists.

| Class | Severity | Meaning |
|---|---|---|
| `dag/cycle` | error | The named tasks form a dependency cycle. Suppresses every class that needs reachability. |
| `dag/dangling-ref` | error | A row's `needs` or `coupling` names a task the store does not hold. |
| `dag/duplicate-number` | error | Two rows claim one task number. `ids` carries the number alone, so the `detail` names the `ref` of every row on it — the key each write verb takes, and the only part of the finding a reader can act on. Rows sharing the `ref` as well are named by their 0-based position in `[[items]]` and their title, since no verb argument separates them and the fix is a hand edit of one row's `id`. |
| `dag/unbuildable` | error | The graph engine refuses the store for a reason the row scans did not name — past the 512-node cap is the live case. Suppressed when `dag/duplicate-number` or `dag/dangling-ref` already accounts for the refusal. |
| `dag/unreachable-claim` | warning | Two rows claim a shared file with no directed path either way — a file-claim collision under parallel dispatch. |
| `dag/stalled-dependency` | warning | A row that is `in-progress`, `failed`, `deferred` or `parked` while pending rows still sit behind it — the frontier's `blocked` bucket. One finding per blocker, its `ids` naming the blocker and its `detail` the dependents. |
| `dag/symbol-without-edge` | warning | A symbol one row's `Action` introduces — `Add`, `Create` or `export` within three words of a backticked identifier — that another row's body names, with no directed path either way. One finding per pair, its `ids` naming both. This is the edge `coupling` exists to carry and nothing populates. Two suppressions: a row whose `files` are all markdown introduces nothing (it is documenting the symbol), and a name more than one row introduces raises nothing against a row that already reaches one of them. |
| `milestone/orphan-task` | warning | A row no milestone holds: `milestone = ""`, or a milestone id no `[[milestones]]` entry declares. Each case is its own finding, and either way only the final commit train commits the task. |
| `milestone/invalid-cut` | error | A group's prefix union is not downward-closed; the ids named are the dependencies that must move earlier. |
| `files/closure` | info | Backticked paths under `packages/`, `apps/`, `docs/` or `scripts/` that a row's `Action` or `Detail` names and its `files` does not claim, one finding per row. Lines carrying `read-only`, `model of`, `pattern` or `cite` are skipped. `info` severity is the contract: it is a list a lens reads, never a gate. |
| `backlog/unknown-id` | error | A linked id is in neither the `backlog` nor the `compacted` array of `.claude/backlog.toml`, whether a `closes` or a `refs` link names it. `ids` names every linking task. A missing backlog reads as empty, so every link in the store is unknown. |
| `backlog/unpromoted` | warning | A `closes` id whose item is still `open` — the task delivers an item nobody promoted. `ids` names the closing tasks; a `refs` link raises nothing. |
| `backlog/claimed-elsewhere` | warning | A `closes` id whose item is `promoted` to a target that is not the flow's slug. `ids` names the closing tasks. Needs the slug, so never raised under `--file`. |
| `backlog/closed` | info | A linked id whose item is `resolved` or `dismissed`, or has been folded into the `compacted` array. `ids` names every linking task. Silent when the item was resolved by this flow through a `closes` task that is `done` with a `commit`. |

**The two prose heuristics.** `files/closure` and `dag/symbol-without-edge` read a row's `Action` and `Detail` rather than its fields, and both are scoped by what an earlier attempt measured: `files/closure` as a *gate* flagged 80 of 117 path tokens across 28 tasks — a 68% false-flag rate — because a read-only reference stays off a task's `files`. What ships is that check narrowed to four path roots, skipping the lines whose prose marks a reference as read-only, and raised at `info` so no engine can gate on it — a list a lens reads, not a verdict. `dag/symbol-without-edge` is warning-class rather than info because it names a specific pair and a specific symbol, and it reads only spans an introducing verb covers for the same reason the closure check was narrowed: an untargeted token scan is what measured unusable.

**The `backlog/*` classes** join the store's `[[backlog_links]]` against `.claude/backlog.toml`, so they are not the store-only engine's: `tasks check` adds them beside it, and reads the backlog only when the store holds a link. A link-free store never touches the backlog; a linked one fails the verb when the backlog does not parse. Each linked id raises at most one finding, since the statuses the four key on are exclusive. A link keyed on a `ref` no row carries contributes no id to `ids`, and the `detail` names it instead.

`dag/stalled-dependency` is a warning because a row a live run is working on and one a crashed run abandoned read identically from the store. `check --in-flight <ids>` is how the caller that does know says so: those rows are treated as legitimately busy rather than stalled, exactly as `ready` treats the same set, so an engine running `check` while workers hold rows passes the ids it last passed to `ready`. One gating *before* it dispatches anything passes nothing, and every stall it then reports is a row a crashed run left behind. Undeclared, the class leaves the exit code at `0`; at error severity it would fail the gate on every healthy run.

`milestone/orphan-task` covers two cases and stays a warning for the first: `milestone = ""` is the legitimate spelling for a row no milestone holds. The second — a milestone id no `[[milestones]]` entry declares — has no legitimate producer, since `add` and `update` refuse one, so only a hand edit reaches it.

**Exit policy.** `tasks check` exits `1` if any finding is error-class and `0` otherwise — warnings and info alone exit `0`. A refusal (`kind=validation`, cyclic graph, empty target) exits `1` on the error path — stderr, no findings array, and no `ok` key at all.

### 8. Writers

Only the orchestrating engine writes plan fields to the store. `add`, `add-many`, `update` and `remove` are orchestrator verbs; a sub-agent gets the read verbs — `show`, `list`, `edges`, `ready`, `closure`, `check`, `snapshot` — and, if it is a plan worker, the one write below.

A plan worker (`plan-worker-lite`, `plan-worker-deep`) dispatched by the implement engine writes `status` and `agent` on its own row, through `update <n> --status <status> --agent <name>` and nothing else. The other writes such a worker may make are those of the "One row, one question and one request" rule in [`plan-worker-deep`](../../agents/plan-worker-deep.md#what-you-never-do); what a granted request changes on the row, the orchestrator writes at the drain (the `implement-engine` skill's `references/requests.md`). Plan fields and `commit` stay the orchestrator's, which stamps `commit` after the milestone commit. Each row has one writer at a time — its worker during a run, the orchestrator between runs — and since nothing enforces that, the orchestrator compares the store with a pre-launch snapshot at the drain. A set `agent` also marks a row a worker has begun, which is how the implement engine's pre-flight tells the flow's own unfinished edits from someone else's, so no writer clears it while the row's `commit` is empty.

`agents.toml`, beside the store in the flow directory, is not the task store and no engine writes it. It is written by `glimpse hook`'s in-process `tomlctl::record_agent`, which the harness hooks run as agents start and stop; `tomlctl agents record` is the manual entry point to the same code; `tasks snapshot` reads it and nothing else in the task-store contract touches it.

### 9. Fetch by id at dispatch

A dispatch prompt carries the task's **id** and the command to fetch its body, not pasted prose:

```bash
tomlctl plan view --slug <slug> --for worker --task <id>
```

`plan view` prints the row with its spec and the plan records binding it. A field the view does not print is read with `tasks show <id> --slug <slug> --with spec`. `--with deps` gives the row's direct dependency summaries; `--with dependents` is a planning read, not a dispatch read — it walks the transitive successor set and grows with the plan.

### 10. Degradation is a halt, never a fallback

An engine halts with a named diagnostic when any of these holds:

- `tasks check` reports an error-class finding;
- the store is absent or fails `--verify-integrity`;
- `tomlctl tasks` is unrecognised — a stale binary on `PATH`.

The diagnostic names the recovery: `cargo xtask install tomlctl` for the stale binary, and §11 for a damaged store. It **never proceeds on partial store output**. A frontier computed from a store that failed its own checks dispatches the wrong tasks in the wrong order, and it does so silently.

### 11. Recovery after a failed write

A write that fails mid-flight — a rename losing a race with a virus scanner is the live case on Windows (`os error 5`) — lands nothing. The writer stages both files, commits the `.sha256` sidecar before the TOML, and retries a held-open rename three times 50 ms apart; if the TOML rename still fails, it puts the previous sidecar back. A failed write therefore leaves the old store and its old sidecar, and is safe to re-run. Re-running an append that *succeeded* is what writes a second copy, so check the store before retrying a call whose result you did not see.

The sidecar goes stale only when that reset itself fails, which the error names, after an out-of-band edit, or when a checkout rewrites the store's line endings. The next read with `--verify-integrity` then errors, and nothing auto-repairs it. If the store shows CRLF, stop and follow the [line-ending recovery](../tomlctl/references/flow.md#line-endings) instead.

The store is the plan's only copy, so a damaged one is restored from git, never rebuilt: restore the store and its `.sha256` sidecar together from the flow's last flow-store commit (`git show <commit>:.claude/flows/<slug>/tasks.toml`, and the same for the sidecar), then check the store with `tomlctl validate`. A store whose sidecar cannot be restored gets a fresh one from its next mutating write. Status and commit stamps written since that commit are re-applied with `tasks update`.
