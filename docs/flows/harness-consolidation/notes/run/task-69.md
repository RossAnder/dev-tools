Status: done — tasks store is schema_version 8 with one [[milestones]] array and rows keyed `milestone`; v1 fields gone; the task check passes

```toml run-note
files_touched = [
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/parse_policy.rs",
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/ready.rs",
  "tomlctl/src/tasks/backlog_refs.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/check.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/closure.rs",
  "tomlctl/src/tasks/edges.rs",
  "tomlctl/src/tasks/list.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/plan/request.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/drift.rs",
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/backlog/reconcile.rs",
  "tomlctl/src/output/template.rs",
  "tomlctl/src/review/add.rs",
  "tomlctl/src/review/tier.rs",
]

[[deviations]]
what = "The store-shape refusal writes its own sentence naming `cargo xtask migrate <folder>` instead of reusing layout::UNMIGRATED_MESSAGE"
why = "That constant says the repository has no layout stamp. A store copied into a stamped repository is refused even though the stamp is there, so reusing the constant would state something false. layout.rs is not one of this task's files, so the migrate hint could not be split out into its own constant"
means = "the layout refusal message (tomlctl::layout)"

[[deviations]]
what = "A schema_version above 8 still gets the 'upgrade tomlctl' refusal; below 8 or missing gets the migrate refusal"
why = "Migrating cannot fix a store from a newer binary, so telling the user to run the migration would point them at the wrong fix"
means = "from_toml refuses a schema_version other than 8 with the layout refusal"

[[deviations]]
what = "Removed the plan/orphan-row class with last_import_refs and minted_refs, and removed the remove verb's `pruned_override_fields` output with import_overrides"
why = "Both read only the fields this task strips"
means = "detail's field list"

[[deviations]]
what = "A [[milestones]] row produces a MilestoneSpec only when it holds a key other than id and rationale. A spec whose id no checkpoint names is written as a row of its own after the checkpoint rows"
why = "This keeps the in-memory Checkpoint/MilestoneSpec split lossless across a round trip until the type merge, which another task owns. A goal-only milestone reads with no spec, as it did before the merge"
means = "on disk one [[milestones]] array, each row its id, rationale and milestone fields"

[[deviations]]
what = "tasks/store.rs mutate seeds a missing store as an empty version-8 store rather than io's generic schema_version 1 seed"
why = "from_toml refuses the generic seed, so creating a new tasks store would fail"
means = "detail (not addressed)"

[[deviations]]
what = "parse_policy.rs is left as an empty file"
why = "tasks/mod.rs declares the module, and mod.rs is not one of this task's files"
means = "drop parse_policy.rs's values"

[[deviations]]
what = "backlog_refs now matches a backlog claim against the flow slug only"
why = "plan_path, the only other value a claim could name, is gone. The test fixture item that relied on a plan-path claim is dropped"
means = "detail's backlog_refs.rs entry"

[[tangential]]
kind = "bug"
area = "tomlctl/src/review/cells/propose.rs"
summary = "load_tasks reads each stored row's raw `checkpoint` key, which is now stored as `milestone`, so it reads empty until the key is renamed there"
why = "This is a production raw read of the stored shape. The file belongs to the checkpoint-rename task, which should read the `milestone` key"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/mod.rs"
summary = "`mod parse_policy;` now declares an empty module; remove the declaration and delete parse_policy.rs"
why = "Dead module left behind because mod.rs was outside this task's files"

[[tangential]]
kind = "debt"
area = "tomlctl/src/layout.rs"
summary = "Split the 'run `cargo xtask migrate <folder>` ... then again with --apply' clause of UNMIGRATED_MESSAGE into its own constant so tasks/schema.rs's store-shape refusal can share it"
why = "The migrate instruction is written out twice"

[[tangential]]
kind = "other"
area = "tomlctl/src/tasks/list.rs"
summary = "`tasks list` reads the raw store, so `--where checkpoint=X` matches nothing now that rows store `milestone`, until the --where field rename lands"
why = "This is a temporary state inside milestone E"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 69"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- review::add:: review::tier::"
result = "fail"
```

## What changed

- **tasks/schema.rs**:
  - Removed plan_path, last_import_refs, minted_refs, Policy, ImportOverride, prune_minted_refs, find_override, the version-tier constants and the holds_vN_keys helpers, and the row fields phase, phase_depth, heading_depth, deps_note and acceptance.
  - SCHEMA_VERSION is 8, and to_toml always writes 8.
  - from_toml refuses these as unmigrated, naming `cargo xtask migrate`: a missing version, a version below 8, a top-level `checkpoints` key, and a row `checkpoint` key. A version above 8 keeps the "upgrade tomlctl" message.
  - One [[milestones]] array is read into the Checkpoint list and the MilestoneSpec list, and written back merged in checkpoint order. The row key is `milestone`.
  - The Rust names (Checkpoint, store.checkpoints, row.checkpoint) are unchanged.
  - The tests are rewritten for the new shape, with a new test covering the refusals.
- **tasks/check.rs**: removed the policy/* classes and plan/orphan-row. The symbol scan reads action and detail. Messages name [[milestones]].
- **plan/stage.rs**: removed those classes from the remedy table and its test.
- **tasks/store.rs**: a missing store is created as an empty version-8 store, and the prune call is gone.
- **tasks/add.rs, dispatch.rs, cli/types/tasks.rs**: removed `--deps-note`, `--acceptance` and `--acceptance-file`, the NDJSON fields deps_note and acceptance, and the minted_refs bookkeeping.
- **tasks/update.rs**: removed acceptance and deps_note from SETTABLE, the audit values, the review row fields and the review values. A ref rename no longer carries an override or minted ref.
- **tasks/remove.rs**: removed override pruning and the `pruned_override_fields` output.
- **tasks/show.rs**: removed the acceptance body key and the `import_override` key.
- **tasks/snapshot.rs**: removed the phase, deps_note and acceptance row keys, and the fixture is in the new shape.
- **tasks/backlog_refs.rs**: claims match the slug only.
- **tasks/list.rs**: acceptance is out of the default grep fields.
- **plan/request.rs, plan/view.rs, backlog/reconcile.rs**: these no longer read acceptance or deps_note. The reconcile fixture is at version 8.
- **Test constructors**: drift.rs, holders.rs, lane.rs, closure.rs, edges.rs, ready.rs, milestones.rs and the other files above construct rows without the removed fields.
- **output/template.rs**: the test row no longer uses a policy table.
- **review/add.rs, review/tier.rs**: granted under request Q13 (both items `granted`). Their TASKS fixtures now say schema_version 8.

## Checks

This run restarted with the earlier attempt's edits in place and the row back at `pending`. I re-ran the three rg accept checks, and they pass. Then I made the task check again, and it now exits 0: 33 checks pass, none fail. The dispatch-test reds described below have cleared now that the documentation rows have landed. I made no new code edits in this run.

In the earlier attempt, the task check's last call failed on c26, the dispatch tests, and nothing else. These are the expected reds the detail names:

- `finding_classes`: `documented_finding_classes_match_the_source` and `a_class_shape_is_required_of_both_sides`, on the policy/* classes and plan/orphan-row. The second asserts that the source emits plan/orphan-row, a fixture in finding_classes.rs.
- `command_lint` and `flag_table_lint`, on the removed `--deps-note`, `--acceptance` and `--acceptance-file` in the task-store skill and tasks-write.md.

Their documentation rows move in tasks 83 and 107, and the finding_classes.rs fixture moves in task 70. Everything else passed: clippy (workspace), every format check, the three rg accept checks, and `cargo test --lib -- tasks::`.

The hand run of review::add:: and review::tier:: had 21 tests pass. The one failure, `review::tier::tests::stamp_freezes_a_tier_and_skips_an_unreadable_store`, is a refusal from the review store's version check, which task 71 is changing in review/store.rs; this task touches nothing there. The tasks-store fixtures in both modules load.

In-crate fixtures that still seed old-shape tasks stores sit in files other tasks hold: plan/check.rs, plan/target.rs, plan/task_check.rs and review/reconcile.rs (tasks 70 and 96), and review/apply.rs (task 71). The gate's full lib run will fail on them until those tasks land.
