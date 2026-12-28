Status: done — `tasks show` is documented and tested with a target form records do have, `task:<ref>.spec.accept[0]`

```toml run-note
files_touched = ["claude/skills/tomlctl/references/tasks.md", "tomlctl/src/tasks/show.rs", "tomlctl/tests/tasks_read.rs"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 241"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(a_ref_prints_the_same_object_as_its_id) + test(keys_resolve_ids_refs_and_task_targets)'"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/tasks.md`: the positional row of `tasks show` says a ref is also taken as `task:<ref>` or as a target below it, such as `task:<ref>.spec.accept[0]`.
- `tomlctl/src/tasks/show.rs`: the doc of `resolve_keys` says the same, and `keys_resolve_ids_refs_and_task_targets` uses the `.spec.accept[0]` form. The task check's formatter then split that test's array over several lines.
- `tomlctl/tests/tasks_read.rs`: `a_ref_prints_the_same_object_as_its_id` uses the new form, in its doc and its keys.

The parser is unchanged: it cuts the key at its first dot. No `task:<ref>.acceptance` form was found elsewhere under `claude/`, `tomlctl/`, `glimpse/` or `docs/references/`.

The test build printed one dead-code warning, on `MutationPlan`, which none of this task's files defines or was changed to affect.
