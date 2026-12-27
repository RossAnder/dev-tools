Status: done — `plan milestone drop` finds its row through `milestone_index`

```toml run-note
files_touched = ["tomlctl/src/plan/drop.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 15"
result = "pass"
```

## What changed

`tomlctl/src/plan/drop.rs`: the lookup and not-found refusal are now a call to `milestone_index`, and the `ErrorKind` and `tagged_err` import it alone used is gone. The refusal keeps its kind and words, since `milestone_index` produces the same ones.

`tomlctl/src/plan/milestone.rs` needed no edit: `milestone_index` is already `pub(super)`.

The accept check that runs the `plan_milestone` drop tests is left to the gate.
