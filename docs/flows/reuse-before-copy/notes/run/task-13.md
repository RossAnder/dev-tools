Status: done — `plan next` names the duplicate check in `beside` while it is owed alongside the reproduce check

```toml run-note
files_touched = [
    "tomlctl/src/plan/next.rs",
    "tomlctl/tests/plan_next.rs",
    "claude/skills/tomlctl/references/plan-next.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 13"
result = "pass"
```

## What changed

- `tomlctl/src/plan/next.rs`: `plan next` prints a `beside` list, `["duplicates"]` when the step is `reproduce` and the duplicate check is owed, `[]` otherwise. The owed test is now `duplicates_owed`, used by both the `duplicates` step and `beside`.
- `tomlctl/tests/plan_next.rs`: one test covering both checks owed, the duplicate check finished, a gate run recorded, a milestone of one task, and the `duplicates` step itself.
- `claude/skills/tomlctl/references/plan-next.md`: documents the key.
