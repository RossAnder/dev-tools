Status: done — two admission tests pin the flow-bound merge and the plan-family exemption

```toml run-note
files_touched = ["tomlctl/tests/review_propose_admission.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 38"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_propose_admission::/)'"
result = "pass"
```

## What changed

`tomlctl/tests/review_propose_admission.rs`:

- `a_flow_at_lens_merges_down_to_the_room_left` (F71): on a planned flow's store, a per-file
  `idioms` lens with only `flow_at = "standard"` merges its four slices to fit a ceiling of 4
  and is not left out for `ceiling`.
- `flow_at_owes_nothing_on_a_plan_family_run` (F72): on a plan-family run in a planned flow's
  store, a candidate `plan-structure` lens with `flow_at = "standard"` is proposed, and removing
  it with `--lens` leaves no waiver owed. The first assertion is an addition to the finding's
  edit: it shows the lens reads the scope, so the second cannot pass emptily.
- Two helpers were split so the new tests reuse them: `seed_flow_run` out of `seed_flow`, and
  `owed_when_removed` out of `idioms_owed`. Existing callers are unchanged.

`owed_when_removed` matches the reason `removed by --lens` as well as the concern, which is
the row the finding says appears without the guard.

## Proof the tests bite

With `Tier::FlowBound` dropped from `matched` in `propose.rs` and the `Family::Code` guard dropped
from `pick_lenses` in `mod.rs`, both at once, exactly the two new tests failed and the other ten
in the file passed. Both edits were in this task's files, stood for that one test run, and were
reverted; neither source file has a diff. A sibling's test run in those few seconds could have
compiled the mutated code.

The accept check is the gate's to run and was not run here.
