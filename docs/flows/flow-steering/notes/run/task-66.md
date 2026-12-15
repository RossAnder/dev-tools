Status: done — plan/serves-unknown now maps to a milestone update remedy

```toml run-note
files_touched = ["tomlctl/src/plan/stage.rs", "tomlctl/tests/plan_stage.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 66"
result = "pass"
```

## What changed
- stage.rs: new `SERVES_UPDATE` ("plan milestone update --serves <ids>"), mapped from `plan/serves-unknown` in `remedy`, added to `PROVE_ORDER` after `MILESTONE_UPDATE`, and to the class table unit test. The existing deferral remedy string is deferral-specific, so a separate constant was used.
- plan_stage.rs: test `an_unknown_served_criterion_points_at_milestone_update`.
