Status: done — the agreed-direction test now covers a milestone dropped before the agreement

```toml run-note
files_touched = ["tomlctl/tests/plan_checkpoint.rs"]

[[reuse]]
need = "a dropped milestone and its drop entry dated before the agreement"
found = "tomlctl/tests/plan_checkpoint.rs dropped, entry, BEFORE"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 111"
result = "pass"
```

## What changed

`tomlctl/tests/plan_checkpoint.rs`, `direction_lists_an_agreed_milestone_whose_work_is_gone`: added
the dropped milestone `G` after `E`, and its `elaboration` change to `dropped` with `at` set to
`BEFORE`. The expected `changed` list still holds only B and C.
