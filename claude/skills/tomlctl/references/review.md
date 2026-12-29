# tomlctl — review reference

The flag surface of the `tomlctl review` group and the shape of the review store it writes: one store per flow at `.claude/flows/<slug>/review.toml`, or per scope at `.claude/review/<scope>.toml`. How a run is composed, which agent calls which verb and how the orchestrator reads the results are the `review-engine` and `review-method` skills' call, not this one's.

## Contents

- [Shared behaviour](#shared-behaviour)
- [Store shape](#store-shape)
- [Field catalogue](#field-catalogue)
- [Roles](#roles)
- [Routing](#routing)
- [Run lifecycle](#run-lifecycle) — the `run` verbs (`start`, `update`, `finish`, `list`, `show`) are [review-runs.md](review-runs.md)
- [Coverage](#coverage) — `survey`, `plan`, `escalation`, `cover`
- [Findings and verdicts](#findings-and-verdicts) — `add`, `verdict`, `resolve`
- [Plan records](#plan-records) — flow mode, `target`, `tier`, `proof`, `apply` are [review-dispositions.md](review-dispositions.md#plan-records)
- [Reads](#reads) — `list`, `show`, `digest`, `recheck-targets`, `report`, `stats`
- [Dispositions](#dispositions) — `triage` is [review-dispositions.md](review-dispositions.md#dispositions)
- [Apply through a flow](#apply-through-a-flow) — `schedule`, `settle`, `reconcile`, `anchor`, `reproduce`, `reproduce-status` are [review-apply.md](review-apply.md)
- [Catalogue and schema](#catalogue-and-schema) — `catalogue`, `schema`

## Shared behaviour

- **Store target.** Every verb except `catalogue` and `schema` takes exactly one of `--slug` (the flow store) or `--scope` (the flow-less store); `stats` also accepts `--all`. Both names are validated like a flow slug. The store stamps its own `last_updated`, so no verb takes `--no-stamp`.
- **Run directory.** `.review-runs/<store-key>/U<n>/` at the repo root, where `<store-key>` is the slug or `scope-<scope>`. `run start` creates it with a `payloads/` subdirectory, where agents stage their NDJSON payloads, and writes a `.gitignore` holding `*` at `.review-runs/` when none is there. It and every `--out` must resolve, symlinks followed, under `.review-runs/` or `.claude/`; `run start`, `plan --propose` and `report` take `--allow-outside` to override that.
- **Catalogue drift.** A verb that reads a run's catalogue — `survey`, `plan`, `add`, `run finish` and the others that bind or route against it — reloads it from the roots the run recorded and fails `kind=validation` naming `tree_sha` or `config_sha` when either no longer matches the value `run start` recorded; start a new run. A run recorded without `tree_sha` is not checked.
- **Integrity flags.** The writing verbs (`run *`, `survey`, `plan`, `escalation`, `cover`, `add`, `verdict`, `resolve`, `reproduce`, `apply`, `triage`, `settle`, `schedule`, `reconcile`) carry the write bundle — `--allow-outside`, `--no-write-integrity`, `--verify-integrity`, `--strict-integrity`, `--no-create`. The reading verbs (`run list`, `run show`, `list`, `show`, `anchor`, `reproduce-status`, `digest`, `recheck-targets`, `report`, `stats`, `catalogue`, `schema`) carry `--verify-integrity` and `--strict-read`; `report` also takes `--allow-outside`, for its `--out`. The flag tables below leave both bundles out.
- **Missing store.** `stats` and `reconcile` read an absent store as empty and create nothing; `run start` seeds one; every other verb fails `kind=not_found`.
- **Payload sources.** Each `--ndjson` takes `-` for stdin, otherwise a file path; a leading `@` is accepted, and a `.toml` path is a TOML record file, one line per row. Prose flags (`--note`, `--rationale`, `--incomplete`, the triage reasons, `--trigger`) read stdin when given `-`, and each has a `-file` twin that reads a file the Write tool staged. Text is read with `\r\n` as `\n` and trimmed; an empty value is refused.
- **Replays are harmless.** `cover`, `verdict`, `resolve`, `reproduce`, `triage`, `settle` and `reconcile` compute their result against the stored rows first and write nothing when it changes nothing, and `plan --ndjson` recognises the wave it already minted, so replaying a call that succeeded reports itself `unchanged` rather than writing a duplicate.
- **Partial batches.** `add`, `plan --ndjson`, `verdict --ndjson`, `reproduce`, `triage` and `schedule` refuse a failing row or id with its reasons, under `refused`, while the rest land. A call whose every row is refused fails `kind=validation` and writes nothing, as does a refused single `verdict`; `schedule --all` reports their refusals and exit 0.
- **Output.** Writes print a compact `{"ok":true,…}` envelope. `list` and `show` are row reports ([Rows and header](../SKILL.md#rows-and-header-per-command)); `plan --propose` without `--out` prints NDJSON text. Errors are `kind=validation` unless named otherwise. A run id the store does not hold is `kind=not_found`, with `file` set to the store, from every verb that takes one, except `list --run`, which prints no rows.

## Store shape

```toml
schema_version = 3
last_updated = 2026-10-12

[id_high_water]                    # prefix → highest id a removal retired

[[runs]]
id = "U1"
command = "review"                 # review | optimise | review-plan
family = "code"                    # code | perf | plan
depth = "standard"                 # quick | standard | deep
started = "2026-10-12T10:00:00Z"
base = "e23b918…"                  # --base resolved to a commit sha
head = "4a7c01d…"                  # --head resolved to a commit sha; absent measures to HEAD
scope = ["tomlctl/src/review/**"]
changed_lines = 412
catalogue = { project = ".claude/review-lenses", tree_sha = "…" }  # + builtin when --builtin was passed, project_layer_changed
signals = [ { name = "lang:rust", source = "detector", roots = ["tomlctl"] } ]
waivers = [ { concern = "security", reason = "no input handling in scope" } ]
rechecks = "U0"                    # plan family: the run whose applied edits this run re-checks
recheck_milestone = "C"            # plan family, never beside rechecks: the one milestone this run reviews
ceiling_overrides = [ { wave = 3, ceiling = 24, planned = 22, added = 6, reason = "the user wants the hot-path cells" } ]  # computed; written only by plan --over-ceiling-file
apply_picks = ["F3", "F9"]         # computed; the user's apply picks, written only by triage --picks
stamps = ["4a7c01d…"]              # computed; the flow commit stamps a --flow-bounds run covers, as full shas

[[cells]]
id = "C1"
run = "U1"
wave = 1
slice = ["tomlctl/src/review/add.rs"]
concerns = ["correctness", "type-design"]
agent = "review-finder"            # review-finder | review-finder-cf | review-sweeper | plan-executor
reason = "proposed"
bound = [ { concern = "correctness", hash = "9c1e…", path = "…", methods = ["trace"] } ]
status = "covered"                 # assigned | covered | thin | uncovered
sealed = true
ruled_out = [ { file = "tomlctl/src/review/add.rs", symbol = "prepare", reason = "the early return is deliberate" } ]  # set by cover --ruled-out
escalations = [ { n = 1, wave = 1, text = "the retry bound lives in a file outside the slice", status = "open", finding = "" } ]  # computed; set by escalation record and fix

[[findings]]
id = "F1"
run = "U1"
cell = "C1"
kind = "defect"                    # defect | cleanup | advisory
lens = "correctness"
route = "verifier"                 # verifier | panel | checker | none
file = "tomlctl/src/review/verdict.rs"
line = 88
fix_files = ["tomlctl/src/review/store.rs", "tomlctl/tests/review_verdict.rs"]  # optional; files the fix edits or creates beyond the anchor
status = "open"

[[verdicts]]
finding = "F1"
by = "verifier"                    # verifier | panel | checker | audit | orchestrator (a stored sync still reads)
verdict = "confirmed"              # confirmed | plausible | refuted | unsettled
citation = "tomlctl/src/review/verdict.rs:88"

[[reproductions]]
finding = "F1"
flow = "auth-apply"                # the apply flow that ran the fix
milestone = "B"
round = 1                          # positive integer
task = "fix-the-retry-bound"       # the apply task's ref; optional
verdict = "gone"                   # gone | reproduces | unsettled
by = "verifier"                    # verifier | checker | orchestrator
citation = "src/retry.rs:40"
at = 2026-11-12                    # stamped by `reproduce`
```

Ids are minted inside the write lock with the prefixes `U` (runs), `C` (cells) and `F` (findings); verdicts carry no id and are keyed by (finding, `by`, `seat`), and reproductions by (finding, `flow`, `milestone`, `round`, `by`). Rows are written in field-catalogue order with unknown keys last, and an empty string, list or absent number is omitted.

**Schema version.** Every write stamps `schema_version = 3`, the one version this binary reads. A store stamped above `3` is refused as needing a newer tomlctl, and one at any other version, or with none, is refused as a shape this tomlctl no longer reads, naming `cargo xtask migrate`.

**Finding statuses:** `unverified`, `superseded`, `open`, `refuted`, `merged`, `parked`, `dismissed`, `deferred`, `backlogged`, `converted`, `resolved`, `scheduled`. A status owns its companions: `merged` → `merged_into`, `parked` → `park_reason`, `dismissed` → `dismiss_reason`, `deferred` → `defer_reason` + `defer_trigger`, `backlogged` → `backlog_ref`, `converted` → `converted_to` (the minted replacement carries `converted_from`, the advisory id, which is not a companion and which the verifier's projection shows), `resolved` → `resolution` + `resolved` (+ `addressed`, the targets a hand edit changed, set by `triage --addressed`), `open` → `reopen_reason`; the rest own none. Every status write that changes the status, or supplies companions, clears every other status's companions first. `outcome` (`repeat`, `contested`, `reopened`, `regression`, `suppressed`) is set by `resolve`.

**Apply link.** `apply_flow` and `apply_task` name the flow and the task `ref` a `scheduled` finding is held by, and `apply_task_id` that task's numeric id, which a retitle does not change; `schedule` sets them and they are computed, never supplied. They are not companions either: `reconcile`'s move to `resolved` keeps them, and its move back to `open` clears them. `scheduled` owns no companion and, like `superseded`, `merged` and `converted`, is never moved by `triage`; only `reconcile` moves it. As a `resolve` target it reads as `open` does.

**Blocked findings.** A defect or cleanup that cannot be fixed as written names what it lacks in `blocked_on` — `decision`, `evidence`, `measurement`, `alternatives` or `design` — with its detail fields ([Field catalogue](#field-catalogue)); one without `blocked_on` is fixable. A legacy row stored with the retired `needs-plan` shape and no `blocked_on` reads as blocked on `design`. A block is answered three ways, each clearing `blocked_on`, its detail fields and any legacy `needs-plan` shape and recording `unblocked_by`: a verifier `verdict --unblocks` (`verifier`, with `fix_sketch` and the block it answered as `unblocked_from`), `triage --answer-file` on a decision block (`user`, with `decision_answer`; `blocked_options` is kept), and `settle --accept` on an evidence block (`settle`, with `fix_sketch` and `settle_tier`). These fields are computed and survive every later status. `schedule` and `--all` selections refuse a finding that is still blocked.

**Deferred proposals.** `settle --defer` records `proposal` (the note's repo-relative path) and `proposal_at` (UTC datetime) on an open evidence-blocked finding and leaves it blocked. Its age is the number of runs of its family started after `proposal_at` (every run of the family when `proposal_at` is missing or unreadable); at age 3 it is overdue. `digest` lists each deferred proposal of the run's family under `proposals`, and `run finish` refuses, even with `--incomplete`, while one is overdue, until `settle --accept` or `--refute` disposes of it or `triage` moves the finding off `open`.

## Field catalogue

The finding fields an agent supplies, with their caps in characters. Every other field is set by tomlctl, and a row supplying one is refused.

| Kind | Required | Optional |
|---|---|---|
| every kind | `kind`, `lens` (one of the cell's concerns; see the cleanup exception below), `file`, `summary` (≤160) | `symbol`, `same_as`, `depends_on` |
| `defect` | `line` (outside flow mode), `severity` (`critical` \| `major` \| `minor`), `failure_scenario` (≤600; aim for 450), `fix` (≤800), `effort`, `counter` (≤300), `grade` (`high` \| `medium` \| `low`), `evidence` (≤5 × 300) | — |
| `cleanup` | `line` (outside flow mode), `edit` (≤800), `direction` (`add` \| `remove` \| `change`), `effort`; `old` (≤400) for `change` and `remove`, and for `add` unless `target_file` names a new file; never required on a plan review, for any direction | `target_file`, `instances` (≤50 paths), `counter` |
| `defect` or `cleanup` | — | `fix_files` (≤8 paths): every file the fix edits or creates beyond the finding's own anchor, test files included; `review schedule` widens the fix task's files by it ([review-apply.md](review-apply.md#tomlctl-review-schedule)); `owner`: the existing file the fix uses, or the one home it settles on, which `review schedule` puts in the fix task's `precedent` as `extend` or `call`; `owner_concern` (≤80, refused without `owner`): what that home owns. `review reconcile` records both in the owner record ([review-apply.md](review-apply.md#tomlctl-review-reconcile)) |
| `defect` or `cleanup`, blocked | `blocked_missing` (≤400) with any block; `blocked_options` (2–6 × 300, each option naming its consequence) for `decision` and `alternatives`; `blocked_metric` (≤200) and `blocked_command` (≤300) for `measurement`; `blocked_contract` (≤600) for `design` | `blocked_on` |
| `advisory` | `angle` (`risk` \| `challenge` \| `probe` \| `alternative` \| `direction`), `rationale` (≤800), `adoption_cost`; `challenges` when `angle = challenge` | `alternative`, `line` |
| plan family, flow mode | `target` (≤300) on defect and cleanup | `expect`, `new`, `proof` on defect and cleanup; `target` on advisory; `line` |

`review add`, not the catalogue, holds the `line` requirement, since it depends on the mode, so `review schema` does not list it as required. It also holds the **mechanical-cleanup exception**: a `cleanup` row carrying `old` may name any lens the run's catalogue marks `mode = "mechanical"` for the run's family, from any cell, whether or not the cell covers it; it is routed like any other cleanup. See [Plan records](review-dispositions.md#plan-records). `tier`, `applied`, `applying` and `addressed` are computed.

**Computed record fields.** A cell's `escalations` is a list of `{n, wave, text, status, finding}`: `n` counts from 1 within the cell, `wave` is the cell's wave, `status` is `open` or `fixed`, and `finding` names the finding a `fixed` escalation minted and is empty while it is `open`. The escalation's id is `<cell>:<n>`. A run's `ceiling_overrides` is a list of `{wave, ceiling, planned, added, reason}`, one entry for each wave `review plan --ndjson --over-ceiling-file` appended past the run's ceiling. A run's `apply_picks` is the list of finding ids the user picked to apply at triage. None of these is supplied on a row; `review escalation` writes the first, `review plan` the second and `review triage --picks` the third. A run's `stamps` is the list of flow commit stamps a `--flow-bounds` run covers; `run start --unreviewed` and `plan checkpoint` read it, and a run without it covers the stamps between its `base` and `head`.

`effort` is `trivial`, `small`, `medium` or `large`. A row still supplying the retired shape field (`edits` or `needs-plan`) is refused, naming `blocked_on` as its replacement. Paths (`file`, `target_file`, `instances`, `fix_files`, `owner`) are repo-relative and `/`-separated, with no `..` and no absolute part. An `instances` entry may end in a position (`:<line>`, `:<line>-<line>` or `:<line>:<col>`); wherever its path is read, for routing, selection and a fix task's `files`, the position is dropped.

A cell row takes `slice`, `concerns` (1–3), `agent` and `reason`, plus `question` for a `probe:` concern, `pass` (1 or 2) and `facets` edits (`+id` / `-id`). A verdict row takes `finding`, `by`, `verdict`, `citation` and `rationale` (≤600; aim for 450), plus `seat` (1–3, panel only), `severity` (defects only) and `unblocks` (bool) with `fix_sketch` (≤800), each refused without the other; `unsettled` is the checker's alone. `tomlctl review schema` emits the same rules as JSON Schema.

## Roles

`list` and `show` project every row through one of eight roles, `--for <role>`:

| Role | Sees |
|---|---|
| `finder` | The identity fields and status, for a slice's `PRIOR`. A cell carries its assignment: slice, concerns with bound paths, facet and method paths, `pack`, `baselines`. A `review-finder-cf` cell carries no `pack`; it carries the run's `base` instead, to read the slice as `git diff <base>`, and the run's `head` beside it when the run records one. No other cell carries `head`. Every cell but the context-free one carries `flow_base` on a flow's store, as [Bounds](review-runs.md#bounds) says. A plan-family cell adds `plan_documents`, the run's scope, with the plan first, and in flow mode `flow`, the slug. |
| `verifier` | The claim to refute (`failure_scenario`, `counter`, `evidence`) and the `same_as` target; never `grade` or `fix`; the edit fields only when routed to it. |
| `checker` | The cleanup edit fields, the `lens` and the `same_as` target. |
| `implementer` | The fix, what done means, and the latest citation. |
| `orchestrator` | Status, `blocked_on` with its detail, the latest verdict, and the advisory fields until triaged; `failure_scenario` only when contested; never `evidence`. |
| `audit` | The verifier view plus every verdict and `excerpts`: ±5 lines around the finding's `file:line` and each `path:line` citation. |
| `backlog` | A `backlog add` object (`summary`, `kind`, `area`, `tags`, `evidence`, `problem`, `proposal`, `value`, `origin`; `problem` carries the rationale and challenges, `proposal` the alternative, and `value` the adoption cost, where the finding gives them), carrying the finding id as `id`. |
| `report` | What the markdown report renders. |

`verifier` and `audit` rows also carry `ruled_out`, `[{cell, reason}]`: each rule-out another cell of the finding's run recorded at the finding's place (matched as for the digest's `ruled_out_hits`), whatever its wave; the key is absent when there is none.

A flow-mode finding's `target` shows in every role but `checker` and `backlog`; `expect`, `new` and `proof` in `verifier`, `implementer`, `audit` and `report`; `tier`, `applied` and `applying` in `implementer`, `orchestrator`, `audit` and `report`.

`blocked_on`, its detail fields and `decision_answer` show in `verifier`, `implementer`, `orchestrator`, `audit` and `report`; `fix_sketch` in `implementer` and `report`; `settle_tier` in `implementer`, `orchestrator`, `audit` and `report`; `unblocked_by` and `unblocked_from` in `finder`, `orchestrator` and `report`; `proposal` and `proposal_at` in `orchestrator` and `report`.

`finder`, `verifier` and `checker` reports also carry `references`, the absolute paths of the `review-method` worked examples (`finding-kinds`, `verifying`, `plan-records`). A cell takes `finder`, `orchestrator` or `report` only.

A `--select`, `--where*` or `--count-by` that names a finding field the role never prints fails `kind=validation`, even when no finding matches, and the error lists the roles that print it: `instances` under `orchestrator`, `status` under `implementer`. A field the role prints only on some findings passes, and is left out of the rows without it. A name that is no finding field follows [Unknown paths](output-options.md).

## Routing

`add` computes each finding's `route`; agents never choose it.

- `advisory` → `none`.
- `defect` → `verifier`, or `panel` for a `critical` defect in a `deep` run.
- `cleanup` on a `plan`-family run → `verifier`, always: the checker's projection hides a flow-mode row's `target` and edit.
- any other `cleanup` → `verifier` when any edited path (`target_file` or `file`, and every `instances` and `fix_files` path) matches the vocabulary's `[routing].executable` globs, or matches its `[routing].tests` globs with `direction = remove`; otherwise `checker`.
- A checker's `unsettled` verdict re-routes the finding to `verifier`.
- A finding minted by `triage --convert` is never routed to the checker: a verifier judges it, and only a row routed to the verifier or a panel shows that verifier its edit.

## Run lifecycle

### The `run` verbs

`run start` (with `--base` and the optional `--head` that bound a run), `run update`, `run finish`, `run list` and the read-back `run show` are documented in [review-runs.md](review-runs.md).

## Coverage

### `tomlctl review survey`

Evaluates every `stack`, `diff` and `health` detector of the merged vocabulary — stack over `git ls-files`, diff over the run's `base..head` patch inside its scope (`base..HEAD` when the run records no `head`; a changed file's bytes are read at `head` when it is set, else from the working tree), health over HEAD or a `git log` window — and records each true signal with `source = "detector"` and its `roots`. A detector that cannot be evaluated is recorded with `source = "unknown"` and its reason. The catalogue check and `review run start` refuse a health detector whose `window` exceeds 36,500 days; the survey records one under `unknown`, with the reason "`window` must be at most 36500 days, got <n>", only for a run started before that check; a valid window is passed to git as an absolute `--max-age=<epoch secs>` cutoff, with no filter when the cutoff reaches the epoch. A commits-per-file detector (`churn-hotspot`) keeps only scope files in its evidence, though it counts their commits repo-wide, so the proposal's `hotspots` never name a file outside the scope. A rerun replaces both and keeps judged signals. Prints `{ok, run, signals: [{name, kind, roots, evidence?}], unknown: [{name, kind, reason}]}`.

```bash
tomlctl review survey --slug <slug> --run U1
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run surveyed. | required |

### `tomlctl review plan`

Two modes, exactly one per call.

`--propose` prints the default coverage map as NDJSON and writes nothing to the store: one cell row per line (`slice`, `concerns`, `agent`, `reason = "proposed"`, `pass` on a repeat), then a last `{"proposal":{…}}` line with `run`, `family`, `depth`, `changed_lines`, `ceiling`, `reserve`, `mechanical_pool`, `context_free`, `cells`, `executor_cells`, `agents`, `hotspots`, `unselected` (`[{concern, reason}]`), `unsliced`, `over_cap`, `disabled` and, when the task store is empty, `tasks`. With `--out` the NDJSON goes to that file and stdout carries `{ok, out}` merged with the summary. `reserve` echoes `--reserve`; `mechanical_pool` is the number of cells the sweeper tier was allowed; `context_free` is the number of context-free correctness cells proposed (0 without `--context-free`).

The proposal never emits more cells than `ceiling` minus the run's non-executor cells already planned and minus `--reserve`, check cells included. Cells are admitted in phases. First the judgement lenses, the context-free cells and the check cells, one cell held back for each floor sweeper; floor-lens slices merge toward half that room, and a lens that joins an existing cell's bundle adds no cell and is never cut for `ceiling`. Second the mechanical pool, the sweeper lenses, which share about a quarter of the ceiling (`ceil(ceiling / 4)`, at least 1) or only their held-back cells once a matched judgement lens was cut; a sweeper slice is split at 40 files, each part a cell counted against the pool. Last the repeat passes, from what room is left, and none while a signal-matched lens, or one its `apply_when.flow_at` owes to the run's flow, is cut for `ceiling`. When the room still cannot hold the cells, slices keep merging past those targets, down to one whole-scope cell per lens, and each sweeper cell left over 40 files is listed under `over_cap` as `{concerns, slice, files}`: it is a sweeper cell the pool could not split finer, not a cell past the ceiling. A check cut for the room appears in `unselected` as `check:<id>` with reason `ceiling`, as a cut lens does under its id.

**Slicing.** A judgement lens on a code or perf run reads only the file kinds it declares (`code` when it declares none; kinds come from the vocabulary's `[routing]` globs: `code`, `test`, `lockfile`, `other`), and its slices keep kinds apart. Two slice rules join `per-subsystem` and `per-file`: `signal-evidence` slices only the in-scope files the lens's matched signals point at (their evidence paths, or files under their roots), grouped by subsystem, and falls back to `per-subsystem` when none is pointed at; `changed-with-tests` slices the changed code files by subsystem and adds each subsystem's tracked test files. On a plan run both fall back to `per-subsystem`. A subsystem is a file's deepest stack root, else its top directory.

`--context-free` adds the context-free correctness cells (`review-finder-cf`, standard and deep only; a quick run is refused), covering the code-kind slices `correctness` was admitted with, merged down to `max(1, ceil(ceiling / 6))` cells.

`--ndjson` appends cells as the next wave, status `assigned`, binding each concern's content hash, path and methods and attaching facets. It skips a `{"proposal":…}` line, so an edited proposal file is written back as is. Counting the run's non-executor cells already planned plus the wave's non-executor rows, a wave that would pass the run's ceiling is refused whole, naming the count, the ceiling and `--over-ceiling-file`; with `--over-ceiling-file` the wave lands and the run gains a `ceiling_overrides` entry `{wave, ceiling, planned, added, reason}`, `reason` being the file's text, and the envelope carries `ceiling_override: true`. A replay is never refused and records nothing. When the run's newest wave is unsealed, its cells are all still `assigned`, and they are exactly the incoming rows — compared on `slice` in order, `concerns`, `pass`, `question` and `agent` — the call is a replay: it prints that wave's cells with `unchanged: true` and mints nothing. A partial overlap, or a wave with any cell sealed, mints a new wave. Prints `{ok, run, wave, cells: [{id, agent, slice, concerns, pass, facets}], refused, accounting: {unselected, unsliced, disabled}, ceiling, unchanged}`, plus `ceiling_override: true` when the wave went past the ceiling. A cell's `slice` here is a short text naming it: its only entry, else the folder holding every entry, else its first entry and `+N` for the rest, which it also is when another cell of the wave has a different slice in that same folder.

```bash
tomlctl review plan --slug <slug> --run U1 --propose --accept-signals trust-boundary,hot-path --lens -doc-drift --lens +contrarian --context-free --reserve 2 --out <run-dir>/proposal.ndjson
tomlctl review plan --slug <slug> --run U1 --ndjson <run-dir>/proposal.ndjson
tomlctl review plan --slug <slug> --run U1 --ndjson <run-dir>/extra.ndjson --over-ceiling-file <run-dir>/payloads/over-ceiling.txt
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run planned; a finished run is refused. | required |
| `--propose` | bool | Print the default coverage map. | one mode required |
| `--ndjson` | `-` \| path | Cells to append, one JSON object per line. | one mode required |
| `--accept-signals` | `a,b` | Judged signals accepted for the proposal; each must be a `judged` vocabulary signal. Excludes `--ndjson`. | none |
| `--lens` | `+id` \| `-id` | Force a lens into or out of the proposal. Repeatable; a hyphen-led value is accepted. Excludes `--ndjson`. | none |
| `--out` | path | Write the proposal here instead of stdout. Excludes `--ndjson`. | stdout |
| `--context-free` | bool | Propose the context-free correctness cells too; standard and deep runs only. Excludes `--ndjson`. | off |
| `--reserve` | N | Leave N cells of the ceiling free for cells added after the proposal. Excludes `--ndjson`. | 0 |
| `--over-ceiling-file` | path | Append a wave past the run's ceiling, recording the user's reason read from the file. Excludes `--propose`. | none |

A cell row is refused when a `slice` entry is not repo-relative, its `concerns` do not bind (1–3 enabled lenses of one mode and the run's family, one `probe:<slug>` with a `question`, or `check:<id>` entries), or its `agent` is not the one its concerns run on. The one exception is `review-finder-cf`, the finder run without CLAUDE.md, accepted in place of `review-finder` on a cell whose concerns are exactly `["correctness"]`.

### `tomlctl review escalation record`

Escalations are the questions a wave's agents raised past their slices, kept on their cells so triage can name them after a session break. An escalation's id is `<cell>:<n>`, `n` counting from 1 within the cell.

`record` stores a batch on the cells named, each `open`, and prints `{ok, recorded: [{id, cell, n, wave, text, status}], skipped}`. A row whose (cell, text) is already stored is skipped, so a replay writes nothing. The batch is all or nothing: a row with an unknown key, a blank or non-string `cell` or `text`, or a cell not in the run refuses the whole call with every reason, and so does an empty batch or an unknown run.

`--index` takes the wave's Workflow index JSON as written, the result the `review-pipeline` Workflow returns, and records its top-level `escalations` array of `{cell, text}` objects, so no glue reshapes it into NDJSON. An index with an empty array records nothing and succeeds; one whose `run` names another run, one without the array, and an entry that is not an object or fails the row rules are refused, entries numbered from 1.

```bash
tomlctl review escalation record --slug <slug> --run U1 --ndjson <run-dir>/payloads/escalations.ndjson
tomlctl review escalation record --slug <slug> --run U1 --index <run-dir>/payloads/index-w1.json
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run whose cells the escalations belong to. | required |
| `--ndjson` | `-` \| path | One `{cell, text}` object per line. Conflicts with `--index`. | required, or `--index` |
| `--index` | `-` \| path | The wave's Workflow index JSON as written; its `escalations` array is recorded. Conflicts with `--ndjson`. | required, or `--ndjson` |

### `tomlctl review escalation fix`

Takes one `open` escalation and mints the finding the orchestrator wrote for it, through `triage --convert`'s mint path, into the escalating cell: `unverified`, routed to the verifier whatever its kind, with an `orchestrator` verdict; the escalation becomes `fixed` with `finding` set. The row must be a `defect` or `cleanup` with `blocked_on = "evidence"` and a non-blank `blocked_missing`, so it reaches `/apply` through its settle route. Prints `{ok, escalation, status, minted}`. It refuses a malformed id, an unknown cell or escalation, an escalation already `fixed` (naming its finding), a finished run, and a row that fails those rules, writing nothing.

```bash
tomlctl review escalation fix C3:1 --slug <slug> --ndjson <run-dir>/payloads/C3-1-finding.ndjson
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | `<cell>:<n>` | The escalation fixed. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--ndjson` | `-` \| path | The finding as one JSON object. | required |

### `tomlctl review cover`

Records a cell's coverage status and note, and its rule-outs when `--ruled-out` is passed, and seals the cell. A cell already sealed with the same status and note succeeds unchanged, unless `--ruled-out` brings a different set, which replaces the stored `ruled_out`; a different status or note is refused, and so is any write to a finished run's cell. Without `--ruled-out` the stored rule-outs are kept. Prints `{ok, cell, status, sealed, unchanged}`, plus `ruled_out` (the entry count) only when the flag is passed. A note over its 600-character cap is not refused: it is cut on a character boundary to fit the cap, ending `…(+K)` where K is the number of characters cut, stored, and reported as `note_truncated: K`. A `--ruled-out` reason over its 200-character cap is cut the same way, and `reasons_truncated` counts the reasons cut. Each key is present only when something was cut. A replay of the same over-cap note matches the stored cut note and reports `unchanged: true`.

**Rule-outs.** Each `--ruled-out` entry is one site the cell judged deliberate: `file` (required, repo-relative), a `symbol` or a `line` (a positive integer) or both, and `reason` (required, at most 200 characters); any other key is refused. One refused entry refuses the whole call, and nothing is sealed. An entry whose `file` lies outside the cell's slice is refused unless one of the cell's concerns is a mechanical lens, whose sweep reaches past the slice. In flow mode the flow's `tasks.toml` and `plan.toml` are in reach of every plan cell, whatever its slice. An entry matches a finding by the digest's place rule, which needs a symbol or a line, so an entry with neither is refused.

```bash
tomlctl review cover C3 --slug <slug> --status thin --note-file <run-dir>/payloads/C3-note.txt
tomlctl review cover C4 --slug <slug> --status covered --note-file <run-dir>/payloads/C4-note.txt --ruled-out <run-dir>/payloads/C4-ruled-out.ndjson
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | cell id | The cell sealed. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--status` | `covered` \| `thin` \| `uncovered` | The coverage reached. | required |
| `--note` / `--note-file` | text \| path | The coverage line, at most 600 characters, cut to fit beyond that; aim for 450. | required, one of |
| `--ruled-out` | `-` \| path | The cell's rule-outs, one JSON object per line, or a `.toml` record file; replaces the stored set. | none |

## Findings and verdicts

### `tomlctl review add`

Writes one cell's full finding set. Each row is checked against the field catalogue, `lens` against the cell's concerns (except a `cleanup` row with `old` on a mechanical lens, [Field catalogue](#field-catalogue)), `old` against its file (within 20 lines of `line`, `\r\n` read as `\n`; in `target_file` when given and existing), and a plan row's `target`, `expect` and `proof` against the flow's records ([Plan records](review-dispositions.md#plan-records)). Outside flow mode a defect or cleanup row without `line` is refused. `route`, `anchor` and the anchor candidates are computed; a `same_as` must name a candidate, and a row with candidates but no `same_as` gets them as `related`. The cell's earlier `unverified` rows, and its `open` advisory rows, become `superseded`. Defect and cleanup rows are minted `unverified`; an advisory row `open`, with its `tier` in flow mode, or `merged` with `outcome = "suppressed"` when its `same_as` names a dismissed, deferred, parked, backlogged or converted finding. Prints `{ok, run, cell, findings: [{id, kind, severity, route, summary}], superseded, refused}`; a `findings` entry also carries `same_as: true` when its row names a `same_as`, as the `cell-return` schema allows. `--dry-run` runs every check the write runs against the store as loaded, takes no lock, mints no id and writes nothing. It prints `{ok, dry_run: true, run, cell, findings, superseded, refused}`, where `findings` entries carry no `id` and `superseded` lists the rows the write would withdraw. It exits 0 even when every row would be refused, so the refusals reach stdout.

On a sealed cell `add` prints `{ok: false, sealed: true, cell, status, findings}` with the cell's standing findings and exits 1. A finished run is refused.

**Anchor candidates.** Within the row's family, the findings on the same `(file, symbol)` when `symbol` is set, otherwise in the same file within 10 lines. `lens` and `kind` are not part of the key.

```bash
tomlctl review add --slug <slug> --run U1 --cell C3 --ndjson <run-dir>/payloads/C3.ndjson --dry-run
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run the cell belongs to. | required |
| `--cell` | cell id | The cell written. | required |
| `--ndjson` | `-` \| path | The cell's full finding set, one JSON object per line. | required |
| `--dry-run` | bool | Run every check and print the outcome with no ids minted; writes nothing. | off |

### `tomlctl review verdict`

Upserts a verdict on (finding, `by`, `seat`): an identical replay writes nothing and a changed one moves to the end, where readers take the latest from. A finding with no `same_as` takes its status at once — `confirmed` or `plausible` → `open`, `refuted` → `refuted`, `unsettled` → `unverified`, re-routed to `verifier`; a panel decides once two seats agree (two non-refuted → `open`, two refuted → `refuted`). A finding with a `same_as` stays `unverified` for `resolve`. Only `unverified`, `open` and `refuted` findings take a status from a verdict. A verdict with `unblocks` answers a blocked finding: it clears the block and copies its `fix_sketch` onto the finding with `unblocked_by = "verifier"` and the cleared block as `unblocked_from` ([Blocked findings](#store-shape)). Prints `{ok, verdicts: [{finding, verdict, reroute?, unblocks?, fix_sketch?}], refused, unchanged}`.

```bash
tomlctl review verdict F3 --slug <slug> --verdict confirmed --by verifier --citation tomlctl/src/io.rs:88 --rationale-file <run-dir>/payloads/F3.txt
tomlctl review verdict --slug <slug> --ndjson <run-dir>/payloads/checker-1.ndjson
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | finding id | The finding judged. Excludes `--ndjson`. | required without `--ndjson` |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--verdict` | `confirmed` \| `plausible` \| `refuted` \| `unsettled` | The call. | required without `--ndjson` |
| `--by` | `verifier` \| `panel` \| `checker` \| `audit` \| `orchestrator` | Who made it. | required without `--ndjson` |
| `--seat` | 1–3 | The panel vote; required for `panel`, refused otherwise. | none |
| `--severity` | `critical` \| `major` \| `minor` | A reassessed defect severity. | none |
| `--citation` | text | `file:line` or command output backing the verdict. Optional to the parser; a verdict without one is refused `kind=validation`. | none |
| `--rationale` / `--rationale-file` | text \| path | Why, at most 600 characters (aim for 450); refused when absent, as `--citation` is. | none |
| `--strike-same-as` | bool | Clear the finding's `same_as`, so it resolves on its own verdict. | off |
| `--unblocks` | bool | The verifier's answer to a blocked finding; needs a fix sketch. | off |
| `--fix-sketch` / `--fix-sketch-file` | text \| path | How to fix the unblocked finding, at most 800 characters; `-` reads stdin, and is refused when `--rationale` is also `-`. Only with `--unblocks`. | none |
| `--ndjson` | `-` \| path | A batch of verdict rows, one per line; a row may carry `unblocks` and `fix_sketch`. Excludes every single-verdict flag. | none |

Refused: `unblocks` from anyone but the verifier, on a `refuted` verdict, or on a finding with no block (a replay excepted); a verdict on an advisory or `superseded` finding; `severity` on a non-defect; a checker's `plausible`; a checker's `refuted`, unless a `review-sweeper` cell wrote the row or it is a `cleanup` row whose lens the run's catalogue marks `mode = "mechanical"` (a catalogue that cannot be read refuses it, naming why); `unsettled` from anyone but the checker.

### `tomlctl review resolve`

Resolves every `unverified` finding of the run whose `same_as` has complete verdicts, passing until none resolves, so a same-run target always settles first; a `merged` target is followed through `merged_into`, and a `converted` advisory through `converted_to` to its replacement, which must itself be verified before the row resolves. By the target's status and the row's call:

| Target status | `confirmed` | `plausible` | `refuted` |
|---|---|---|---|
| `open`, `scheduled` | repeat | repeat | contested |
| `refuted` | reopened | contested | repeat |
| `resolved` | regression | contested | repeat |
| `dismissed`, `deferred`, `parked`, `backlogged` | suppressed | suppressed | suppressed |

A repeat appends the run to the target's `seen_in` and refreshes its `evidence`, and its `line` only when both findings name the same `file`; a contested or reopened target gains the deciding verdicts, and a reopened one returns to `open`. The row becomes `merged` with `merged_into`, except a regression, which stays `open` with `related = [target]`. Prints `{ok, linked: [{finding, same_as}], resolved: [{finding, outcome, target, status}], pending: [{finding, same_as, reason}], unchanged}`; `linked` is empty without `--same-as`. An advisory with a `same_as` takes no verdict, so it resolves from its target's status alone: suppressed on a suppressing status, otherwise a repeat that leaves the target's status, `line` and `evidence` as they were.

**Linking duplicates.** Each `--same-as <DUP>=<TARGET>` sets the duplicate's `same_as` before the pass, and the pair resolves by the same table whatever wave the duplicate came from, so a `duplicate_candidates` pair whose duplicate has its verdicts settles in one call; one still awaiting them is listed under `pending`. Every pair is checked before any is set, and one refused pair refuses the call with each reason and writes nothing: a finding linked to itself; one duplicate given two targets; an unknown id; either finding from another run, or `superseded`; a pair of different families; a duplicate already `merged` into another row; a duplicate already naming another target in `same_as` (strike it with `verdict --strike-same-as` first); a duplicate at any status but `unverified`, `open` or `refuted`; and a link that would close a cycle through `same_as`, `merged_into` or `converted_to`. A duplicate already merged into, or already naming, its target is accepted and changes nothing.

```bash
tomlctl review resolve --slug <slug> --run U1 --wave 2
tomlctl review resolve --slug <slug> --run U1 --same-as F12=F7 --same-as F15=F9
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run resolved. | required |
| `--wave` | N | Only findings from cells of this wave; a `--same-as` duplicate resolves whatever its wave. | every wave |
| `--same-as` | `DUP=TARGET` | Link the duplicate to the target and resolve the pair. Repeatable. | none |

## Plan records

Flow mode, the `target`, `expect` and `new` fields, tiers, proofs and the `apply` verb that writes a plan finding's record edit are documented in [review-dispositions.md](review-dispositions.md#plan-records).

## Reads

### `tomlctl review list`

Lists findings through a role projection. Prints `{for, count, references?, findings: [rows]}`; `findings` holds the rows the global output options act on.

```bash
tomlctl review list --slug <slug> --in tomlctl/src/review --for finder
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--kind` | `defect` \| `cleanup` \| `advisory` | Keep this kind. | any |
| `--lens` | lens id or `probe:<slug>` | Keep this lens. | any |
| `--run` | run id | Keep findings minted by this run. | any |
| `--cell` | cell id | Keep findings of this cell. | any |
| `--status` | status | Keep this status; `superseded` rows appear only when asked for. | any but `superseded` |
| `--route` | `verifier` \| `panel` \| `checker` \| `none` | Keep this route. | any |
| `--blocked-on` | `decision` \| `evidence` \| `measurement` \| `alternatives` \| `design` \| `any` \| `none` | Keep findings blocked on this; `any` keeps every blocked finding, `none` fixable and advisory ones. A legacy `needs-plan` row counts as `design`; any other value fails `kind=validation`. | any |
| `--in` | glob | Keep findings whose `file` matches, as a `:(glob)` pathspec (`*` within one segment); a plain path also matches everything under it. | any |
| `--for` | role | The projection; see [Roles](#roles). | `orchestrator` |
| `--count` | flag | Print `{"count": N}` over the rows instead of the report. | off |
| `--count-by` | field | Print the row count per value of the field, as a map, instead of the report. Excludes `--count`. | off |

### `tomlctl review show`

Prints findings (`F<n>`) or cells (`C<n>`) through a role projection, in the order given, as `{for, references?, items: [rows]}`. An unknown id fails `kind=not_found`.

```bash
tomlctl review show F3,F7 --slug <slug> --for audit
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | ids | Finding or cell ids, comma- or space-separated. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--for` | role | The projection. A cell takes `finder`, `orchestrator` or `report`. | required |
| `--count` | flag | Print `{"count": N}` over the rows instead of the report. | off |
| `--count-by` | field | Print the row count per value of the field, as a map, instead of the report. Excludes `--count`. | off |

### `tomlctl review digest`

The orchestrator's view of one run, as a single object: `run` (and `since_wave`); `counts` by `kind`, `lens` and `status`; `cells` (`status` counts, `unsealed` ids, the `notes` of `thin` and `uncovered` cells); `unverified` (`[{id, kind, route, cell}]`); the coverage accounting `unselected`, `unsliced` and `disabled`, the first two needing a waiver before `run finish`; `contested` rows with their `target`; `refuted_criticals`; `duplicate_candidates` and `ruled_out_hits`, each a count unless `--with` names it; `audit_sample`; the open `advisory` rows; and `proposals`, `[{id, kind, summary, proposal, proposal_at, age, overdue}]`, every deferred proposal of the run's family in the store, whichever run found it ([Deferred proposals](#store-shape)). Rows are projected `--for orchestrator`, so the digest never carries `evidence`.

- **Place rule.** Two places match when they share a `file` and either both carry a `symbol` and the symbols are equal once separators and case are ignored (`routes.DELETE`, `routes DELETE` and `routes::delete` are one symbol), or otherwise both carry a `line` within 10 lines of each other. `lens` and `kind` play no part.
- **`duplicate_candidates`**, the number of pairs by default, and under `--with duplicates` the pairs in full, `[{a, b, file, symbol, cells}]`: pairs of the run's non-superseded findings from different cells whose places match, `a` the lower id, `symbol` the first non-empty of the two, `cells` the two cells in pair order. A pair is omitted when the `same_as` / `merged_into` chains of its members meet. A candidate is a question for `resolve --same-as`, never a fold.
- **`ruled_out_hits`**, the number of hits by default, and under `--with ruled-out` the hits in full, `[{finding, cell, ruled_out_by, reason}]`: each finding whose place matches a rule-out another cell of the run recorded with `cover --ruled-out`, once per matching entry. A cell's own rule-outs never count against its findings.
- **`audit_sample`**: `confirmed_defects` (defects whose standing verdict is `confirmed` or `plausible`), `refuted_defects` (refuted non-critical defects) and `checked_cleanup` (checker-decided cleanup, including a sweeper row when there is one), two each, picked by position in store order. The standing verdict is that of the verifier, the panel or the checker, by the majority of its seats for a panel. Each `refuted_defects` slot left empty takes one more standing defect, so `confirmed_defects` holds up to four.

Under `--since-wave`, a duplicate pair shows when either member is in the window, and rule-outs from every wave count against the windowed findings.

```bash
tomlctl review digest --slug <slug> --run U1 --since-wave 2
tomlctl review digest --slug <slug> --run U1 --with duplicates,ruled-out
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run summarised. | required |
| `--since-wave` | N | Only cells and findings from this wave onward. | every wave |
| `--with` | `duplicates` \| `ruled-out`, comma-separated | Print `duplicate_candidates` (`duplicates`) and `ruled_out_hits` (`ruled-out`) in full under the same keys. | both as counts |

### `tomlctl review recheck-targets`

The distinct plan targets a re-check covers, sorted. Writes nothing. Give exactly one of `--run` and `--milestone`.

- **`--run`**: the `applied.target` of every finding the run minted that `review apply` wrote, and every entry of those findings' `addressed` lists. Prints `{run, targets}`.
- **`--milestone`**: the records a small review of one milestone covers. These are every field of the milestone and of its rows; each decision that binds one of its rows, as `plan view --for worker` prints it in full; each contract that lists one; each handover that comes from one or blocks one; and each design section one cites. The brief is left out. When the milestone's last surface was removed since a finished plan run digested it, `milestone:<id>.surfaces` is listed too. It works in a flow that was never reviewed. A milestone the store does not hold is `kind=not_found`. Prints `{milestone, targets}`. A run started with [`recheck_milestone`](review-runs.md#tomlctl-review-run-start) digests the same targets.

```bash
tomlctl review recheck-targets --slug <slug> --run U1
tomlctl review recheck-targets --slug <slug> --milestone <id>
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store, or with `--milestone` the flow, which only `--slug` names. | required, one of |
| `--run` | run id | The plan run re-checked. | required without `--milestone` |
| `--milestone` | milestone id | The milestone reviewed. Refused with `--run` or `--scope`. | none |

### `tomlctl review report`

Writes the run's markdown report — unblocked defects by severity, a Blocked group with one subsection per `blocked_on` value holding its defects and cleanup with what each lacks (missing, options, metric, command, contract), unblocked cleanup by file, advisory with dispositions, the coverage map — from the store alone, so one store always writes the same bytes. The report is derived and has no sidecar. Prints `{path, counts}`, where `counts` is the report's counts line (`defect n · cleanup n · advisory n · refuted n · suppressed n · unverified n · cells n · uncovered n`).

```bash
tomlctl review report --slug <slug> --run U1 --out <run-dir>/report.md
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--run` | run id | The run reported. | required |
| `--out` | path | Where the report is written; under `.review-runs/` or `.claude/`, like every `--out`. | required |
| `--allow-outside` | bool | Write `--out` outside those roots. | off |

### `tomlctl review stats`

Rates per lens, probe, run or model over one store or all of them. Writes nothing. Prints `{ok, stores: [paths], by?, rows?, apply?, escapes?, calibration?, plan_outcomes?, yield?}`.

- **Rows** (`--by`, or no section flag): `key`, `families`, `runs`, `cells`, `findings` by kind, `yield_per_cell`, `verified`, `refuted`, `refute_rate`, `audited`, `overturned`, `audit_overturn_rate`, `dismissed`, `dismissal_rate`, `thin`, `uncovered`, `uncovered_rate`; per lens also `hashes`, `waived` and `waiver_rate`, per probe tag `probes`. A rate over zero is `null`. A probe groups under the tag its `reason` opens with (`nearest <tag>:`), else `untagged`.
- **`audit_classes`** on every `--by lens`, `probe`, `run` and `model` row splits `audited` and `overturned` by what the audit judged: `{confirmed_defect, refuted_defect, checked_cleanup, other}`, each `{audited, overturned, rate}`. A row's class comes from its kind and the deciding verifying verdict: a `defect` the verifier or panel left standing is `confirmed_defect`, a refuted one `refuted_defect`, a `cleanup` decided by the checker `checked_cleanup`, and anything else (an advisory, or a cleanup the verifier decided) `other`. The classes sum to `audited` and `overturned`, which keep their totals.
- **`--by run`** rows also carry `store`, `command`, `depth`, `started`, `finished`, `waves` (derived from the run's cells, as `run list` does), `agents`, `waivers` (`concerns`, `files`) and `ceiling_overrides` (`{count, over}`: the waves the user let past the run's ceiling, and the cells past it in all, summing `planned + added - ceiling` of each entry).
- **`--by model`** rows are keyed by the model of the verifying role that decided each finding — `models.verifier` for `verifier` and `panel`, `models.checker` for `checker`, read from the run that verdict names — and carry `roles`, `runs`, `verified`, `refuted`, `refute_rate`, `audited`, `overturned` and `audit_overturn_rate`. A run without `models`, or without the role, keys as `unknown`.
- **`plan_outcomes`** (`--plan-outcomes`; `--slug` or `--all`, flow stores only, plan family only): per run and in `total`, `tiers` (tier → disposition → count; dispositions `applied`, `applied-disclosed` for cited, `user-accepted`, `user-vetoed` for a dismissed `user` row or a dismissed non-advisory tiered row of a run started at or after the plan's first `[[approval]]`, except that a small review of one milestone (a run with `recheck_milestone`) counts only a dismissed `user` row, as on a draft, `user-answered` for a `question` row resolved without an edit, `author-addressed` for a resolved row carrying `addressed` and no `applied`, else the status), `veto_rate` (vetoed over accepted plus vetoed; `user-answered` counts on neither side), `growth` (`edits`, net `chars_added`, `entries_added`, `entries_removed`), `recheck_yield` (findings minted by a run with `rechecks`), and `cost` (`agents`, `minutes`); each run also names `rechecks` and `recheck_milestone`. A rate or yield with nothing to count is `null`.
- **`apply`** (`--apply`): read from the store alone. `outcomes` holds one row per lens and kind with any natively applied finding — `{lens, kind, scheduled, resolved, reopened, reproductions}` — where `scheduled` counts findings at that status, `resolved` resolved findings that keep an `apply_flow`, `reopened` open findings whose `reopen_reason` starts `apply: `, and `reproductions` maps each verdict (`gone`, `reproduces`, `unsettled`) to the findings whose current reproduction has it. `reproductions` is `{rows, findings}`, each a verdict → count map: `rows` over every reproduction row, `findings` over each finding's current one. A reproduction of a finding `--family` drops is not counted. `blocked` is `{lens, agent}`, one row per lens and per agent of the finding's cell (`unknown` when the cell names none): `key`, `findings` (every kind), `blocked`, `blocked_rate`, `blocked_on` (each block; an answered block is read from `unblocked_from`, else from `unblocked_by`, and a verifier unblock stored without `unblocked_from` counts under `unrecorded`), `verifier_unblocked`, `verifier_unblock_rate` and the row's `settle` counts. `settle` counts settle outcomes over the view: `mechanical`, `cited` and `user` accepts by tier, `refuted` and `deferred`.
- **`yield`** (`--yield`): what the first-pass, repeat and context-free arms each found, as `{runs, pooled}`. `runs` holds one row per run with `store`, `run` and `depth`; `pooled` maps each depth to the sum of its runs. Each row carries one entry per arm, `first`, `repeat` and `cf`, of `{cells, findings, verified, unique, applied, scheduled}`, and `cross_run`, an arm → count map. A finding's arm is its cell's: `cf` for a `review-finder-cf` cell, `repeat` for a cell with `pass` 2 or more, else `first`, which also holds a finding with no known cell. `verified` counts findings the verifying side left standing. A finding is clustered with every finding of the same run linked by `same_as` or `merged_into`, in either direction, so a first-pass row the orchestrator merged into a repeat row still counts for the first pass. An arm's `unique` counts clusters with a verified member in that arm; the `repeat` and `cf` arms are credited only when no first-pass member of the cluster is verified. `applied` and `scheduled` read the cluster's apply state (`resolved` or `scheduled`) and are counted per credited cluster. A finding linked to another run's finding is left out of the clusters and counted only in `cross_run` under its arm.
- **`escapes`**: `count`, `by_concern` and `findings` minted in a file and concern an earlier run's cell had sealed `covered`.
- **`calibration`**: per area, the top exemplar sentences with `count` and `sources`, drawn only from user dismissals and audit overturns.

```bash
tomlctl review stats --all --by lens
tomlctl review stats --slug <slug> --escapes --calibration --exemplars 3
tomlctl review stats --all --apply
tomlctl review stats --all --plan-outcomes --by model
tomlctl review stats --all --yield
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` / `--all` | name \| bool | One store, or every flow and flow-less store. | required, one of |
| `--family` | `code` \| `perf` \| `plan` | Only this family. | every family |
| `--by` | `lens` \| `probe` \| `run` \| `model` | The grouping axis of `rows`. | `lens` |
| `--plan-outcomes` | bool | Add the plan-review outcomes; refused with `--scope`. | off |
| `--apply` | bool | Add the native apply outcomes, reproductions, blocked rates and settle outcomes. | off |
| `--escapes` | bool | Add the coverage escapes. | off |
| `--yield` | bool | Add the per-arm yield per run and pooled per depth. | off |
| `--calibration` | bool | Add the calibration exemplars. | off |
| `--exemplars` | N | Exemplars per area; needs `--calibration`. | 5 |

## Dispositions

`triage`, which moves a finding to its disposition, is documented in [review-dispositions.md](review-dispositions.md#dispositions).

## Apply through a flow

`schedule`, `settle`, `reconcile`, `anchor`, `reproduce` and `reproduce-status` — fixing code and perf findings through a flow's task store, settling evidence-blocked findings, and the build-free checks a fix task asks — are documented in [review-apply.md](review-apply.md).

## Catalogue and schema

### `tomlctl review catalogue`

Merges the built-in and project layers and applies the project config. Takes no store. Prints `{tree_sha, config_sha, entries}`, one entry per lens, facet, method and check: `type`, `id`, `hash`, `status`, `families`, `mode`, `produces`, `activation`, `apply_when` (`signals`, `paths`, `min_depth`, `always_at`, `flow_at`), `matched`, `attaches_to`, `executor`, `command`, `path`, `layer`, `disabled`. `executor` (`tomlctl`, `surveyor`, `verification`, `cell`) and `command` belong to checks, `null` on the other types; a project check from `.claude/review-lenses/config.toml` prints `executor = "verification"` and its configured `command`. Every mode but `--check` fails when a catalogue file could not be read or parsed, listing those errors; `--check` reports them with the rest.

```bash
tomlctl review catalogue --check
tomlctl review catalogue --family code --signals lang:rust,public-api-change
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--builtin` | dir | The built-in catalogue root. | `<claude dir>/skills/review-lenses` |
| `--project` | dir | The project layer; a named directory must exist (`kind=not_found`), as for `run start`. | `.claude/review-lenses` under the repo root, when present |
| `--family` | `code` \| `perf` \| `plan` | Only entries of this family. | every family |
| `--signals` | `a,b` | Mark the entries these signals match, under `matched`; a name the vocabulary does not declare is refused. | none |
| `--vocabulary` | bool | Print `{signals: [{name, kind, meaning, detect, hint, layer}]}` instead. | off |
| `--owners` | bool | Print `{owners: [{family, tag, owners}]}`, the concern-ownership map, instead. | off |
| `--check` | bool | Validate; print `{"ok":true}`, or exit 1 listing every error. | off |

`--check` covers unique ids, the frontmatter schema per type, signals and tags drawn from the merged vocabulary, one owner per (family, tag) matching each lens's Owns section, existing `methods` and `attaches_to` targets, a Probes section per declared family, config and scope ids that exist, no id both enabled and disabled, the `project:` prefix rule for project additions, every `contains` pattern compiling, and valid families. `run start` runs the same validation.

### `tomlctl review schema`

Prints a JSON Schema (draft 2020-12) built from the field catalogue. `finding` is the row `review add` accepts — closed, with each kind's required set; `cell-return` is what a cell agent returns, `{cell, findings: [{id, kind, severity, route, summary?}], status, escalate?}` — `add`'s cell and findings with the status `cover` sealed; `verdict-return` is `{finding, verdict, reroute?, unblocks?, fix_sketch?}`, each of the last two requiring the other.

```bash
tomlctl review schema finding --kind cleanup
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | `finding` \| `cell-return` \| `verdict-return` | The schema printed. | required |
| `--kind` | `defect` \| `cleanup` \| `advisory` | Narrow `finding` to one kind; refused on the other targets. | every kind |
