Status: done — tests/common sandboxes write the layout stamp, path helpers read tomlctl::layout, and new tasks-store builders emit schema_version 8 with [[milestones]] and the milestone key.

```toml run-note
files_touched = ["tomlctl/tests/common/mod.rs"]

[[deviations]]
what = "Added an unstamped_sandbox() constructor beside sandbox(), which now wraps it and writes the stamp"
why = "Tests of the unmigrated-repo refusal still need a root without the stamp; keeping sandbox()'s signature meant a second constructor rather than a flag"
means = "Keep every existing helper's signature; add new helpers beside them"

[[deviations]]
what = "The new store shape comes from new builders (tasks_store_head, tasks_store_row, tasks_store, TASKS_SCHEMA_VERSION), not from rewriting an existing seeded fixture"
why = "tests/common held no seeded tasks-store literal of the old shape: seed_tasks and stage_tasks_flow take the store text from their callers, so the family rows move their fixtures onto these builders"
means = "move the helpers' seeded tasks stores to schema_version 8"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 76"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^common::tests::(sandbox_carries_the_layout_stamp|seeded_tasks_store_reads)$/)'"
result = "pass"
```

## What changed

`tomlctl/tests/common/mod.rs` (this run picked up an earlier attempt's edits, checked them, and kept them unchanged):

- `sandbox()` and `seed_ledger()` write `.claude/layout.toml` with `tomlctl::layout::LAYOUT_STAMP_CONTENT` through the new `stamp_layout(root)` helper. `unstamped_sandbox()` gives the bare root that refusal tests need.
- New path helpers read their names from `tomlctl::layout`: `layout_stamp_path`, `flow_dir`, `flow_tasks_path`, `flow_review_store_path`, `scope_review_store_path`, `review_runs_dir` and `implement_runs_dir`. `stage_tasks_flow` now uses `flow_dir`.
- New tasks-store builders: `TASKS_SCHEMA_VERSION = 8`, `tasks_store_head(milestones)`, `tasks_store_row(id, milestone)` and `tasks_store(milestones, rows)`. They emit `[[milestones]]` rows and the `milestone` key on each item.
- Two in-module tests: one checks the stamp is present in `sandbox()` and absent in `unstamped_sandbox()`, and one checks that a `tasks_store` seed reads back through `tasks list` with its milestones.

Existing helper signatures are unchanged, and the shipped-gitignore shared block is untouched (`verify-shared-blocks.sh` passed in the task check).
