Status: done — the 16 cut-verb test files are gone with their mod lines, and every remaining test that drove a cut verb now seeds its fixture directly or goes through a kept verb.

```toml run-note
files_touched = [
  "tomlctl/tests/it.rs",
  "tomlctl/tests/common/mod.rs",
  "tomlctl/tests/clusters.rs",
  "tomlctl/tests/flow_ensure_artifact.rs",
  "tomlctl/tests/flow_envelope.rs",
  "tomlctl/tests/flow_find_plans.rs",
  "tomlctl/tests/flow_init.rs",
  "tomlctl/tests/flow_record.rs",
  "tomlctl/tests/flow_stale.rs",
  "tomlctl/tests/render_progress_log.rs",
  "tomlctl/tests/review_export.rs",
  "tomlctl/tests/review_sync.rs",
  "tomlctl/tests/tasks_import.rs",
  "tomlctl/tests/tasks_render.rs",
  "tomlctl/tests/tasks_train.rs",
  "tomlctl/tests/items_dedupe.rs",
  "tomlctl/tests/id_minting.rs",
  "tomlctl/tests/items_id_prefix.rs",
  "tomlctl/tests/agent_contract.rs",
  "tomlctl/tests/doc_writes.rs",
  "tomlctl/tests/field_flags.rs",
  "tomlctl/tests/in_process.rs",
  "tomlctl/tests/integration.rs",
  "tomlctl/tests/integrity_guards.rs",
  "tomlctl/tests/items_dry_run.rs",
  "tomlctl/tests/last_updated_stamp.rs",
  "tomlctl/tests/payload_toml.rs",
  "tomlctl/tests/store_guard.rs",
  "tomlctl/tests/sweep.rs",
  "tomlctl/tests/updated_stamp.rs",
  "tomlctl/tests/output_trim.rs",
  "tomlctl/tests/flow_list.rs",
  "tomlctl/tests/review_runs.rs",
  "tomlctl/tests/review_stats.rs",
]

[[tangential]]
kind = "debt"
area = "tomlctl/tests/fixtures"
summary = "tests/fixtures/render/*, tests/fixtures/tasks/house-plan.*, tests/fixtures/context.toml and tests/fixtures/ledger.toml are no longer read by any test, and tomlctl/.gitattributes still pins render/* and tasks/* to LF for the deleted golden tests"
why = "dead fixtures and a stale attributes stanza for verbs that no longer exist; this task's files did not include them"

[[tangential]]
kind = "debt"
area = "tomlctl/src/fields.rs"
summary = "fields::build's `base` parameter is now always None: its one live caller, review run update's flag_fields, passes no JSON base, so the flags-merge-over-json path has no integration coverage and no live caller"
why = "the merge path survives only as dead weight once items add and items update were cut"

[[tangential]]
kind = "annoyance"
area = "tomlctl/src/payload.rs"
summary = "the record-file refusal for a top-level key beside [[record]] rows still advises `--defaults-json / --set`, and io.rs claim_stdin's message still lists --ops, --defaults-json and `--summary -`; no kept verb carries --ops or --defaults-json"
why = "user-facing errors point at flags the CLI no longer has"

[[tangential]]
kind = "debt"
area = "tomlctl/src/integrity.rs"
summary = "refuse_crlf_stamp's non-.toml pass and lone-CR pass were covered only through integrity refresh; the CRLF refusal itself is still covered through flow doctor --fix in flow_doctor.rs, but integrity.rs has no unit tests for the other two branches"
why = "a regression in the lone-CR or non-toml handling would no longer fail a test"

[[tangential]]
kind = "question"
area = "tomlctl/src/tasks"
summary = "`tasks add --slug <slug>` on a flow with no tasks.toml creates the store, and the flow directory, without complaint"
why = "noticed while reseeding in_process.rs; probably intended, but a typo in --slug silently creates a new flow's store"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 93"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^common::/) | test(=every_test_file_is_a_module_of_this_binary)'"
result = "pass"
```

## What changed

**Deleted, with their `mod` lines in `tests/it.rs`:** clusters, flow_ensure_artifact,
flow_envelope, flow_find_plans, flow_init, flow_record, flow_stale, render_progress_log,
review_export, review_sync, tasks_import, tasks_render, tasks_train, items_dedupe, id_minting,
items_id_prefix. Each one tested only a cut verb.

**Reseeded or trimmed:**

- `common/mod.rs`: `refresh_sidecar` is now `pub`, so a test can stamp a sidecar without the cut
  `integrity refresh`. Dropped `TOMLCTL_NO_DEDUP_ID` from the in-process overlay keys and from their
  test, since the product no longer reads it. Fixed the `tasks_context` doc comment, which named the
  cut `flow init`, `import-plan`, `render` and `check --plan`.
- `in_process.rs`: the stdin-through-`-` case now goes through `tasks add-many --ndjson -`. The
  env-overlay case now overlays `TOMLCTL_ROOT` on a `tasks add` instead of `TOMLCTL_NO_DEDUP_ID` on
  `items add`, and watches both roots' stores.
- `review_runs.rs`: the removed-run-id case deletes U2 from the store directly, then refreshes the
  sidecar, instead of calling `items remove --raw-store`.
- `flow_list.rs`: the good flow's sidecar comes from `common::refresh_sidecar`.
- `output_trim.rs`: the omit-a-finding's-detail case now runs on `tasks check` over a two-row cycle.
  Findings are matched by class, because that fixture also raises a `checkpoint/orphan-task`
  warning. `tasks check` is a row report, so the omit path is `detail`, not `findings.*.detail`.
- `updated_stamp.rs`: dropped the `array-append` case and its header mention.
- `review_stats.rs`: the store fixture had F13 and F14 at `status = "exported"`, which the store
  schema now refuses, so every test in the file failed to load its fixture. They are now `open` and
  no longer carry the export fields, and lens counts are unchanged. Dropped the v1 review ledger
  fixture, the two `--outcomes` tests and the calibration's v1-wontfix assertion. The `--apply`/v1
  test became a check that a store with no apply links reports no apply outcomes.
- `items_dry_run.rs`: kept the `set` and `set-json` dry-run cases. The missing-file dry-run case now
  runs on `set`. Every `items` and `array-append` case is gone.
- `doc_writes.rs`: dropped the three `array-append` cases.
- `field_flags.rs`: rewritten around `review run update`, now the only verb with
  `--set`/`--set-json`/`--set-file`. It covers a `--set-file` prose round trip on a dotted key, a
  single-field `--set`, a key given twice, `--set-json KEY=@file` with BOM and CRLF plus both
  bad-JSON errors, and the refusal when no flag is given.
- `agent_contract.rs`: `@file` now goes through `set-json --json @…`. The pipe idiom and
  `@`-prefixed NDJSON go through `tasks add-many`. A missing `@file` goes through `set-json`. The
  second-stdin refusal uses two `--set-file KEY=-` on `review run update`. The two
  `find-duplicates --tier` cases are gone.
- `integrity_guards.rs`: dropped the four `integrity refresh` cases. The CRLF-value case now writes
  through `set` and checks that the file holds no CRLF and its sidecar verifies. The writer set for
  the `--verify-integrity` refusals is now `set`, `set-json` and `tasks add --file`.
- `last_updated_stamp.rs`: the stamping now goes through `set-json`, a `tasks add` on a task store,
  and `set --no-stamp`. The no-op case is a same-value `set`. The dedupe-skip, id-prefix and
  v1-review-ledger bootstrap cases are gone.
- `payload_toml.rs`: the record-file cases now use `tasks add-many`, covering prose, CRLF, a syntax
  error, a single `[record]` table and a top-level key, each refusal leaving the store
  byte-identical. The one-object case uses `set-json --json @one.toml`. Dropped `--ops` and
  `--defaults-json` (only `items` had them) and the `flow record` case.
- `store_guard.rs`: the generic writers are now `set`, `set-json` and `set-json --json -`.
- `sweep.rs`: kept the three top-level `sweep` cases. Replaced the `items sweep` cases with one that
  checks `.claude/` stays out of the hits by default.
- `integration.rs`: rewritten whole. The kept parts are the get/parse reader parity (sidecars from
  `refresh_sidecar`), the `--pluck --raw` advice, the whole `items list` query suite, the settings
  shape, auto-mkdir under and outside `.claude/`, the `--allow-outside` stray file and the
  capabilities check. Lock contention now races two `set` processes, and sidecar coverage now goes
  through `set-json`. The `created` envelope (true on create, false on an existing file, a no-op
  leaving bytes and sidecar unchanged, envelope-only signalling) and `--no-create` now go through
  `set`. Dropped next-id, every `items apply` case, the `items add-many` and `array-append` cases,
  the `integrity refresh` cases and the `mutate_doc_plan` created cases.

## Notes

- `tests/it.rs` is also in the siblings list, because row 64 holds it for the `tasks_corpus`
  mention. I edited only the deleted modules' `mod` lines, each with a small Edit, and left the
  `tasks_corpus` doc comment and filter for row 64.
- `plan_refusals.rs` (not this task's file) still runs `tasks render`, `import-plan`, `batches`,
  `train` and `check --plan`, but only to check that each is refused. The accept check's regex does
  not match it.
- The orphaned fixtures and `.gitattributes` stanza are outside this task's files, so I left them.
  They are in the tangential block.
