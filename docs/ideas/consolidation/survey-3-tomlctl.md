# Survey 3: tomlctl crate, v1 removal and v2 consolidation

Surveyed 2026-12-14, read-only, on `main` at 450c9be0 with an uncommitted working tree (8 modified files in plan/emit, gate-fix etc.), against installed tomlctl 0.31.0.

How this was built:
- **Survivor set.** The commands `apply-v2 backlog backlog-clear commit implement-v2 optimise-v2 plan-v2 review-plan-v2 review-v2 test-bootstrap`, every agent except `flow-bootstrap`, `implement-lite`/`implement-deep` and `verification`, every skill except `flow-contract-*` (kept: `-task-store`, `-user-inputs`, `-showcase-bundle`) and `skills/tomlctl`, all Workflows, and `plugins/question-guard`. 183 files.
- **v1 set.** The 9 v1 commands, the 4 v1 agents and the 18 cut `flow-contract-*` skills. 33 files.
- **Other.** `glimpse/src`, `scripts/`, `.githooks/`, `xtask/`, `.claude/skills/`.
- **Counting.** Counts are files that match `\b<group> <verb>\b`. Each survivor hit on a v1 verb was then read by hand.

## 0. Totals

- **Source.** `tomlctl/src` is 167,244 lines, unit tests included.
  - Whole-file cuts come to **15,060 lines**, listed in §2.
  - Partial cuts inside kept files are estimated at **~9,000 lines** (items.rs, the flow REVISE modules, tasks schema/update/remove/check/snapshot, the review store fields, ledgers, cli types and dispatch).
  - The source total is therefore **~24k lines (~14%)**.
- **Integration tests.** `tomlctl/tests` is 92,155 lines.
  - Whole-file cuts come to **~9,600 lines** (16 files plus `flow_init.rs`).
  - Partial cuts are estimated at **~6,000 lines** (integration.rs, library_facade, capabilities `--help` snapshots, output_options, the flow_doctor/flow_resolve remnants, tasks_graph/tasks_write/tasks_snapshot, items_dry_run).
- **Fixtures.** `fixtures/tasks/` (4 files) and `fixtures/render/` (4 files) go. `fixtures/ledger.toml` and `fixtures/context.toml` go once integration.rs is rewritten. `gate_replay/`, `gate_runner/` and `review_replay/` stay.
- **Capabilities.** 30 of the 259 features go (§4). No surviving carrier's `capabilities --require` list names any of them, so no carrier pre-flight breaks.

## 1. Verb table

The callers column covers who still calls each verb after the cut. `docs` means only `claude/skills/tomlctl/references/*` mentions it, and `test` means only tomlctl's own tests do.

### Top level

| verb | callers after cut | verdict |
|---|---|---|
| `parse` | docs only | KEEP (cheap generic) |
| `get` | commit-conventions (detection.md, runbook), documentation-conventions, review-plan-v2.md (reads `context_path plan_path`, a markdown-mode leftover) | KEEP |
| `set` | none (v1 only) | KEEP as a generic writer (user listed `set`); no survivor uses it |
| `set-json` | none | KEEP with `set` or CUT; no caller |
| `validate` | flow-contract-task-store recovery recipe | KEEP |
| `array-append` | none (v1 rollback_events only) | **CUT** |
| `capabilities` | 6 survivor pre-flights | KEEP, prune the feature list (§4) |
| `sweep` | 10 survivor files (review lenses, engines) | KEEP |
| `integrity refresh` | flow-contract-task-store §recovery only | CUT, as the user listed. Consider keeping it as the store-repair primitive the migration (§6) can use |
| `blocks verify` | It is the Rust mirror of `scripts/verify-shared-blocks.sh` (manifest `scripts/shared-blocks.toml`), checked by `skills.rs::blocks_verify_agrees_with_shell_gate`. `plan/gate/record.rs` also imports the `blocks` module. The lumina-only `verify-plan-story-blocks.sh` is plain shell and never calls it | KEEP, not lumina-only (see §9) |

### items

| verb | callers after cut | verdict |
|---|---|---|
| `items list` | implement-v2-engine drain-leftovers.md and apply-rows.md (`--array attempt` on plan.toml, `--array finding_links/changes` on tasks.toml), agents | KEEP |
| `items get` | plan-worker-*, plan-investigator, research-* (canon block) | KEEP |
| `items apply` | no real survivor (flow-contract-user-inputs "request" maps to a v1 ledger op; review-plan-v2.md only explains the old mapping) | KEEP as a generic writer (user listed it), drop the ledger semantics (status companions, dedup_id) |
| `items add`, `add-many`, `update`, `remove`, `next-id` | none, v1 ledgers only | **CUT**. They embed ledger semantics: dedup_id auto, status companions, R/O/P prefixes, `last_updated` |
| `items find-duplicates`, `fingerprint`, `orphans`, `sweep`, `clusters`, `backfill-dedup-id` | none | **CUT** |

### flow

| verb | callers after cut | verdict |
|---|---|---|
| `flow list` | plan-v2-engine (SKILL, open-and-challenge, fanout-check.sh), apply-v2-engine, glimpse (`flow_list_matching`) | KEEP |
| `flow tracking` | plan-v2-engine, review-v2-engine, implement-v2-engine finish.md, gate/plan internals | KEEP |
| `flow active` | plan-v2 approve.md (registry message), backlog-capture seed recipe (v1-style, see notes) | KEEP. `plan approve` upserts the registry |
| `flow resolve` | commit.md (`--branch`), **review-v2-engine stage 0 via the envelope** (§7.1) | REVISE: drop plan_path/markdown/staleness logic |
| `flow doctor` | plan-v2 carrier, plan-v2-engine SKILL and elaborate.md (`--slug`) | REVISE: drop execution-record, ledger, PROGRESS-LOG and plan_path checks |
| `flow envelope` | **review-v2-engine SKILL.md stage 0 step 3** (via the v1 `flow-contract-flow-context` skill, `--command review/optimise/review-plan`) | CUT after the review engine is rewritten to resolve its slug another way |
| `flow init` | backlog-capture "Seed flows" and /backlog promote (markdown stub in `plansDirectory`, v1 path), .claude/skills/adopt-flow-registry | **CUT the CLI verb**. Keep `flow::init` as an internal (plan open calls `init_flow`, `deregister` and `bootstrap_plan_store`), drop its execution-record seeding |
| `flow record` | **plan-v2-engine approve.md step 6** (status-transition entry) | CUT, with approve step 6 removed (§8 Q1) |
| `flow render-progress-log` | **plan-v2-engine approve.md step 6** | CUT (same) |
| `flow find-plans`, `stale`, `ensure-artifact` | none | **CUT** |

### json

| verb | callers after cut | verdict |
|---|---|---|
| `json get` | implement-v2-engine gate.md (progress-file watch loop) | KEEP. backlog.md also reads `plansDirectory` with it, which goes with the seed flows |
| `json set`, `unset` | none | KEEP (generic group, user listed it). No caller |

### backlog

The whole group is KEEP: `add add-many check list show get relate triage edit next focus reconcile cluster compact evidence`. Callers are /backlog, backlog-capture, backlog-clear, the engines and glimpse (`backlog_triage`, `_set_tier`, `_focus`, `_focus_plan`, `BACKLOG_TIERS`, `BACKLOG_MANAGED_FIELDS`, `BacklogTriage`).

REVISE the edges that assume v1:
- `reconcile --adopt` reports `render_needed` and tells the caller to run `tasks render`.
- `/backlog` Step 3 runs `tasks render --check`.
- `triage --promote --to` is combined with `flow init` seed flows. `plan open --from <B-ids>` is the v2 equivalent.

### tasks

| verb | callers after cut | verdict |
|---|---|---|
| `tasks list`, `show`, `update` | ~30 to 37 survivor sites | KEEP. update.rs and remove.rs branch on `is_v2_flow` in 6 places, so collapse to the v2 branch |
| `tasks add`, `add-many` | plan-v2-engine elaborate.md, implement-v2-engine apply-rows.md and visual.md; review schedule calls internals | KEEP |
| `tasks ready` | implement-v2-engine run-milestone.md (`--checkpoint <id>`) | KEEP |
| `tasks edges` | review lens check acceptance-contradiction.md | KEEP |
| `tasks closure`, `remove` | prose mentions only (requests.md, replan.md, finish-reentry.md) | KEEP (cheap graph verbs). Verify the engines want them |
| `tasks check` | plan check calls `tasks::check` internally, review-surveyor store-check | REVISE: drop `--plan` (render drift) and the policy classes from parse_policy |
| `tasks snapshot` | glimpse (`snapshot_if_changed`, `SNAPSHOT_INPUTS`) | REVISE: drop `record` (execution-record join), `policy`, `plan_path` and the context fields from the document |
| `tasks import-plan` | review-v2-engine stage 0 step 6 (plan family, markdown mode), review-plan-v2.md, store-check.md (`--dry-run`); several agents name it only in prohibition lists | **CUT**. Markdown mode is dropped |
| `tasks render` | /backlog Step 3, store-check.md | **CUT** |
| `tasks batches` | flow-contract-task-store doc only | **CUT**. The snapshot's `layers` covers the Kahn rounds |
| `tasks train` | flow-contract-task-store doc only | **CUT** (v1 commit trains) |

### agents

| verb | callers after cut | verdict |
|---|---|---|
| `agents record` | hooks, plus glimpse in-process `record_agent` | KEEP |
| `agents audit` | implement-v2-engine report path | KEEP |
| `agents list` | docs only | KEEP (cheap) |

agents/correlate.rs has a regex that hard-codes `review-ledger`, `optimise-findings`, `plan-review-findings` and `review-v2` (line 268): REVISE it.

### inputs

All verbs KEEP: `list add ack handle withdraw answer`. Callers are implement-v2-engine questions.md, /backlog and glimpse (`inputs_*`).

REVISE `inputs::LEDGERS = ["review","optimise","plan-review","backlog","plan"]` (inputs.rs:58). Drop `optimise` and `plan-review`, and decide whether `review` now names the review store (§8 Q5). inputs.rs also borrows `ledgers::with_borrowed_doc`; move that helper to io.

### review

| verb | callers after cut | verdict |
|---|---|---|
| run, survey, plan, cover, add, verdict, resolve, reproduce, reproduce-status, list, show, anchor, digest, recheck-targets, report, triage, settle, escalation, apply, stats, schedule, reconcile, catalogue, schema | review-v2-engine, apply-v2-engine, implement-v2-engine, plan-review-lead, the review agents, Workflows | KEEP, then RENAME the store and commands (§5) |
| `review sync-v1` | **review-v2-engine SKILL.md stage 0 step 4**, measurement.md, plan-flow.md, review-plan-v2.md | **CUT**, and delete stage 0 step 4 |
| `review export-v1` | apply-v2-engine mentions only | **CUT** |
| `review stats --v1` (the `v2_ref` join, stats.rs:58) | — | CUT the flag |

### plan

The whole group is KEEP: `open decide contract handover request run milestone check view task-check probes stage next progress drain gate approve drift emit`. RENAME only the strings listed in §5.

Two REVISEs:
- `plan open` refuses a v1 flow (open.rs:121, store.rs:450-468). With no v1 flows that refusal is dead.
- `plan approve`'s printed "Bare v1 carriers will now pick this flow…" block lives in approve.md, not the binary.

### gate

| verb | callers after cut | verdict |
|---|---|---|
| `gate run`, `run-list`, `reap`, `base` | implement-v2-engine | KEEP |
| `gate extract`, `rerun` | docs only; meant for gates.toml rerun templates | KEEP (v2-generation surface) |

## 2. Module table

Line counts are `wc -l` and include in-file unit tests.

### Whole-file CUT

| path | lines | depends-on / used-by |
|---|---|---|
| clusters.rs | 603 | `items clusters` only. Uses anchor and union_find |
| orphans.rs | 351 | `items orphans` only |
| items_sweep.rs | 1113 | `items sweep` only. Uses items `compute_apply_mutation`, sweep, anchor |
| dedup.rs | 1008 | items add/update/find-duplicates/backfill. **Keep `fingerprint_hex`** (~30 lines) for backlog/ids.rs, moving it into backlog/ids or io |
| flow/envelope.rs | 171 | `flow envelope`; the review-v2 engine depends on it (§7.1) |
| flow/find_plans.rs | 461 | also referenced from io.rs (shared enumerate helper); trim io |
| flow/stale.rs | 166 | used by flow/resolve and time.rs; cut with resolve's staleness |
| flow/ensure_artifact.rs | 401 | used by flow/doctor |
| flow/render_progress_log.rs | 764 | `flow render-progress-log` |
| flow/record.rs | 483 | `flow record`. Imports items `items_append_minted` |
| flow/record_schema.rs | 875 | `RecordType`; used by cli/types/flow.rs and the skills.rs `skill_states_the_enforced_contract` gate |
| flow/record_path.rs | 186 | `execution_record_path`; used by tasks/import_plan, init, ensure_artifact |
| flow/artifacts.rs | 119 | doctor/init/resolve artifact list (ledgers, record, PROGRESS-LOG) |
| tasks/import_plan.rs | 2484 | `tasks import-plan`; the only user of tasks::update internals from outside |
| tasks/render.rs | 1314 | `tasks render` |
| tasks/parse_policy.rs | 762 | import/render/train/check. **Move** `CHECKPOINTS_VALUES`, `GRANULARITY_VALUES` and `ORIGIN_VALUES` out of it, or drop them with `[policy]` |
| tasks/parse_tasks.rs | 1790 | import/render only |
| tasks/batches.rs | 89 | `tasks batches` |
| tasks/train.rs | 257 | `tasks train`. Uses union_find and parse_policy |
| tasks/snapshot_record.rs | 340 | snapshot's execution-record join (`record`, commit trains) |
| review/export.rs | 838 | `review export-v1`. Uses `ledgers::LedgerKind` |
| review/sync.rs | 485 | `review sync-v1`. Uses `items::status_companions` |

Subtotal: **15,060** lines.

### REVISE (shrink inside a kept file)

| path | lines | what goes / note |
|---|---|---|
| items.rs | 4996 (~2440 non-test) | Goes: dedup_id on add/update, fingerprints, `find_dedupe_match`, next-id/infer-prefix, backfill, `status_companions`/`STATUS_COMPANIONS`/`is_terminal_status` (ledger vocab, exported to glimpse). Stays: ndjson parsers (`parse_ndjson*`, `row_*`) used by tasks, plan, backlog and review; `items_append_minted`, `record_id_high_water`, `array_append`, `compute_apply_mutation_with` (backlog/ledgers use `StaleOp`, `MutationPlan`). Estimate −2,000 |
| cli/dispatch/items.rs | 1154 | The dispatch arms of the cut items verbs. Estimate −700 |
| cli/types/items.rs | 518 | The args of the cut items verbs. Estimate −300 |
| cli/types/flow.rs | 379 | The envelope/doctor/init/record/find-plans/stale/ensure-artifact/render args. Estimate −250 |
| cli/types/tasks.rs | 560 | The import-plan/render/batches/train args and `check --plan`. Estimate −150 |
| cli/types/mod.rs | 600 | `FEATURES` (30 entries), the `SUBCOMMANDS` `array-append` entry, the help that names v2 |
| ledgers.rs | 793 | **The glimpse library surface.** `LedgerKind` (Review/Optimise/PlanReview), `ledger_read/scopes/transition/classify/restore` serve glimpse's v1 ledger browser. Keep `LedgerRef::Backlog`, `set_backlog_tier`, restore-for-backlog and `with_borrowed_doc`. Glimpse must drop its v1 views first (§7.3). review/catalogue.rs also uses `LedgerKind::categories` (§7.6) |
| flow/doctor.rs | 1894 | Keep slug, context and registry checks plus the v2 store checks; drop the artifacts, record, PROGRESS-LOG, ledger and plan_path containment checks. Estimate −1,000 |
| flow/resolve.rs | 1292 | Uses `tasks::markdown::sections` to see whether a plan declares tasks, plus staleness and plan_path. Keep `--flow/--branch/--path` resolution. Estimate −600 |
| flow/init.rs | 622 | Becomes an internal of plan open: drop `bootstrap_execution_record`, the `/tdd` sub-flow slug rule and the `--plan` markdown arg. Estimate −250 |
| flow/active.rs, list.rs, schema.rs, tracking.rs, dispatch.rs, mod.rs | 702 / 322 / 290 / 497 / 118 / 34 | KEEP. `FlowProjection` is used by backlog/target. tracking holds the run-dir names (§5) |
| tasks/markdown.rs | 369 | Keep `FenceState` (plan/view, target and check use it); `sections`, `replace_section` and `insert_section_*` go. Estimate −250 |
| tasks/schema.rs | 3333 | `[policy]`, `plan_path`, `last_import_refs`, `minted_refs` and `import_overrides` are import-only. Row fields `phase`, `phase_depth`, `heading_depth`, `deps_note` and `acceptance` are markdown-derived (§3.1) |
| tasks/check.rs | 1298 | Policy classes and the `--plan` drift path |
| tasks/update.rs (3018), tasks/remove.rs (699) | — | Collapse the `is_v2_flow` branches and the import-ownership (`import_overrides`) handling. Estimate −600 |
| tasks/snapshot.rs | 710 | Drop the `record`, `policy` and `plan_path` outputs and the execution-record and context reads |
| tasks/dispatch.rs | 488 | Drop the import-plan/render/batches/train arms and `refuse_v2_flow` |
| tasks/backlog_refs.rs | 519 | KEEP (plan/check uses it) |
| review/fields.rs | 2288 | `Exported` status, `LINK_FIELDS` (`exported_as`, `export_ledger`), markdown-mode plan rows (`plan_section`, `line`), `COMMANDS` values (§5) |
| review/store.rs, add.rs, stats.rs, resolve.rs, digest.rs, matching.rs, schedule.rs, query.rs | — | Exported/v1 handling, markdown-mode plan-family rows, store file names |
| review/catalogue.rs | 3192 | The `v1_category` frontmatter field and `BadV1Category` error (19 refs), plus the default root `skills/review-v2-lenses` |
| inputs.rs | 1277 | `LEDGERS` vocabulary; move `with_borrowed_doc` out of ledgers |
| agents/correlate.rs | 1278 | The v1 ledger filename regex |
| io.rs | 3889 | The shared flow enumerators for find_plans/doctor/resolve (io.rs:2064), plus the `flow::init` and `find_plans` references |
| anchor.rs | 184 | Only review/anchor.rs (`symbol_regex`) remains as a user. Keep, shrink |
| union_find.rs | 96 | KEEP (backlog/cluster) |
| convert.rs, payload.rs, output*, query*, fields.rs, json.rs, time.rs, invocation.rs, integrity.rs, store_guard.rs, sweep.rs, repo_*.rs, owner.rs, generated.rs, gates_config.rs, ui_capture.rs, blocks.rs, errors.rs | — | KEEP. All generic. store_guard names `review-v2` (§5) |
| lib.rs | 585 | Drop the `ledger_*` facade (or keep the backlog half), `STATUS_COMPANIONS`, `LedgerKind`, `RestoreRow`. In `SNAPSHOT_INPUTS`, drop `execution-record.toml` (and `context.toml` if the snapshot stops reading it) |

### KEEP unchanged apart from renames

`plan/**` (~28k), `gate/**` (~13.6k), `review/**` apart from the files above, `backlog/**` apart from the reconcile `render_needed` note, `agents/**` apart from correlate, `capabilities.rs` (718, the `--require` machinery).

## 3. Schema fields that exist for v1 only

### 3.1 tasks.toml (inspected `.claude/flows/v2-soak-fixes/tasks.toml`)

Every v2 tasks.toml still carries:
- `plan_path = ""` and `last_import_refs = []`.
- `[policy]`: `checkpoints = "milestones"`, `max_parallel`, `commit_granularity`, `origin = "plan"`, `note`. No `src/plan` or `src/review` code reads it; only snapshot echoes it and tasks/check validates it.
- Row fields `phase = ""`, `phase_depth = 0`, `heading_depth = 3`, `deps_note = ""`, `acceptance = ""`, the markdown `## Tasks` heading residue. `plan/view.rs:832` still prints "Dependency note" from `deps_note`.

Two things are live v2 and stay:
- `[[checkpoints]]` (id + rationale) is still the v2 milestone list. plan/milestone.rs and plan/view.rs read `store.checkpoints`, and `[[milestones]]` is the side table keyed by those ids. Row `checkpoint` = milestone id (`tasks ready --checkpoint`).
- `ref` is still the row key. It is now slugified from `title` by `tasks add`, and `finding_links` and `--ref` use it.

Dropping the dead fields is a schema change plus a data rewrite of 18 v2 tasks.toml files. The schema writer re-emits every field, so the only ways to drop them are a new `schema_version` or simply no longer emitting them, since unknown keys are already dropped on read. See §8 Q3.

### 3.2 Review store

- Status `exported`, link fields `exported_as` and `export_ledger`, and `v2_ref` on v1 rows.
- **Data still holds `exported` rows:** 29 in jiggly-exploring-robin (a v1 flow holding a review-v2.toml), plus 1 each in v2-verify-early and mid-run-requests and 11 matches in v2-apply (the last three counted by a looser match than `^status = "exported"`).
- Run `command` values must migrate: 28 × `review-plan-v2`, 6 × `review-v2` (§6).
- Catalogue entries carry `v1_category` (31 files under claude/ and .claude/review-lenses).

### 3.3 Flow context and registry

- context.toml `status` today: 55 `review`, 17 `in-progress`, 3 `draft`, 2 `complete`.
- Every v2 flow is `draft` or `in-progress`. **No v2 path ever moves a flow past `in-progress`.** Only the v1 carriers wrote `review` and `complete`.
- flow/resolve still treats `complete` specially (resolve.rs:871). See §8 Q2.
- `plan_path` in context.toml points at `docs/flows/<slug>/brief.md` for v2 flows.

### 3.4 execution-record.toml and PROGRESS-LOG.md

All 18 v2 flows carry them. The only v2 writer is plan-v2 approve.md step 6 (one `status-transition` row). `tasks snapshot` and glimpse read them. See §8 Q1.

## 4. capabilities

**Features that go (30):** `dedupe_by dedup_id_auto find_duplicates_across fingerprint backfill_dedup_id integrity_refresh flow_doctor? flow_init flow_ensure_artifact flow_envelope_build flow_stale flow_find_plans flow_render_progress_log flow_record flow_record_row_task tasks_import_plan tasks_batches tasks_render tasks_train items_sweep items_clusters orphans_instances review_sync_v1 review_export_v1 next_id_bare infer_prefix id_prefix apply_id_prefix agent_context update_ref`.
- `flow_doctor` stays if doctor is revised.
- Verify `update_ref`, `agent_context` and `reconcile_counts` before cutting them. `agent_context` was flow-bootstrap's and `update_ref` was the import-rename recovery.

**Subcommands that go:** `array-append`. Also `integrity`, if refresh is cut.

**Carrier pre-flights.** The six survivor files that call `capabilities --require` (apply-v2, implement-v2, plan-v2 and review-plan-v2 commands, review-v2-engine SKILL and plan-flow.md) require 109 distinct names, none in the cut list. `carrier_capabilities.rs` reads implement-v2.md and apply-v2.md **by file name**, so it must follow the carrier rename.

**Tests.** `tests/capabilities.rs` (2877 lines, `--help` snapshot suite) and `tests/output_options.rs` (2906 lines, a case per leaf verb) need every cut verb's case removed.

## 5. Rename inventory (`v2` literals)

There are 303 `v2` hits in `src` and 1,019 in `tests`.

Not renames:
- `tasks/schema.rs` (35 hits) and review/store.rs `holds_v2_rows` speak of **store schema version 2** (`v2_schema_version`, `holds_v2_keys`, "v2 store"). Keep those, or reword them as "schema 2".
- `cli/types/mod.rs:495` and `shared.rs:148` `KEY=V1,V2` are placeholders.

### Source literals to rename (non-test code first)

| file:line | literal | proposed |
|---|---|---|
| review/store.rs:53 | `STORE_FILE = "review-v2.toml"` | `review.toml` |
| review/store.rs:55 | `SCOPE_DIR = "review-v2"` | `review` (see §6, not `reviews`) |
| review/store.rs:59 | `RUNS_DIR = ".review-v2-runs"` | `.review-runs` |
| plan/store.rs:33 | `REVIEW_STORE_FILE = "review-v2.toml"` | share review/store.rs const |
| plan/lane.rs:44 | `REVIEW_STORE = "review-v2.toml"` | same (third copy of the name) |
| plan/emit.rs:554-557 | `.review-v2-runs`, `/review-v2.toml`, `.claude/review-v2/` | same (fourth copy) |
| plan/claims.rs:124 | `format!(".claude/flows/{slug}/review-v2.toml")` | same (fifth copy) |
| store_guard.rs:145,165 | `"review-v2"`, `"review-v2.toml"` | same (sixth copy) |
| flow/tracking.rs:32 | `RUNS_DIR = ".implement-v2-runs"` | `.implement-runs` |
| flow/tracking.rs:45,47,48 | exclude patterns `/.claude/review-v2/`, `/.implement-v2-runs/`, `/.review-v2-runs/` | new names; the local-mode `.git/info/exclude` block must be rewritten (§6) |
| review/fields.rs:343 | `COMMANDS = ["review-v2","optimise-v2","review-plan-v2"]` (validated on `run start --command`) | `review`, `optimise`, `review-plan`. Data migration needed |
| review/runs.rs:69 | help `review-v2\|optimise-v2\|review-plan-v2` | same |
| review/runs.rs:99, catalogue_cmd.rs:22, catalogue.rs:2261 | default catalogue root `skills/review-v2-lenses` | `skills/review-lenses` |
| review/query.rs:154,158,162 | `skills/review-v2-method/references/{finding-kinds,verifying,plan-records}.md` (printed to agents) | follow the skill rename |
| review/stats.rs:58,280; stats.rs:923 `"v2": g.mapped` | `--v1` help, scope dir walk, stats key | cut `--v1`; rename dir; drop the `v2` key with the v1 join |
| review/stats.rs:102, cli/types/review.rs:19 | help `.claude/review-v2/<SCOPE>.toml` | new dir |
| review/digest.rs:70 | help `.review-v2-runs/` | new dir |
| review/schedule.rs:60, review/reconcile.rs:39 | help "The v2 flow whose tasks.toml…" | "The flow…" |
| review/apply.rs:187, review/add.rs:507,512 | "…edit a v2 flow's records…", "`target` is required on a v2 flow" | drop "v2"; add.rs's v1/markdown branch disappears |
| review/export.rs, review/sync.rs | `v2_ref` | cut with the files |
| plan/stage.rs:29 | `"the /plan-v2 Review step, …"` | new carrier name |
| cli/types/plan.rs:587 (+2) | help names `.implement-v2-runs` | new dir |
| cli/types/shared.rs:118 | help "…inputs, review-v2) with this generic writer" | `review` |
| cli/types/cmd.rs (3) | group help "The v2 review store over `…/review-v2.toml`…bridge to the v1 ledgers", "The v2 plan…" | reword |
| lib.rs (2) | `review_finding` doc names `review-v2.toml`, "v2 review store" | reword |
| agents/correlate.rs:268 | regex alternation `…\|review-v2)\.toml` | `review` only |
| tasks/dispatch.rs (5), tasks/store.rs (2), tasks/update.rs (20), tasks/remove.rs (15), flow/doctor.rs (3), review/schedule.rs:240 | `is_v2_flow`, `refuse_v2_flow`, `v2` locals | collapse: every flow is a plan flow |
| plan/holders.rs, plan/request.rs, plan/run_report.rs, plan/gate/run_dir.rs, plan/schema_request.rs, gate/run_list.rs:1764 | `.implement-v2-runs/…` in unit tests | follow the const |
| plan/schema.rs:2127 | test `workflow: "plan-v2-investigate"` | follow the Workflow rename |
| plan/note_sources.rs:260,268 | `docs/ideas/v2-pipeline.md` (fixture text) | harmless |
| agents/record.rs:1337, correlate.rs:1075,1246 | `/implement-v2` and `review-v2.toml` in test transcripts | follow |
| review/catalogue.rs, stats.rs, tier.rs, bounds.rs, reconcile.rs:283, apply.rs:941, store.rs:1673-2044 | `review-v2` and `.claude/review-v2/t.toml` in unit tests | follow |

### cli/dispatch/tests

- **finding_classes.rs:29,32** (`PROSE`) names `claude/commands/review-plan-v2.md` and `claude/skills/review-v2-lenses/checks/store-check.md`. `DOCUMENTED` (line 16) names `claude/skills/flow-contract-task-store/SKILL.md`.
- **lint.rs:42,517** and **catalogue.rs:17** hard-code the `review-v2-lenses` path.
- **carrier_capabilities.rs:41-47** names `implement-v2.md` and `apply-v2.md`.
- **skills.rs:1646-1702** is the carrier table for review-v2, optimise-v2, review-plan-v2, plan-v2, implement-v2 and apply-v2 with the `v2-dialogue`, `review-v2-engine`, `plan-v2-engine`, `implement-v2-engine` and `apply-v2-engine` skills. skills.rs:1768 and 1826 hold engine names.

### Integration tests

- **Files to rename:** `tests/review_store_v2.rs` (and its `mod` line in it.rs).
- **Helpers:** `seed_v2`, `mark_v2`, `v2_fixture` and `v2_flow` (≈90 uses).
- **Path literals:** `.claude/review-v2/t.toml` (82), `review-v2` (57), `review-v2.toml` (40).
- **Fixtures:** `fixtures/review_replay/**` and `gate_replay/tasks.toml` may hold the store names; regenerate them.

## 6. Migration proposal

### Store rename

| from | to | note |
|---|---|---|
| `.claude/flows/<slug>/review-v2.toml` (+`.sha256`) | `.claude/flows/<slug>/review.toml` | No collision once v1 `review-ledger.toml` goes. Today 15 stores: 14 v2 flows plus jiggly-exploring-robin, a v1 flow whose history is discarded, so 14 to migrate |
| `.claude/review-v2/<scope>.toml` | `.claude/review/<scope>.toml` | **Not `.claude/reviews/`.** That is v1's flow-less ledger directory and holds 3 `[[items]]` ledgers in this repo, so a clone not yet cleaned would parse them as review stores. No flow-less store exists in this repo today |
| `.review-v2-runs/` | `.review-runs/` | absent here; tracked on purpose per memory |
| `.implement-v2-runs/` | `.implement-runs/` | git-ignored (`.gitignore:49-50`); transient, rename or delete |

### Content rewrites (targeted keys, not blind replace)

1. **Review stores:** `[[runs]].command` maps `review-v2`→`review`, `optimise-v2`→`optimise`, `review-plan-v2`→`review-plan`. This is **required**, because `run start` validates against `COMMANDS` and digest, stats and query filter by it.
2. **tasks.toml `[[finding_links]].store`:** `…/review-v2.toml` → `…/review.toml` (103 rows). This is **required**, because the reconcile, schedule and reproduce verbs open that path.
3. **Review stores:** settle findings still at `status = "exported"` (§8 Q4) and drop `exported_as` and `export_ledger`.
4. **Optional, historical:** rewrite the following, or leave them as history.
   - Review store cell catalogue bindings `path = "claude/skills/review-v2-lenses/…"`. These are re-read only by an open run, and none are open.
   - plan.toml `[[run]].workflow = "implement-v2-milestone"` (100), `plan-v2-*` (46), `agent = "plan-v2"` (16). These are free text with no validation.
5. **The tracking exclude block** in each local-mode clone's `.git/info/exclude`. Re-run `tomlctl flow tracking --set local` after upgrading, if `--set` rewrites the block idempotently; verify that.

### Sidecars

A sidecar is `<hex>  <basename>\n`, and the basename is embedded, for example `76fd…  review-v2.toml`. A plain `git mv` therefore leaves every renamed store's sidecar failing `--verify-integrity`, so each must be rewritten.

### Recommendation: a one-shot script, not a tomlctl verb

Write `scripts/migrate-drop-v2.sh` and delete it in the following commit. Per store:
1. `git mv` the store and its sidecar.
2. Apply the targeted `sed` on the exact `key = "value"` forms above.
3. Regenerate the sidecar with `(cd dir && sha256sum review.toml > review.toml.sha256)`. That format is byte-identical to tomlctl's and LF-safe.
4. Verify with the new binary, `tomlctl review list --slug <s> --verify-integrity` and `tomlctl tasks list --slug <s> --verify-integrity` over every flow, all in one commit with the renamed binary.

A tomlctl `migrate` verb would add a permanent verb (plus a capabilities feature and an output_options case) for a one-off, against the ruthless-cut decision. The trade-off: a script cannot use tomlctl's compare-and-set. That is acceptable because the migration runs attended on a quiescent tree.

The pre-commit hook's sidecar-vs-index check will catch any mismatch, provided store and sidecar are staged together.

## 7. Cross-area notes (non-obvious couplings)

1. **The v2 review engine depends on the v1 flow-bootstrap envelope.** review-v2-engine SKILL.md stage 0:
   - Step 3 invokes `flow-contract-flow-context` and builds `flow envelope --command review|optimise|review-plan` ("The envelope builder knows only the v1 names").
   - Step 4 runs `review sync-v1`.
   - Step 6 runs the `tasks import-plan` auto-import for the markdown plan family.

   The skills.rs carrier test **asserts** that review-v2, optimise-v2 and review-plan-v2 invoke `flow-contract-flow-context`, and that review-plan-v2 also invokes plansdirectory-prompt, plan-output-format and task-store. The engine needs a v2-native slug resolution (`flow resolve --flow/--branch` or an explicit slug) before `flow envelope` can be cut.
2. **plan-v2 approve still writes the v1 execution record.** approve.md step 6 runs `flow record --type status-transition` plus `flow render-progress-log`. `plan open` → `flow::init::init_flow` seeds execution-record.toml and tasks.toml and upserts then deregisters the registry entry. Cutting `flow record` means removing step 6 and the execution-record seeding together. glimpse's `SNAPSHOT_INPUTS` lists execution-record.toml and context.toml.
3. **glimpse is the biggest library consumer of v1 code.**
   - Read side: `LedgerKind`, `LedgerRef::{Flow,Scope,File}`, `ledger_read(_if_changed)` and `ledger_scopes`, which browse review-ledger.toml, optimise-findings.toml and plan-review-findings.toml.
   - Write side: `ledger_transition`, `ledger_classify`, `ledger_restore_many`, `STATUS_COMPANIONS`, `RestoreRow`.
   - The v2 store reaches glimpse only through `review_finding`, read-only.
   - Those ledgers must leave glimpse (or glimpse must gain review-store triage) before `ledgers.rs` and `LedgerKind` can be cut. `LedgerRef::Backlog`, `backlog_*`, `inputs_*`, `snapshot_if_changed`, `flow_list_matching`, `authored_*`, `record_agent` and `validate_slug` stay.
   - glimpse tests construct `LedgerRef::File("review-ledger.toml")` in view/items.rs, view/mod.rs, details.rs and app.rs.
4. **Backlog seed flows are a v1 path inside a surviving skill.** backlog-capture "Seed flows" and /backlog Step 2 and Step 3 do the following: write a markdown stub to `plansDirectory`, `flow init --plan`, `flow active remove`, `backlog triage --promote`, then `backlog reconcile --adopt` and `tasks render`. The v2 replacement is `plan open --from <B-ids>`. `backlog reconcile` still emits `render_needed`.
5. **Five, maybe six, copies of the review store filename** are spread across review/store.rs, plan/store.rs, plan/lane.rs, plan/emit.rs, plan/claims.rs and store_guard.rs. Consolidate them into one const during the rename.
6. **The catalogue validator borrows v1 ledger vocabulary.** review/catalogue.rs checks each lens's `v1_category` against `LedgerKind::categories()`. Cut the field from the catalogue schema and from all 31 catalogue files in the same change, or the catalogue gate (`catalogue_validates`) fails.
7. **The finding-class gate points at a v1 skill.** `finding_classes.rs::DOCUMENTED` names `flow-contract-task-store/SKILL.md`. If that skill is cut or renamed, the gate's table moves to `tomlctl/references/tasks.md` alone. The policy, import and render classes (`plan/override-held`, `policy/*`, …) leave both the source and the docs together.
8. **The execution-record contract test.** `skills.rs::skill_states_the_enforced_contract` reads `flow-contract-execution-record-schema/SKILL.md` against `flow::record_schema`. Cut both together.
9. **The pre-commit plan-corpus gate.** `scripts/gate-stamp.sh` step `plan-corpus` (`--test tasks_corpus -- --ignored` over `docs/plans/`) and `.githooks/pre-commit`'s `docs/plans/**` trigger go with `tests/tasks_corpus.rs`. CLAUDE.md's gate table and `.claude/gates.toml` (if it lists the step) need the edit too.
10. **No v2 flow ever reaches `complete`.** All 18 v2 flows are draft or in-progress. Once v1 is gone, nothing writes `review` or `complete`, and `flow resolve`, `flow list --status` and the registry keep every finished v2 flow live.
11. **Generic `items` survives mainly as an array reader.** The engines read plan.toml `[[attempt]]` and tasks.toml `[[finding_links]]` / `[[changes]]` through `items list --array`. Keep `--array` reading, and the ndjson parsers that tasks, plan, backlog and review share, when the ledger lifecycle is cut out of items.rs.
12. **`test-bootstrap` survives but requires `flow-contract-vet-research`,** a v1 flow-contract skill, in the skills.rs carrier table. Decide whether that skill survives, which is another area.
13. **Agents' prohibition lists name cut verbs.** `tasks import-plan --dry-run` and `tasks render` appear in review-surveyor, -sweeper, -verifier, plan-executor and store-check.md. After the cut, command_lint will flag them as unknown subcommands wherever they sit in a fenced or backticked `tomlctl` span.

## 8. Open questions for the user

1. **The execution record for v2 flows.** Cut `execution-record.toml` and `PROGRESS-LOG.md` entirely? That means deleting plan-v2 approve step 6, `flow record` and `flow render-progress-log`, `flow::init` seeding, the snapshot's `record`, and glimpse's input, and treating plan.toml approvals as the transition history. Or keep a minimal record?
2. **Flow completion.** Add a v2 transition to `complete` (a `plan` verb at the end of `/implement-v2`), or drop `context.toml` `status`/`review`/`complete` and the registry's notion of a live flow?
3. **Slimming the tasks.toml schema.** Drop `[policy]`, `plan_path`, `last_import_refs`, `minted_refs`, `import_overrides` and the row fields `phase`, `phase_depth`, `heading_depth`, `deps_note` and `acceptance` now, by rewriting the 18 v2 tasks.toml files in the same migration? Also merge `[[checkpoints]]` into `[[milestones]]`? Or defer that to a later schema pass?
4. **Findings still `exported`.** 29 sit in the discarded v1 flow and a few in v2 flows. Settle them to `dismissed` (or `resolved`) during the migration, given the open ones already have backlog items?
5. **inputs `--ledger` vocabulary.** Keep `review` as a name for the review store and drop `optimise` and `plan-review`? Or reduce it to `plan` and `backlog`?
6. **The flow-less review store directory.** Is `.claude/review/<scope>.toml` acceptable, rather than `.claude/reviews/`, which collides with v1 leftovers? And should the run dirs be `.review-runs/` and `.implement-runs/`, or one `.flow-runs/{review,implement}/`?

## 9. Archive with lumina

Scope update: lumina, the `lumina-story-blocks` plugin and `scripts/verify-plan-story-blocks.sh` are being archived.

**No tomlctl verb, module or test exists only for lumina, so nothing needs to be CUT for this reason alone.** Evidence (`rg -i lumina|plan-story|story-blocks` over `tomlctl/`):
- **No code dependency in either direction.**
  - lumina is its own workspace (`exclude = ["statusline", "lumina"]` in the root Cargo.toml) and does not link tomlctl.
  - `lumina/core/src/error.rs` and `export.rs` only mirror tomlctl's error envelope and atomic write in comments.
  - The plugin's `skills/mcp/SKILL.md` names tomlctl only in prose.
- **`blocks verify` is not lumina's.**
  - It mirrors `verify-shared-blocks.sh`, which stays.
  - `verify-plan-story-blocks.sh` is separate shell that tomlctl never calls and no tomlctl test runs.
  - `plan/gate/record.rs` uses `crate::blocks`.
- **Lumina strings in tomlctl are sample data only.** These are backlog `area` paths such as `lumina/server/tests/pty_readiness_probe.rs` in unit tests:
  - `src/backlog/{add,check,query,ids,compact,cluster}.rs`
  - `tests/backlog_{check_batch,write,read}.rs`, `tests/id_aliases.rs`, `tests/review_query.rs:109`
  - They don't touch the filesystem. Optional cosmetic rename only.
- **The replay fixtures are frozen snapshots.** `tests/fixtures/review_replay/u3/run.toml` lists `lumina/**` roots and `claude/plugins/lumina-story-blocks/skills/*` paths in a recorded `tracked.txt`/`run.toml`. The replay test reads the fixture files, not the live tree, so it stays valid after the archive. Keep.
- **`tests/tasks_corpus.rs:38` expects a `plan/files-malformed` finding in `docs/plans/lumina-vertical-slice.md`**, one of 24 lumina plans in `docs/plans/`. That file is already CUT in §2/§3 with the v1 plan import, so archiving lumina adds nothing here.
- **`skills.rs:1044`** (`skill_descriptions_under_spec_cap`) walks every `claude/plugins/*` directory generically, so removing the plugin needs no test change.

Edits outside tomlctl that go with the archive:
- `.githooks/pre-commit:12` runs `scripts/verify-plan-story-blocks.sh`; drop that line. The CLAUDE.md "Developer setup" paragraph names the verifier too.
- Root `Cargo.toml` `exclude = ["statusline", "lumina"]`: drop `"lumina"`. `tomlctl/Cargo.toml:45` has a comment citing lumina's dependency graph; drop the citation.
- `.claude/flows/lumina-*` (about 20 v1 flows) and `.claude/optimise-findings/lumina-db-repo.toml` go with the v1 history discard, not as a tomlctl change.
