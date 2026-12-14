Status: done — plan open and flow init no longer seed an execution record

```toml run-note
files_touched = ["tomlctl/src/flow/init.rs", "tomlctl/tests/flow_init.rs", "tomlctl/tests/plan_open.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 13"
result = "pass"
```

## What changed
- init.rs: removed the execution-record bootstrap, `bootstrap_execution_record` and `execution_record_path_for` (no other caller; ensure_artifact has its own), the dry-run `execution_record_bootstrap` key and the `[artifacts].execution_record` seed in the new context.
- flow_init.rs and plan_open.rs: tests now expect no record, no created entry, no dry-run key, no context artifact. The init JSON `artifacts` output still lists the canonical path (not in scope).
- The accept check (nextest) is gate-run; task-check passed (rustfmt fixed one test file).
