Status: done — added the plan next tests over a narrow pass the closing-run rule lets stand

```toml run-note
files_touched = ["tomlctl/tests/plan_run_records.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 84"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_run_records::a_passing_narrow_run/)'"
result = "pass"
```

## What changed

`tomlctl/tests/plan_run_records.rs`: `narrow_flow_minted_at` now delegates to a new `narrow_flow_shaped(minted, later)` that can add a second milestone. Two tests: with a later milestone a passing narrow run gives gate_passed true and `plan next` step `commit`; with a single milestone it gives gate_passed false and step `gate`. `tomlctl/src/plan/next.rs` is unchanged.
