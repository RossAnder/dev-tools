Status: done — every checkpoint name in tomlctl/src is now milestone, and the task store has one milestone row type

```toml run-note
files_touched = [
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/list.rs",
  "tomlctl/src/tasks/edges.rs",
  "tomlctl/src/tasks/backlog_refs.rs",
  "tomlctl/src/tasks/mod.rs",
  "tomlctl/src/tasks/check.rs",
  "tomlctl/src/tasks/closure.rs",
  "tomlctl/src/tasks/ready.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/graph.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "tomlctl/src/cli/types/cmd.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/cli/dispatch/tests/finding_classes.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/check/generated_outputs.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/probes.rs",
  "tomlctl/src/plan/view.rs",
  "tomlctl/src/plan/holders.rs",
  "tomlctl/src/plan/drift.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/plan/target.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/plan/run_visual.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/review/reproduce.rs",
  "tomlctl/src/review/reconcile.rs",
  "tomlctl/src/review/cells/propose.rs",
  "tomlctl/src/store_guard.rs",
  "tomlctl/README.md",
]

[[deviations]]
what = "MilestoneSpec gained `rationale` and a `MilestoneSpec::new(id, rationale)` constructor; a row whose facts all equal the defaults (no gates, `upfront`, no reason, every list empty) is written as `id` and `rationale` alone, decided by `has_facts()`"
why = "With one row type there is no longer a separate spec to be absent, so the writer needs a rule for which rows carry fact keys. Comparing against the default keeps a migrated `id`+`rationale` row byte-stable. Alternatives weighed: always writing `gates`/`elaboration`/`defer_reason` (adds keys to every bare row on the first write after migration), or a stored has-spec flag (a second notion of presence the merge exists to remove). Trade-off: a row stored with explicit `gates = []`, `elaboration = \"upfront\"`, `defer_reason = \"\"` and nothing else is rewritten without those three keys; it reads back to the same value."
means = "detail: merge Checkpoint's rationale into MilestoneSpec"

[[deviations]]
what = "Removed the two unmigrated-store refusals keyed on the old names (a root `checkpoints` table, a row `checkpoint` key) and their two test cases; the `schema_version` refusal stays"
why = "The outcome forbids the word in tomlctl/src. A store at version 8 comes only from the migration or this binary, so the version check alone refuses every unmigrated store; a hand-made v8 store with an old key now has that key dropped as unknown, like any other unknown key."
means = "outcome: nothing in tomlctl/src says checkpoint"

[[deviations]]
what = "Every consumer that unioned `checkpoints` with `milestones` now walks `milestones` alone, and lookups by id now find every milestone, not only those that recorded facts. `plan view --human` prints Elaboration and Gates for every milestone; `plan view` digest `milestones.total` and `plan approve`'s gate_lists now count every milestone row"
why = "A spec-less milestone exists only in hand-built stores; read from disk every row was already both. Where a missing spec was read as defaults (upfront, no gates) the merged default gives the same answer. `tasks snapshot` keeps its old `milestones` output by filtering on `has_facts()`, since glimpse reads it."
means = "constraint: a rename and a type merge, never a behaviour change"

[[deviations]]
what = "Snapshot group list renamed to `milestone_groups` (the key `milestones` already holds the milestone fact list); `review schedule --settle-checkpoint` renamed to `--settle-milestone`; the `tasks update --set` vocabulary and review row fields list `milestone` in alphabetical order"
why = "The detail names a milestone-based key for the group list but not the exact one, and the settle flag carries the old word too"
means = "detail: the checkpoints group list becomes milestone groups under a milestone name"

[[deviations]]
what = "Also fixed version-stale inline fixtures in my files' tests that the earlier rows of this milestone broke: review-store fixtures in review/reproduce.rs and review/reconcile.rs to schema_version 3, and plan/holders.rs's staged-content test to `.implement-runs/`"
why = "They are in this task's files and the gate runs their module tests; each is a test-data change only"
means = ""

[[tangential]]
kind = "bug"
area = "xtask/src/migrate"
summary = "The migration must also rewrite `[[changes]]` rows whose `field = \"checkpoint\"` to `field = \"milestone\"`"
why = "`tasks remove` and `tasks update --milestone` now record `field = \"milestone\"`, and `plan emit lane-check` (plan/lane.rs, MILESTONE_FIELD) uses that field to tell which milestone a removed row left. An unmigrated trail row would no longer be matched, so a removal from a deferred milestone could be reported as a lane write."

[[tangential]]
kind = "debt"
area = "tomlctl/tests"
summary = "The integration tests still seed `[[checkpoints]]`, row `checkpoint` keys, `--checkpoint` flags, the `checkpoints` snapshot key and `checkpoint/*` classes (tasks_read, tasks_graph, tasks_snapshot, plan_milestone, plan_check, review_schedule, capabilities and others)"
why = "This task held only tomlctl/src and the README; those files need the same rename before the full suite passes"

[[tangential]]
kind = "debt"
area = "tomlctl/src/plan/progress.rs"
summary = "The module doc still names `.implement-v2-runs/<slug>/progress.json`; `plan check` and the `plan` help text now say `.implement-runs`"
why = "It is the only run-dir mention left on the old name in this task's files, and the task scoped the run-dir rename to plan.rs and check.rs"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 70"
result = "pass"
```

## What changed

- `tasks/schema.rs`: removed the `Checkpoint` type and `Store.checkpoints`; `MilestoneSpec` now holds `id`, `rationale` and the execution facts, and `Store.milestones` holds every `[[milestones]]` row in store order. `TaskRow.checkpoint` is now `TaskRow.milestone`. Added `MilestoneSpec::new` and `has_facts`. The read is one `milestone_from_toml` per row, and the write emits `id`, `rationale`, then the fact keys only when the row has facts. Tests now use the merged type.
- `tasks/*`: `row.checkpoint` is `row.milestone` everywhere. `reject_undeclared_checkpoint` is now `reject_undeclared_milestone`, with the message "unknown milestone `Z` — declared milestones are …". `ready_in_checkpoint` is now `ready_in_milestone`, and `closure::Target::Checkpoint` is now `Target::Milestone` with output key `milestone`. `graph::Node.checkpoint` is now `Node.milestone`. In the snapshot, the per-task key and the `milestone_groups` list are renamed, and the `add`/`add-many` payload key, the `--set` field and the `show`/`update` JSON key are all `milestone`. The classes are now `milestone/orphan-task` and `milestone/invalid-cut`. The `field` that `tasks remove` records on a trail row is now `milestone`.
- `cli/types/tasks.rs`: `tasks add/update --milestone`, `tasks ready --milestone`, `tasks closure --milestone`. `cli/types/mod.rs`: FEATURES `tasks_ready_milestone`. `cli/types/cmd.rs`: the review store is described as `.claude/flows/<slug>/review.toml` / `.claude/review/<scope>.toml`, and the dropped v1 bridge mention and the v2 prefixes are gone. `cli/types/plan.rs`: the "The checkpoint whose…" help strings now say milestone, and the help text uses `.implement-runs` and `/implement`.
- `plan/*`: `lane.rs` drops the `checkpoints` digest key and matches `MILESTONE_FIELD`. `milestone.rs` adds and patches one row and `milestone_value` reads it. `check.rs` (now `milestone_order`, the messages, the `/implement` name and the class) and `emit.rs`/`probes.rs` ("names no milestone in the store") were updated, as were `view.rs`, `target.rs` and `stage.rs` (the class), plus the `row.milestone` renames in the remaining plan files. The inline fixtures in `check.rs`, `target.rs`, `task_check.rs` and `gate/list.rs` were rewritten to the v8 shape.
- `review/schedule.rs`: `--milestone` and `--settle-milestone`, and the minted rows' payload key is `milestone`. `review/cells/propose.rs` reads the row key `milestone`. `review/reproduce.rs` has the help text and rename. `store_guard.rs`: the tasks message names `plan milestone` for `[[milestones]]` (the cut `tasks import-plan` is gone).
- `cli/dispatch/tests/finding_classes.rs`: the synthetic fixtures now use the milestone names.
- `tomlctl/README.md`: only the two `tasks_ready_checkpoint` rows changed.

The files `plan/holders.rs`, `plan/stage.rs`, `plan/progress.rs`, `plan/run_report.rs`, `plan/gate/record.rs`, `review/reconcile.rs` and `store_guard.rs` appear in both this task's files and the siblings list. Their edits here are the compile-coupled renames the type change forces, plus the fixture fixes noted above.

## Checks

This attempt was a restart: the row was `pending` with the first attempt's edits and note in place. I kept the edits, confirmed `! rg -q -i checkpoint tomlctl/src` still holds, and ran the task check again. It exited 0, with 51 pass and no fail, noise or not_run, because the sibling rows have since landed the texts and fixtures behind the earlier failures. The first attempt's record follows for reference.

`! rg -q -i checkpoint tomlctl/src` and the capability check both pass, and `cargo clippy --workspace --locked` passes. The first attempt's last task-check call exited 1, and only on failures outside this rename:

- c48 (`cli::dispatch::tests`), the expected red the detail names. `finding_classes`: `checkpoint/*` is still documented in the task-store skill, `references/tasks.md` and `store-check.md`. `command_lint`/`flag_table_lint`: `--checkpoint`/`--settle-checkpoint` are still in `claude/` text (rows 77, 83, 104–107). `carrier_capabilities`: `tasks_ready_checkpoint` is still in the carriers' `--require` lists. Also failing, not from this task: `a_class_shape_is_required_of_both_sides` and the `plan/orphan-row`/`policy/*` "documented but never emitted" lines. `plan/orphan-row` stopped being emitted in `tasks/check.rs` before this task started (HEAD raises it, and the working tree at my start did not). `--deps-note`/`--acceptance` in tasks-write.md are cut flags, also not this task's.
- c52 (`tasks:: plan:: review::`): 3 failures, all in files outside this task. `plan::gate::run_dir::tests::runs_root_ignores_itself` (run_dir.rs). `plan::store::tests::unsettled_names_every_reason_and_its_ids` and `review::tier::tests::stamp_freezes_a_tier_and_skips_an_unreadable_store` (store.rs, tier.rs: review fixtures not at schema_version 3). These come from the layout and review-version flips of other rows. Every test in this task's own files passes.
