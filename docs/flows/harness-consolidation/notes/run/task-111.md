Status: done — tomlctl seeds, guards and documents only the stores the harness has

```toml run-note
files_touched = [
  "tomlctl/src/io.rs",
  "tomlctl/src/store_guard.rs",
  "tomlctl/src/cli/types/shared.rs",
  "tomlctl/tests/integration.rs",
  "tomlctl/tests/store_guard.rs",
  "tomlctl/tests/plan_open.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 111"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: the four old store names left `SCHEMA_SEEDED_FLOW_FILES`, and
  `SCHEMA_SEEDED_LEDGER_DIRS` is gone, so `is_schema_seeded` is a basename match. A write to a file
  with one of the old names takes the existing unrecognised-basename path and seeds an empty table,
  which `seed_doc_for_unrecognised_basename_is_empty_table` pins. The seeding tests use `agents.toml`.
- `tomlctl/src/store_guard.rs`: the `ExecutionRecord` variant, its message and its match are gone.
  The existing-file and detour test uses `plan.toml`; the unowned paths now include a flow's
  `agents.toml` and a `plan.toml` directly under `.claude/`.
- `tomlctl/src/cli/types/shared.rs`: the `--no-create` help lists `backlog.toml`, `tasks.toml`,
  `plan.toml` and `agents.toml`. `plan.toml` was already seeded but missing from that list. The
  `--raw-store` help no longer names the execution record.
- `tomlctl/tests/integration.rs`: the creation and `--no-create` tests write `agents.toml`. The
  missing-parent test no longer passes `--raw-store`, since its target is not a guarded store.
- `tomlctl/tests/store_guard.rs`: the unowned-store case uses `agents.toml`.
- `tomlctl/tests/plan_open.rs`: the assertion that no execution record is seeded is deleted, and the
  refused-open message says "registry entry".
