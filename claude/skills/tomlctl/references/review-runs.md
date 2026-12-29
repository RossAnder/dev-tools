# tomlctl — review runs reference

The `tomlctl review run` verbs: starting, patching, finishing, listing and reading back one run of the review store. The store shape, the shared flag bundles, payload sources and output conventions are [review.md](review.md)'s, under Shared behaviour and Store shape; this file holds only the `run` verbs. How a run's bounds and scope are chosen is the `review-engine` skill's call, not this one's.

## Contents

- [Bounds](#bounds) — `base`, `head` and what reads them
- [`run start`](#tomlctl-review-run-start)
- [`run update`](#tomlctl-review-run-update)
- [`run finish`](#tomlctl-review-run-finish)
- [`run list`](#tomlctl-review-run-list)
- [`run show`](#tomlctl-review-run-show)

## Bounds

A run is measured from `base` to `head`, both stored as commit shas. `head` is optional: a run without one measures to `HEAD`, read afresh by each verb. `changed_lines` and the survey's diff detectors read `base..head` (or `base..HEAD`), so uncommitted edits are invisible to them, while the project-layer check of `run start` compares `base` with the working tree; with `head` set, the survey reads each changed file's bytes at `head` rather than from the working tree. The finder assignment of a `review-finder-cf` cell carries `base`, and `head` when the run records one.

Every other finder assignment on a flow's store carries `flow_base`, the commit the flow's work began from: the first parent of the oldest commit any of the flow's task rows is stamped with, whether or not an earlier run reviewed it. It is computed at each read and never stored, and it differs from the run's `base` when `--unreviewed` left earlier work out. The key is absent on a flow-less store, for a flow with no stamped commit, and where the stamps give no single start: a stamp names no commit, two stamps lie on different ancestry lines, or the oldest has no parent.

Agents read files from the working tree whatever the bounds are, so a `head` behind `HEAD` leaves later commits' edits in what an agent reads.

## Verbs

### `tomlctl review run start`

Mints `U<n>`, stamps `started`, resolves `--base` (and `--head`, when given) to a commit sha, or computes both under `--flow-bounds`, computes `changed_lines` (lines added plus removed over `scope` in `base..head`, or the scope's tracked line count when that is 0; absent for the plan family), validates the merged catalogue — halting with every error — records the catalogue roots and shas, and creates the run directory. Prints `{ok, run, dir, base, head, changed_lines}`, `head` being `null` when `--head` was not passed.

`--head` is refused unless `base` is its ancestor (`git merge-base --is-ancestor`); a `--head` equal to `--base` is accepted.

`--flow-bounds`, in place of `--base` and `--head` and with `--slug`, computes the bounds and the scope from the flow's task commit stamps by the rule the `review-engine` skill states under Bounds and scope. The distinct stamps must lie on one ancestry line, or the start is refused naming two that do not. `base` is the oldest stamp's first parent, and the scope is every file the stamps touch, renames counting both paths; a merge stamp counts the files it changes against its first parent. A commit after the newest stamp that touches a scope file and anything besides the flow's own records (`.claude/flows/<slug>/`, `docs/flows/<slug>/`, `.claude/backlog.toml`, `.claude/inputs.toml`, `.claude/owners.toml`) is a follow-up: with any, `head` is left unrecorded so the run measures to `HEAD`, and each follow-up's files join the scope; with none, `head` is the newest stamp. Each scope entry is written as a glob matching only its own path, `[`, `*` and `?` each wrapped in a bracket class (`src/[[]slug]/page.svelte`). The output adds `scope`, `stamps` (full shas, oldest first) and `follow_ups` (`[{sha, subject}]`, in commit order) for the run's opening line. With `--unreviewed` it also adds `uncounted_runs`, the ids of finished runs of the family that record no stamps and whose `base` or `head` is absent or no longer names a commit, so they count as covering nothing; and the start is refused when finished runs cover every stamp. It is refused for the plan family, with `--scope`, with a `scope` given through `--set-json`, for a flow with no stamps, and when the oldest stamp has no parent.

```bash
tomlctl review run start --slug <slug> --command review --family code --depth standard --flow-bounds --set substrate=workflow
```

Without `--project`, it refuses when `.claude/review-lenses` in the working tree differs from `--base` — an added, edited or deleted path, committed after `base` (including after `--head`) or uncommitted — listing those paths. The layer the run loads is the working tree's, and it can carry check commands, so a change to it would otherwise configure its own review. Passing `--project <dir>` accepts the layer, and the changed paths are recorded as `catalogue.project_layer_changed` for the orchestrator to show the user.

```bash
tomlctl review run start --slug <slug> --command review --family code --depth standard --base HEAD~3 --head HEAD~1 --set-json 'scope=@<run-scratch>/scope.json' --set substrate=workflow
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--command` | `review` \| `optimise` \| `review-plan` | The carrier. | required |
| `--family` | `code` \| `perf` \| `plan` | The finding family. | required |
| `--depth` | `quick` \| `standard` \| `deep` | The depth envelope. | required |
| `--base` | rev | The commit the change is measured from; stored as its sha. Conflicts with `--flow-bounds`. | required without `--flow-bounds` |
| `--head` | rev | The commit the change is measured to, a descendant of `--base`; stored as its sha in `head`. Conflicts with `--flow-bounds`. | `HEAD`, unrecorded |
| `--flow-bounds` | bool | Compute `base`, `head` and `scope` from the `--slug` flow's task commit stamps and the follow-up commits touching their files, as above. | off |
| `--unreviewed` | bool | With `--flow-bounds`, leave out the stamps a finished run of the same family already covers, so the run reviews only the flow's work not yet reviewed. Refused without `--flow-bounds`. | off |
| `--builtin` | dir | The built-in catalogue root, recorded as an absolute path; the default is left unrecorded and resolved again by each later verb. | `<claude dir>/skills/review-lenses` |
| `--project` | dir | The project catalogue layer; a named directory must exist (`kind=not_found`). Passing it accepts a layer that differs from `base`. | `.claude/review-lenses` when present |
| `--set` / `--set-json` / `--set-file` | `KEY=…` | Only `scope` (repo-relative paths or globs), `models` (a table), `substrate` (`workflow` \| `agent-waves`), `rechecks` (the run id a plan re-check run re-reads; `stats --plan-outcomes` counts its findings as re-check yield), `recheck_scope` and `recheck_milestone`. `recheck_scope` (value `delta`; requires `rechecks`) widens the re-check to the plan records changed since the latest finished plan run, besides the ones the rechecked run's findings target. `recheck_milestone` (a milestone id) makes the run a small review of that milestone, as below. `--set-json KEY=@<path>` reads the JSON value from a file the Write tool staged. A field tomlctl computes, such as `incomplete` or `counts`, is refused as set by tomlctl. | none |

The claude dir is `CLAUDE_CONFIG_DIR`, else `USERPROFILE` or `HOME` joined with `.claude`.

A plan-family run on the store of a flow holding `plan.toml` also carries a computed `plan_digest`, a table of the plan records the run covers, stamped by `run start`; it cannot be supplied with `--set`. Without `rechecks` it digests the whole plan; with `rechecks` only the rechecked targets, plus the records changed since the latest finished plan run when `recheck_scope` is `delta`; with `recheck_milestone` exactly the targets [`review recheck-targets --milestone`](review.md#tomlctl-review-recheck-targets) prints. The `review_delta` that `plan stage`, `plan gate` and `plan approve` read from these digests is described in [plan-engine.md](plan-engine.md#plan-stage).

**A small review of one milestone.** `--set recheck_milestone=<id>` is taken only by a plan-family run on a flow that holds a plan, whether or not that plan was ever reviewed. It is refused beside `rechecks` or `recheck_scope`, and for a milestone the store does not hold (`kind=not_found`). Such a run is not the review of the plan: once finished it does not let `plan approve --review ran` pass, though while unfinished it still blocks it. Nor does it spend the plan's one re-check, and it cannot be re-checked: a `rechecks` naming it is refused, and another run with `recheck_milestone` reviews that milestone again. Its `rechecks` is `null` in `run list`, as a full review's is, so whoever tells from those rows whether the re-check is spent leaves out every row whose `recheck_milestone` is not `null`.

### `tomlctl review run update`

Patches one run. Prints `{ok, run, updated: [keys]}`.

```bash
tomlctl review run update U1 --slug <slug> --set-json 'waivers=[{"concern":"security","reason":"no input handling in scope"}]'
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | run id | The run patched. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--set-json` / `--set` / `--set-file` | `KEY=…` | Only `signals`, `waivers`, `audit`, `agents` and `baselines`. `--set-json KEY=@<path>` reads the JSON value from a file. A computed field, such as `incomplete` or `waves`, is refused as set by tomlctl. | at least one |

- `signals` are upserted by `name`. They may only add `judged` entries (`source` absent or `judged`; keys `name`, `source`, `roots`, `accepted`, `evidence`) or set an existing judged entry's `accepted`; a detector entry is never changed here.
- `waivers` name exactly one of `concern` and `file`, with a `reason`; a repeated key replaces its reason.
- `agents` is a non-negative integer; `audit` and `baselines` are tables merged into the stored ones. Each `baselines` value is a log path or `none — <reason>`.

### `tomlctl review run finish`

Stamps `finished` and computes `counts` (`cells`, `uncovered`, `defect`, `cleanup`, `advisory`, `refuted`, `suppressed`). Refuses while a finding is `unverified`, a `same_as` awaits `resolve`, an unselected matched concern or unsliced scope file has no waiver, or a cell of the run is unsealed — unless `--incomplete` records why, in which case the reason and the `gaps` are printed and the reason is stored as the run's `incomplete` field, a catalogue field only `run finish` writes. A later clean finish clears an earlier `incomplete`. It also refuses while a deferred proposal of the run's family is overdue, and `--incomplete` / `--incomplete-file` does not waive that refusal; [Deferred proposals](review.md#store-shape) says how a proposal ages and is disposed of. Prints `{ok, run, finished, counts}`.

```bash
tomlctl review run finish U1 --slug <slug> --incomplete-file <run-dir>/payloads/incomplete.txt
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | run id | The run finished. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
| `--incomplete` / `--incomplete-file` | text \| path | Finish despite open gaps, recording why; never waives an overdue deferred proposal. | none |

### `tomlctl review run list`

Lists the store's runs ordered by id number. Writes nothing. Prints `{ok, runs: [{id, command, family, depth, started, finished, base, head, scope, substrate, rechecks, recheck_milestone, waves, agents, incomplete, apply_picks}]}`, `apply_picks` being the finding ids `review triage --picks` recorded as the user's apply picks; every row carries every key, `null` when the run has none, so an open run reads `finished: null` and a run without `--head` reads `head: null`. `waves` is derived from the run's cells — the highest `wave` among them, `0` when it has none — never read from a stored field; `review stats --by run` and `run show` derive it the same way. `runs` holds the rows the global output options act on.

```bash
tomlctl review run list --slug <slug> --open --where family=plan --lines
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| `--slug` / `--scope` | name | The store. | required, one of |
| `--open` | bool | Only runs without `finished`; conflicts with `--finished`. | every run |
| `--finished` | bool | Only runs with `finished`; conflicts with `--open`. | every run |

### `tomlctl review run show`

Prints one run read back from the store. Writes nothing. Prints `{ok, run, base, head, scope, depth, baselines, waves, agents, audit, apply_picks, signals: [{name, source, roots, roots_outside_scope, accepted, evidence}]}`: `apply_picks` is the list `review triage --picks` recorded; `head`, `audit` and `apply_picks` are `null` when the run has none, `baselines` is `{}`, and `waves` is derived from the run's cells as in `run list`. An unknown run fails `kind=not_found`.

Each signal keeps in `roots` only the roots that meet the run's scope — a root under a scope entry, a root above one, or the repository root (`""` or `.`) — and counts the rest in `roots_outside_scope`. A run with no scope keeps every root. `signals` holds the rows the global output options act on, so `--lines` prints the run's fields as one header line and then one line per signal, and `--header` reads the run fields alone.

```bash
tomlctl review run show U1 --slug <slug> --lines
tomlctl review run show U1 --slug <slug> --header --get baselines
```

| Flag | Value | Meaning | Default |
|---|---|---|---|
| *(positional)* | run id | The run shown. | required |
| `--slug` / `--scope` | name | The store. | required, one of |
