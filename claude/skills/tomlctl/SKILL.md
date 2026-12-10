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
| Open, record, prove and approve a v2 plan over `.claude/flows/<slug>/` (`plan.toml`, `tasks.toml`) and `docs/flows/<slug>/brief.md` | `tomlctl plan open\|decide\|contract\|handover {set\|done\|reopen}\|run {start\|finish\|abandon\|skip\|notes\|gate\|report\|visual}\|milestone {add\|update}\|check\|view\|probes\|stage\|next\|gate\|approve\|drift --slug <s>` |
| Run a v2 review over its store (`.claude/flows/<slug>/review-v2.toml`, or `.claude/review-v2/<scope>.toml` under `--scope`) | `tomlctl review sync-v1\|run {start\|update\|finish\|list\|show}\|survey\|plan\|cover\|add\|verdict\|resolve\|reproduce\|reproduce-status\|list\|show\|anchor\|digest\|report\|triage\|settle\|apply\|stats\|export-v1\|schedule\|reconcile --slug <s>`; `tomlctl review catalogue\|schema` take no store |
| Build a v2 milestone's Workflow args, gate command list or reproduce launches from the stores, check its latest run stayed in its lane, or list the paths its work or flow-store commit stages | `tomlctl plan emit launch-args\|gate-list\|reproduce-units\|lane-check --slug <s> --milestone <id>`; `tomlctl plan emit commit-paths --slug <s> --milestone <id> --for work\|flow`; list the run-note lines a commit body may claim: `tomlctl plan emit commit-notes --slug <s> --milestone <id>`; list each milestone's state and the next to run: `tomlctl plan emit schedule --slug <s>` |
| Post, rule, list or mark applied a running worker's request for files or spec corrections | `tomlctl plan request add --slug <s> --task <n> --json @<path>`; `plan request rule <request-id> --slug <s> --ndjson <path>`; `plan request list --slug <s>`; `plan request applied <request-id> --slug <s>` |
| List a flow's agent records (`.claude/flows/<slug>/agents.toml`; written by `glimpse hook` in-process, never by a carrier; `agents record` is the manual form) | `tomlctl agents list --slug <s>` |
| Launch, reap or provision the base tree for a gate command, read its log or fill its rerun (slug-free) | `tomlctl gate run --run-dir <d> --id <id> --timeout-s <n> -- <cmd>`; `tomlctl gate reap --run-dir <d> [--lock <p>]...`; `tomlctl gate base add\|remove --at <d>`; `tomlctl gate extract --log <path> [--runner <id>]`; `tomlctl gate rerun --form <t> --ids-file <path>` |
| Report the build and test-suite commands a Workflow launch's agents ran | `tomlctl agents audit --transcripts <dir> [--pattern <regex>]... [--gate <command>]...` |
| Refresh integrity sidecar | `tomlctl integrity refresh <file>` |

<a id="flow-bootstrap-agent-entrypoint"></a>**`flow-bootstrap` agent entrypoint**: per-command pre-flight is delegated to the `flow-bootstrap` sub-agent (`claude/agents/flow-bootstrap.md`), which composes `tomlctl flow resolve --with-staleness`, `tomlctl flow doctor`, and (for `plan-new` / `plan-update` / `review-plan`) `tomlctl json get "<worktree>/.claude/settings.json" plansDirectory` into a single JSON envelope. Each carrier's `## Step 0: Pre-flight (flow resolution + doctor)` section dispatches via `Task` with `subagent_type: "flow-bootstrap"` and a JSON-encoded input envelope; downstream phases consume `envelope.resolved.{slug,context_path,artifacts.*,status,plan_path,scope,stale}` plus `envelope.doctor.ok` instead of running the resolve / doctor primitives inline. The agent is read-only — never passes `--fix` to doctor — so auto-repair stays an orchestrator decision.

## References

The per-verb flag tables, recipes, and contract prose live in the sibling files below. Each is self-contained and opens with its own `## Contents` list.

- [references/output-options.md](references/output-options.md) — the global output flags (`--select` through `-q`): the flag table, path and wildcard syntax, rows versus header, combinations, unknown paths, truncation, text output, and the rows and header of each command's report.
- [references/capabilities.md](references/capabilities.md) — `tomlctl capabilities`: `--require`, the feature table a carrier gates on, and the per-subcommand flag schema under `.commands`.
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
- [references/plan.md](references/plan.md) — the `plan` group over a v2 flow's `.claude/flows/<slug>/plan.toml`, `docs/flows/<slug>/brief.md` and task store: every verb's flag table and output but `plan probes`, `plan stage`, `plan next`, `plan drift`, `plan emit`, `plan request`, `plan task-check`, the run-record leaves and `plan milestone add` and `update`, whose flag tables live in [references/plan-milestone.md](references/plan-milestone.md), and the check classes. The side tables a plan adds to `tasks.toml` are [references/tasks-store.md](references/tasks-store.md).
- [references/plan-milestone.md](references/plan-milestone.md) — `plan milestone add` and `plan milestone update`, which write a milestone's `[[checkpoints]]` and `[[milestones]]` rows with its gates, gate metadata, base-tree declarations, ordering, UI states and deferral: flag tables and output.
- [references/plan-task-check.md](references/plan-task-check.md) — `plan task-check`, a worker's one call that runs its task's own checks (files forms, worker checks, narrowed accept checks) through the list runner, classes noise and records `task-result.json` under the flow's run directory: flags, the list, outcomes and the digest.
- [references/plan-probes.md](references/plan-probes.md) — `plan probes`: its flags, the accept and premise scripts it emits, what `--record` accepts, and the probe verdicts it stores on `accept` rows (`healthy` through `broken`) and on premises (`holds`, `fails`, `broken`).
- [references/plan-engine.md](references/plan-engine.md) — `plan stage` (the stages, `next` hints and blockers), `plan next` (what to settle and the step to run) and the `plan emit` leaves (`schedule`, `launch-args`, `gate-list`, `reproduce-units`, `lane-check`, `commit-paths`, `commit-notes`) with their flag tables and output keys.
- [references/plan-progress.md](references/plan-progress.md) — `plan progress` and `plan drain`: the milestone progress feed at `.implement-v2-runs/<slug>/progress.json`, what rewrites it, its keys and states, and the drain request a running milestone's workers read: flag tables and output.
- [references/plan-run.md](references/plan-run.md) — the run-record leaves `plan run notes`, `plan run gate`, `plan run report` and `plan run visual`, which record a milestone's attempts, gate runs and needs-human report in `plan.toml`: flag tables, row keys and output.
- [references/plan-request.md](references/plan-request.md) — the `plan request` leaves `add`, `rule`, `list` and `applied`, a running worker's one request for files and spec corrections: flag tables, the payload and rule row shapes, the mechanical rulings `add` makes, item ids `p<n>` and `c<n>`, and output.
- [references/plan-store.md](references/plan-store.md) — the `plan.toml` store shape: the sample, the key order, and each `[[decision]]`, `[[contract]]`, `[[approval]]`, `[[run]]`, `[[handover]]` and `[[request]]` key. The verbs that write it are [references/plan.md](references/plan.md).
- [references/gate.md](references/gate.md) — the slug-free `gate` group a gate run stands on: `gate run` (the launcher, its pid and exit files), `gate reap` (ending what it started and clearing dead locks), `gate extract` (a log's summary, failed and passed ids, and tail) and `gate rerun` (a filled rerun template), and `gate base add` / `gate base remove`, the base tree a base rerun checks out, with flag tables and output.
- [references/generated.md](references/generated.md) — the optional `.claude/generated.toml` generator map: its keys, what the loader refuses, and the readers (`plan check`, `plan emit gate-list`, the worker view and `plan request add`).
- [references/gates-config.md](references/gates-config.md) — the optional `.claude/gates.toml` gates config: a wrapped command's runner and tier, the `files` and `fix` forms of a format or lint gate with their `paths`, `transient` patterns and time budgets, what the loader refuses, and when a reader takes the file as committed at `HEAD`.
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

Global flags shape the output of every command, so no tomlctl output needs `python`, `node`, `jq`, `head`, `tr` or a shell loop. Each is accepted before or after the subcommand: `--select`, `--omit`, `--limit`, the `--where*` family, `--rows`, `--header`, `--max-chars`, `--text-view`, `--lines`, `--get`, `--template` and `-q`.

The flag table, path syntax, combinations, unknown-path and truncation rules, and which commands print text: [references/output-options.md](references/output-options.md#output-options).

### Rows and header per command

A report holding a collection is a row report, whose other fields form its header; the row options act on the rows. Which field is the row set and which are header fields, verb by verb: [references/output-options.md](references/output-options.md#rows-and-header-per-command).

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
cargo xtask install tomlctl
```

That drops `tomlctl` into `~/.cargo/bin/` (already on PATH if Rust is installed). A running `tomlctl`, such as a long `gate run-list`, is moved aside rather than blocking the install: it finishes on its old build and the next call starts the new one. Verify:

```bash
tomlctl --version
```

## Feature-gate with `tomlctl capabilities`

`tomlctl capabilities` emits a stable JSON document with `version`, `features`, `subcommands`, and `commands` keys, so a carrier feature-gates at boot without parsing `--help` prose. Check every name a carrier needs in one call; any missing exits 1 naming each one and `cargo xtask install tomlctl`:

```bash
tomlctl capabilities --require plan_emit,plan_records_new,review  # {"ok":true}
```

The feature table and the per-subcommand flag schema under `.commands`: [references/capabilities.md](references/capabilities.md#feature-gate-with-tomlctl-capabilities).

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
