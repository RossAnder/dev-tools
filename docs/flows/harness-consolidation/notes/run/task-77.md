Status: done — carriers renamed to plain names and swept; task check passes

```toml run-note
files_touched = ["claude/commands/plan.md","claude/commands/implement.md","claude/commands/review.md","claude/commands/optimise.md","claude/commands/review-plan.md","claude/commands/apply.md","claude/commands/backlog.md","tomlctl/src/cli/dispatch/tests/carriers.rs","tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 77"
result = "pass"
```

## What changed
An earlier attempt had already moved the six carriers and swept the command files, backlog.md and the two carrier gate tests. I confirmed no -v2, v2 or checkpoint names remain in them and the task check passed (6 pass).
