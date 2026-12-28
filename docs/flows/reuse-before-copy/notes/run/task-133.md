Status: done — `plan probes --task` refuses an unknown task id with the shared `not_found` refusal

```toml run-note
files_touched = [
  "tomlctl/src/plan/probes.rs",
  "tomlctl/tests/plan_probes.rs",
  "claude/skills/tomlctl/references/plan-probes.md",
]

[[reuse]]
need = "refuse an unknown task id"
found = "tomlctl/src/tasks/schema.rs unknown_task"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 133"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_probes::an_unknown_task_is_refused_in_both_modes$/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/probes.rs`: the task arm of `refuse_out_of_store` returns `unknown_task`, so `--emit --task` and `--record --task` give kind `not_found` and "no task N in the store". The milestone arm is unchanged and still answers `validation`.
- `tomlctl/tests/plan_probes.rs`: `an_unknown_task_is_refused_in_both_modes` expects the new kind and words in both modes.
- `claude/skills/tomlctl/references/plan-probes.md`: the `--task` row names `kind=not_found`.

The accept check `review reproduce-status` is the gate's and was not run here.
