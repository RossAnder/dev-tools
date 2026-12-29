Status: done — the step-name clause of the two `--step` helps is written once

```toml run-note
files_touched = ["tomlctl/src/cli/types/plan.rs"]

[[reuse]]
need = "a help string built from a shared part"
found = "tomlctl/src/cli/types/shared.rs ndjson_source and json_payload, macros expanding to concat!"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 86"
result = "pass"
```

## What changed

`tomlctl/src/cli/types/plan.rs`: a file-local `step_names_read!` macro holds the clause, and the `--step` help of `PlanRunStartArgs` and `PlanRunSkipArgs` is `concat!` of each opening and the macro.

The printed help was not compared against a rebuilt binary: the build in `target/debug` predates the edit. Each opening plus the clause is character for character the earlier string.
