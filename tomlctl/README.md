# tomlctl

Small CLI that reads, writes and validates the TOML stores Claude Code flows use.

Built because `python3 -c "import tomllib"` is unreliable on Windows Git Bash, and the stores (`context.toml`, `plan.toml`, `tasks.toml` and `review.toml` under `.claude/flows/<slug>/`, and `backlog.toml`, `inputs.toml` and `owners.toml` under `.claude/`) need parse-rewrite operations rather than line-level edits.

## Install

From the repo root:

```bash
cargo xtask install tomlctl
```

It builds the release binary and installs it into cargo's bin directory, moving a running `tomlctl` aside rather than failing on it, so a long gate run never has to be stopped first. The minimum Rust version is `rust-version` in `Cargo.toml`.

## Usage

See [`claude/skills/tomlctl/SKILL.md`](../claude/skills/tomlctl/SKILL.md) for the full reference.

Quick tour:

```bash
tomlctl get         <file> [path]                     # JSON of value (or whole file)
tomlctl set         <file> <path> <value> [--type T]  # scalar
tomlctl set         <file> --set <path>=<value> [--set <path>=<value>]...   # several scalars in one write; types inferred
tomlctl set-json    <file> <path> --json <json>       # array / object / scalar
tomlctl json get    <file> <path>                     # read a value via the json subcommand
tomlctl json set    <file> <path> --json <value>      # write a value (array / object / scalar)
tomlctl json unset  <file> <path>                     # delete a key at path
tomlctl validate    <file>                            # parse-check
tomlctl items list  <file> [--status X] [--category Y] [--file PATH] [--count]
tomlctl items get   <file> <id>[,<id>...]               # one row; several ids print an array in the order given
tomlctl sweep -e <regex> [-e ...] [--exclude <glob>]... [--max-file-bytes N] [--max-hits N]  # regex hits over tracked files as file:line, with coverage + skip counts; skips .claude/** and docs/flows/** by default
tomlctl flow active list|add|remove [--slug <s>] [--branch <b>] [--worktree <w>] [--scope <glob>]...  # manage active-flow registry
tomlctl flow active touch --slug <s> [--dry-run]                    # refresh last_used timestamp for a flow in the registry
tomlctl flow doctor [--slug <s>] [--fix] [--dry-run]                # invariant checks across flows; always emits JSON; --fix regenerates sidecars / prunes stale registry entries / makes registry worktree paths relative
tomlctl flow list [--status <s>] [--branch <b>] [--active-only]     # enumerate flows under .claude/flows/
tomlctl flow resolve [--flow <s>] [--path <p>]... [--branch <b>]     # the flow a command binds; emits {resolved, slug, source, context_path, ...}
tomlctl flow tracking [--set tracked|local] [--untrack]             # whether this clone keeps its flow stores in git
tomlctl blocks verify  <file>... [--block <marker-name>]...  # cross-file shared-block parity
tomlctl backlog check  --summary <s> [--area PATH] [--kind K] [--tag T]... [--evidence REF]...  # is it already known? read-only graded verdict
tomlctl backlog check  --ndjson <src>                  # one {summary,kind?,area?,evidence?,tags?} probe per line; one verdict row per probe
tomlctl backlog add    --summary <s> [--kind K] [--area PATH] [--evidence path:line]... [--set problem=<what-is-wrong>]...
tomlctl backlog add-many --ndjson <src> [--auto-base-sha] [--on-duplicate bump|skip|fail]   # one `add --json` payload per line; one lock, one write, all-or-nothing
tomlctl backlog list   [--open|--live] [--kind K] [--tag T]... [--area-prefix PATH]... [--touching PATH]... [--need N|--unsorted] [--has-evidence] [--count]   # --live is open or promoted; --touching matches whole path components; plus the full --where-* query surface
tomlctl backlog show   <id>[,<id>...]                  # one item + its one-hop relations + its evidence listing; several ids print an array
tomlctl backlog get    <id>[,<id>...]                  # the stored row only, with no relations or evidence listing; several ids print an array
tomlctl backlog edit   <id> [--set FIELD=VALUE]... [--set-file FIELD=PATH]... [--clear FIELD]... [--tags T,...|--add-tag T|--remove-tag T] [--evidence R|--add-evidence R] [--origin O] [--flow S] [--base-sha SHA] [--tier T|--clear-tier] [--dry-run]   # every content field, and tier
tomlctl backlog edit   --ndjson <src> [--dry-run]      # one {id, summary?, area?, kind?, need?, problem?, tags?, evidence?, origin?, flow?, base_sha?, tier?, ...} edit per line; all rows apply in one write, or none
tomlctl backlog next   [--tier lite|deep|human] [--fill]   # ranked open rows in queue order; --fill appends unranked open rows whose need is ready or unset, oldest-first; a waiting row is never printed
tomlctl backlog focus  <id>... [--at K|--remove|--up|--down] [--dry-run]   # add rows to the focus queue (bottom by default), drop them, or move one row a step
tomlctl backlog seen   <id> [--summary <s>] [--evidence R]...   # a known item met again: bump seen_count, refresh last_seen
tomlctl backlog relate B7 --to B3 --as relates-to|duplicates|supersedes [--remove]   # duplicates dismisses B7, supersedes dismisses B3; --remove takes the edge off and moves no status
tomlctl backlog triage --promote --to <flow-slug> B7   # --to must name a flow (see --external / --allow-closed); or --take / --park --reason / --dismiss --reason / --resolve --resolution / --reopen --rationale
tomlctl backlog triage --dismiss --reason <r> --expect-status open B7 B9   # move only ids still at that status; the rest land in skipped_stale
tomlctl backlog triage --ndjson <src> [--dry-run]      # one {id, resolve|dismiss|promote|reopen|park: <companion>, expect_status?} or {id, take: true, expect_status?} transition per line; all rows apply in one write, or none
tomlctl backlog reconcile [--flow <s>] [--adopt] [--apply]   # bucket promoted items by their closing tasks; --adopt links by id mention, --apply resolves the ready ones; emits a counts map with all seven bucket keys
tomlctl backlog evidence dir <id>                      # per-item .claude/backlog-evidence/<id>/, created on demand
tomlctl backlog evidence audit [--strict] [--max-bytes N]   # unowned dirs, policy breaches, stale references
tomlctl backlog cluster --by all                       # group open items into candidate work scopes
tomlctl backlog compact [--older-than 90d] [--dry-run]  # ages resolved and dismissed items into [[compacted]]; open, promoted and parked items never move
tomlctl tasks update <N>... --slug <s> [--status S] [--set k=v]...   # patch one or more rows in one write
tomlctl tasks update --ndjson <src> --slug <s>         # one {ids|id, status?, agent?, commit?, ref?, set?} patch per line, all in one write; prints {ok, results:[...]}; a .toml path is a record file
tomlctl tasks snapshot --slug <s>                      # one consistent read of a flow: rows, graph products, agent records, plan store
tomlctl tasks show <N> --slug <s> --with absent        # the row's files that do not exist yet
tomlctl agents record --harness claude-code|codex|manual [-]   # one hook payload from stdin into the dispatching flow's agents.toml; the manual form of what the harness hooks do by running `glimpse hook`, which writes the same file in-process
tomlctl agents list --slug <s>                         # a flow's agent lifecycle records as a JSON array
tomlctl agents audit --transcripts <dir> [--pattern <re>]...   # {agent, command} rows for the Bash commands in a launch's agent-*.jsonl transcripts that match; the defaults are in claude/skills/tomlctl/references/agents.md
tomlctl inputs list [--pending] [--kind K]... [--ledger L] [--flow <s>] [--scope <s>] [--item <id>]   # .claude/inputs.toml as {path, revision, inputs}
tomlctl inputs add --json '{"kind":"note",...}'        # append one record as `new`; prints its {id}
tomlctl inputs ack <id>... --by <command>              # new → acknowledged
tomlctl inputs handle <id>... --by <command> --note <text>   # new or acknowledged → handled
tomlctl inputs withdraw <id>...                        # withdraw new records, all or none
tomlctl inputs answer <question-id> [--pick <option>]... [--text <text>]   # answer a new question and mark it handled
tomlctl owners list [--touching <path>]...             # .claude/owners.toml as {path, owners}: which file or directory owns each concern
tomlctl owners add --json '{"concern":"...","owner":"src/dates.rs"}'   # record an owner, or replace the entry of a concern already recorded; --ndjson takes several
tomlctl owners remove <id>...                          # take entries out, all or none
tomlctl plan open|decide|contract|handover|request|run|milestone|surface|critique|page|check|view|task-check|probes|stage|next|checkpoint|progress|drain|gate|approve|close|drift --slug <s>   # a flow's plan.toml, brief and task-store side tables; `plan open` creates the flow
tomlctl plan emit launch-args|gate-list|reproduce-units|lane-check|commit-paths|commit-notes --slug <s> --milestone <id>   # what the execution engine passes on for one milestone, built from the stores; read-only
tomlctl plan surface set --slug <s> --ndjson <src> [--reason <text>]   # write a milestone's surfaces whole, one {milestone, id, job, states, must_haves, parts, ...} per line; `surface list` prints them in the same shape, `surface remove <id>... --milestone <m>` takes them out
tomlctl plan critique open|read --slug <s> --milestone <m> --surface <id> --round <round>   # lay out a round of a surface for a blind critic, then join its notes: {against, dull, blockers, refused, keep, next, ...}; `read --partial` takes the notes there are
tomlctl plan run duplicates --slug <s> --milestone <m> --source check|survey --note <path> [--ndjson <src>]   # store what became of each duplicate a check or a survey named; `--folder <path>` with `survey`
tomlctl plan duplicates --slug <s> [--milestone <m>]   # each milestone's duplicate figures and the folders a larger cleanup is due for; read-only
tomlctl plan critique score --pairs <dir> --notes <dir>   # how often a critic's notes on the test pairs agree with answers.toml; reads no flow, writes nothing
tomlctl plan page --slug <s> --milestone <m> --kind directions|finished   # one local HTML file for the user to look at, pictures inside: the drawn directions beside today's screens, or the finished surfaces beside what they replace; prints its path
tomlctl plan emit schedule --slug <s>                  # each milestone's state and the one /implement runs next
tomlctl plan emit surface-args --slug <s> --milestone <m> --surface <id> --round <round> --reading <k>   # what a critic is given for one reading of a surface's round; `--pair <dir> --reading <k> --out <dir>` for a test pair
tomlctl gate run --run-dir <dir> --id <id> --timeout-s <n> -- <cmd>...   # one gate command in a named job or session
tomlctl gate run-list --run-dir <dir> [--resume]       # every command of the run directory's list.toml, in tier order, with retries and narrow reruns
tomlctl gate extract --log <path> [--runner <id>]      # a gate log's summary and failed ids; `gate rerun` fills a rerun template with them
tomlctl gate reap --run-dir <dir> [--lock <path>]...
tomlctl gate base add|remove --at <dir>
tomlctl capture check --dir <dir> [--state <name>]... [--must-fit <name>]... [--against <dir>]   # judge a UI capture directory: {ok, states, faults, breaks, evidence}, plus unchanged with --against; exits 1 on a fault or a break, writes nothing
tomlctl design show [--path <path>]...                 # .claude/design.toml as {declared, grade, area, reason, declaration}: how settled the design is, for the project or for the area the paths fall in
tomlctl design passages [--core] [--outline] [--opens <text>]...   # passages of the design documents: those `core` names, those opening with the given words, or a list of all by name; at least one flag
tomlctl design looks [--path <path>]...                # literal colours, sizes and radii written outside the token and part files; a report, exits 0 whatever it finds
tomlctl design check                                   # {ok, declared, problems, warnings}; exits 1 when a declared document, token file or passage is not there, an area's glob matches nothing, or the table of parts and the part files disagree
tomlctl review run start --slug <s> --command review --family code --depth standard --base <rev> [--head <rev>] [--set-json scope=<json>]   # mint U<n>, validate the lens catalogue, create the run directory
tomlctl review run update <U> --slug <s> --set-json waivers=<json>   # patch signals, waivers, audit, agents or baselines (--set / --set-file also)
tomlctl review survey --slug <s> --run <U>             # record the vocabulary's detector signals with their roots
tomlctl review plan --slug <s> --run <U> --propose [--accept-signals <a,b>] [--lens <+id>]... [--out <path>]   # default coverage map as NDJSON
tomlctl review plan --slug <s> --run <U> --ndjson <path>   # append the edited map as the next wave of cells
tomlctl review add --slug <s> --run <U> --cell <C> --ndjson <path>   # one cell's full finding set; supersedes its unverified rows
tomlctl review cover <C> --slug <s> --status covered --note-file <path> [--ruled-out <src>]   # seal a cell with its coverage line and the sites it judged deliberate
tomlctl review verdict <F> --slug <s> --verdict confirmed --by verifier --citation <file:line> --rationale-file <path> [--unblocks --fix-sketch-file <path>]   # upsert on (finding, by, seat); or --ndjson <path>
tomlctl review resolve --slug <s> --run <U> [--wave <n>] [--same-as <dup>=<target>]...   # identity outcomes for rows naming a same_as; --same-as links a pair first
tomlctl review list --slug <s> [--kind <k>] [--blocked-on <block>|any|none] [--in <glob>] [--for <role>]   # findings through a role projection (default orchestrator)
tomlctl review show <ids> --slug <s> --for <role>      # findings or cells through a role projection
tomlctl review digest --slug <s> --run <U> [--since-wave <n>]   # counts, coverage gaps, unverified ids, contested, audit sample, deferred proposals
tomlctl review report --slug <s> --run <U> --out <path> [--allow-outside]   # markdown report; prints {path, counts}
tomlctl review triage <ids> --slug <s> --dismiss-file <path> [--expect-status open]   # or --defer/--reopen/--park/--resolve, --backlog-ref, --convert [--run <open U>], --answer-file
tomlctl review settle <F> --slug <s> --accept --tier cited --fix-file <path>   # or --refute --citation <c>, --defer --proposal <note>: the outcome of an evidence-blocked finding's settle task
tomlctl review apply <ids> --slug <s> [--user-accepted] [--dry-run]   # write plan findings' record edits, compare-and-set on expect
tomlctl review schedule <ids> --slug <s> --flow <apply-slug> --milestone <id> [--settle-milestone <id>] [--dry-run]   # or --all: mint fix and settle tasks in a flow's tasks.toml and mark each finding scheduled; --dry-run writes nothing and may omit --flow and --milestone
tomlctl review reconcile --slug <s> --flow <apply-slug>   # move scheduled findings by their task: resolved once committed, open when gone or deferred
tomlctl review anchor <F> --slug <s> [--gone]          # exit 0 when the finding's anchor holds (or, --gone, a remove cleanup's old text is gone); read-only
tomlctl review reproduce --slug <s> --ndjson <path>    # upsert reproduce verdicts on (finding, flow, milestone, round, by); never moves a status
tomlctl review reproduce-status <ids> --slug <s> --expect gone   # exit 0 when each finding's current reproduction has that verdict; read-only
tomlctl review reproduce-status --flow <f> --milestone <id> --slug <s> --expect gone   # the same over every defect the milestone's fix rows link
tomlctl review run finish <U> --slug <s> [--incomplete-file <path>]   # stamp finished + counts; refuses open gaps without --incomplete
tomlctl review run list --slug <s> [--open|--finished]   # the store's runs ordered by id; read-only
tomlctl review run show <U> --slug <s>                 # one run's bounds, signals, baselines, waves, agents and audit; read-only
tomlctl review stats --all [--by lens] [--yield] [--apply] [--escapes] [--calibration]   # read-only rates per lens, probe, run or model; --plan-outcomes for plan-family runs
tomlctl review catalogue [--check] [--vocabulary] [--owners]   # the merged lens catalogue's index, or its validation
tomlctl review schema finding [--kind <k>]             # JSON Schema from the field catalogue; or cell-return, verdict-return

# Output options (work before or after the subcommand): --select, --limit, --lines, --get, --template, -q,
#   --rows, --header, --max-chars, --omit, --text-view, and the --where* filters

# Integrity flags (accepted after the subcommand name on any TOML-touching command):
#   --allow-outside           bypass the best-effort .claude/ containment guard (not a sandbox)
#   --no-write-integrity      suppress the <file>.sha256 sidecar on write
#   --verify-integrity        verify <file> against <file>.sha256 before any read
#   --strict-integrity        make a failed sidecar an error for `json set` and `json unset`, which otherwise warn; a TOML write always errors
```

`items list` also offers a full query surface — `--where / --where-not / --where-in / --where-has / --where-missing / --where-gt[e] / --where-lt[e] / --where-contains / --where-prefix / --where-suffix / --where-regex`, a text filter (`--grep <REGEX>` over the verb's default text fields, `--grep-field` to choose others), projections (`--select`, `--exclude`, `--pluck`), shaping (`--sort-by`, `--limit`, `--offset`, `--distinct`), aggregation (`--count`, `--count-by`, `--group-by`), and `--ndjson` output. All `KEY=VAL` right-hand sides accept typed prefixes (`@date:`, `@datetime:`, `@int:`, `@float:`, `@bool:`, `@string:` / `@str:`). See [references/query.md](../claude/skills/tomlctl/references/query.md#query-items-full-query-surface) for the full reference.

**Stdin input** (`-` sentinel on `--json` / `--ndjson`): see [references/write.md stdin section](../claude/skills/tomlctl/references/write.md#stdin-input-for-large-json-payloads) for the full reference.

Most commands print JSON on stdout; `plan view`, `gate extract` and `--text-view` print text, and `-q` prints nothing on success. Commands exit non-zero on failure.

`set` and `set-json` refresh an existing root `last_updated` to today (UTC) when they change the document; pass `--no-stamp` to leave it as it is.

## Design

- Uses [`toml 1.1.2+spec-1.1.0`](https://crates.io/crates/toml) with `preserve_order` for stable key layout.
- Whole-file parse → mutate → re-serialise. No format preservation: comments are lost on write.
- Dates round-trip as TOML date literals; JSON strings matching `YYYY-MM-DD` are promoted to dates on write.
- **Integrity sidecar.** Every write emits `<file>.sha256` alongside the target, in standard `sha256sum` format (`<64-hex>  <basename>\n`), staged with the target and renamed into place just before it, so a failed write leaves the old pair. Pass `--no-write-integrity` to opt out. Pass `--verify-integrity` on any invocation to verify the target against its sidecar before every read, a writer verifying before its write when the file exists — a missing sidecar or digest mismatch aborts with expected/actual hashes named in the error. `tomlctl` never auto-repairs; a mismatch means an out-of-band edit, a corrupted sidecar, or changed line endings, and a human should decide which. A store showing CRLF has [its own recovery](../claude/skills/tomlctl/references/flow.md#line-endings), which does not start with a refresh. **Threat model.** The sidecar is a consistency check against accidental corruption and collaborative out-of-band edits — it is **not** a MAC or tamper-proof signature. An attacker with write access to a store can trivially rewrite the sidecar; hostile-actor threat models still require auditing the store's git history.

### Editing settings.json safely

Use `tomlctl json` as the safe edit path for `.claude/settings.json` rather than `tomlctl set` or `tomlctl set-json` — TOML writers refuse `.json` paths with a `kind=validation` error directing you to `tomlctl json set`. Quick reference:

```bash
tomlctl json get .claude/settings.json tomlctl.flowStoresTracked               # read current value
tomlctl json set .claude/settings.json tomlctl.flowStoresTracked --json true   # write
tomlctl json unset .claude/settings.json tomlctl.flowStoresTracked             # delete the key
```

**Whitespace-churn caveat.** `tomlctl json` uses `serde_json`'s pretty-printer (2-space indent, trailing newline). If `settings.json` was previously hand-formatted or written by a different tool with different indentation, a round-trip through `tomlctl json set` will normalise the entire file's whitespace. This shows as a large diff in `git diff` even when only one value changed — it is cosmetic and safe to commit.

**Sidecar.** `tomlctl json` does not maintain a `.sha256` sidecar for `settings.json` because the Claude Code harness writes that file out-of-band (e.g. on `/config`). Sidecar refresh is skipped by default on paths matching `**/settings.json`; pass `--no-write-integrity` explicitly on other `.json` files if you wish the same behaviour there.

## Contracts

### Dedup fingerprint

`backlog add` and `backlog add-many` give each new row a fingerprint: the
SHA-256 of `area|summary`, truncated to 16 hex chars. `summary` is normalised
first, so a rephrasing that differs only in case, punctuation or stopwords
gives the same digest; `area` is hashed verbatim and `kind` is left out, so
re-sorting a row never changes what it is known by. `backlog seen` indexes a
further wording a row was met under.

- The row's `B-<hex>` id is derived from its first digest and widens on
  collision, as [Id derivation](../claude/skills/tomlctl/references/backlog.md#id-derivation)
  says. A stored row keeps the id it was written with.
- A capture whose digest is already stored follows `--on-duplicate`: `bump` (the
  default), `skip` or `fail`.
- `backlog edit` changes any content field, `area` and `summary` among them. The row keeps its id and its earlier fingerprints, so it is still found by each earlier wording, and a wording another row holds is refused.

### File state contract

`tomlctl` distinguishes three states for a target file:

| State                     | Default mode                              | `--strict-read` mode         |
|---------------------------|-------------------------------------------|------------------------------|
| Missing                   | Error `kind=not_found`, or an empty default on the reads below | Error `kind=not_found` |
| Zero-byte                 | Treated as a minimal valid doc            | Same (no error)              |
| Exists but malformed TOML | Error `kind=parse`                        | Same                         |

Five read surfaces default silently on a missing file, and `--strict-read`
turns each into `kind=not_found`:

- The `backlog` read verbs read a missing `.claude/backlog.toml` as an empty
  store, because the first capture in a repo runs `backlog check` before
  anything exists.
- `inputs list` reads a missing `.claude/inputs.toml` as no records.
- `owners list` reads a missing `.claude/owners.toml` as no entries.
- `agents list` returns `[]` for a missing `agents.toml`, the state of a flow
  whose hooks have not fired yet.
- `review stats` reports no stores for a missing review store.

Reads of a named file (`parse`, `get`, `validate`, `json get`, `items list`,
`items get`) and the `tasks` read verbs already error on a missing file, so the
flag is accepted there and changes nothing; `tasks snapshot`'s companion files
stay optional under it. `flow list` gives the flag a meaning of its own: it
errors on an unreadable `context.toml` it would otherwise skip.
`flow resolve --flow <slug>` errors with `kind=not_found` on a slug with no
`context.toml` whether or not the flag is set, and never falls through to
another flow. `sweep` reads no TOML and takes no integrity flag at all.

Pass `--strict-read` when a caller needs to distinguish "no matches in an
existing store" from "store does not exist".

`--strict-read` fires **before**
`--verify-integrity`: a missing file under both flags produces
`kind=not_found`, not `kind=integrity` (the sidecar check would also have
failed, but the underlying state is "file missing", not "file tampered").

### Capabilities feature list

`tomlctl capabilities` emits a stable JSON description of this binary so
downstream flow-command templates can feature-gate at boot without parsing
`--help` prose:

```json
{
  "version": "0.35.0",
  "features": ["count_distinct", "raw", "lines", "capabilities",
               "error_format_json", "strict_read", "dry_run", "agent_context",
               "flow_resolve", "flow_active", "flow_doctor", "flow_list",
               "json_ops", "backlog_capture", "backlog_add_many",
               "backlog_check", "backlog_cluster", "backlog_compact",
               "backlog_evidence", "backlog_list", "backlog_show",
               "backlog_relate", "backlog_triage", "backlog_triage_expect",
               "backlog_reconcile", "tasks_add", "tasks_add_many",
               "tasks_update", "tasks_remove", "tasks_show", "tasks_list",
               "tasks_edges", "tasks_ready", "tasks_closure", "tasks_check",
               "tasks_snapshot", "agents_record", "agents_list", "inputs",
               "sweep", "output_options", "auto_last_updated", "multi_id",
               "path_wildcard", "rows_header", "global_where",
               "array_predicates", "max_chars", "omit", "template_width",
               "list_limited", "field_flags", "multi_set",
               "context_updated_stamp", "id_high_water", "show_absent",
               "update_ref", "backlog_check_batch", "suggestions",
               "review_store", "review_survey", "review_cells", "review_add",
               "review_verdict", "review_resolve", "review_digest",
               "review_triage", "review_stats", "review_catalogue",
               "review_schema", "review_apply", "review_targets",
               "review_plan_outcomes", "review_run_list", "regex_unicode",
               "template_escapes", "text_view", "relaxed_refusals",
               "items_get_multi", "list_grep", "reconcile_counts",
               "toml_records", "tasks_update_batch", "backlog_triage_batch",
               "backlog_get", "backlog_edit", "backlog_next", "backlog_focus",
               "backlog_tier", "backlog_datetime_stamps", "owned_store_guard",
               "plan_store", "task_status_parked", "tasks_ready_milestone",
               "premise_probes_scoped", "premise_probe_record",
               "plan_drift_uncommitted", "plan_view_writes_build",
               "review_run_head", "review_run_show", "review_ruled_out",
               "review_same_as_link", "tasks_finding_links", "review_schedule",
               "review_reconcile", "review_anchor", "review_reproduce",
               "review_stats_apply", "review_blocked_on", "review_settle",
               "review_triage_answer", "review_fix_files", "review_addressed",
               "review_digest_with", "review_add_dry_run",
               "review_reproduce_checker", "accept_run_by",
               "reproduce_status_milestone", "gate_probes", "plan_emit",
               "agents_audit", "plan_emit_lane_check", "plan_emit_commit_paths",
               "effect_mark", "plan_run_gate_blocks", "milestone_schedule",
               "snapshot_plan_records", "plan_run_records", "plan_run_visual",
               "plan_close", "authored_files", "agent_usage",
               "review_finding_read", "decision_class", "ui_look",
               "inputs_plan_ledger", "plan_request", "generated_config",
               "review_propose_kinds", "review_plan_ceiling",
               "review_escalations", "review_stats_yield", "gate_base_rerun",
               "gate_accept", "gate_list_after_round", "worker_build_check",
               "baseline_gates", "launch_args_builds", "handover_blocks",
               "drift_affected_decisions", "run_note_sources",
               "review_plan_digest", "plan_decide_new", "review_schedule_tasks",
               "path_folder_entries", "lane_check_preflight",
               "gate_blocks_strict", "plan_records_new", "handover_reopen",
               "run_report_include", "tasks_show_auto_with", "header_fallback",
               "tasks_update_echo", "tasks_update_dry_run",
               "review_same_as_advisory", "review_schedule_constraint",
               "tasks_show_ref", "capabilities_require", "gate_metadata",
               "gate_narrow", "gate_reap", "gate_base",
               "review_apply_digest_refresh", "review_converted_from",
               "review_apply_picks", "plan_request_writes",
               "report_tracked_stores", "plan_emit_commit_notes", "plan_next",
               "gates_config", "gate_runner", "gate_extract", "gate_run_list",
               "gate_base_overlay", "plan_gate_proofs", "plan_task_check",
               "plan_view_latest_holder", "plan_request_declared_configs",
               "flow_tracking", "commit_paths_stage", "audit_ref",
               "drift_stale_stamps", "milestone_before", "gate_resume",
               "gate_progress", "transient_scope", "rerun_budget",
               "dotnet_proofs", "wrapper_runners", "narrow_owned",
               "closing_run", "task_expected_s", "plan_progress", "plan_drain",
               "review_flow_bounds", "report_kept_transcripts", "backlog_rows",
               "backlog_seen", "backlog_directions", "backlog_touching",
               "milestone_serves", "milestone_drop", "review_unreviewed",
               "plan_checkpoint", "gate_standing", "handover_review_edits",
               "ui_describe", "relative_transcripts", "audit_read_paths",
               "agents_guard", "owners", "finding_owner",
               "plan_spec_no_precedent", "review_flow_at", "review_flow_base",
               "survey_test_lines", "launch_conflicts", "tasks_owner_notes",
               "plan_next_duplicates", "capture_check", "design_home",
               "plan_surfaces", "plan_run_look", "plan_critique",
               "other_version", "plan_page", "plan_duplicates", "run_note_reuse",
               "precedent_use", "plan_view_usable", "plan_next_beside",
               "owner_symbol", "run_note_owns", "plan_view_planned",
               "request_accept_check", "minted_precedent", "duplicates_own",
               "milestone_size", "checkpoint_direction", "checkpoint_work_left",
               "recheck_milestone", "brief_request", "premises_standing",
               "reproduce_defects_only", "directions_run",
               "critique_not_blind"],
  "subcommands": ["parse", "get", "set", "set-json", "validate",
                  "items", "blocks", "capabilities", "flow", "json",
                  "backlog", "tasks", "agents", "inputs", "owners",
                  "sweep", "review", "plan", "gate", "capture", "design"],
  "global_flags": {
    "--error-format": {"type": "enum", "required": false, "default": "text", "values": ["text","json"], "repeatable": false},
    "--select":       {"type": "string", "required": false, "repeatable": false},
    "--limit":        {"type": "string", "required": false, "repeatable": false},
    "--lines":        {"type": "bool",   "required": false, "values": ["true","false"], "repeatable": false},
    "--get":          {"type": "string", "required": false, "repeatable": false},
    "--template":     {"type": "string", "required": false, "repeatable": false},
    "--quiet":        {"type": "bool",   "required": false, "values": ["true","false"], "repeatable": false},
    "--rows":         {"type": "string", "required": false, "repeatable": false},
    "--header":       {"type": "bool",   "required": false, "values": ["true","false"], "repeatable": false},
    "--max-chars":    {"type": "string", "required": false, "repeatable": false},
    "--omit":         {"type": "string", "required": false, "repeatable": false},
    "--text-view":    {"type": "bool",   "required": false, "values": ["true","false"], "repeatable": false},
    "--where":        {"type": "string", "required": false, "repeatable": true}
  },
  "commands": {
    "items": {
      "subcommands": {
        "list": {
          "flags": {
            "<file>":  {"type": "string", "required": true,  "repeatable": false},
            "--count": {"type": "bool",   "required": false, "values": ["true","false"], "repeatable": false},
            "--array": {"type": "string", "required": false, "default": "items", "repeatable": false},
            "--where": {"type": "string", "required": false, "repeatable": true},
            "--pluck": {"type": "string", "required": false, "repeatable": false}
          },
          "mutex_groups": [["count","count_by","group_by","pluck","count_distinct"]]
        }
      }
    }
  }
}
```

(The `commands` slice above is abbreviated — every subcommand has an entry; run `tomlctl capabilities` for the full tree. `global_flags` is abbreviated too: it lists every `--where*` filter, of which only `--where` is shown.) Each flag entry carries `type` (`string` / `bool` / `enum`), `required`, `repeatable`, and optional `default` / `values`. `mutex_groups` lists clap `ArgGroup` mutex sets so an agent can pre-validate a flag combination before invoking the binary. `global_flags` uses the same entry shape for the root's flags, which every subcommand accepts and which no `commands` entry repeats.

Stability contract:

- Each entry in `features` is stable across patch versions within a minor
  release. Removing an entry is a breaking change that ships in a minor
  version bump.
- New user-facing flags add new `features` entries; do NOT version-qualify
  (the `version` field is the release marker).
- `subcommands` mirrors the top-level `Cmd` enum's kebab-case names.
- `version` reads from `CARGO_PKG_VERSION` via `env!`, so `tomlctl/Cargo.toml`
  is the single source of truth.

**`commands` key — best-effort introspection, not a stable contract.** The `version`, `features`, and `subcommands` top-level keys are stable across minor releases (additive only — new entries may appear, none are removed within a minor line). The `commands` key (gated by the `agent_context` feature) is **best-effort runtime introspection** of the clap command tree. Its shape (`flags`, `mutex_groups`, nested `subcommands`) is intended to be additive across minor releases, but specific edge cases — particularly the `flags.<name>.type` mapping for repeatable / non-string Append flags — depend on clap-4 implementation details and may shift if clap evolves its `ArgAction` surface. Consumers MUST treat unknown `type` values as opaque strings rather than relying on a closed set of `{string, bool, enum, count}`. To audit the `commands` schema for a given release, run `tomlctl capabilities` against that binary directly rather than caching the shape across upgrades.

Feature meanings:

| Feature | What it enables |
|---|---|
| `count_distinct` | `--count-distinct <FIELD>` on `items list` |
| `raw` | `--raw` scalar emit on `get` and on single-value `items list` shapes |
| `lines` | `--lines` on `items list --pluck` prints one value per line; on every other command `--lines` is the global compact NDJSON form listed under `output_options` |
| `capabilities` | this subcommand itself |
| `error_format_json` | `--error-format json` global flag + `ErrorKind` taxonomy |
| `strict_read` | `--strict-read` on every read subcommand that takes the integrity flags; `sweep` takes none |
| `dry_run` | `--dry-run` on the write subcommands that support previewing mutations, including `set`, `set-json`, `json set`, `json unset`, `flow doctor`, `flow active add` / `remove` / `touch`, `backlog add` / `add-many` / `edit` / `focus` / `compact`, `tasks update`, and `review add` / `apply` / `schedule` |
| `agent_context` | `tomlctl capabilities .commands` emits per-subcommand flag schema (type / required / default / values / repeatable + mutex_groups) for runtime introspection without parsing `--help` prose |
| `flow_resolve` | `flow resolve` — pick the flow a command binds, by explicit slug, scope glob, registry, then branch, emitting the JSON flow envelope |
| `flow_active` | `flow active list` / `add` / `remove` / `touch` — the `.claude/active-flow.toml` registry |
| `flow_doctor` | `flow doctor` — cross-flow invariant checks; `--fix` repairs sidecar mismatches, prunes stale registry entries, and rewrites an absolute registry worktree under the main worktree to its relative spelling |
| `flow_list` | `flow list` — enumerate every flow under `.claude/flows/`, filterable by `--status` / `--branch` / `--active-only` |
| `json_ops` | `json get` / `set` / `unset` — dotted-path read and write against JSON files such as `.claude/settings.json` |
| `backlog_capture` | `backlog add` — capture a discovery into the repo-scoped backlog store |
| `backlog_add_many` | `backlog add-many --ndjson <SRC>` — capture a batch, one `backlog add --json` payload per line, under one lock and one write; a malformed line, an unknown key or a refused row aborts the whole batch, naming its line |
| `backlog_check` | `backlog check --summary <TEXT>` — read-only graded verdict on whether a discovery is already known, before minting it; `in-flight` when the match is a `promoted` item, with the flow it is promoted to |
| `backlog_cluster` | `backlog cluster --by <VIEW>` — group open items into candidate work scopes |
| `backlog_compact` | `backlog compact --older-than <DURATION>` — age resolved and dismissed items into `[[compacted]]`; `open`, `promoted` and `parked` items are never touched |
| `backlog_evidence` | `backlog evidence dir` / `audit` — per-item evidence directories under `.claude/backlog-evidence/` |
| `backlog_list` | `backlog list` — query the store, with `--open` / `--live` (open or promoted) / `--area-prefix` / `--has-evidence` on top of the shared filter and projection surface |
| `backlog_show` | `backlog show <ID>` — one item with its one-hop relation neighbourhood and evidence listing; `backlog show <ID>,<ID>...` prints an array of those objects, and an unknown id fails the whole call |
| `backlog_relate` | `backlog relate <A> --to <ID> --as <KIND>` — write a typed edge between two items, or with `--remove` take it off |
| `backlog_triage` | `backlog triage <ID>... --promote` / `--dismiss` / `--resolve` / `--reopen` — transition items out of (or back into) `open`; `--promote --to` must name an existing flow, `--external` stores `external:<REF>` unresolved, and `--allow-closed` accepts a flow at `complete`. Resolving or dismissing a promoted item keeps its `promoted` / `promoted_to` claim |
| `backlog_triage_expect` | `backlog triage --expect-status <STATUS>` — move only the ids still at that status; the envelope lists the moved ids under `applied` and each other id under `skipped_stale` with its expected and found status |
| `backlog_reconcile` | `backlog reconcile [--flow <SLUG>]` — join each `promoted` item to the tasks that close it in its flow's `tasks.toml` and bucket it as `ready`, `in-progress`, `stalled`, `unlinked`, `orphaned`, `dangling` or `external`, each entry with a `reason`; read-only by default. `--adopt` links an item no task links yet to the tasks whose prose names its id; `--apply` resolves the `ready` items, recording `resolved_flow`, `resolved_tasks` and `resolved_commits` |
| `tasks_add` | `tasks add --title <TEXT> --effort <S\|M\|L>` — append one row, refusing a dangling dependency target or a cycle before writing |
| `tasks_add_many` | `tasks add-many --ndjson <SRC>` — append a batch of rows all-or-nothing |
| `tasks_update` | `tasks update <N>[,<N>...] --status <STATUS>` — patch the mutable fields of one row, or of several in one locked write that prints `{"ok":true,"results":[{"id":N,"ref":"...","changed":[...]},...]}` (one id prints `{"ok":true,"id":N,"ref":"...","changed":[...]}`); an unknown id writes nothing; `ref` moves only under an explicit `--ref`, which takes a single id |
| `tasks_remove` | `tasks remove <N>` — retire one row (only this verb and `plan milestone drop` delete rows); a settled row, or one other rows depend on, needs `--force`, which splices its dependencies into every dependent |
| `tasks_show` | `tasks show <N>[,<N>...] --with body,files,deps` — one row, or an array of rows for several ids; the single-id call is the fetch-by-id form an orchestrator hands a dispatched agent in place of pasted prose |
| `tasks_list` | `tasks list` — query rows with the full `items list` predicate, projection and aggregation surface |
| `tasks_edges` | `tasks edges --kind needs\|coupling\|overlap` — the edge list, or Graphviz DOT under `--dot` |
| `tasks_ready` | `tasks ready --in-flight <N1,N2,...>` — the dispatchable frontier, which rows a file claim holds, and what unblocks once the round lands |
| `tasks_closure` | `tasks closure --milestone <ID>` / `--task <N> --up` / `--down` — a milestone's task set or one task's transitive closure, plus its maximal elements |
| `tasks_check` | `tasks check --in-flight <N1,N2,...>` — the store's invariant checks; any `error`-class finding exits 1 |
| `tasks_snapshot` | `tasks snapshot --slug <SLUG>` — one read-only JSON view of a flow for a viewer: rows, Kahn layers, the `tasks ready` frontier, edges, milestones, the plan and the agent records; absent sibling files read as empty, and `revision` fingerprints the raw input bytes |
| `agents_record` | `agents record --harness <HARNESS> [PAYLOAD]` — record one hook payload (an agent starting, idling or stopping) into the dispatching flow's `.claude/flows/<SLUG>/agents.toml`; the manual form of what `glimpse hook` does in-process; never run by carriers or sub-agents |
| `agents_list` | `agents list --slug <SLUG>` — a flow's agent lifecycle records as a JSON array |
| `inputs` | `inputs list` / `add` / `ack` / `handle` / `withdraw` / `answer` — the repo-scoped `.claude/inputs.toml` store of captures, requests, notes, questions and answers, each moving `new` → `acknowledged` → `handled` (or withdrawn while `new`) |
| `sweep` | `sweep -e <REGEX>...` — regex hits over the repo's tracked files as sorted `file:line` sites, with `skipped` counts, `truncated` and `coverage_complete`; `.claude/**` and `docs/flows/**` are excluded by default |
| `output_options` | the global output flags `--select`, `--limit`, `--lines`, `--get`, `--template` and `-q`/`--quiet` (`--rows`, `--header`, `--where*`, `--omit` and `--max-chars` each have their own row), accepted before or after the subcommand on every command and listed once under the root `global_flags` key — a command's accepted flags are its `.commands` flags plus `global_flags` |
| `auto_last_updated` | CLI writes through `set` and `set-json` refresh an existing root `last_updated` to today (UTC) when they change anything else; `--no-stamp` opts out, and dry-run previews are unstamped |
| `multi_id` | `tasks update`, `tasks show` and `backlog show` take a comma- or space-separated id list; one id prints exactly the single-id output; `items get` takes one too (see `items_get_multi`) |
| `path_wildcard` | a `*` segment in a `--select`, `--get` or template path matches every element of an array or every value of an object; `--select` keys the matches by the path string as an array, `--get` prints one match per line, a template placeholder joins them with commas; a path that resolves nothing suggests up to three dotted paths one level deeper |
| `rows_header` | global `--rows <PATH>` turns the array at PATH of a single-object report into the rows, with the rest as the header; global `--header` shapes a row report's header as one object; the two are exclusive; `--rows` naming the row field of a row report is a no-op, `--header` on a single object returns it, and both are otherwise refused on the list verbs (see `relaxed_refusals`) |
| `global_where` | the `--where*` filters are global: they filter any row report (including one re-rooted by `--rows`) before `--limit`; on a single object without `--rows` they are a `kind=validation` error, and `--where*` given on both sides of the subcommand is refused |
| `array_predicates` | a `--where*` filter on an array field matches element by element — any element for `--where`, `-in`, the string and comparison filters, no element for `--where-not`; a dotted key absent flat is navigated as a path |
| `max_chars` | global `--max-chars <N>` cuts every string value longer than N characters to its first N followed by `…(+K)`, K being the number cut |
| `omit` | global `--omit <P1,P2,...>` drops dotted paths from each row and the header, or from the single object; exclusive with `--select`, `--get` and `--template` |
| `template_width` | a template placeholder `{path:N}` truncates its value as `--max-chars N` does |
| `list_limited` | the list verbs report a `limited` header (`{"shown":n,"total":N}`) when `--limit` cut rows; streamed `--ndjson`, `--pluck` and `--raw` output reports it on stderr instead |
| `field_flags` | `--set KEY=VALUE` (string), `--set-json KEY=JSON` (or `KEY=@<path>`, the JSON read from that file) and `--set-file KEY=PATH` (file text, `-` for stdin) set fields on `review run start` and `review run update`; `set` and `tasks update` take `--set` alone |
| `multi_set` | `set <FILE> --set PATH=VALUE...` — several scalars in one write, alongside or instead of the positional pair; a repeated or overlapping path is refused |
| `context_updated_stamp` | `set` and `set-json` on a `context.toml` refresh its existing root `updated` to today (UTC) unless the write set it; `--no-stamp` opts out |
| `id_high_water` | the task, plan, review and inputs stores keep the highest id number minted in the root `id_high_water`, so minting never reuses a removed top id |
| `show_absent` | `tasks show <N> --with absent` — the row's `files` that do not exist under the repository root |
| `update_ref` | `tasks update` envelopes carry each row's `ref` |
| `regex_unicode` | the `regex` crate's `unicode-perl` and `unicode-case` features: `\w`, `\d` and `\s` match Unicode, and case-insensitive matching folds Unicode case, in `--where-regex`, `--grep` and `sweep` |
| `template_escapes` | `--template` text honours `\n`, `\t` and `\\`; `{{` and `}}` still escape braces |
| `text_view` | global `--text-view` prints each object as `key: value` lines (multi-line strings indented, scalar arrays comma-joined, nested objects as dotted keys); a row report prints its header block, then one block per row; not combinable with `--get`, `--template`, `--lines` or `-q` |
| `relaxed_refusals` | `--rows` naming the row field of a row report is a no-op, `--header` on a single object returns it, and `--template` with `--select` is allowed, the selection extended with each template path it does not cover |
| `items_get_multi` | `items get <FILE> <ID>[,<ID>...]` — several ids print an array of rows in the order given; one id prints the bare row |
| `list_grep` | `--grep <REGEX>` on `items list`, `backlog list` and `tasks list` — case-insensitive match over the verb's default text fields, or over the fields named by repeated `--grep-field` |
| `reconcile_counts` | `backlog reconcile` emits a `counts` map carrying all seven bucket keys, zero included |
| `toml_records` | a `.toml` path on a payload flag (`--ndjson`, `--json`) is read as a record file, so prose needs no JSON escaping |
| `tasks_update_batch` | `tasks update --ndjson <SRC>` — one patch per row, every row in one write; the envelope is `{ok, results:[...]}` |
| `backlog_triage_batch` | `backlog triage --ndjson <SRC>` — one transition per row, all in one write or none; `--dry-run` is accepted only with `--ndjson` |
| `backlog_get` | `backlog get <ID>[,<ID>...]` — the stored row only, with no relations or evidence listing |
| `backlog_edit` | `backlog edit <ID>` with field flags, or `--ndjson` for a row per id — change any content field (`summary`, `area`, `kind`, `need`, `waits_on`, `problem`, `proposal`, `value`, `settled_by`, `tags`, `evidence`, `origin`, `flow`, `base_sha`) and `tier`; all rows apply in one write, or none |
| `backlog_next` | `backlog next [--tier T] [--fill]` — a read verb printing the ranked open rows in queue order, each with its `position`; `--fill` appends unranked open rows whose `need` is `ready` or unset, oldest-first; a `waiting` row is never printed |
| `backlog_focus` | `backlog focus <ID>... [--at K\|--remove\|--up\|--down]` — add rows to the per-row `focus` queue, drop them, or move one row a step; gaps are kept except when duplicates force a renumber |
| `backlog_tier` | `tier = lite\|deep\|human` on backlog rows, set by `backlog add` payloads and `backlog edit --tier` / `--clear-tier`, and used by `backlog next --tier` |
| `backlog_datetime_stamps` | new `backlog add` / `add-many` captures stamp `created` and `last_seen` as UTC `Z` datetimes; date-only rows still read, and a bare-date filter matches a datetime field by its date |
| `owned_store_guard` | the generic writers `set` and `set-json` refuse a verb-owned store (backlog, inputs, owners, tasks, plan, review) unless `--raw-store` is given |
| `backlog_check_batch` | `backlog check --ndjson <SRC>` — one `{summary,kind?,area?,evidence?,tags?}` probe per line, read against one load of the store; one `results` row per probe with its `verdict`, `fingerprint` and up to five `candidates` |
| `suggestions` | a mistyped subcommand or flag gets clap's `did you mean` hint; hidden aliases accept `read` for `parse`, `--as related` for `relates-to`, and `--id` / `--ids` beside the positional ids of `tasks show`, `tasks update`, `backlog show` and `backlog triage` |
| `review_store` | the `review` group over the review store, `.claude/flows/<SLUG>/review.toml` (`--slug`) or `.claude/review/<SCOPE>.toml` (`--scope`), exactly one per verb except `catalogue` and `schema`; `review run start` / `update` / `finish` mint, patch and close a run |
| `review_survey` | `review survey --run <U>` — evaluate the vocabulary's stack, diff and health detectors and record each true signal with the directories it matched |
| `review_cells` | `review plan --run <U> --propose` prints the default coverage map; `review plan --ndjson <SRC>` appends cells, and a replay matching the newest wave while all its cells are still `assigned` returns that wave with `unchanged: true` and mints nothing; `review cover <C>` records a cell's status and note and seals it |
| `review_add` | `review add --run <U> --cell <C> --ndjson <SRC>` — one cell's full finding set, validated against the field catalogue, routed to its verifier, superseding the cell's earlier unverified rows |
| `review_verdict` | `review verdict <F>` / `--ndjson <SRC>` — upsert a cited verdict on (finding, `--by`, `--seat`) |
| `review_resolve` | `review resolve --run <U>` — resolve each finding naming a `same_as` into a repeat, contested, reopened, regression or suppressed outcome |
| `review_digest` | `review digest --run <U>` for the orchestrator, `review list` / `show --for <ROLE>` role projections, and `review report --run <U> --out <PATH>` |
| `review_triage` | `review triage <ID>... --dismiss` / `--defer` / `--reopen` / `--park` / `--resolve` / `--backlog-ref` / `--convert` (with `--run <U>` to mint a finished run's replacement into a named open run), each prose flag with a `--<flag>-file` twin, and `--expect-status` compare-and-set |
| `review_stats` | `review stats` — yield, refute, audit and outcome rates per lens, probe or run, over one store or `--all`; writes nothing |
| `review_catalogue` | `review catalogue` — the merged lens catalogue's index; `--vocabulary`, `--owners`, and `--check` exiting 1 on a validation error |
| `review_schema` | `review schema finding\|cell-return\|verdict-return` — JSON Schemas built from the field catalogue |
| `review_apply` | `review apply <ID>... --slug <SLUG> [--user-accepted] [--dry-run]` — write the edits of open plan defect and cleanup findings through each target's own store, compare-and-set on `expect`; refuses question-tier and untiered rows, advisory-tier rows except one carrying `new` under `--user-accepted`, and user-tier rows or an approved plan without `--user-accepted`; prints `{ok, applied, already, skipped_stale}` and stamps each applied finding `resolved` with an `applied` table |
| `review_targets` | plan findings name a record in `target` (`task:<ref>.<field>`, `task:<ref>.spec.<field>`, `decision:D<n>.<key>`, `contract:C<n>.<key>`, `milestone:<id>.<field>`, `handover:H<n>.<field>`, `brief#<Section>`, `design/<file>.md#<anchor>`) with JSON-text `expect` and `new` and an optional `proof`; `review add` checks each against the current record, and a computed `tier` (`question`, `user`, `mechanical`, `cited` or `advisory`) is frozen when the finding settles open |
| `review_plan_outcomes` | `review stats --plan-outcomes` with `--slug` or `--all` — per plan-family run and in total, tier by disposition, user-veto rate, growth from applied edits, re-check yield and cost; `review stats --by model` groups audit overturns by the verifying role's model; writes nothing |
| `review_run_list` | `review run list --slug <SLUG>\|--scope <SCOPE> [--open\|--finished]` — the store's runs ordered by id, as `{ok, runs}` rows the output options act on; writes nothing |
| `plan_store` | the `plan` group over a flow's `.claude/flows/<SLUG>/plan.toml`, `docs/flows/<SLUG>/brief.md` and task store, each verb taking `--slug` |
| `task_status_parked` | `parked` in the task status vocabulary, for a row only a human can unblock; like `failed` and `deferred` it blocks its dependents in `tasks ready` |
| `tasks_ready_milestone` | `tasks ready --milestone <ID>` — every list keeps only that milestone's rows, while dependencies in other milestones still gate; an id the store does not carry is refused |
| `premise_probes_scoped` | `plan probes --task <N1,N2>` covers only those tasks' pending rows, and `--premises` emits an `after:<ID>` premise once task `<ID>` is `done` |
| `premise_probe_record` | `plan probes --record <CAPTURE> --premises` stores each premise's verdict on its `probe`: `holds` (exit 0), `fails` (non-zero) or `broken` (a breakage marker on stderr) |
| `plan_drift_uncommitted` | `plan drift --uncommitted` adds the working tree's modified and untracked paths as `uncommitted_files`, and each affected pending row lists its own under `uncommitted`; a path that a `done`, `in-progress`, `failed` or `parked` row with an empty `commit` also names affects no row, and paths under the flow's own directories are never listed |
| `plan_view_writes_build` | `plan view --for worker` and the human view print a `Writes build: yes\|no` line under each accept check, so a worker reads from the view whether it may run that check |
| `review_run_head` | `review run start --head <REV>` bounds a run at a descendant of `--base`, stored as its sha in the run's `head`; the survey's diff detectors and changed-line reads measure `base..head`, and `HEAD` when it is absent; `review run list` rows carry `head` and the `waves` derived from the run's cells |
| `review_run_show` | `review run show <RUN> --slug <SLUG>\|--scope <SCOPE>` — one run's `base`, `head`, `scope`, `depth`, `baselines`, `waves`, `agents`, `audit` and `signals`, each signal's `roots` limited to roots that meet a scope entry (under it, above it, or the repository root) with the rest counted in `roots_outside_scope`; an unknown run is `kind=not_found`; writes nothing |
| `review_ruled_out` | `review cover --ruled-out <SRC>` stores the sites a cell judged deliberate on the cell as `ruled_out` (`file`, a `symbol` or a `line`, `reason`; an entry with neither is refused); `review digest` lists other cells' findings on a matching anchor under `ruled_out_hits`, and the verifier and audit projections carry the matching rule-outs on each finding |
| `review_same_as_link` | `review resolve --run <RUN> --same-as <DUP>=<TARGET>` (repeatable) sets the duplicate's `same_as` and resolves the pair in the same call, refusing a self-link, a second target or a cycle; the envelope lists the pairs under `linked`, and `review digest` lists unlinked pairs from different cells on a matching anchor under `duplicate_candidates` |
| `tasks_finding_links` | the task store's `[[finding_links]]` table (`ref`, `store`, `fixes`, `settles`), written by `tasks add-many` from a row's `review_store`, `fixes` and `settles` keys, dropped by `tasks remove` and re-keyed by `tasks update --ref`; `plan view --for worker` prints the linked findings, read from their review store, under `## Findings` |
| `review_schedule` | `review schedule <ID>... \| --all --flow <SLUG> --milestone <ID>` — mint fix tasks in a flow's `tasks.toml` from open code and perf defect and cleanup findings, one task per group of findings whose edited paths overlap, each linked through `[[finding_links]]`, and mark each finding `scheduled` with `apply_flow` and `apply_task`; `--all` leaves out blocked findings, test removals and plausible cleanups, and a rerun finds a still-live linked task rather than minting again |
| `review_reconcile` | `review reconcile --flow <SLUG>` — move each finding scheduled into that flow by its task: `resolved` once the task is `done` with a `commit`, `open` (with an `apply: ` `reopen_reason`) when the task is gone, deferred, or a committed task only settles it; a retitled task is followed through its finding link |
| `review_anchor` | `review anchor <F>` — exit 0 when a finding's anchor holds in the working tree (a cleanup's `old`, as `review add` matches it; a defect's file and symbol), 1 when it does not; `--gone` asks that a `remove` cleanup's `old` occurs nowhere in its edit target; writes nothing |
| `review_reproduce` | `review reproduce --ndjson <SRC>` upserts reproduce verdicts (`gone`, `reproduces`, `unsettled`) into the store's `[[reproductions]]`, keyed on (finding, flow, milestone, round, by) and never moving a finding's status; `review reproduce-status <ID>... --expect <VERDICT>` exits 0 when each finding's current reproduction has that verdict |
| `review_stats_apply` | `review stats --apply` — per lens and kind, the applied findings `scheduled`, `resolved` and `reopened`, with each finding's current reproduction verdict, plus reproduction counts by verdict over every row and over each finding's current one, the blocked rate by `blocked_on` and the verifier-unblock rate per lens and per cell agent, and settle outcomes by tier, refuted and deferred; read from the store alone |
| `review_blocked_on` | a defect or cleanup that cannot be fixed as written names what it lacks in `blocked_on` (`decision`, `evidence`, `measurement`, `alternatives` or `design`) with its `blocked_*` detail fields; `review list --blocked-on <BLOCK>\|any\|none` filters on it, `review report` groups blocked findings by it, `review schedule` refuses a blocked finding other than one it can settle, and `review verdict --unblocks --fix-sketch <TEXT>` lets a verifier clear a block with a fix sketch |
| `review_settle` | `review schedule --settle-milestone <ID>` mints one settle task per evidence-blocked finding with no proposal; `review settle <F> --accept --tier <TIER> --fix-file <PATH>` / `--refute --citation <TEXT>` / `--defer --proposal <PATH>` records its outcome; a deferred proposal ages by the family's later runs, `review digest` lists it under `proposals`, and `review run finish` refuses while one is three runs old |
| `review_triage_answer` | `review triage <F> --answer-file <PATH>` records the user's answer to an open finding blocked on `decision` as `decision_answer`, clearing the block and keeping its options; `review schedule` binds the answer to the fix task as a constraint |
| `review_fix_files` | a defect or cleanup finding may carry `fix_files`, at most 8 repo-relative paths the fix edits or creates beyond its anchor, test files included; `review schedule` adds them to the minted row's `files`, groups findings by the widened set, counts it for the lite rule, and writes each path absent from the working tree to the row's `file_notes` as `(new)` |
| `review_addressed` | `review triage <F>... --addressed <TEXT>` (or `--addressed-file <PATH>`) resolves plan findings the author fixed by hand, storing the text as `resolution` and the changed targets as `addressed` (`--targets <T>,...`, defaulting to each finding's own `target`; a finding with neither is refused, and the whole set lands or none does); a reopen clears it, `review stats --plan-outcomes` counts such rows as `author-addressed`, and `review recheck-targets --run <RUN>` prints `{run, targets}`, the sorted distinct `applied.target` and `addressed` entries of the run's findings |
| `review_digest_with` | `review digest` prints `duplicate_candidates` and `ruled_out_hits` as counts; `--with duplicates,ruled-out` prints the named arrays in full under the same keys |
| `review_add_dry_run` | `review add --dry-run` runs every check the write runs against the store as loaded and prints `{ok, dry_run, run, cell, findings, superseded, refused}` with no ids minted, writing nothing; cell-return `findings` entries carry `same_as: true` when the row names one; `review cover` cuts a note or `--ruled-out` reason over its cap, ending `…(+K)`, and reports `note_truncated` / `reasons_truncated` |
| `review_reproduce_checker` | a reproduction may be recorded `by = "checker"`, beside `verifier` and `orchestrator` |
| `accept_run_by` | an `accept` entry may carry `run_by` (`worker`, `gate`, `look` or `covered`) and, with `covered`, `covered_by`, the exact command of one gate of the row's milestone; the effective owner is `run_by`, else `worker` for `writes_build = false` and `gate` otherwise; only a `worker` check is probed, `plan check` reports `plan/accept-owner-invalid` and `plan/accept-cover-unknown`, and the worker view prints a `Run by:` line under each check |
| `reproduce_status_milestone` | `review reproduce-status --flow <SLUG> --milestone <ID> --expect <VERDICT>` selects the defects that the milestone's fix rows link, in place of positional ids, and passes when they link cleanups alone; `review schedule` gives each fix row that is not a `remove` cleanup one gate-owned milestone check of that form |
| `gate_probes` | a milestone may carry `gate_probes`, set with `plan milestone add\|update --gate-probe '<GATE> :: <PROBE>'`; `plan probes --emit --gates` prints one line per probe and `plan probes --record <CAPTURE> --gates` stores `holds`, `fails` or `broken`; `plan check` reports `plan/gate-probe-unknown` for a probe whose gate is gone |
| `plan_emit` | `plan emit launch-args\|gate-list\|reproduce-units --slug <SLUG> --milestone <ID>` print the milestone Workflow's args with their hash, the gate's command list, and the reproduce check's launches, which cover defects alone, built from the stores and writing nothing; `plan run start --tasks <N1,N2>` stores the ids a launch dispatched |
| `agents_audit` | `agents audit --transcripts <DIR> [--pattern <REGEX>]...` prints `{agent, command}` rows for the Bash commands in a launch's `agent-*.jsonl` transcripts that match a pattern, by default those [agents.md](../claude/skills/tomlctl/references/agents.md#agents-audit) lists; writes nothing |
| `plan_emit_lane_check` | `plan emit lane-check --slug <SLUG> --milestone <ID>` reports the uncommitted paths outside the latest `implement:<ID>` run's lanes and every task-store write beyond a worker's `status` and `agent`, from the `[[changes]]` trail and the `store_digest` `plan run start` records on the run; `plan emit launch-args` also takes `--max-compile-parallel <N>` |
| `plan_emit_commit_paths` | `plan emit commit-paths --slug <SLUG> --milestone <ID>` prints the changed files a milestone's rows name, for its commit |
| `effect_mark` | a gate command or accept check can carry an external-effect mark, and `plan emit gate-list` reports the marked commands under `held` |
| `plan_run_gate_blocks` | `plan run gate --blocks` records a gate's results from the verification agent's blocks without retyping them |
| `milestone_schedule` | `plan emit schedule --slug <SLUG>` prints each milestone's state and the milestone `/implement` runs next; `plan milestone add\|update --after <ID>` and `update --clear-after` order a milestone after an earlier one; `plan check --milestone <ID>` keeps findings on that milestone and its upstream rows; after approval `plan stage` keeps open `elaborate:<id>`, `cold-read:<id>` and `checkpoint:<id>` runs out of `blockers`; `plan emit launch-args` drops `need-not-committed:<task>`; the lane check leaves out milestones deferred when the run opened |
| `snapshot_plan_records` | `tasks snapshot` also carries each task's spec, the plan's milestones, its changes and its plan keys |
| `plan_run_records` | `plan run notes`, `plan run gate` and `plan run report` read and record a milestone run's notes, gate result and report |
| `plan_run_visual` | `plan run visual --accept` records the user's acceptance of a failed visual pass in the plan store |
| `plan_close` | `plan close --slug <SLUG>` marks a flow whose milestones are all done and committed, empty or dropped, `complete`, drops it from the active-flow registry, and warns about review findings and backlog claims still open on it |
| `authored_files` | the library's `authored_list` and `authored_read` list and read the authored files under a flow's directory |
| `agent_usage` | the agent record carries a `usage` table of the token counts a hook payload reported |
| `review_finding_read` | the library's `review_finding` reads a single finding row from a review store |
| `decision_class` | a plan decision may carry `class` (`structure`, `look`, `ux`, `cost`, `vocabulary`, `architecture`, `compromise`) via `plan decide`; `plan gate` groups agent-assumed decisions by it |
| `ui_look` | milestones carry `ui_states` and `ui_controls` (`plan milestone add\|update --ui-state/--ui-control/--clear-ui`), an accept entry may be `run_by = "look"` with `states`, `plan emit gate-list` prints `visual`, and `plan check` reports the UI classes |
| `inputs_plan_ledger` | `inputs` reads and writes the plan ledger the implement engine uses to ask the user its questions |
| `plan_request` | the `plan request` group records a running worker's requests for a file or a spec correction, and the lane check reads the grants they produce |
| `generated_config` | `.claude/generated.toml` declares generators and their outputs; `plan check`, `plan emit gate-list` and the worker view read it |
| `review_propose_kinds` | `review plan --propose` slices by kind, applies the signal-evidence and changed-with-tests rules, and takes `--context-free` and `--reserve` |
| `review_plan_ceiling` | `review plan` append refuses cells past the run's ceiling unless `--over-ceiling-file` directs an override, recorded in the run's `ceiling_overrides` |
| `review_escalations` | `review escalation record` stores a wave's escalations on their cells and `review escalation fix` mints a finding blocked on evidence from one |
| `review_stats_yield` | `review stats` reports per-class audit counts and `--yield` reports what repeat-pass and context-free cells add beyond the first pass |
| `gate_base_rerun` | a gate failure is rerun at the milestone base commit to tell a pre-existing failure from a new one |
| `gate_accept` | a gate still failing after the last round can be recorded as accepted by the user |
| `gate_list_after_round` | `plan emit gate-list` narrows the gate to what a fix round could affect |
| `worker_build_check` | a worker may run its own reproducing check, with the view naming which checks build |
| `baseline_gates` | gates are run on the unchanged tree to record a baseline for comparison |
| `launch_args_builds` | the launch arguments mark which tasks run builds |
| `handover_blocks` | a handover can block a task from starting until a user-supplied input is done |
| `drift_affected_decisions` | `plan drift` names the decisions a changed record affects |
| `run_note_sources` | a run note records the outside sources a worker verified |
| `review_plan_digest` | `review` reads a plan digest so edits made after the re-check can be re-reviewed |
| `plan_decide_new` | `plan decide --new` refuses a row carrying `id`, and `plan decide` prints the ids it `updated` |
| `review_schedule_tasks` | `review schedule --max-findings <N>` splits an overlap group of more than N findings (default 10) into fix tasks ordered by `needs`, and `--dry-run` lists each task it would mint once under `tasks`, off the per-finding rows |
| `path_folder_entries` | a folder entry in a task's `files` owns every file beneath it in `plan drift`, `plan emit lane-check`, `plan emit commit-paths`, request holders and `plan check`, and a gate round is never carried forward over a folder the milestone owns |
| `lane_check_preflight` | `plan emit lane-check --preflight` checks the tree before a run, and lane-check reports an edit under the flow's docs outside `notes/run/` as out of lane |
| `gate_blocks_strict` | `plan run gate --blocks` refuses an outcome line it cannot place, and a normal round missing any of its commands, naming the line or the command |
| `plan_records_new` | `plan contract --new` and `plan handover set --new` refuse a row carrying an existing id |
| `handover_reopen` | `plan handover reopen` reopens a handover marked done, recording why |
| `run_report_include` | `plan run report --include audit,handovers,ignored` builds those rows from the stores, and a re-record of the same run replaces its report |
| `tasks_show_auto_with` | `tasks show` adds the `--with` section a requested `--select`, `--get`, template or `--rows` path lives in, and `--omit` of a section name is satisfied |
| `header_fallback` | a row report reads a requested path from its header without `--header` when no row carries it and no `--where*` or `--limit` is given |
| `tasks_update_echo` | `tasks update` accepts a spec printed by `tasks show --with spec`, its recorded probes included, and still refuses a forged probe |
| `tasks_update_dry_run` | `tasks update --dry-run` prints what would change and leaves the store untouched |
| `review_same_as_advisory` | an advisory linked by `same_as` settles with its target |
| `review_schedule_constraint` | `review schedule --constraint <GLOB>=<RULE>` appends a rule to each minted task holding a matching file |
| `tasks_show_ref` | `tasks show` takes a task's `ref` or `task:<ref>` in place of its id |
| `capabilities_require` | `capabilities --require <name>[,<name>...]` prints `{"ok":true}` when every name is an advertised feature or subcommand, and otherwise exits 1 naming each missing one and `cargo xtask install tomlctl` |
| `gate_metadata` | a gate run records its scope, rerun template and owed commands, and a gate entry may declare its lock file |
| `gate_narrow` | a fix round's gate run is narrow, rerunning only the failed tests and the fix rows' own checks, and is never read as a passed gate |
| `gate_reap` | `gate run` starts a command in a named job or session, and `gate reap` ends everything it started and removes a declared lock whose holder is dead |
| `gate_base` | `gate base add` provisions the base tree without installing anything, and `gate base remove` unlinks it and removes the worktree |
| `review_apply_digest_refresh` | `review apply` refreshes the plan digest after the edits it writes |
| `review_converted_from` | a finding converted from an advisory records the advisory it came from in `converted_from` |
| `review_apply_picks` | `review triage --picks` recording the user's apply picks on the run as `apply_picks`, which `review run list` and `run show` print |
| `plan_request_writes` | `plan request` records the writes a granted request allowed |
| `report_tracked_stores` | a run report records whether the project tracks its flow stores in git |
| `plan_emit_commit_notes` | `plan emit` prints the run-note lines a commit body may claim |
| `plan_next` | `plan next` prints the orchestrator's next step for the flow |
| `gates_config` | `.claude/gates.toml` maps a wrapped gate command to its runner and declares a gate's tier, named-files and fix forms, rerun template and transient patterns |
| `gate_runner` | one runner module recognises each test, format and lint command and gives its narrow and rerun forms and its log and report readers |
| `gate_extract` | `gate extract` reads a gate log's summary, failed and passed ids, and `gate rerun` fills a rerun template with them |
| `gate_run_list` | `gate run-list` runs a whole gate's run directory in tier order, with transient retries, narrow reruns of failed ids and fix forms |
| `gate_base_overlay` | `gate base add --overlay` brings ignored files into the base tree, checks every declaration before the worktree exists, and reuses one tree per repository under the cache directory |
| `plan_gate_proofs` | `plan emit gate-list` proves accept checks from a suite gate's passed ids instead of running them, and orders the list by tier |
| `plan_task_check` | `plan task-check` runs one task's own checks through the list runner and records what passed |
| `plan_view_latest_holder` | the worker view shows a task's spec in full through a shared file only when that task is the file's latest earlier holder |
| `plan_request_declared_configs` | a `plan request` writes item may target a declared project config, such as `.claude/gates.toml`, though a `.sha256` sidecar sits beside it |
| `flow_tracking` | a project can keep every flow and tomlctl file out of git, chosen once through the flow tracking setting |
| `commit_paths_stage` | `plan emit commit-paths` prints `stage`, the paths to stage for the commit `--for` names |
| `audit_ref` | each `audit` entry of `plan run report` carries a `ref`, `<agent>:<hex>`, and an `--ndjson` `audit` row naming that `ref` overrides the entry |
| `drift_stale_stamps` | `plan drift` reports commit stamps that no longer match the history |
| `milestone_before` | a milestone can be inserted before another in a running plan |
| `gate_resume` | `gate run-list` keeps the credit for what passed in a stopped or timed-out run and resumes from it |
| `gate_progress` | a running gate publishes its progress in a machine-readable feed |
| `transient_scope` | a transient pattern judges only a failure whose runner parsed no failed test id, and a `[[gate]]` entry's own `transient` patterns apply to that command alone |
| `rerun_budget` | a failed command's reruns are bounded by a budget, so a long failed test is not rerun to the same failure |
| `dotnet_proofs` | dotnet VSTest and MTP reports prove accept checks and flag flaky tests |
| `wrapper_runners` | a wrapper command that runs several runners is read as each of them |
| `narrow_owned` | a narrow list follows the milestone's current gates and attributes ownership of its ids |
| `closing_run` | a passing narrow fix round that covered every failed command closes the milestone |
| `task_expected_s` | an `accept` entry of a task's spec can carry `expected_s`, the whole seconds its check is expected to take, which `plan emit gate-list` carries as the entry's `expected_s` |
| `plan_progress` | a running milestone publishes its progress in a machine-readable feed |
| `plan_drain` | a running milestone can be asked to drain without killing tasks mid-edit |
| `review_flow_bounds` | a review run can be bounded by a flow's range |
| `report_kept_transcripts` | `plan run report --include audit` reads each implement run's transcript directory from the file its launch kept in the git-ignored run directory |
| `backlog_rows` | backlog rows in the `defect`, `debt`, `direction`, `question` and `unsorted` kinds, with `problem`, `proposal` and `value` fields, a `need` of `ready`, `decision`, `investigation` or `waiting`, and the `parked` status |
| `backlog_seen` | `backlog seen <ID>` (or `--ndjson`) — record that a known item was met again: raises `seen_count`, refreshes `last_seen`, adds evidence and tags, and indexes the wording it was met under |
| `backlog_directions` | `backlog triage --take` and `--park`: take an open or parked item, park an open one, `--reopen` returns any other; `backlog check --kind direction` also lists the open, parked and dismissed directions on the same ground |
| `backlog_touching` | `backlog list --touching <PATH>` (repeatable, whole path components), `--need <N>` and `--unsorted` |
| `milestone_serves` | `serves` on a milestone naming the success criteria it meets; `plan check` reports a milestone that serves none and `plan gate` prints each with its goal, support, state and defer reason |
| `milestone_drop` | `plan milestone drop` removes a milestone |
| `review_unreviewed` | `review run start --flow-bounds --unreviewed` — bound a run to the flow's commit stamps no finished run of the same family covers |
| `plan_checkpoint` | `plan checkpoint` prints what a checkpoint between milestones would rest on, computed from the stores and git with no threshold; `plan next` names the oldest open checkpoint run under `checkpoint`, as `{milestone, step, session}`, or `null` |
| `gate_standing` | a milestone's standing of what its gate still owes: held commands and unjudged proofs, which route `plan next` to `gate` and a failed run to `gate-fix` |
| `handover_review_edits` | review may write handover edits, always as the user's call |
| `ui_describe` | a milestone's `ui_describe` map, written by repeatable `--ui-describe 'NAME :: TEXT'` and carried by `plan emit gate-list`'s `visual` object |
| `relative_transcripts` | transcript paths in `agents.toml` are written relative to the session's transcript directory and resolved on read; `cargo xtask migrate-transcripts` rewrites old rows |
| `audit_read_paths` | `agents audit --read-path` reports each read of a barred path by a `Read`, `Grep`, `Glob` or Bash tool use; the default audit also reports a copy of the tree or a build target outside the repository, and reads a heredoc fed to a shell |
| `agents_guard` | `agents guard` denies a tree copy or a barred read from a PreToolUse hook, and `agents audit --read-prefix` reports a recursive search rooted at or above a barred location |
| `owners` | `owners add` / `remove` / `list` — the project's `.claude/owners.toml` record of which file or directory holds the one implementation of a concern; `owners list --touching <PATH>` keeps the entries bearing on a path |
| `finding_owner` | a finding may carry `owner` and `owner_concern`, and `review reconcile` appends the owner record entry when it resolves one |
| `plan_spec_no_precedent` | `plan check` warns `plan/spec-no-precedent` on a `lite` or `deep` task that names no precedent, in an unapproved plan, in a milestone an open `elaborate:<id>` run holds, or on a row added after approval that no worker has started |
| `review_flow_at` | the catalogue's `apply_when` key `flow_at` makes a lens owed a cell or a waiver on a flow-bound code run at that depth and above |
| `review_flow_base` | a finder's assignment on a flow's run carries `flow_base`, the commit the flow's work started from |
| `survey_test_lines` | a health signal's `test_lines` detect key also raises it on test lines per 1000 production lines |
| `launch_conflicts` | each task `plan emit launch-args` prints carries its `title` and the ids of the dispatched tasks whose files overlap its own (`conflicts`) |
| `tasks_owner_notes` | `tasks update` stamping a done row's commit records an owner for each file noted `(owns: <concern>)` |
| `plan_next_duplicates` | `plan next` names the step `duplicates` once, before the first gate run of a milestone of more than one task, until a `duplicates:<id>` run is finished or skipped |
| `capture_check` | `capture check --dir <DIR>` judges what a UI capture command wrote: `faults` of the capture, `breaks` of the screen and `evidence` that blocks nothing, exiting 1 on a fault or a break; `--state` names the states that must be there and `--must-fit` those that must fit their window; `--against <DIR>` names an earlier capture and adds `unchanged` to the report |
| `design_home` | `design show [--path <PATH>]...` prints the project's `.claude/design.toml` with the grade that holds for the paths, or `{"declared": false}`; `design passages` prints passages of its documents and `design looks` lists the looks written outside its tokens; `design check` exits 1 when something it names, a passage included, is not there, or the table of parts does not match the part files |
| `plan_surfaces` | a milestone may hold its surfaces as `[[milestones.surfaces]]`, written by `plan surface set` and `remove` and printed by `plan surface list`, in place of `ui_states`; a row's spec may name the one it builds as `surface`. A binary without this drops both at its next write |
| `plan_run_look` | `plan run look` records what the user said of a milestone's finished surfaces as a `[[look]]` in the plan store, and a run note's block may list `new_patterns`, which a binary without this reads as malformed |
| `plan_critique` | `plan critique open` lays out a surface's round for a critic who is not told which candidate is new, `plan critique read` joins its notes into what blocks, which build to keep and what to do next, and `plan critique score` counts a critic's notes on the stored test pairs against their answers |
| `other_version` | `plan next` prints `surfaces`: for each surface with a version saved, which one landed, which other the user may still pick and which round judged the landed one last; and `plan run look` takes the answer `other-version`, a word a binary without this refuses to read in a plan store |
| `plan_page` | `plan page --kind directions` or `finished` writes `.implement-runs/<slug>/pages/<milestone>-<kind>.html`, one file that loads nothing, showing a milestone's drawn directions beside today's screens or its finished surfaces beside what they replace |
| `plan_duplicates` | `plan run duplicates` stores what became of every duplicate a check or a survey named as a `[[duplicates]]` row of the plan store, and `plan duplicates` prints the figures drawn from those rows and the folders a larger cleanup is due for |
| `run_note_reuse` | a run note's block may list `[[provides]]` and `[[reuse]]` entries, which `plan run notes` records on the attempt; a binary without this reads them as a malformed block |
| `precedent_use` | a `precedent` entry opens with its use (`call`, `extend`, `follow` or `none found:`), `plan check` reports `plan/precedent-no-use` and `plan/extend-outside-files`, and `review schedule` fills the entry from a finding's `owner` |
| `plan_view_usable` | the worker view of `plan view` carries a `What you can use` section: what the tasks it needs and its done milestone siblings provide, the unfinished neighbours planned beside it, and the recorded owners closest to it in words |
| `plan_next_beside` | `plan next` prints `beside`, the checks to settle together with `step`, which is then `reproduce` or `settle` |
| `owner_symbol` | an owner record entry may name its function, type or heading as `symbol`, and `owners list` prints `symbol` and `stale`, which marks an entry whose file or symbol is gone |
| `run_note_owns` | a `[[provides]]` entry of a run note may name the concern it answers as `owns`, which picks the `symbol` a commit stamp records for that owner; a binary without this leaves out a `[[provides]]` entry that carries `owns` and records the rest of the block |
| `plan_view_planned` | the worker view's `What you can use` section lists `Planned beside this task`: the closest unfinished rows of the milestone that can run beside the task |
| `request_accept_check` | a `plan request` change item may name an accept entry as `accept` and give its corrected command as `check`, which `plan task-check` runs once granted |
| `minted_precedent` | `plan check` raises the precedent warnings on a row added after approval that no worker has started, outside deferred milestones |
| `duplicates_own` | a duplicate may carry `own`, saying the checked change wrote a copy of it, and `plan duplicates` counts a milestone's own shipped copies when every duplicate says |
| `milestone_size` | `plan duplicates` prints each milestone's `size`, the lines and files its stamped commits changed, `null` when git or the stamps cannot give it |
| `checkpoint_direction` | `plan checkpoint` prints `direction`: when the direction of the work left was last agreed, what has changed since in the milestones not yet begun, and how many departures and items touch nothing left |
| `checkpoint_work_left` | `direction.left` in `plan checkpoint` lists the ids of the milestones not yet begun, whether or not a direction was ever agreed |
| `recheck_milestone` | `review recheck-targets --milestone <ID>` prints the plan records a small review of one milestone covers, and a plan-family run started with `recheck_milestone` digests those records and never counts as the review of the plan |
| `brief_request` | a new brief opens with `## Request`, the user's own words; `plan check` reports it when its heading stands empty, and an edit to it is the user's |
| `premises_standing` | `plan probes --record --premises` stores the `tree` digest each verdict was taken on, and `plan next` and `plan emit launch-args` ask for a new run only of a premise whose verdict does not stand on the tree as it reads now |
| `reproduce_defects_only` | the reproduce launches of `plan emit reproduce-units` and `review reproduce-status --flow --milestone` cover the defects a milestone fixes and never its cleanups |
| `directions_run` | an open run of step `directions:<id>` holds up nothing after approval, in `plan stage` and `plan next` |
| `critique_not_blind` | `plan critique read` and `score` print `not_blind`, and `plan critique open` prints `version` |
