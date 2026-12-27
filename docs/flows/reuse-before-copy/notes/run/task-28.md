Status: done — the first launch, the duplicate-check step name, the gate-command test, the outcome tally and the cleanup support word each have one home

```toml run-note
files_touched = [
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/schema_duplicates.rs",
  "tomlctl/src/plan/run_duplicates.rs",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 28"
result = "pass"
```

## What changed

- `checkpoint.rs`: `implement_step`, `first_launch` (optional task id, used by `respecified` and by `time_to_gate`) and `CLEANUP_SUPPORT`, which `PASS_SUPPORT` also uses.
- `duplicates.rs`: uses those, `DUPLICATES_PREFIX` and `Counts`; its own tally, step name, launch rule and support word are gone.
- `next.rs`: `duplicates_owed` takes whether the milestone has a gate command; the step rule passes the answer from the gate sets it already built, and the reproduce step builds its own. The in-progress rule takes the launch step name from `implement_step`.
- `stage.rs`: `DUPLICATES_PREFIX` beside `SURVEY_PREFIX`.
- `gate/list.rs`: `GateSets::holds_a_command`.
- `schema_duplicates.rs`: `Counts`, `DuplicateCheck::counts` and `Counts::to_json`, which writes the five keys in the order both leaves printed them.
- `run_duplicates.rs`: reports the counts from the stored row.
