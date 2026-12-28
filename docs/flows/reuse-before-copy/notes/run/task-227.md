Status: done — the minor severity case for a stale flag spelling is limited to the action or detail

```toml run-note
files_touched = ["claude/skills/review-lenses/lenses/plan-executor.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 227"
result = "pass"
```

## What changed

`claude/skills/review-lenses/lenses/plan-executor.md`, Severity calibration: the `minor` line now reads "a stale flag spelling in the action or detail with an obvious correction", so a wrong flag in an accept check falls under the `critical` line alone. The two-control-probe check already rates an accept check that cannot run as `critical` and was not edited.
