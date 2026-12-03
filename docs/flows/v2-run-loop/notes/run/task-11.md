Status: done — plan run report --include ignored builds no entries when tomlctl.flowStoresTracked is true

```toml run-note
files_touched = ["tomlctl/src/plan/run_report.rs", "tomlctl/tests/plan_run_records.rs", "claude/skills/tomlctl/references/plan-run.md"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (run_report.rs, plan_run_records.rs)"
result = "pass"
```

## What changed

- run_report.rs: `flow_stores_tracked` reads `.claude/settings.json` (nested `tomlctl.flowStoresTracked`, the same shape as `tomlctl.plansDirectories`); a missing or unreadable file, a missing key or a non-true value is false. The ignored entries are built only when it is false.
- plan_run_records.rs: `report_tracked_true_suppresses_the_ignored_entries` and `report_tracked_false_or_absent_keeps_the_ignored_entries`. The plan's nextest accept check is the gate's and was not run.
- plan-run.md: documented the key under `ignored`.
