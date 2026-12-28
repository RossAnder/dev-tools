Status: done — the outcome mapping in plan-run.md now names `deferred_to_gate` as `not-run`

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-run.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 45"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan-run.md`: the sentence mapping task-check outcomes to an
attempt's checks now reads `noise`, `not_run` or `deferred_to_gate` as `not-run`, with the paragraph
rewrapped. No other text changed.
