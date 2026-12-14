Status: done — the v1 items verbs, array-append, integrity refresh, the dedup module and the ledger facade's v1 half are cut; the task check passes

```toml run-note
files_touched = [
  "tomlctl/src/items/ledger.rs",
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/clusters.rs",
  "tomlctl/src/orphans.rs",
  "tomlctl/src/items_sweep.rs",
  "tomlctl/src/dedup.rs",
  "tomlctl/src/ledgers.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/integrity.rs",
  "tomlctl/src/fields.rs",
  "tomlctl/src/anchor.rs",
  "tomlctl/src/capabilities.rs",
  "tomlctl/src/cli/dispatch/items.rs",
  "tomlctl/src/cli/types/items.rs",
  "tomlctl/src/cli/dispatch/doc.rs",
  "tomlctl/src/cli/dispatch/tests/store_guard_gate.rs",
  "tomlctl/src/backlog/ids.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/dispatch.rs",
  "tomlctl/tests/library_facade.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/json.rs",
  "tomlctl/src/inputs.rs",
  "tomlctl/src/flow/active.rs",
  "tomlctl/src/output.rs",
  "tomlctl/src/items/ndjson.rs",
]

[[deviations]]
what = "Kept the generic add/update/remove op pipeline in items/mod.rs (items_apply_parsed_to_opts, apply_single_op, apply_op_indexed) and stripped only its dedup_id hooks and ledger wording"
why = "compute_apply_mutation_with is the engine of the kept backlog facade writes (ledgers::write_guarded). Narrowing it to update-only ops would be a larger refactor of shared code with no outcome gain; its add and remove branches are still compiled and tested code, not dead code"
means = "Delete code only the cut verbs reach"

[[deviations]]
what = "items_append_minted now appends directly, with no defaults/dedupe layer, and AddManyOutcome carries only `ids`"
why = "Its one caller, review/store.rs mint, reads only `ids`. `added` and `skipped_rows` were read only by the cut items add-many arm, so they would have become dead fields"
means = ""

[[deviations]]
what = "Also deleted io.rs stamp_baseline, stamped and canonical_key (with its unit test), beyond the three io.rs helpers the request named"
why = "Once the cut verbs were gone, clippy reported them unused: only items add/update/remove/apply and items sweep/clusters/orphans reached them. io.rs was a granted path"
means = ""

[[deviations]]
what = "anchor.rs shrinks to symbol_regex and its tests; Anchor, AnchorAt, parse and files_of are deleted"
why = "review/anchor.rs calls only symbol_regex; the rest served items sweep, clusters and orphans"
means = ""

[[deviations]]
what = "fingerprint_hex moved into backlog/ids.rs as a private fn, with its pinned-digest test"
why = "backlog/ids.rs is its only caller now that dedup.rs is gone; the implementation hashes and truncates the same way, and the moved test pins the same digests"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/convert.rs"
summary = "walk_json_path, str_field, i64_field and i64_field_json have no caller left after the items/dedup cut, and clippy warns that they are dead"
why = "Their only callers were in the deleted items/ledger.rs and dedup.rs; convert.rs was not in this task's files"

[[tangential]]
kind = "debt"
area = "tomlctl/src/sweep.rs"
summary = "The FileLines::line method in sweep.rs has no caller left (a clippy dead-code warning) now that items sweep is cut"
why = "items_sweep.rs was its only user; sweep.rs was not in this task's files"

[[tangential]]
kind = "debt"
area = "tomlctl/src/items/mod.rs"
summary = "SkippedRow's row and matched_id fields are never read (a clippy warning): backlog/add.rs builds them, but output only counts MutationPlan.skipped"
why = "Making `skipped` a count would also need an edit to backlog/add.rs, which this task does not hold"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/types/shared.rs"
summary = "Doc comments on ReadIntegrityArgs, WriteIntegrityArgs and StampArgs still name items next-id, items orphans, items sweep --update, array-append and the items writers"
why = "These now describe verbs that no longer exist, and --help shows part of that text"

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/mod.rs"
summary = "The module doc still lists emit_dry_run_plan, which this task deleted from output.rs"
why = "The doc comment names a function that no longer exists"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 55"
result = "pass"
```

## What changed

- **Deleted files.** `dedup.rs`, `clusters.rs`, `orphans.rs`, `items_sweep.rs` and `items/ledger.rs`. Their `mod` lines are gone from `lib.rs`, and the `items/mod.rs` re-exports and the ledger hooks are gone with them.
- **CLI surface.**
  - `cli/types/items.rs` keeps only `List` and `Get`; `OnStale` is gone.
  - `cli/types/cmd.rs` loses `ArrayAppend`, `Integrity` and `IntegrityOp`.
  - `cli/dispatch.rs` loses `integrity_dispatch`, those two match arms and the `strict` wiring.
  - `cli/dispatch/items.rs` is now the `list` and `get` arms only.
  - `cli/dispatch/doc.rs` loses `array_append`.
  - The store-guard gate test checks `set`, `set-json` and any future `items` writer, without the old `sweep` allowlist.
- **Ledger facade.** `ledgers.rs` keeps the backlog half only, as D27 says. `LedgerRef` has the single variant `Backlog`, and `read`, `with_borrowed_doc`, `FACADE_WRITE`, `restore`, `RestoreRow` and `set_backlog_tier` remain. `LedgerKind`, the `Flow`, `Scope` and `File` variants, `scopes`, `transition`, `classify` and their vocabularies are gone. `lib.rs` drops the `STATUS_COMPANIONS` and `LedgerKind` exports and `ledger_scopes`, `ledger_transition` and `ledger_classify`; the doc comments that pointed at `ledger_transition` now point at `ledger_restore`.
- **Integrity.** `IntegrityOpts.strict` is removed. `refresh_sidecar` stays, since `json.rs` and the `flow` group still call it; only its verb is cut.
- **Capabilities.** `DupTier`'s `tier` row leaves `ENUM_VALUES`, along with its use in `enum_values_match_value_enum_variants`. FEATURES and SUBCOMMANDS are untouched: they belong to task 63.
- **Small edits.** `fields.rs` drops the `items update` mention from the `--set` help. `anchor.rs` and `backlog/ids.rs` are as the deviations above describe.
- **items/mod.rs.** Add and update no longer stamp `dedup_id`. `compute_apply_mutation` is `#[cfg(test)]`. The comments and error wording that named cut verbs are reworded. The unit test for `items_append_minted` is rewritten so it no longer uses the dedupe fixture.
- **tests/library_facade.rs.**
  - Deleted: the review, optimise and plan-review cases (`ledger_scopes`, every `ledger_transition` and `ledger_classify` case).
  - Rewritten against the backlog: the read, missing-file, `ledger_restore_many` and mismatched-root cases.
  - Left alone: STORE, RECORD and the snapshot cases, which belong to task 57.

## Request Q9

All six paths were granted:

- `tomlctl/src/io.rs`: dropped `strict: false` and deleted the dead stamping, plan-write and canonical-key helpers.
- `tomlctl/src/json.rs`, `tomlctl/src/inputs.rs` and `tomlctl/src/flow/active.rs`: dropped `strict: false`.
- `tomlctl/src/output.rs`: deleted `emit_dry_run_plan` and fixed the doc comments that named the cut verbs.
- `tomlctl/src/items/ndjson.rs`: deleted `parse_apply_ops`.

## Checks

The last task-check run passed all 21 checks, including both forward accept checks and the `library_facade` nextest run. The workspace clippy warnings left come from files this task does not hold:

- `convert.rs`, `sweep.rs` and the `SkippedRow` fields, recorded as tangential above.
- `tasks/mod.rs` and `tasks/import_plan.rs`, which are task 57's.
- `glimpse`.

The integration tests that drive the cut verbs through the binary (`items_dry_run.rs`, `integration.rs` and others) are task 93's, and they will fail at the gate until it lands.
