Status: done — the `it` test binary builds again, and every test of the thirteen files passes

```toml run-note
files_touched = ["tomlctl/tests/plan_checkpoint.rs"]

[[reuse]]
need = "the change entry of a milestone dropped before the direction was agreed"
found = "tomlctl/tests/plan_checkpoint.rs direction_lists_an_agreed_milestone_whose_work_is_gone"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 121"
result = "pass"
```

## What changed

`tomlctl/tests/plan_checkpoint.rs`: in `direction_lists_an_agreed_milestone_whose_work_is_gone`, the entry
for milestone G with its earlier `at` is now bound as `dropped_before` ahead of the `flow.tasks` call and
named in the array. `json!` read the bare block inside its array as an object, which stopped the whole
binary from compiling. The case and its assertions are unchanged.

The task check failed on that macro error before the edit and passed after it. The parse error had hidden
no type error in the other files, and none of the twelve other files needed a change.
