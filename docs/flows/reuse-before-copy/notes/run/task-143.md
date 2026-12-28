Status: done — both reference pages hold the added fact and the `MutationPlan` comment names only functions that exist

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan-check.md",
  "claude/skills/tomlctl/references/generated.md",
  "tomlctl/src/items/mod.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 143"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/plan-check.md`: the `plan/ui-milestone-no-states` row says a folder entry that could hold a matching path counts too.
- `claude/skills/tomlctl/references/generated.md`: the `inputs` row says a trailing `/` of a glob is ignored, as a leading `./` is.
- `tomlctl/src/items/mod.rs`: the `MutationPlan` doc comment names `compute_apply_mutation_with` in place of `compute_remove_mutation`, which does not exist. The file also holds an earlier task's uncommitted edits, left as they were.
