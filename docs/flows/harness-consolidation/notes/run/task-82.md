Status: done — glimpse reads tomlctl's milestone keys, names no checkpoint or v2 store, and its seeded tests write the layout stamp

```toml run-note
files_touched = [
  "glimpse/src/cli.rs",
  "glimpse/src/config.rs",
  "glimpse/src/flows.rs",
  "glimpse/src/ledger.rs",
  "glimpse/src/main.rs",
  "glimpse/src/model.rs",
  "glimpse/src/model/plan.rs",
  "glimpse/src/nav.rs",
  "glimpse/src/plan_state.rs",
  "glimpse/src/rollup.rs",
  "glimpse/src/source/doc.rs",
  "glimpse/src/theme.rs",
  "glimpse/src/view/details.rs",
  "glimpse/src/view/doc_view.rs",
  "glimpse/src/view/ego.rs",
  "glimpse/src/view/layers.rs",
  "glimpse/src/view/legend.rs",
  "glimpse/src/view/plan_details.rs",
  "glimpse/src/view/task_spec.rs",
  "glimpse/src/writer.rs",
  "glimpse/tests/cli.rs",
  "glimpse/tests/fixtures/snapshot.json",
]

[[deviations]]
what = "Also dropped the task row's `phase` field and the details panel's `phase` fact, beside deps_note and acceptance"
why = "tomlctl's snapshot row_json no longer emits `phase` (tomlctl/src/tasks/snapshot.rs row_json), so the field would always read empty and the fixture would carry a key tomlctl never writes"
means = "detail: drop the stripped deps_note and acceptance fields"

[[deviations]]
what = "The details fact label and legend text read `milestone` where they read `checkpoint`; the Checkpoint type is now MilestoneGroup, Snapshot.checkpoints is milestone_groups, Index::checkpoint is Index::milestone_group"
why = "D32 renames checkpoint to milestone everywhere; MilestoneGroup keeps the snapshot's group list distinct from the plan's Milestone record already in model/plan.rs"
means = ""

[[deviations]]
what = "The test helper that writes the layout stamp lives in flows.rs as a cfg(test) fn, and tests/cli.rs's stage_flow writes it through tomlctl::layout's constants; once_renders_a_live_flow_in_process now seeds through stage_flow"
why = "Only tests that seed flow data and then call a tomlctl facade (the backlog fixture, the writer sandbox, the review-finding document test, the CLI live-flow and hook cases) are refused without the stamp; the others use fake fetchers"
means = ""

[[tangential]]
kind = "debt"
area = "glimpse/src/plan_state.rs"
summary = "The Plan surface's empty text still says `not a v2 flow: it has no plan store` (NOT_V2), and several comments and test names say `v2 flow` or `v2 task`; the fixture's agents read implement-lite and implement-deep"
why = "With v2 the only harness under plain names, the user-visible `v2` wording is stale vocabulary; it is outside this task's accept check and changes visible text"

[[tangential]]
kind = "debt"
area = "glimpse/README.md"
summary = "The README's theme table and prose may still name the `checkpoint` theme key and the checkpoint row; the key is now `milestone`"
why = "A user editing their glimpse config from the README would hit the unknown-key error"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 82"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --bin glimpse -- model:: view::details:: view::layers:: theme:: source::doc:: rollup:: ledger:: writer:: config::tests::theme plan_state:: view::plan_details:: view::task_spec:: view::doc_view:: view::legend"
result = "pass"

[[checks]]
command = "cargo test --manifest-path glimpse/Cargo.toml --test cli -- once_ hook_start"
result = "pass"
```

## What changed

- `model.rs`: `Task.checkpoint` is `milestone`; `phase`, `deps_note` and `acceptance` are gone; `Snapshot.checkpoints` is `milestone_groups` (tomlctl's `milestone_groups` key) of type `MilestoneGroup`; the Index lookup is `milestone_group`.
- `theme.rs`, `config.rs`: the `checkpoint` theme key and style are `milestone`. A config naming `checkpoint` now fails with the existing unknown-key error (D32).
- Views (`details`, `ego`, `layers`, `legend`, `plan_details`, `task_spec`), `plan_state.rs`, `rollup.rs`: follow the renames. The details panel no longer draws Acceptance, Dependency note or phase.
- `main.rs`, `cli.rs`, `model/plan.rs`, `nav.rs`, `source/doc.rs`: wording and comments say milestone and review store.
- Tests: the fixture follows tomlctl's snapshot shape (milestone, milestone_groups, no phase/deps_note/acceptance, `review.toml`, plain Workflow names). `doc.rs`'s finding test writes a schema_version 3 store under `tomlctl::layout::REVIEW_SCOPE_DIR`. Every test that seeds flow data before calling a facade writes `tomlctl::layout::LAYOUT_STAMP`. The CLI live store is at schema_version 8.

The task check passed: workspace clippy, rustfmt over every glimpse file (it reformatted `theme.rs` and `details.rs`), and the accept grep. The gate runs the full glimpse suite. I ran the affected unit modules (160 tests) and the CLI cases that read a live flow (11 tests) by hand, and all passed.
