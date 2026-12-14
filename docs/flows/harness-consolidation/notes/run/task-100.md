Status: done — the nine plan test modules use the plain names, the version 8 tasks shape, version 3 review stores and stamped temp repos, and pass

```toml run-note
files_touched = [
    "tomlctl/tests/plan_probes.rs",
    "tomlctl/tests/plan_progress.rs",
    "tomlctl/tests/plan_records.rs",
    "tomlctl/tests/plan_refusals.rs",
    "tomlctl/tests/plan_request.rs",
    "tomlctl/tests/plan_run_records.rs",
    "tomlctl/tests/plan_stage.rs",
    "tomlctl/tests/plan_task_check.rs",
    "tomlctl/tests/plan_view.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 100"
result = "pass"
```

## What changed

An earlier attempt at this task had already made the edits. This run checked them against the
spec and the `tests/common` helpers, then ran the task check. It made no further edits.

- Every seeded tasks store is now at `schema_version` 8, through `TASKS_SCHEMA_VERSION` where the
  fixture is built in JSON and as a literal `8` in the raw TOML fixtures. Each `[[checkpoints]]`
  row is merged into its `[[milestones]]` row, which keeps the `rationale`. Each row's
  `checkpoint` key is now `milestone`. The `plan_path` and `last_import_refs` keys are gone from
  the stores. The `row` helper's parameter is renamed to `milestone`. One test name changed:
  `a_milestone_restricts_both_modes_to_its_checkpoint` is now `..._to_its_own_rows`.
- Review-store fixtures are at version 3, with `.claude/review/`, `REVIEW_STORE_FILE`, and the
  command names `review` and `review-plan`.
- Run-directory paths go through `implement_runs_dir` or `tomlctl::layout::IMPLEMENT_RUNS_DIR`.
  Flow paths go through `common::flow_dir`, `flow_tasks_path` and `flow_review_store_path`. The
  plan run Workflow names are now `plan-investigate` and `plan-prove`, the `/plan` Review step
  hint replaces the old `/plan-v2` one, and the narrow-gate fixture's actor is `implement`.
- Every temp repo that seeds flow data is stamped. The local constructors in `plan_progress`,
  `plan_records`, `plan_refusals`, `plan_stage` and `plan_view` call `stamp_layout`. The other
  modules use `common::sandbox`, which already stamps.

The plan.toml `schema_version` literals (2, 4 and the asserted bumps to 7, 8 and 9) are unchanged.
They belong to the plan store, whose own version and migration these tests assert, so changing them
would change what the assertions mean.

The task check exited 0 with 12 checks passing: nine per-file rustfmt checks, the workspace
clippy, the no-old-name accept check and the nextest run over the nine modules.
