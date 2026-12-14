Status: done — flow doctor no longer checks the execution record; record_less_flow_is_healthy added.

```toml run-note
files_touched = ["tomlctl/src/flow/doctor.rs", "tomlctl/tests/flow_doctor.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 14"
result = "pass"
```

## What changed

- `tomlctl/src/flow/doctor.rs`: removed the `execution-record-exists` and `execution-record-sidecar` checks, the `execution_record` key handling (custom-path warning) in `check_artifacts_canonical`, and the record-to-store ref join in `check_tasks_counters` (with its helpers). `completed > total` remains. The module header and unit tests were updated.
- `tomlctl/tests/flow_doctor.rs`: seeded flows no longer write an execution record; record-specific tests were removed or retargeted at `tasks.toml`; added `record_less_flow_is_healthy`.
