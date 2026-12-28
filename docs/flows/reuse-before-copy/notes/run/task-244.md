Status: done — MutationPlan no longer carries the mutated document

```toml run-note
files_touched = [
  "tomlctl/src/items/mod.rs",
  "tomlctl/src/backlog/add.rs",
  "tomlctl/src/backlog/add_many.rs",
  "tomlctl/src/output.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 244"
result = "pass"
```

## What changed

- `tomlctl/src/items/mod.rs`: removed the `new_doc` field from `MutationPlan` and corrected its doc comment.
- `tomlctl/src/backlog/add.rs`: `preview_plan` takes only the outcomes; its caller updated. The task check's formatter adjusted this file.
- `tomlctl/src/backlog/add_many.rs`: caller updated.
- `tomlctl/src/output.rs`: the two tests no longer set the field; its comment is gone.
