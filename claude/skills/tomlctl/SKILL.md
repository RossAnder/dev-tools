---
name: tomlctl
description: "Read, write, query and validate the TOML files Claude Code flows use (context, ledgers, tasks, plan, backlog, inputs, owners, review stores) and their `[[items]]` arrays; also `sweep`, the `file:line` enumerator over tracked files. Use for any flow TOML mutation — never line-edit ledger arrays-of-tables."
---

# tomlctl

> This document is the navigational entry point. Each verb's flag table lives in the sibling file listed under [References](#references); the top-level `tomlctl/README.md` is a short human tour that defers to those.

A small Rust CLI that reads and writes the TOML files used by the flow commands, plus the repo-scoped capture log behind `/backlog`. It also walks the git-tracked tree: `sweep` enumerates regex sites as `file:line` without reading any TOML.

## When to use this skill

Every flow-TOML mutation routes through `tomlctl` — no Python, no line-level `Edit`, no `jq` for TOML parsing. Reach for it whenever a flow command needs to read, filter, or mutate `context.toml`, `plan.toml`, `tasks.toml`, a review store, the backlog, the inputs store or the owner record. Shell-level post-processing of tomlctl's JSON output is not needed either — use the in-tool primitives (`--get` / `--select` / `--omit` / `--template` / `--lines` / `--limit` / `--where*` / `--rows` / `--header` / `--max-chars`, see [Output options](#output-options), and `--raw` / `--count-distinct` / `--count`) instead of a pipe through `python`, `node`, `jq`, `head` or `sort -u | wc -l`. The [Guidance canon](#guidance-canon) is the full rule set.

## Quick Reference

The highest-frequency patterns. Deeper treatment lives in the reference files listed under [References](#references).

| Task | Command |
|---|---|
| Update several tasks with per-task values (rows from a record file or NDJSON) | `tomlctl tasks update --slug <s> --ndjson <path>` |
| Read one or several ledger items | `tomlctl items get <file> R22,R25` |
| Filter items | `tomlctl items list <file> --where status=open` |
| Find rows by text (case-insensitive, any default text field) | `tomlctl items list <file> --grep <regex>` (also `backlog list`, `tasks list`) |
| Count / bucket items | `tomlctl items list <file> --count` / `--count-by status` / `--group-by file` |
| Regex sites over the tracked files (`file:line`, for an `Instances` line) | `tomlctl sweep -e <regex> [-e <regex>]... [--exclude <glob>]... [--max-hits <n>]` |
| Bump scalar field | `tomlctl set <file> <key.path> <value>` |
| Set several scalars in one write | `tomlctl set <file> --set <key.path>=<value> --set <key.path>=<value>` |
| Set array / sub-table | `tomlctl set-json <file> <key.path> --json '<json>'` |
| Read value via json subcommand | `tomlctl json get <file> <path>` |
| Write value via json subcommand | `tomlctl json set <file> <path> --json <value>` |
| Delete a key at path | `tomlctl json unset <file> <path>` |
| Capture / triage the repo backlog (`.claude/backlog.toml`) | `tomlctl backlog add\|add-many\|check\|list\|show\|relate\|triage\|seen\|reconcile\|cluster\|compact\|evidence {dir\|audit}` |
| Read stored backlog rows, no `item` wrapper | `tomlctl backlog get <id>[,<id>...]` |
| Correct a backlog row's summary, kind, need, problem, proposal, tags, evidence or tier | `tomlctl backlog edit <id> --set-file problem=<path> --add-tag <t>` or `tomlctl backlog edit --ndjson <path>` |
| Record a known backlog item met again | `tomlctl backlog seen <id> --summary-file <path> --evidence <ref>` |
| Take or park a backlog item for the user | `tomlctl backlog triage <id> --take` or `tomlctl backlog triage <id> --park --reason-file <path>` |
| List backlog items by ground or need | `tomlctl backlog list --live --touching <path> [--need <n> \| --unsorted]` |
| Read the rows an agent should pick up next | `tomlctl backlog next [--tier lite\|deep\|human] [--fill]` |
| Add, remove or move backlog rows in the focus queue | `tomlctl backlog focus <id>[,<id>...] [--at <k> \| --remove \| --up \| --down]` |
| Resolve / dismiss / promote / reopen / take / park many backlog rows | `tomlctl backlog triage --ndjson <path>` |
| Manage active-flow registry | `tomlctl flow active list\|add\|remove\|touch [--slug <s>] [--branch <b>] [--worktree <w>] [--scope <glob>]...` |
| Run flow invariant checks (optionally auto-fix) | `tomlctl flow doctor [--slug <s>] [--fix]` |
| Enumerate flows under .claude/flows/ | `tomlctl flow list [--status <s>] [--branch <b>] [--active-only]` |
| Resolve the flow a command binds (explicit slug, scope glob, registry, branch; emits slug, status, branch and scope) | `tomlctl flow resolve [--flow <s>] [--path <p>]... [--branch <b>]` |
| Query, mutate or gate that DAG (`.claude/flows/<slug>/tasks.toml`) | `tomlctl tasks add\|add-many\|update\|remove\|show\|list\|edges\|ready\|closure\|check\|snapshot --slug <s>` |
| Open, record, prove and approve a plan over `.claude/flows/<slug>/` (`plan.toml`, `tasks.toml`) and `docs/flows/<slug>/brief.md` | `tomlctl plan open\|decide\|contract\|handover {set\|done\|reopen}\|run {start\|finish\|abandon\|skip\|notes\|gate\|report\|visual\|look\|duplicates}\|milestone {add\|update\|drop}\|check\|view\|task-check\|probes\|stage\|next\|checkpoint\|progress\|drain\|gate\|approve\|close\|drift\|duplicates --slug <s>` |
| Write, list or take out the surfaces a milestone builds or reshapes | `tomlctl plan surface set --slug <s> --ndjson <path>`; `plan surface list --slug <s> [--milestone <id>]`; `plan surface remove <id>[,<id>...] --slug <s> --milestone <id>` |
| Have a surface's build judged beside what it replaces, by a critic who is not told which is new, or count a critic against the test pairs | `tomlctl plan critique open\|read --slug <s> --milestone <id> --surface <id> --round <round>`; `tomlctl plan critique score --pairs <dir> --notes <dir>` |
| Write the page the user looks at: a milestone's drawn directions beside today's screens, or its finished surfaces beside what they replace | `tomlctl plan page --slug <s> --milestone <id> --kind directions\|finished` |
| Run a review over its store (`.claude/flows/<slug>/review.toml`, or `.claude/review/<scope>.toml` under `--scope`) | `tomlctl review run {start\|update\|finish\|list\|show}\|survey\|plan\|cover\|add\|verdict\|resolve\|reproduce\|reproduce-status\|list\|show\|anchor\|digest\|report\|triage\|settle\|apply\|stats\|schedule\|reconcile --slug <s>`; `tomlctl review catalogue\|schema` take no store |
| Build a milestone's Workflow args, gate command list or reproduce launches from the stores, check its latest run stayed in its lane, or list the paths its work or flow-store commit stages | `tomlctl plan emit launch-args\|gate-list\|reproduce-units\|lane-check --slug <s> --milestone <id>`; `tomlctl plan emit commit-paths --slug <s> --milestone <id> --for work\|flow`; list the run-note lines a commit body may claim: `tomlctl plan emit commit-notes --slug <s> --milestone <id>`; list each milestone's state and the next to run: `tomlctl plan emit schedule --slug <s>`; print what a critic is given for one reading of a surface: `tomlctl plan emit surface-args --slug <s> --milestone <id> --surface <id> --round <round> --reading <k>` |
| Post, rule, list or mark applied a running worker's request for files or spec corrections | `tomlctl plan request add --slug <s> --task <n> --json @<path>`; `plan request rule <request-id> --slug <s> --ndjson <path>`; `plan request list --slug <s>`; `plan request applied <request-id> --slug <s>` |
| List a flow's agent records (`.claude/flows/<slug>/agents.toml`; written by `glimpse hook` in-process, never by a carrier; `agents record` is the manual form) | `tomlctl agents list --slug <s>` |
| Find, record or drop the module that owns a concern (`.claude/owners.toml`) | `tomlctl owners list [--touching <path>]...`; `tomlctl owners add --json '@<path>'`; `tomlctl owners remove <id>[,<id>...]` |
| Launch, reap or provision the base tree for a gate command, read its log or fill its rerun (slug-free) | `tomlctl gate run --run-dir <d> --id <id> --timeout-s <n> -- <cmd>`; `tomlctl gate reap --run-dir <d> [--lock <p>]...`; `tomlctl gate base add\|remove --at <d>`; `tomlctl gate extract --log <path> [--runner <id>]`; `tomlctl gate rerun --form <t> --ids-file <path>` |
| Judge what a UI capture command wrote (slug-free) | `tomlctl capture check --dir <dir> [--state <name>]... [--must-fit <name>]... [--against <dir>]` |
| Ask where a project's design is written down and how settled it is, read passages of it, or list the looks written outside its tokens (`.claude/design.toml`) | `tomlctl design show [--path <path>]...`; `tomlctl design passages [--core] [--outline] [--opens <text>]...`; `tomlctl design looks [--path <path>]...`; `tomlctl design check` |
| Report the build and test-suite commands a Workflow launch's agents ran | `tomlctl agents audit --transcripts <dir> [--pattern <regex>]... [--gate <command>]...` |
| Deny a tree copy or a barred read before it runs, from a sub-agent's PreToolUse hook (fails open) | `tomlctl agents guard [--read-path <regex>]... [--read-prefix <path>]...` |

## References

The per-verb flag tables, recipes, and contract prose live in the sibling files below. Each is self-contained and opens with its own `## Contents` list.

- [references/output-options.md](references/output-options.md) — the global output flags (`--select` through `-q`): the flag table, path and wildcard syntax, rows versus header, combinations, unknown paths, truncation, text output, and the rows and header of each command's report.
- [references/capabilities.md](references/capabilities.md) — `tomlctl capabilities`: `--require`, the feature table a carrier gates on, and the per-subcommand flag schema under `.commands`.
- [references/query.md](references/query.md) — the read-only verbs: `get` / `parse` / `validate`, the full `items list` query surface (filters, projection, shaping, aggregation, output shapes), `items get`, and the tree-walking `sweep`.
- [references/write.md](references/write.md) — the mutating verbs: `set` and `set-json`, plus auto-create, `--dry-run` and stdin payload handling.
- [references/flow.md](references/flow.md) — the cross-cutting surface: the `--verify-integrity` support matrix, what the `.sha256` sidecar does and does not promise, the `--error-format json` envelope, and the infrastructure-only `blocks` verbs.
- [references/backlog.md](references/backlog.md) — the `backlog` group's flag tables, the `.claude/backlog.toml` store shape, id derivation, the `check` verdict ladder, and the evidence drop-box. When to mint a row is the `backlog-capture` skill's call, not this one's.
- [references/backlog-edit.md](references/backlog-edit.md) — `backlog get`, `backlog edit`, `backlog seen` and `backlog triage --ndjson`: flag tables, the editable fields, the batch row shapes.
- [references/backlog-queue.md](references/backlog-queue.md) — the `tier` field, the focus queue, `backlog next`, `backlog focus`, `backlog cluster` and `backlog compact`: flag tables, queue semantics, output shapes.
- [references/backlog-recipes.md](references/backlog-recipes.md) — reading, searching, batch-resolving and editing stored backlog rows without grepping the store or piping to `jq`, plus the output shapes and field names to template against.
- [references/backlog-reconcile.md](references/backlog-reconcile.md) — `backlog reconcile`: its flags, the buckets it sorts promoted rows into, what `--apply` writes, and the output shape.
- [references/tasks.md](references/tasks.md) — the `tasks` group's read verbs (`show` through `check`, and `snapshot`) with their flag tables, the `--slug` / `--file` target group, and the `check` finding classes. What the fields mean and which verb a carrier reaches for is the `flow-contract-task-store` skill's call, not this one's.
- [references/tasks-write.md](references/tasks-write.md) — the `tasks` group's mutating verbs: `add`, `add-many`, `update`, `remove`.
- [references/tasks-store.md](references/tasks-store.md) — the `.claude/flows/<slug>/tasks.toml` store shape, `ref` derivation, the derived graph products, the 512-node cap, and the frozen contracts.
- [references/plan.md](references/plan.md) — the `plan` group over a flow's `.claude/flows/<slug>/plan.toml`, `docs/flows/<slug>/brief.md` and task store: every verb's flag table and output but `plan probes`, `plan stage`, `plan next`, `plan checkpoint`, `plan drift`, `plan emit`, `plan request`, `plan task-check`, `plan surface`, `plan critique`, `plan page`, the run-record leaves, `plan duplicates` and `plan milestone add`, `update` and `drop`, whose flag tables live in [references/plan-milestone.md](references/plan-milestone.md). The side tables a plan adds to `tasks.toml` are [references/tasks-store.md](references/tasks-store.md).
- [references/plan-check.md](references/plan-check.md) — the classes `plan check` reports, with each one's severity and meaning.
- [references/plan-duplicates.md](references/plan-duplicates.md) — `plan run duplicates`, which records what became of each duplicate a check or a survey named, and `plan duplicates`, which prints the figures: the note block, flag tables and output.
- [references/plan-milestone.md](references/plan-milestone.md) — `plan milestone add` and `plan milestone update`, which write a milestone's `[[milestones]]` row with its goal, gates, gate metadata, base-tree declarations, ordering, UI states and deferral, and `plan milestone drop`, which takes a milestone and its rows out of the flow: flag tables and output.
- [references/plan-surface.md](references/plan-surface.md) — `plan surface set`, `list` and `remove` over the surfaces a milestone builds or reshapes: a surface's keys, what is refused beside capture states, flag tables and output; and `plan page`, the local HTML page of directions or finished surfaces the user looks at.
- [references/plan-critique.md](references/plan-critique.md) — `plan critique open`, `read` and `score`: the rounds a surface is judged in, the block a critic's note holds, what may block and what is refused, the build to keep and the next step, and counting a critic against the test pairs.
- [references/plan-task-check.md](references/plan-task-check.md) — `plan task-check`, a worker's one call that runs its task's own checks (files forms, worker checks, narrowed accept checks) through the list runner, classes noise and records `task-result.json` under the flow's run directory: flags, the list, outcomes and the digest.
- [references/plan-probes.md](references/plan-probes.md) — `plan probes`: its flags, the accept and premise scripts it emits, what `--record` accepts, and the probe verdicts it stores on `accept` rows (`healthy` through `broken`) and on premises (`holds`, `fails`, `broken`).
- [references/plan-next.md](references/plan-next.md) — `plan next` (what to settle and the step to run, with its step rules) and `plan checkpoint` (the facts a checkpoint between milestones rests on), the read verbs a run of an approved plan resumes by: output keys.
- [references/plan-engine.md](references/plan-engine.md) — `plan stage` (the stages, `next` hints and blockers), `plan drift` and the `plan emit` leaves (`schedule`, `launch-args`, `gate-list`, `reproduce-units`, `lane-check`, `commit-paths`, `commit-notes`, `surface-args`) with their flag tables and output keys.
- [references/plan-progress.md](references/plan-progress.md) — `plan progress` and `plan drain`: the milestone progress feed at `.implement-runs/<slug>/progress.json`, what rewrites it, its keys and states, and the drain request a running milestone's workers read: flag tables and output.
- [references/plan-run.md](references/plan-run.md) — the run-record leaves `plan run notes`, `plan run gate`, `plan run report`, `plan run visual` and `plan run look`, which record a milestone's attempts, gate runs, needs-human report and what the user said of its finished surfaces in `plan.toml`: flag tables, row keys and output.
- [references/plan-request.md](references/plan-request.md) — the `plan request` leaves `add`, `rule`, `list` and `applied`, a running worker's one request for files and spec corrections: flag tables, the payload and rule row shapes, the mechanical rulings `add` makes, item ids `p<n>` and `c<n>`, and output.
- [references/plan-store.md](references/plan-store.md) — the `plan.toml` store shape: the sample, the key order, and each record's keys: decisions, contracts, approvals, runs, handovers, attempts, gate rounds and acceptances, reports, requests, visual acceptances, looks and duplicates. The verbs that write it are [references/plan.md](references/plan.md).
- [references/gate.md](references/gate.md) — the slug-free `gate` group a gate run stands on: `gate run` (the launcher, its pid and exit files), `gate reap` (ending what it started and clearing dead locks), `gate extract` (a log's summary, failed and passed ids, and tail) and `gate rerun` (a filled rerun template), and `gate base add` / `gate base remove`, the base tree a base rerun checks out, with flag tables and output.
- [references/capture.md](references/capture.md) — the slug-free `capture` group: `capture check`, which judges the pictures, grids, `geometry.json` and `capture.json` of a UI capture directory: flag table, report keys and kinds, exit codes. What a capture command must write is the `ui-capture` skill's call, not this one's.
- [references/design.md](references/design.md) — the `design` group over a project's hand-written `.claude/design.toml`: `design show`, which prints the grade that holds for given paths, `design passages`, which prints passages of the design document, `design looks`, which lists colours, sizes and radii written outside the tokens, and `design check`, which covers the passages and the table of parts too, with the file's keys, what is refused, output and exit codes.
- [references/generated.md](references/generated.md) — the optional `.claude/generated.toml` generator map: its keys, what the loader refuses, and the readers (`plan check`, `plan emit gate-list`, the worker view and `plan request add`).
- [references/gates-config.md](references/gates-config.md) — the optional `.claude/gates.toml` gates config: a wrapped command's runner and tier, the `files` and `fix` forms of a format or lint gate with their `paths`, `transient` patterns and time budgets, what the loader refuses, and when a reader takes the file as committed at `HEAD`.
- [references/agents.md](references/agents.md) — the `agents` group: `agents record` (the CLI entry point for what the harness hooks write in-process), `agents list` and the transcript-reading `agents audit`, the `.claude/flows/<slug>/agents.toml` store shape, the start / stop / idle events, flow selection, and the `record` output and its not-recorded reasons.
- [references/inputs.md](references/inputs.md) — the `inputs` group over the user-input store `.claude/inputs.toml`: `list`, `add`, `ack`, `handle`, `withdraw`, `answer`, their flag tables and output shapes, and the store shape. What a record means, who may write it, and its trust boundary are the `flow-contract-user-inputs` skill's call, not this one's.
- [references/owners.md](references/owners.md) — the `owners` group over the project's owner record `.claude/owners.toml`: `add`, `remove` and `list` with their flag tables and output, the store shape, and who writes and reads it.
- [references/review.md](references/review.md) — the `review` group over the review store (`.claude/flows/<slug>/review.toml` or `.claude/review/<scope>.toml`): every verb's flag table and output, the store shape, the field catalogue summary, the role projections and the routing rules. How a run is composed and who calls which verb are the `review-engine` and `review-method` skills' call, not this one's.
- [references/review-runs.md](references/review-runs.md) — the `review run` verbs: `run start` with its `--base` / `--head` bounds, `run update`, `run finish`, `run list` and the read-back `run show`.
- [references/review-dispositions.md](references/review-dispositions.md) — the `review` verbs that settle a verified finding: flow-mode plan records with `apply` and `triage`.
- [references/review-apply.md](references/review-apply.md) — the `review` verbs that fix code and perf findings through a flow: `schedule`, `settle`, `reconcile`, `anchor`, `reproduce` and `reproduce-status`, with the `[[finding_links]]` chain from review store to task store.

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
- **One entry**: on `set`, `--set PATH=VALUE` infers its type like the positional pair. A verb with its own field flags, such as `backlog add`, takes prose through its `-file` form: write the text to a file with the Write tool and pass its path. Git Bash rewrites a `--set` value that starts with `/` into a Windows path, so prefix the call with `MSYS_NO_PATHCONV=1`, or, on a verb that takes `--set-file`, such as `backlog add`, pass the value through it; `set` has no `--set-file`.
- **Verbs without field flags** (`backlog add` / `check`, `json set`, `inputs`, `tasks add-many`, `plan decide`, `plan contract`): inline single-line JSON for a short machine-built value; otherwise stage the payload with the Write tool and pass `--json '@<path>'` or `--ndjson <path>`. Several backlog probes go through one `backlog check --ndjson <path>`.
- **Several prose records**: stage one TOML record file with the Write tool (`[[record]]` rows, prose in `'''` literals) and pass it to any `--ndjson <path>` or `--json '@<path>'` flag whose path ends `.toml`; one file replaces a scratch file per prose field. `--set-file` stays for a single field. The authoring form is in [write.md](references/write.md).
- **Verb-owned stores**: `set` and `set-json` refuse `backlog.toml`, `inputs.toml`, `owners.toml`, `tasks.toml`, `plan.toml` and the review stores, naming the owning verb. Use that verb; `--raw-store` is for a repair the verbs cannot make, never for routine writes.
- **Many entries or whole payloads**: stage them with the Write tool and pass `--ndjson <path>`, or `--json '@<path>'` — quoted, because PowerShell drops an unquoted `@path`. The single-line `printf '%s\n' '<row>' … | tomlctl … -` pipe stays legal for a few short machine-built rows.
- **No multi-line heredocs** into tomlctl.
- **Templates and wildcard paths**: quote them (`'{id}: {summary:60}'`, `'deps.*.ref'`).
- **Ids**: never numbered by hand; the verb that owns a store mints them.
- **Context**: updated in one `tomlctl set <context> --set <k>=<v> --set <k>=<v>`; the write refreshes the root `updated` itself.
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
- **Unknown-value rules stay with the caller.** `tomlctl` returns raw values; the command's "unknown status → treat as in-progress" / "unknown category → fail-soft" rules apply in the calling command's logic, not in the tool.
- **Errors exit non-zero and print to stderr.** Success paths emit either JSON data (or `--raw` / `--get` / `--template` bare text, or `--lines` NDJSON) or `{"ok":true,…}` to stdout, and nothing under `-q`. Always check exit code in scripted flows. For machine-readable error class, use `--error-format json`.
- **Lock timeout: 30 seconds.** Writes acquire an exclusive OS-level lock on a hashed lock file under `<repo-top-level>/.claude/.locks/<sha256-of-canonical-target-path>.lock`, rather than a sidecar `<file>.toml.lock` that could collide with a real file of that name. `tomlctl` polls `try_lock_exclusive` on this file and bails after 30 s total with an error naming the lock path. On Windows this is a mandatory lock — a crashed or stuck `tomlctl` leaves the `.lock` file present and the OS keeps the lock until the offending process dies. **Recovery when a lock is stranded:** confirm no live `tomlctl` process holds it (Task Manager / `Get-Process tomlctl` / `ps aux | grep tomlctl`), then delete the specific `.claude/.locks/<hash>.lock` file from the error message. The next invocation will recreate and re-acquire it cleanly.
- **Write-path safety (best-effort containment guard, not a sandbox).** Write operations (`set`, `set-json`) reject targets that canonicalise outside the current repo's `.claude/` directory. The guard resolves symlinks and `..` at canonicalisation time and rejects paths not under `<git-top-level>/.claude/`. Read operations are not guarded. Pass `--allow-outside` (a per-subcommand flag) to override when you genuinely need to edit a flow TOML elsewhere — e.g. `tomlctl set /tmp/scratch.toml status draft --allow-outside`. `--allow-outside` is refused by deny rules in the project settings — it should never appear in unattended automation. Treat this as a best-effort guard against agent/user typos that would otherwise land writes in unintended locations; it is not a security sandbox and a TOCTOU-race or symlink swap between canonicalisation and open can in principle escape it. Pair `--allow-outside` with `--no-create` whenever the target should already exist — see [auto-create on first write](references/write.md#auto-create-on-first-write).

## Permissions

`Bash(tomlctl *)` is pre-approved in the project's `.claude/settings.json`. Any invocation passing `--allow-outside` is refused by three deny rules in that same file, with no prompt:

```json
"deny": [
  "Bash(tomlctl --allow-outside *)",
  "Bash(tomlctl * --allow-outside)",
  "Bash(tomlctl * --allow-outside *)"
]
```

Agents should never emit `--allow-outside` unattended — the write-path containment guard is default-on for a reason.
