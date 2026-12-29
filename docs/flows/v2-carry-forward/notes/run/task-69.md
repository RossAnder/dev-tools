Status: done — three help texts corrected

```toml run-note
files_touched = ["tomlctl/src/cli/types/plan.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 69"
result = "pass"
```

## What changed

`tomlctl/src/cli/types/plan.rs`, help text only:

- `plan checkpoint` now names what has changed since the user last agreed the direction.
- `plan emit reproduce-units` now says one launch per review store holding a defect the milestone's rows fix, and that a cleanup is never reproduced.
- `plan run start --step` and `plan run skip --step` now name the step names other plan verbs read.
