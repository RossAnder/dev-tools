---
name: tomlctl
description: "Read, write, query and validate the TOML files Claude Code flows use (context, ledgers, execution records, tasks, plan, backlog, inputs, review-v2 stores) and their `[[items]]` arrays; also `sweep`, the `file:line` enumerator over tracked files. Use for any flow TOML mutation — never line-edit ledger arrays-of-tables."
---

# tomlctl

> This document is the navigational entry point. Each verb's flag table lives in the sibling file listed under [References](#references); the top-level `tomlctl/README.md` is a short human tour that defers to those.

A small Rust CLI that reads and writes the TOML files used by the `/plan-new`, `/implement`, `/plan-update`, `/review`, `/optimise`, `/review-apply`, and `/optimise-apply` commands, plus the repo-scoped capture log behind `/backlog`. It also walks the git-tracked tree: `sweep` enumerates regex sites as `file:line` without reading any TOML, and `items sweep` / `items clusters` re-run a ledger's stored patterns and batch its items for the apply flow.

## When to use this skill

Every flow-TOML mutation routes through `tomlctl` — no Python, no line-level `Edit`, no `jq` for TOML parsing. Reach for it whenever a flow command needs to read, filter, or mutate `context.toml`, `plan.toml`, the review / optimise ledgers, `plan-review-findings.toml`, or their sidecar array-of-tables (`rollback_events`, task-completion records). Shell-level post-processing of tomlctl's JSON output is not needed either — use the in-tool primitives (`--get` / `--select` / `--omit` / `--template` / `--lines` / `--limit` / `--where*` / `--rows` / `--header` / `--max-chars`, see [Output options](#output-options), and `--raw` / `--count-distinct` / `--count`) instead of a pipe through `python`, `node`, `jq`, `head` or `sort -u | wc -l`. The [Guidance canon](#guidance-canon) is the full rule set.

## Quick Reference

The highest-frequency patterns. Deeper treatment lives in the reference files listed under [References](#references).

| Task | Command |
|---|---|
| Append one item, minting its id (field flags; prose staged with the Write tool) | `tomlctl items add <file> --id-prefix R --set severity=major --set-file description=<path> --get id` |
| Append one item from a staged JSON payload | `tomlctl items add <file> --id-prefix R --json '@<path>' --get id` |
| Batch append homogeneous items | `tomlctl items add-many <file> --id-prefix R --ndjson <path>` |
| Apply heterogeneous batch (add/update/remove), minting ids for id-less adds | `tomlctl items apply <file> --id-prefix R --ops '@<path>'` |
| Append an execution-record entry (id, date, `task_ref` and caps handled) | `tomlctl flow record --slug <s> --type <t> [--task <id>] --set agent=<a> --set-file summary=<path>` |
| Update several tasks with per-task values (rows from a record file or NDJSON) | `tomlctl tasks update --slug <s> --ndjson <path>` |
| Group finished tasks into commits | `tomlctl tasks train --slug <s> [--checkpoint <x>]` |
| Read one or several ledger items | `tomlctl items get <file> R22,R25` |
| Filter items | `tomlctl items list <file> --where status=open` |
| Find rows by text (case-insensitive, any default text field) | `tomlctl items list <file> --grep <regex>` (also `backlog list`, `tasks list`) |
| Count / bucket items | `tomlctl items list <file> --count` / `--count-by status` / `--group-by file` |
| Regex sites over the tracked files (`file:line`, for an `Instances` line) | `tomlctl sweep -e <regex> [-e <regex>]... [--exclude <glob>]... [--max-hits <n>]` |
| Re-run items' stored `sweep` strings and diff against `instances` | `tomlctl items sweep <file> [--ids R5,R12] [--update [--dry-run]]` |
| File-disjoint clusters + dependency batches for the apply flow | `tomlctl items clusters <file> [--ids R5,R12] [--lines]` |
| Bump scalar field | `tomlctl set <file> <key.path> <value>` |
| Set several scalars in one write | `tomlctl set <file> --set <key.path>=<value> --set <key.path>=<value>` |
| Set array / sub-table | `tomlctl set-json <file> <key.path> --json '<json>'` |
| Read value via json subcommand | `tomlctl json get <file> <path>` |
| Write value via json subcommand | `tomlctl json set <file> <path> --json <value>` |
| Delete a key at path | `tomlctl json unset <file> <path>` |
| Capture / triage the repo backlog (`.claude/backlog.toml`) | `tomlctl backlog add\|add-many\|check\|list\|show\|relate\|triage\|reconcile\|cluster\|compact\|evidence {dir\|audit}` |
| Read stored backlog rows, no `item` wrapper | `tomlctl backlog get <id>[,<id>...]` |
| Edit a backlog row's context, tags, evidence, origin, flow, base_sha or tier | `tomlctl backlog edit <id> --context-file <path> --add-tag <t>` or `tomlctl backlog edit --ndjson <path>` |
| Read the rows an agent should pick up next | `tomlctl backlog next [--tier lite\|deep\|human] [--fill]` |
| Add, remove or move backlog rows in the focus queue | `tomlctl backlog focus <id>[,<id>...] [--at <k> \| --remove \| --up \| --down]` |
| Resolve / dismiss / promote / reopen many backlog rows | `tomlctl backlog triage --ndjson <path>` |
| Manage active-flow registry | `tomlctl flow active list\|add\|remove\|touch [--slug <s>] [--branch <b>] [--worktree <w>] [--scope <glob>]...` |
| Pre-flight envelope (resolve + doctor + plansDirectory in one dispatch) | `Task(subagent_type: "flow-bootstrap", prompt: <input-envelope-JSON>)` ([`claude/agents/flow-bootstrap.md`](../../agents/flow-bootstrap.md); entrypoint note below) |
| Build the flow-bootstrap input envelope (Step-0 of every flow carrier) | `tomlctl flow envelope build --command <c> [--branch <b>] [--worktree <w>] [--cwd <p>] [--path-arg <p>]... [--require-artifact <a>]...` |
| Run flow invariant checks (optionally auto-fix) | `tomlctl flow doctor [--slug <s>] [--fix]` |
| Report (or bootstrap) flow artifact + sidecar status | `tomlctl flow ensure-artifact --slug <s> --kind <k> [--bootstrap]` |
| Locate plan files | `tomlctl flow find-plans [--dirs <d>...] [--strict-read]` |
| Seed a new flow (context.toml + execution-record.toml + active entry) | `tomlctl flow init --slug <s> --plan <path> [--branch <b>] [--scope <glob>]...` |
| Enumerate flows under .claude/flows/ | `tomlctl flow list [--status <s>] [--branch <b>] [--active-only]` |
| Resolve the active flow (6-step algorithm, emits artifacts + scope) | `tomlctl flow resolve [--flow <s>] [--path <p>]... [--branch <b>] [--worktree <w>] [--with-staleness]` |
| Check whether a flow is stale | `tomlctl flow stale --slug <s> [--threshold <duration>]` |
| Regenerate PROGRESS-LOG.md from the execution record | `tomlctl flow render-progress-log --slug <s> [--stdout] [--verify-integrity]` |
| Import a plan's tasks into the flow's task DAG | `tomlctl tasks import-plan --slug <s> [--plan <p>] [--reconcile-record] [--dry-run]` |
| Query, mutate or gate that DAG (`.claude/flows/<slug>/tasks.toml`) | `tomlctl tasks add\|add-many\|update\|remove\|show\|list\|edges\|ready\|batches\|closure\|check\|render\|snapshot --slug <s>` |
| Open, record, prove and approve a v2 plan over `.claude/flows/<slug>/` (`plan.toml`, `tasks.toml`) and `docs/flows/<slug>/brief.md` | `tomlctl plan open\|decide\|contract\|handover {set\|done}\|run {start\|finish\|skip}\|milestone {add\|update}\|check\|view\|probes\|stage\|gate\|approve\|drift --slug <s>` |
| Run a v2 review over its store (`.claude/flows/<slug>/review-v2.toml`, or `.claude/review-v2/<scope>.toml` under `--scope`) | `tomlctl review sync-v1\|run {start\|update\|finish\|list\|show}\|survey\|plan\|cover\|add\|verdict\|resolve\|reproduce\|reproduce-status\|list\|show\|anchor\|digest\|report\|triage\|settle\|apply\|stats\|export-v1\|schedule\|reconcile --slug <s>`; `tomlctl review catalogue\|schema` take no store |
| Build a v2 milestone's Workflow args, gate command list or reproduce launches from the stores, check its latest run stayed in its lane, or list the paths its work or flow-store commit stages | `tomlctl plan emit launch-args\|gate-list\|reproduce-units\|lane-check --slug <s> --milestone <id>`; `tomlctl plan emit commit-paths --slug <s> --milestone <id> --for work\|flow`; list each milestone's state and the next to run: `tomlctl plan emit schedule --slug <s>` |
| Post, rule, list or mark applied a running worker's request for files or spec corrections | `tomlctl plan request add --slug <s> --task <n> --json @<path>`; `plan request rule <request-id> --slug <s> --ndjson <path>`; `plan request list --slug <s>`; `plan request applied <request-id> --slug <s>` |
| List a flow's agent records (`.claude/flows/<slug>/agents.toml`; written by `glimpse hook` in-process, never by a carrier; `agents record` is the manual form) | `tomlctl agents list --slug <s>` |
| Report the build and test-suite commands a Workflow launch's agents ran | `tomlctl agents audit --transcripts <dir> [--pattern <regex>]... [--gate <command>]...` |
| Refresh integrity sidecar | `tomlctl integrity refresh <file>` |

<a id="flow-bootstrap-agent-entrypoint"></a>**`flow-bootstrap` agent entrypoint**: per-command pre-flight is delegated to the `flow-bootstrap` sub-agent (`claude/agents/flow-bootstrap.md`), which composes `tomlctl flow resolve --with-staleness`, `tomlctl flow doctor`, and (for `plan-new` / `plan-update` / `review-plan`) `tomlctl json get "<worktree>/.claude/settings.json" plansDirectory` into a single JSON envelope. Each carrier's `## Step 0: Pre-flight (flow resolution + doctor)` section dispatches via `Task` with `subagent_type: "flow-bootstrap"` and a JSON-encoded input envelope; downstream phases consume `envelope.resolved.{slug,context_path,artifacts.*,status,plan_path,scope,stale}` plus `envelope.doctor.ok` instead of running the resolve / doctor primitives inline. The agent is read-only — never passes `--fix` to doctor — so auto-repair stays an orchestrator decision.

## References

The per-verb flag tables, recipes, and contract prose live in the sibling files below. Each is self-contained and opens with its own `## Contents` list.

- [references/query.md](references/query.md) — the read-only verbs: `get` / `parse` / `validate`, the full `items list` query surface (filters, projection, shaping, aggregation, output shapes), `items get`, `items find-duplicates`, `items orphans`, and the tree-walking `sweep`, `items sweep`, `items clusters`.
- [references/write.md](references/write.md) — the mutating verbs: `set`, `set-json`, `array-append`, the `items` batch verbs, `integrity refresh`, plus auto-create, `--dry-run`, stdin payload handling, and the dedup fingerprint contract.
- [references/flow.md](references/flow.md) — the cross-cutting surface: the `--verify-integrity` support matrix, what the `.sha256` sidecar does and does not promise, the `--error-format json` envelope, the two emitting `flow` verbs, and the infrastructure-only `blocks` verbs.
- [references/backlog.md](references/backlog.md) — the `backlog` group's flag tables, the `.claude/backlog.toml` store shape, id derivation, the `check` verdict ladder, and the evidence drop-box. When to mint a row is the `backlog-capture` skill's call, not this one's.
- [references/backlog-edit.md](references/backlog-edit.md) — `backlog get`, `backlog edit` and `backlog triage --ndjson`: flag tables, the editable fields, the batch row shapes.
- [references/backlog-queue.md](references/backlog-queue.md) — the `tier` field, the focus queue, `backlog next` and `backlog focus`: flag tables, queue semantics, output shapes.
- [references/backlog-recipes.md](references/backlog-recipes.md) — reading, searching, batch-resolving and editing stored backlog rows without grepping the store or piping to `jq`, plus the output shapes and field names to template against.
- [references/backlog-reconcile.md](references/backlog-reconcile.md) — `backlog reconcile`: its flags, the buckets it sorts promoted rows into, the `render_needed` duty, what `--apply` writes, and the output shape.
- [references/tasks.md](references/tasks.md) — the `tasks` group's read verbs (`show` through `render`, and `snapshot`) with their flag tables, the `--slug` / `--file` target group, and the `check` finding classes. What the fields mean and which verb a carrier reaches for is the `flow-contract-task-store` skill's call, not this one's.
- [references/tasks-write.md](references/tasks-write.md) — the `tasks` group's mutating verbs: `import-plan`, `add`, `add-many`, `update`, `remove`.
- [references/tasks-store.md](references/tasks-store.md) — the `.claude/flows/<slug>/tasks.toml` store shape, `ref` derivation, the derived graph products, the 512-node cap, and the frozen contracts.
- [references/plan.md](references/plan.md) — the `plan` group over a v2 flow's `.claude/flows/<slug>/plan.toml`, `docs/flows/<slug>/brief.md` and task store: every verb's flag table and output but `plan probes`, `plan stage`, `plan emit` and the run-record leaves, and the check classes. The side tables a plan adds to `tasks.toml` are [references/tasks-store.md](references/tasks-store.md).
- [references/plan-probes.md](references/plan-probes.md) — `plan probes`: its flags, the accept and premise scripts it emits, what `--record` accepts, and the probe verdicts it stores on `accept` rows (`healthy` through `broken`) and on premises (`holds`, `fails`, `broken`).
- [references/plan-engine.md](references/plan-engine.md) — `plan stage` (the stages, `next` hints and blockers) and the `plan emit` leaves (`schedule`, `launch-args`, `gate-list`, `reproduce-units`, `lane-check`, `commit-paths`) with their flag tables and output keys.
- [references/plan-run.md](references/plan-run.md) — the run-record leaves `plan run notes`, `plan run gate` and `plan run report`, which record a milestone's attempts, gate runs and needs-human report in `plan.toml`: flag tables, row keys and output.
- [references/plan-request.md](references/plan-request.md) — the `plan request` leaves `add`, `rule`, `list` and `applied`, a running worker's one request for files and spec corrections: flag tables, the payload and rule row shapes, the mechanical rulings `add` makes, item ids `p<n>` and `c<n>`, and output.
- [references/plan-store.md](references/plan-store.md) — the `plan.toml` store shape: the sample, the key order, and each `[[decision]]`, `[[contract]]`, `[[approval]]`, `[[run]]`, `[[handover]]` and `[[request]]` key. The verbs that write it are [references/plan.md](references/plan.md).
- [references/gate.md](references/gate.md) — the slug-free `gate` group a gate run stands on: `gate base add` and `gate base remove`, the base tree a base rerun checks out, with flag tables and output.
- [references/generated.md](references/generated.md) — the optional `.claude/generated.toml` generator map: its keys, what the loader refuses, and the readers (`plan check`, `plan emit gate-list`, the worker view and `plan request add`).
- [references/agents.md](references/agents.md) — the `agents` group: `agents record` (the CLI entry point for what the harness hooks write in-process), `agents list` and the transcript-reading `agents audit`, the gitignored `.claude/flows/<slug>/agents.toml` store shape, the start / stop / idle events, flow selection, and the `record` output and its not-recorded reasons.
- [references/inputs.md](references/inputs.md) — the `inputs` group over the git-ignored user-input store `.claude/inputs.toml`: `list`, `add`, `ack`, `handle`, `withdraw`, `answer`, their flag tables and output shapes, and the store shape. What a record means, who may write it, and its trust boundary are the `flow-contract-user-inputs` skill's call, not this one's.
- [references/review.md](references/review.md) — the `review` group over the v2 review store (`.claude/flows/<slug>/review-v2.toml` or `.claude/review-v2/<scope>.toml`): every verb's flag table and output, the store shape, the field catalogue summary, the role projections and the routing rules. How a run is composed and who calls which verb are the `review-v2-engine` and `review-v2-method` skills' call, not this one's.
- [references/review-runs.md](references/review-runs.md) — the `review run` verbs: `run start` with its `--base` / `--head` bounds, `run update`, `run finish`, `run list` and the read-back `run show`.
- [references/review-dispositions.md](references/review-dispositions.md) — the `review` verbs that settle a verified finding: flow-mode plan records with `apply`, `triage` and `export-v1`.
- [references/review-apply.md](references/review-apply.md) — the `review` verbs that fix code and perf findings through a v2 flow: `schedule`, `settle`, `reconcile`, `anchor`, `reproduce` and `reproduce-status`, with the `[[finding_links]]` chain from review store to task store.

To find a section without reading a whole file:

```bash
grep -n '^##' claude/skills/tomlctl/references/<file>.md
```

## Output options

Global flags shape the output of every command, so no tomlctl output needs `python`, `node`, `jq`, `head`, `tr` or a shell loop — most of which a stock Windows install lacks. Each is accepted before or after the subcommand (`tomlctl --get id items get <f> R1` and `tomlctl items get <f> R1 --get id` are the same call).

| Flag | Value | Effect |
|---|---|---|
| `--select <P1,P2>` | comma-separated paths | Keep only these fields — of each row on a row report, of the object otherwise. A dotted path keys the result by the path string: `{"policy.checkpoints":"milestones"}`. |
| `--omit <P1,P2>` | comma-separated paths | Drop these paths from every row and the header, or from the single object — the inverse of `--select`, for shedding one bulky field such as `body`. |
| `--limit <N>` | integer | Keep at most N rows. Row reports only; on a single object it is a `kind=validation` error. |
| `--where*` | `KEY=VAL`, repeatable | Filter the rows: the `--where` family of [query.md](references/query.md#filters-all-repeatable-all-and-combined) (`--where`, `-not`, `-in`, `-has`, `-missing`, `-gt`, `-gte`, `-lt`, `-lte`, `-contains`, `-prefix`, `-suffix`, `-regex`), on any row report. |
| `--rows <PATH>` | one path | Treat the array at PATH of a single-object report as the row set; the rest of the object becomes its header, and every row option then applies per element. |
| `--header` | — | Shape a row report's header — the report minus its rows — as a single object. |
| `--max-chars <N>` | integer | Cut every string value longer than N characters to its first N, followed by `…(+K)` where K is the number cut. |
| `--text-view` | — | Block view for reading prose: each object prints as `key: value` lines, a multi-line string as `key:` then its lines indented two spaces, scalar arrays comma-joined, nested objects as dotted keys. A row report prints its header block, then one block per row, separated by blank lines. |
| `--lines` | — | Compact NDJSON: a header line, then one row per line; one compact line for a single object. |
| `--get <PATH>` | one path | Bare values: one line per row on a row report; on a single object, the value itself, an array spread one element per line. Strings print unquoted. |
| `--template <T>` | template | One text line per row, or one for a single object. `{path}` is a placeholder, `{path:N}` the same cut to N characters as `--max-chars`, `{{` / `}}` literal braces, and `\n`, `\t` and `\\` in the literal text are a newline, a tab and a backslash; strings print bare, numbers and bools as literals, arrays and objects as compact JSON, null or missing as empty. |
| `-q` / `--quiet` | — | Print nothing on success; the exit code carries the result. Errors still go to stderr. |

A path is dot-separated, with a numeric segment indexing an array (`policy.checkpoints`, `files.0`). A `*` segment matches every element of an array or every value of an object: `--select 'deps.*.ref'` keys an array of every match by the path string, `--get` prints each match on its own line, and a template placeholder renders them comma-joined. Branches that do not resolve drop out, and an empty match set is not an error. Quote a wildcard path, as you quote every template.

`--get` and `--template` print a string value verbatim, so a value containing newlines spans several lines and a row is no longer one line; use `--lines` or `--select` when line-safety matters, and `--max-chars` when only the start of a long field is wanted. A value cut by `--max-chars` says how much is missing; re-run without it to read the full text.

```bash
tomlctl items get ledger.toml R22 --get symbol                 # old::fn
tomlctl items list ledger.toml --where status=open --get id    # R1\nR3
tomlctl tasks show 3 --slug auth-overhaul --select ref,status --lines  # {"ref":"…","status":"done"}
tomlctl tasks show 3 --slug auth-overhaul --with deps --select 'deps.*.ref'  # {"deps.*.ref":["…"]}
tomlctl tasks show 3 --slug auth-overhaul --with deps --rows deps --where status=done --get id
tomlctl tasks show 3 --slug auth-overhaul --with body --omit detail --max-chars 80 --lines
tomlctl tasks show 3 --slug auth-overhaul --with body --text-view
tomlctl tasks list --slug auth-overhaul --where-contains files=output.rs --template '{id} {title:30}'
tomlctl backlog check --summary '<summary>' --kind bug --area <area> --header --get verdict  # novel
tomlctl items orphans ledger.toml --template '{id}: {class}'   # R7: symbol-missing
tomlctl set .claude/flows/auth-overhaul/context.toml status review -q  # nothing; exit 0
```

**Rows versus header.** A report that holds a collection is a row report: either a bare array, or an object whose collection field carries the rows and whose other fields form its header. `--select`, `--omit`, `--get`, `--template`, `--where*` and `--limit` act on the rows; `--omit` and `--max-chars` reach the header too. A header field — `backlog check`'s `verdict`, `tasks check`'s `ok` — is read without `--header` when no row carries any of the requested paths, the header carries all of them, and no `--where*` or `--limit` is given: `tasks check --get ok` prints the header's `ok`. A path any row carries is always read from the rows, and under `--where*` or `--limit` a header path is refused with a hint naming `--header`, which shapes the header as a single object: `--header --get verdict`. Every other report is a single object, and the flags act on the object itself; `--rows <PATH>` turns one of its arrays into a row set (`tasks show <id> --with deps --rows deps`). `--rows <PATH>` on a row report whose row field is exactly PATH is a no-op; any other path is a `kind=validation` error naming that report's row field. `--header` on a single object returns the object. `--rows` excludes `--header`.

**Filters on any row report.** The `--where*` family is global. On `items list`, `backlog list` and `tasks list` the query engine applies it as before; every other row report, including one re-rooted by `--rows`, filters its rows before `--limit`. On a single object without `--rows` it is a `kind=validation` error that names `--rows`. A field holding an array matches element by element — `--where files=<path>` keeps a row whose `files` holds that path, `--where-not` keeps a row where no element equals it, and the comparison and string predicates match when any element does; `--where-has` / `--where-missing` still test for a non-empty value. A key absent from the row but containing `.` is read as a dotted path (`--where meta.owner=ann`). Give every `--where*` on one side of the subcommand: when values sit on both sides, clap keeps only those after it, so tomlctl refuses the split with `kind=validation` rather than filtering on half the predicates.

**Combinations.** `--get` excludes `--select`, `--omit` and `--template`; `--template` excludes `--omit`, and excludes `--select` unless every template path is covered by a `*`-free select path (the select applies first); `--omit` excludes `--select`; `--rows` excludes `--header`; `--text-view` excludes `--get`, `--template`, `--lines` and `-q`, and composes with `--select`, `--omit`, `--max-chars`, `--where*`, `--limit`, `--rows` and `--header`; `-q` excludes every other output flag. Each refusal, and each path failure, is a `kind=validation` error under `--error-format json`. Options apply in this order: `-q` → `--rows` / `--header` → path validation → `--where*` → `--limit` → `--omit` / `--select` → `--max-chars` → `--get` / `--template` → `--lines` or the default style.

**Unknown paths.** When none of the `--select`, `--omit`, `--get` or template paths is present on any row of a non-empty row set, or on a single object, the call errors with the list of fields that do exist, plus `did you mean <path>?` for up to three matching paths one object level deeper — `backlog show <id> --get summary` suggests `item.summary`. A path no row carries passes beside one that matches and projects to absent (renders empty), so an optional field such as `promoted_to` can ride along in a `--select`; the cost is that a typo beside a valid path goes unflagged. A `--template` path is the exception: one that resolves on no row prints `tomlctl: --template path <path> matched nothing` on stderr, exit status unchanged, unless its first segment is an optional field a documented template names (`advisories`, `area`, `context`, `promoted_to`, `resolution`); `--error-format json` suppresses the line. A wildcard path is valid when the segments before its first `*` resolve on some row. The exception to both rules is a path that names a field of an array: it resolves nowhere, so when it matches on no row it is refused even beside a valid path — `flow doctor --select ok,checks.name` exits 1 with `did you mean checks.*.name?`. The suggestion is offered only when it resolves (or the array is empty); otherwise the error lists the fields the elements carry. Validation runs against the full row set before `--where*` and `--limit` cut it; a key missing from only some rows is omitted (or rendered empty) on those rows. An empty row set validates nothing and prints its empty result, so `tasks check --get class` on a clean store exits 0.

**Truncation.** When `--limit` actually removes rows, the report records `"limited": {"shown": n, "total": N}` — in the header of an object report; as a header line `{"limited":{…}}` before the rows of a bare-array report under `--lines`; and by wrapping a bare-array report as `{"rows":[…],"limited":{…}}` in pretty mode. Under `--get` / `--template`, which have no header, `tomlctl: showing n of N rows` goes to stderr instead (suppressed under `--error-format json`). `items list`, `backlog list` and `tasks list` report it the same way — pretty `{"rows":[…],"limited":{…}}`, a leading `{"limited":{…}}` line under `--lines` — except that their `--ndjson`, `--pluck` and `--raw` streams stay header-free and take the stderr line, so `--ndjson` output still feeds `items add-many` unchanged ([output shapes](references/query.md#output-shapes---raw----lines----ndjson)). No `limited` appears when nothing was cut. The list verbs refuse `--rows` and `--header`: their rows are the listed items.

**Write envelopes.** On a write's `{"ok":true,…}` envelope a shaping failure — an unknown path, `--limit` — prints the unshaped envelope, warns on stderr and exits 0: the write has landed, and an exit of 1 would invite a retry that applies it twice. `items add --id-prefix R … --get id` prints the minted id, and `flow record … --get id` the minted `E<n>`.

**Text output.** `get --raw`, `json get --raw`, `items next-id`, `tasks render --stdout`, `flow render-progress-log --stdout`, `tasks edges --dot`, `plan view --for human|worker` and `plan probes --emit` print text, not JSON: they honour `-q` and refuse every other output flag with one shared message (`` `--lines` does not apply to this command's text output ``). `items sweep --update` prints a write envelope, so `--lines` there gives one compact line.

**`-q` and payload verdicts.** Most commands signal failure through a non-zero exit, so `-q` loses nothing. These carry their verdict in the payload and exit 0 regardless, so under `-q` they report only that they ran — read the payload instead: `flow stale`, `flow doctor`, `backlog check`, `items find-duplicates`, `plan drift`, `plan stage`, and `backlog evidence audit` without `--strict`.

### Rows and header per command

Under `--lines`, a report wrapped in an object emits its other fields as one header line first, then one row per line; the header is left out when the object has no other field. A bare-array report emits one element per line, so an empty one prints nothing. The header comes first so that a truncated read still sees the totals and the hazards. The same split decides what `--header` returns and what the row options act on.

| Verb | One row per | Header fields |
|---|---|---|
| `items clusters` | cluster | `batches`, `dropped_deps` |
| `items orphans` | orphan record | — |
| `items find-duplicates` | duplicate group | — |
| `items sweep` (read-only) | swept item | `skipped_items`, `files_scanned`, `coverage_complete`, `truncated` |
| `sweep` | `file:line` hit | `files_scanned`, `skipped`, `truncated`, `coverage_complete` |
| `inputs list` | input record | `path`, `revision` |
| `tasks edges` | edge | — |
| `tasks batches` | Kahn layer | — |
| `tasks check` | finding | `ok` |
| `plan check` | finding | `ok` |
| `tasks snapshot` | task row | every other snapshot field |
| `backlog check` | candidate | `verdict`, `dedup_id`, `thresholds` |
| `backlog check --ndjson` | probe (`line`, `summary`, `verdict`, `dedup_id`, `candidates`) | `thresholds` |
| `tasks train` | commit group (`ids`, `refs`, `files`, `checkpoints`, `shared_with_pending`) | `granularity` |
| `tasks update <id>,<id>` | updated row (`id`, `ref`, `changed`) | `ok` |
| `flow record --ndjson` | recorded entry | `ok`, `ids`, `path` |
| `backlog add-many` | input line's outcome (`line`, `action`, `id`) | `ok`, `path`, `created`, `added`, `bumped`, `skipped`, `advisories` |
| `backlog evidence audit` | finding | `root`, `counts` |
| `flow list` | flow | `ok`, `skipped` |
| `flow find-plans` | plan | — |
| `agents list` | agent record | — |
| `agents audit` | matching command (`agent`, `command`) | — || `blocks verify` | block | `ok` |
| `review list` | finding, projected `--for` a role | `for`, `count`, `references` |
| `review show` | finding or cell, projected `--for` a role | `for`, `references` |
| `review run list` | run | `ok` |
| `review run show` | signal | every other run field |

`items list`, `backlog list` and `tasks list` run on the query engine, whose `--lines` / `--ndjson` is documented under [output shapes](references/query.md#output-shapes---raw----lines----ndjson). `tomlctl capabilities` lists every output flag under its root `global_flags` key, and advertises them as features: `output_options` for the original six, then `path_wildcard`, `rows_header`, `global_where`, `array_predicates`, `max_chars`, `omit`, `template_width`, `list_limited`, `template_escapes`, `text_view` and `relaxed_refusals`.

`review digest`, `review stats`, `review catalogue` and `review export-v1` each print a single object, so `--rows` names the array to act on: `review digest --rows unverified` (or `contested`, `advisory`), `review stats --rows rows`, `review catalogue --rows entries`, `review export-v1 --rows exported`.

## Guidance canon

One rule set for every skill, command and agent that drives tomlctl. Other documents cite this section rather than restating it; [write.md](references/write.md) carries the write-side detail.

- **Shaping output**: the [output options](#output-options) only. Never pipe tomlctl's stdout into `python`, `node`, `jq`, `head`, `tail`, `tr`, `cut`, `sed`, `awk` or `grep`.
- **One entry**: field flags — `--set K=V` (a string; a date key still lands as a TOML date), `--set-json K=JSON` (`--set-json KEY=@<path>` reads the JSON from a file staged with the Write tool, instead of inlining `$(cat …)`), `--set-file K=PATH` — on `items add` / `update`, `array-append` and `flow record`. On `set`, `--set PATH=VALUE` infers its type like the positional pair, and `--set-json` / `--set-file` are not accepted. Write prose to a file with the Write tool and pass it with `--set-file`. Git Bash rewrites a `--set` value that starts with `/` into a Windows path, so pass such a value through `--set-file`, or prefix the call with `MSYS_NO_PATHCONV=1`.
- **Verbs without field flags** (`backlog add` / `check`, `json set`, `inputs`, `tasks add-many`, `plan decide`, `plan contract`): inline single-line JSON for a short machine-built value; otherwise stage the payload with the Write tool and pass `--json '@<path>'` or `--ndjson <path>`. Several backlog probes go through one `backlog check --ndjson <path>`.
- **Several prose records**: stage one TOML record file with the Write tool (`[[record]]` rows, prose in `'''` literals) and pass it to any `--ndjson <path>`, `--json '@<path>'` or `--ops '@<path>'` flag whose path ends `.toml`; one file replaces a scratch file per prose field. `--set-file` stays for a single field. TOML has no `null`, so an `items apply` `expect` absent-field precondition needs the JSON form. The authoring form is in [write.md](references/write.md).
- **Verb-owned stores**: `set`, `set-json`, `array-append` and the `items` writers refuse `backlog.toml`, `inputs.toml`, `tasks.toml`, `plan.toml`, `execution-record.toml` and the review-v2 stores, naming the owning verb. Use that verb; `--raw-store` is for a repair the verbs cannot make, never for routine writes.
- **Many entries or whole payloads**: stage them with the Write tool and pass `--ndjson <path>`, or `--json '@<path>'` — quoted, because PowerShell drops an unquoted `@path`. The single-line `printf '%s\n' '<row>' … | tomlctl … -` pipe stays legal for a few short machine-built rows.
- **No multi-line heredocs** into tomlctl.
- **Templates and wildcard paths**: quote them (`'{id}: {summary:60}'`, `'deps.*.ref'`).
- **Execution records**: written only through `tomlctl flow record`, which mints the id, defaults the date, derives `task_ref` from `--task`, validates and caps.
- **Ids**: never numbered by hand. `--id-prefix` on `items add`, `items add-many` and `items apply` mints them inside the write lock, and a removed top id is never minted again.
- **Context**: updated in one `tomlctl set <context> --set <k>=<v> --set <k>=<v>`; the write refreshes the root `updated` itself.
- **Commits**: grouped by `tomlctl tasks train`.
- **Errors**: read them through `--error-format json`, which puts a `{"error":{"kind",…}}` envelope on stderr. Never `2>&1` tomlctl into anything and never `2>/dev/null` it — its stderr is the diagnosis. A best-effort call that may legitimately fail runs plainly, and a non-zero exit reads as "absent".

## Install

One-time, per machine:

```bash
# from the dev-tools repo root
cargo install --path tomlctl
```

That drops `tomlctl` into `~/.cargo/bin/` (already on PATH if Rust is installed). Verify:

```bash
tomlctl --version
```

## Feature-gate with `tomlctl capabilities`

`tomlctl capabilities` emits a stable JSON document with `version`, `features`, `subcommands`, and `commands` keys so downstream templates can feature-gate at boot without parsing `--help` prose. Features are stable within a minor release; new flags add new feature entries rather than being version-qualified. Example invocation (truncated):

```bash
tomlctl capabilities
# {"version":"…","features":["raw","lines","dedupe_by","dry_run","agent_context","output_options",...],"global_flags":{...},"commands":{...}}
```

Check every name a carrier needs in one call with `--require`, a comma-delimited list matched against `features` and `subcommands`. All present prints `{"ok":true}` and exits 0; any missing exits 1 with one error naming every missing entry and `cargo install --path tomlctl`. A binary older than `capabilities_require` rejects the flag itself with clap's exit 2, which a carrier reads as stale too:

```bash
tomlctl capabilities --require plan_emit,plan_records_new,review  # {"ok":true}
```

Representative entries:

| Feature | What it enables |
|---|---|
| `count_distinct` | `--count-distinct <FIELD>` on `items list` |
| `raw` / `lines` | `--raw` / `--lines` output shapes |
| `dedupe_by` / `dedup_id_auto` | `--dedupe-by <FIELDS>` + auto-populate on every write |
| `find_duplicates_across` | `items find-duplicates --across <other>` (tier A/B) |
| `error_format_json` | `--error-format json` + `ErrorKind` taxonomy |
| `strict_read` / `dry_run` | `--strict-read` on reads / `--dry-run` on every write subcommand (`set`, `set-json`, `array-append`, `items add`, `items add-many`, `items update`, `items remove`, `items apply`, `items backfill-dedup-id`, `items sweep --update`) |
| `backfill_dedup_id` / `integrity_refresh` | legacy upgrade + sidecar regen |
| `sweep` | `tomlctl sweep -e <regex>` — sorted `file:line` hits over `git ls-files` with `skipped` counts and `coverage_complete` |
| `items_sweep` | `items sweep` — per-item `new` / `gone` / `kept` / `unverified` diff of stored `sweep` strings against `instances`, plus `--update` |
| `items_clusters` | `items clusters` — file-disjoint clusters, `depends_on` batches, per-cluster `lite_file_scope` |
| `output_options` | the global `--select` / `--limit` / `--lines` / `--get` / `--template` / `-q` on every command ([Output options](#output-options)) |
| `orphans_instances` | `items orphans` reports the `instance-missing` class (one row per unresolvable `instances` anchor, with `reason`) |
| `next_id_bare` | `items next-id` prints the bare id |
| `id_prefix` | `items add` / `items add-many --id-prefix <P>` mint the id inside the write lock |
| `auto_last_updated` | CLI writes stamp an existing `last_updated` field |
| `multi_id` | `tasks update`, `tasks show` and `backlog show` take lists of ids |
| `text_view` / `template_escapes` / `relaxed_refusals` | `--text-view`; `\n` `\t` `\\` in templates; the redundant `--rows` / `--header` / `--template --select` refusals lifted |
| `toml_records` / `items_get_multi` / `list_grep` / `backlog_get` | TOML record files on payload flags; `items get <ids>`; `--grep` on the list verbs; `backlog get` |
| `tasks_update_batch` / `backlog_triage_batch` / `backlog_edit` / `owned_store_guard` | `tasks update --ndjson`; `backlog triage --ndjson`; `backlog edit`; `--raw-store` guard |
| `path_wildcard` / `rows_header` / `global_where` / `array_predicates` | `*` path segments; `--rows` / `--header`; `--where*` on every row report; any-element matching on array fields |
| `max_chars` / `omit` / `template_width` / `list_limited` | `--max-chars`; `--omit`; `{path:N}` placeholders; the `limited` header on the list verbs |
| `field_flags` / `multi_set` / `context_updated_stamp` | `--set` / `--set-json` / `--set-file`; several pairs in one `set`; `updated` refreshed on `context.toml` writes |
| `flow_record` / `tasks_train` | `flow record` execution-record writes; `tasks train` commit groups |
| `apply_id_prefix` / `id_high_water` | `items apply --id-prefix <P>`; a removed top id is never minted again |
| `show_absent` / `update_ref` / `backlog_check_batch` | `tasks show --with absent`; `ref` in `tasks update` envelopes; `backlog check --ndjson` |
| `review_store` / `review_add` / `review_survey` / `review_catalogue` | the `review` group over the v2 review store, one feature per verb family ([references/review.md](references/review.md)) |
| `tasks_finding_links` / `review_schedule` / `review_reconcile` / `review_anchor` / `review_reproduce` / `review_stats_apply` | review findings fixed through a v2 flow: `[[finding_links]]` on task rows; `review schedule`, `reconcile`, `anchor`, `reproduce` / `reproduce-status` and `stats --apply` ([references/review-apply.md](references/review-apply.md)) |
| `review_blocked_on` / `review_settle` / `review_triage_answer` | findings blocked on what they lack: `blocked_on` replaces the `edits` / `needs-plan` shape field, `review list --blocked-on`, `verdict --unblocks`, `schedule --settle-checkpoint`, `review settle`, `triage --answer-file` ([references/review.md](references/review.md#store-shape), [references/review-apply.md](references/review-apply.md#tomlctl-review-settle)) |
| `review_fix_files` / `review_schedule_tasks` / `review_addressed` / `review_digest_with` / `review_add_dry_run` / `review_reproduce_checker` | `fix_files` widening a scheduled fix task's files; `schedule --max-findings` and the `tasks` rows of its dry run; `triage --addressed` with `--targets` and `review recheck-targets`; `digest --with`; `add --dry-run` and the cut `cover` note; `by = "checker"` on a reproduction ([references/review.md](references/review.md), [references/review-apply.md](references/review-apply.md)) |
| `accept_run_by` / `reproduce_status_milestone` / `gate_probes` / `plan_emit` / `agents_audit` / `plan_emit_lane_check` | `run_by` and `covered_by` on accept entries with the `Run by:` view line; `reproduce-status --flow --milestone` and the gate-owned check `schedule` mints; `--gate-probe` with `plan probes --gates`; `plan emit launch-args\|gate-list\|reproduce-units` and `plan run start --tasks`; `agents audit`; `plan emit lane-check` with `launch-args --max-compile-parallel` ([references/tasks-store.md](references/tasks-store.md), [references/review-apply.md](references/review-apply.md), [references/plan-probes.md](references/plan-probes.md), [references/plan-engine.md](references/plan-engine.md), [references/agents.md](references/agents.md)) |
| `backlog_next` / `backlog_focus` / `backlog_tier` / `backlog_datetime_stamps` | `backlog next`; `backlog focus`; the `tier` field with `backlog edit --tier`; `Z` datetimes on new captures ([references/backlog-queue.md](references/backlog-queue.md)) |
| `suggestions` | `did you mean` hints for a mistyped subcommand, flag or path |
| `path_folder_entries` / `lane_check_preflight` / `gate_blocks_strict` | a folder entry in `files` owns every file beneath it across drift, lane-check, commit-paths, request holders and `plan check`; `plan emit lane-check --preflight` and out-of-lane flow docs; `plan run gate --blocks` refusing a line it cannot place or a missing command |
| `plan_records_new` / `handover_reopen` / `run_report_include` | `--new` on `plan contract` and `plan handover set`; `plan handover reopen`; `plan run report --include audit,handovers,ignored`, replacing a re-recorded run's report |
| `tasks_show_auto_with` / `header_fallback` / `tasks_show_ref` | `tasks show` adding the section a requested path lives in; header fields read without `--header`; `tasks show` taking a `ref` or `task:<ref>` |
| `tasks_update_echo` / `tasks_update_dry_run` | `tasks update` accepting a spec echoed from `tasks show --with spec`; `tasks update --dry-run` |
| `review_same_as_advisory` / `review_schedule_constraint` | an advisory linked by `same_as` settling with its target; `review schedule --constraint <GLOB>=<RULE>` |
| `capabilities_require` | `capabilities --require <name>[,<name>...]` |
| `gate_metadata` / `gate_narrow` / `gate_reap` / `gate_base` | a gate run's recorded scope, rerun template and owed commands; narrow fix-round runs; `gate run` and `gate reap` ending everything a gate command started; `gate base add\|remove` provisioning and removing the base tree ([references/gate.md](references/gate.md)) |
| `review_apply_digest_refresh` / `review_converted_from` / `review_apply_picks` | `review apply` refreshing the plan digest; `converted_from` on a finding converted from an advisory; `review apply` taking the last triage's picks |
| `plan_request_writes` / `report_tracked_stores` / `plan_emit_commit_notes` / `plan_next` | the writes a granted `plan request` allowed; whether flow stores are tracked in git, in the run report; the run-note lines a commit body may claim; `plan next` printing the next step |
| `agent_context` | `tomlctl capabilities` (the `.commands` field of the JSON output) emits a per-subcommand flag schema (type/required/default/values/repeatable + mutex_groups) for runtime introspection without parsing --help prose. |

### Agent-context schema (`tomlctl capabilities` — `.commands` field)

When `features` includes `agent_context`, the capabilities document also carries a `commands` key — a per-subcommand JSON tree that lets agents drive flag assembly programmatically instead of regex-matching `--help` text.

Shape: `commands.<subcommand>` (recursively for nested subcommands like `items.subcommands.list`) carries:

- `flags` — map of flag-name → entry. Each entry has `type` (`string` / `bool` / `enum`), `required` (bool), `repeatable` (bool), and optional `default` and `values` (allowed enum variants). Positional arguments appear with their angle-bracketed display name (e.g. `<file>`).
- `mutex_groups` — list of clap `ArgGroup` mutex sets; an agent can refuse a combination locally without round-tripping through the binary. Note: mutex groups are assembled from two sources — clap's generated `ArgGroup` declarations AND a supplementary `MUTEX_GROUPS` const in `capabilities.rs`. If you extend the CLI, update both; omitting the const supplement will produce incomplete mutex data in the capabilities output.
- `subcommands` — present only when the command has nested subcommands (e.g. `items`, `blocks`, `integrity`).

The global flags — `--error-format` and the [output options](#output-options) — appear once, under the document's root `global_flags` key, in the same entry shape, and in no command's `flags`. A command accepts its `.commands` flags plus every `global_flags` entry.

Feature-gate on its presence before driving flags from the schema:

```
# pseudocode
caps = tomlctl_capabilities()
if "agent_context" in caps.features:
    schema = caps.commands["items"]["subcommands"]["update"]["flags"]
    # build the invocation from schema
else:
    # fallback: parse `tomlctl items update --help`
```

## Constraints and gotchas

- **No comment preservation.** The schemas forbid inline comments, so this is fine for flow/ledger files. Do not point `tomlctl` at TOML files where comments matter.
- **Whole-file rewrite.** Any write operation reparses, mutates, and re-serialises the whole document. Never runs a line-level Edit.
- **Whitespace may change.** Long inline arrays may be reflowed to multi-line by the serializer. Semantically identical.
- **`created` is preserved verbatim.** The tool never touches it unless you explicitly `set created <date>` (don't).
- **`dedup_id` auto-populates on every write** unless `TOMLCTL_NO_DEDUP_ID=1`. First-time upgrade of a legacy item (add/add-many path) populates without marking it as a user-intended change — the sidecar refresh is an implicit one-time event.
- **Unknown-value rules stay with the caller.** `tomlctl` returns raw values; the command's "unknown status → treat as in-progress" / "unknown category → fail-soft" rules apply in the calling command's logic, not in the tool.
- **Errors exit non-zero and print to stderr.** Success paths emit either JSON data (or `--raw` / `--get` / `--template` bare text, or `--lines` NDJSON) or `{"ok":true,…}` to stdout, and nothing under `-q`. Always check exit code in scripted flows. For machine-readable error class, use `--error-format json`.
- **Lock timeout: 30 seconds.** Writes acquire an exclusive OS-level lock on a hashed lock file under `<repo-top-level>/.claude/.locks/<sha256-of-canonical-target-path>.lock`, rather than a sidecar `<file>.toml.lock` that could collide with a real file of that name. `tomlctl` polls `try_lock_exclusive` on this file and bails after 30 s total with an error naming the lock path. On Windows this is a mandatory lock — a crashed or stuck `tomlctl` leaves the `.lock` file present and the OS keeps the lock until the offending process dies. **Recovery when a lock is stranded:** confirm no live `tomlctl` process holds it (Task Manager / `Get-Process tomlctl` / `ps aux | grep tomlctl`), then delete the specific `.claude/.locks/<hash>.lock` file from the error message. The next invocation will recreate and re-acquire it cleanly.
- **Write-path safety (best-effort containment guard, not a sandbox).** Write operations (`set`, `set-json`, `items add|update|remove|apply|add-many|backfill-dedup-id`, `items sweep --update`, `array-append`) reject targets that canonicalise outside the current repo's `.claude/` directory. The guard resolves symlinks and `..` at canonicalisation time and rejects paths not under `<git-top-level>/.claude/`. Read operations are not guarded. Pass `--allow-outside` (a per-subcommand flag) to override when you genuinely need to edit a flow TOML elsewhere — e.g. `tomlctl set /tmp/scratch.toml status draft --allow-outside`. `--allow-outside` is pinned behind an interactive permission prompt at the project settings level — it should never appear in unattended automation. Treat this as a best-effort guard against agent/user typos that would otherwise land writes in unintended locations; it is not a security sandbox and a TOCTOU-race or symlink swap between canonicalisation and open can in principle escape it. Pair `--allow-outside` with `--no-create` whenever the target should already exist — see [auto-create on first write](references/write.md#auto-create-on-first-write).

## Permissions

`Bash(tomlctl *)` is pre-approved in the project's `.claude/settings.json`. Any invocation passing `--allow-outside` is explicitly denied by three deny rules in that same file and falls through to an interactive permission prompt:

```json
"deny": [
  "Bash(tomlctl --allow-outside *)",
  "Bash(tomlctl * --allow-outside)",
  "Bash(tomlctl * --allow-outside *)"
]
```

Agents should never emit `--allow-outside` unattended — the write-path containment guard is default-on for a reason.
