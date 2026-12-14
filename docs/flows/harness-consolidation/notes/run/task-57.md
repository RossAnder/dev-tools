Status: done — tasks group loses import-plan, render, batches, train and check --plan; the snapshot reads tasks.toml, agents.toml and plan.toml only

```toml run-note
files_touched = [
  "tomlctl/src/tasks/import_plan.rs",
  "tomlctl/src/tasks/render.rs",
  "tomlctl/src/tasks/parse_tasks.rs",
  "tomlctl/src/tasks/batches.rs",
  "tomlctl/src/tasks/train.rs",
  "tomlctl/src/tasks/snapshot_record.rs",
  "tomlctl/src/tasks/markdown.rs",
  "tomlctl/src/tasks/check.rs",
  "tomlctl/src/tasks/finding.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/mod.rs",
  "tomlctl/src/flow/record_path.rs",
  "tomlctl/src/flow/mod.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "tomlctl/src/cli/dispatch/tests/finding_classes.rs",
  "tomlctl/src/lib.rs",
  "claude/skills/tomlctl/references/tasks.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
  "claude/skills/review-v2-lenses/checks/store-check.md",
  "tomlctl/tests/tasks_snapshot.rs",
  "tomlctl/tests/tasks_graph.rs",
  "tomlctl/tests/tasks_write.rs",
  "tomlctl/tests/plan_lifecycle.rs",
  "tomlctl/tests/plan_refusals.rs",
  "tomlctl/tests/library_facade.rs",
  "tomlctl/tests/tasks_audit.rs",
  "tomlctl/tests/plan_stage.rs",
  "tomlctl/src/tasks/parse_policy.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/slug.rs",
  "tomlctl/tests/tasks_read.rs",
]

[[deviations]]
what = "Removed the --unlock-import-fields and --relock-import-fields flags from tasks update, together with the stamp-writing and stamp-dropping code behind them"
why = "Once the is_v2_flow branch was gone, every store took the v2 path, where unlock already did nothing. Keeping it would have left a flag that does nothing, which the plan's non-goals rule out. Relock only handed fields back to an import that no longer exists. Stored import_overrides stay readable, because the schema is milestone E's to change: show still prints them, a ref rename carries them and remove prunes them."
means = "detail: remove the is_v2_flow branches in update and remove"

[[deviations]]
what = "Kept the is_v2_flow guard on the progress-feed refresh in update::run, and kept store::is_v2_flow itself"
why = "That guard checks whether the flow has a plan.toml, not whether it is v1, and refreshing without one would warn on stderr. review/schedule.rs, which this task does not hold, also calls is_v2_flow."
means = "detail: remove the is_v2_flow branches in update and remove"

[[deviations]]
what = "parse_policy.rs is cut down to the three [policy] vocabulary constants. CommitGranularity, every markdown parser and their tests are gone."
why = "The parsers' only callers were the deleted import_plan, render and train modules, and the lib build would otherwise have emitted about 25 dead-code warnings. The [policy] schema and check's policy/* classes are unchanged. Granted under request Q10."
means = "detail: parse_policy.rs stays until milestone E's migration"

[[deviations]]
what = "plan_refusals.rs now asserts that the cut verbs and check --plan are clap usage errors (exit 2), instead of being deleted"
why = "All of its old cases tested refuse_v2_flow, which is gone. it.rs, which this task does not hold, still declares the module, so the file has to stay. The new cases pin the outcome."
means = ""

[[tangential]]
kind = "bug"
area = "tomlctl/tests/plan_approve.rs"
summary = "plan_approve::approve_stamps_the_plan_and_activates_the_flow panics with 'index not found' at its assert on context[\"tasks\"]"
why = "context.toml no longer carries a tasks key after the earlier flow-verb cut. The test fails on a file this task never touched, so the gate will report it."

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/check.rs"
summary = "plan/orphan-row, last_import_refs, minted_refs and the import_overrides table remain, though nothing writes them any more"
why = "They are schema, which milestone E's migration strips. Once it lands, check's orphan-row class and its docs rows can go."

[[tangential]]
kind = "debt"
area = "glimpse/src/model.rs"
summary = "Snapshot.flow_status is still deserialised and shown in the header, but the snapshot no longer emits it, so it always reads as empty"
why = "glimpse reads with serde(default), so it degrades quietly. The field and the header badge are now dead."

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 57"
result = "pass"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- tasks::update tasks::remove tasks::snapshot tasks::markdown"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- tasks::slug tasks::check tasks::schema"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^(tasks_audit|plan_stage|tasks_read|plan_refusals|tasks_snapshot)::/)'"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check on stdin over the six granted files"
result = "pass"
```

## What changed

- **Deleted modules.** `tasks/import_plan.rs`, `render.rs`, `parse_tasks.rs`, `batches.rs`, `train.rs`, `snapshot_record.rs` and `flow/record_path.rs` are gone. `flow/mod.rs` drops `mod record_path` and its `execution_record_path` re-export.
- **`tasks/mod.rs`.** The deleted modules, `context_plan_path`, `context_plan_path_in`, the `CommitGranularity` re-export and the now-unused `cycle_within`/`layered_kahn` re-export are removed.
- **`tasks/markdown.rs`.** Only `FenceState` remains, with new unit tests. Plan check, view and target use nothing else from it. `is_open` lost its last caller and is gone too.
- **`tasks/dispatch.rs` and `cli/types/tasks.rs`.** The `ImportPlan`, `Batches`, `Train` and `Render` arms and variants are removed, along with `check --plan`, `refuse_v2_flow`, `plan_target`, `read_plan` and the unlock/relock flags. Doc text that pointed at import is updated.
- **Snapshot (`tasks/snapshot.rs`, `lib.rs`).** `SNAPSHOT_INPUTS` is now `["tasks.toml", "agents.toml", "plan.toml"]`, and the revision is hashed over those three files in that order. The `plan_path`, `flow_status`, `policy` and `record` keys are gone, nothing reads `context.toml`, and each checkpoint carries only `id`, `rationale`, `members`, `maximal` and `valid_cut`. This matches tasks-store.md.
- **`tasks/update.rs`.** The `v2` parameter is gone, so `files` and `needs` can always be set with `--set`. No stamp is ever written, and `stamp`, `drop_stamp`, `IMPORTED`, `OVERRIDE` and the import-owned refusal are removed. Unit tests are rewritten to match.
- **`tasks/remove.rs`.** Every removal now raises `id_high_water`, drops the row's notes and links, and reports `plan.toml` records that name the removed id. A missing `plan.toml` reports nothing. The refusal message no longer mentions the execution record.
- **`check.rs` and `finding.rs`.** Header prose only.
- **Docs.** The rows for `checkpoint/marker-mismatch`, `plan/effort-untagged`, `plan/policy-absent`, `plan/no-tasks`, `plan/heading-too-deep`, `plan/heading-anchor`, `plan/files-span-unclaimed`, `plan/files-malformed`, `plan/text-unstored`, `plan/override-held`, `plan/override-released` and `render/drift` are removed from tasks.md and the task-store skill, along with `import-plan` mentions in the remaining rows. `store-check.md` drops its `marker-mismatch` mention. The `finding_classes.rs` doc comment no longer cites parse_tasks.
- **Tests.** tasks_snapshot, tasks_graph, tasks_write, plan_lifecycle, plan_refusals and library_facade are updated as above.

## Request Q10: all six paths granted

- `tomlctl/tests/tasks_audit.rs`: granted. Two v1 tests deleted, and the unlock-flag test now sets `files` with no flag.
- `tomlctl/tests/plan_stage.rs`: granted. `--unlock-import-fields` dropped from one call.
- `tomlctl/src/tasks/parse_policy.rs`: granted. Reduced to the vocabulary constants.
- `tomlctl/src/tasks/schema.rs`: granted. `ImportOverride::new` removed.
- `tomlctl/src/tasks/slug.rs`: granted. `normalise_for_match` and its test removed, and the header reworded.
- `tomlctl/tests/tasks_read.rs`: granted. Doc comment reworded.

## Left for others

- tests/capabilities.rs, tests/output_options.rs and the capability strings in cli/types/mod.rs still name the cut verbs and flags. They belong to task 63.
- The dead-code warnings in convert.rs, items/mod.rs and sweep.rs come from earlier cuts in files this task does not hold.
