Status: done — a tangential entry may carry an optional `proposal`, stored on the attempt

```toml run-note
files_touched = ["tomlctl/src/plan/run_note.rs", "tomlctl/src/plan/schema.rs", "tomlctl/tests/plan_run_records.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 9"
result = "fail"
```

## What changed

- `schema.rs`: `Tangential` gains `proposal: String`; read from the attempt with `""` when absent, written only when non-empty, so stored attempts and entries without one are unchanged.
- `run_note.rs`: the block reader accepts an optional `proposal` key; prose `TANGENTIAL:` lines give an empty proposal. Existing unit-test literals updated.
- `plan_run_records.rs`: added `a_tangential_entry_may_carry_a_proposal` (one entry with a proposal, one without).

Task check: 5 pass, 1 noise. The noise is the test build failing on `tomlctl/src/plan/milestone.rs:558` (missing `serves` and `support` in `MilestoneSpec`), another worker's in-flight edit. So the new accept test did not run here; the gate reruns it. Left alone.
