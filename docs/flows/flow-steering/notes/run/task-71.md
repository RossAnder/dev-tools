Status: done — dropped-milestone gate test now ends at the refused add

```toml run-note
files_touched = ["tomlctl/tests/plan_approve.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 71"
result = "pass"
```

## What changed
In tomlctl/tests/plan_approve.rs the test is renamed `the_gate_leaves_out_a_dropped_milestone`. The final `tasks add --milestone B` now asserts failure, and the gate report is asserted unchanged (only A) after the refusal. Earlier checks are untouched.
