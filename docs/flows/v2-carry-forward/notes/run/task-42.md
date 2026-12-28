Status: done — `plan request add --json` help now spells the `writes` key

```toml run-note
files_touched = ["tomlctl/src/cli/types/plan.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 42"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/plan.rs`: the payload literal in the `--json` help of `PlanRequestAddArgs` ends with `"writes":[{"path","from"}]`. The doc comment of `PlanRequestOp::Add` now names files under `.claude/` for tomlctl to write.
