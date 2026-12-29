Status: done — `plan_outcomes` asks `Run::plan_cover` whether a run covers one milestone

```toml run-note
files_touched = ["tomlctl/src/review/stats.rs"]

[[reuse]]
need = "tell whether a plan review run covers one milestone"
found = "tomlctl/src/review/store.rs Run::plan_cover"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 102"
result = "pass"
```

## What changed

`tomlctl/src/review/stats.rs`: the `after_approval` test in `plan_outcomes` compares `run.plan_cover()` with `store::PlanCover::Milestone` in place of reading the `recheck_milestone` field. The two lines that print the stored `rechecks` and `recheck_milestone` fields are unchanged.
