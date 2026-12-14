Status: done — items.rs split into items/mod.rs (kept plumbing), items/ledger.rs (ledger verbs) and items/ndjson.rs, every crate::items:: path unchanged

```toml run-note
files_touched = ["tomlctl/src/items.rs", "tomlctl/src/items/mod.rs", "tomlctl/src/items/ledger.rs", "tomlctl/src/items/ndjson.rs"]

[[deviations]]
what = "next_id_number, items_next_id_in, validate_id_prefix, refuse_supplied_id, with_leading_id, mint_row_id and the id_high_water helpers stay in mod.rs; ledger.rs holds items_next_id, items_infer_and_next_id and compute_apply_mutation_minting, which call them"
why = "items_append_minted, which the detail keeps in mod.rs and review/store, review/export and flow/record call, mints through mint_row_id -> items_next_id_in -> next_id_number. Putting next_id_number in ledger.rs would make kept plumbing depend on the file milestone D deletes"
means = "detail: next_id_number goes to items/ledger.rs"

[[deviations]]
what = "items_add_value_to, add_value_to, DedupId, items_update_value_to, items_remove_from, defaults_base, merge_row_over_base, add_many_with_dedupe, AddManyOutcome and SkippedRow stay in mod.rs; the add/update/remove verb wrappers (items_add_to, items_update_to, compute_*_mutation, items_add_many, items_add_many_with_dedupe) go to ledger.rs"
why = "the kept apply pipeline (compute_apply_mutation_with) and items_append_minted run through these funnels, and MutationPlan.skipped holds SkippedRow. The three calls from kept code into ledger code (apply_dedup_id_on_add, apply_dedup_id_on_update twice, find_dedupe_match) are written as ledger:: paths so milestone D can find and trim them"
means = "detail: add, add-many, update, remove go to items/ledger.rs"

[[deviations]]
what = "items_fingerprint (the tier-B digest verb) moved to ledger.rs; parse_apply_ops moved to ndjson.rs"
why = "items_fingerprint is used only by the items dispatch and belongs with the dedup_id helpers; parse_apply_ops is an NDJSON parser built on parse_ndjson_lines. The detail names neither"
means = ""

[[deviations]]
what = "test fixtures led() and dedupe_fixture() stay in items::tests as pub(super), and ledger's tests import them; a mod.rs test that used a ledger symbol moved to ledger.rs"
why = "items_append_minted's test (kept) and the find_dedupe_match tests (ledger) share dedupe_fixture; keeping the fixtures in mod.rs leaves the mod.rs tests compiling once ledger.rs is deleted"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 2"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"
```

## What changed

- `tomlctl/src/items.rs`: moved to `tomlctl/src/items/mod.rs` (plain `mv`), then trimmed by the edits below.
- `tomlctl/src/items/mod.rs`: keeps get, the `apply` pipeline (`StalePolicy`, `StaleOp`, `items_apply_parsed_to_opts`, the indexed and linear op paths, `compute_apply_mutation(_with)`, `GuardedPlan`), `MutationPlan`, `items_append_minted` and its minting helpers, `record_id_high_water`, and the shared add/update/remove funnels. Declares `mod ledger; mod ndjson;`, re-exports `STATUS_COMPANIONS` with `pub use` (as `lib.rs` re-exports it) and every ledger and NDJSON symbol a caller names with `pub(crate) use`. The three calls into the ledger's `dedup_id` hooks and `find_dedupe_match` are spelled `ledger::...`. The module header gained four lines describing the split.
- `tomlctl/src/items/ledger.rs`: the `dedup_id` kill switch and the hooks (now `pub(super)`), `merged_fingerprint`, `items_fingerprint`, `items_add(_to)`, `find_dedupe_match` and `narrow_toml_field`, `AddOutcome`, `items_add_value_with_dedupe_to`, `items_update(_to)`, `items_next_id`, `items_infer_and_next_id`, `items_add_many`, `array_append`, `MintedPlan` and `compute_apply_mutation_minting`, `compute_remove_mutation(_recorded)`, `compute_backfill_mutation`, `items_add_many_with_dedupe`, `compute_add(_many)/update/array_append_mutation`, `is_terminal_status`, `STATUS_COMPANIONS`, `status_companions`, `DispositionError` and `Item`, with their unit tests.
- `tomlctl/src/items/ndjson.rs`: `parse_ndjson`, `parse_apply_ops`, `parse_ndjson_lines`, `numbered_lines`, `parse_ndjson_objects`, `parse_ndjson_batch`, the `NDJSON_*` constants and the `row_*` helpers, with their four tests.

Function bodies and doc text were moved verbatim. A sorted-line diff of `git show HEAD:tomlctl/src/items.rs` against the three new files shows only the new headers, imports, re-exports, visibility changes, `ledger::` call paths, two section-comment lines and one rewording ("invariance above" lost its "above"). No caller file was edited. The task check passed all seven checks, including the `items::` unit tests and workspace clippy, and needed no format fix. By hand, `cargo clippy --all-targets` showed only two dead-code warnings, both in `tomlctl/src/flow/doctor.rs`, a sibling's file.
