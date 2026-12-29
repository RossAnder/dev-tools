Status: done — three repeated test sections removed from plan_next

```toml run-note
files_touched = ["tomlctl/tests/plan_next.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 119"
result = "pass"
```

## What changed

`tomlctl/tests/plan_next.rs`:

- The premises-then-launch test lost its git and bash cycle, asserts the `approved` stage on its last step, and is now `an_approved_plan_owes_a_premise_check_until_a_verdict_carries_its_digest`.
- `fix_rows_of_the_next_round_once_done_give_gate` is deleted.
- The capture-states test keeps only its `launch` half and is now `surface_step_before_is_not_owed_by_a_milestone_with_capture_states`.
