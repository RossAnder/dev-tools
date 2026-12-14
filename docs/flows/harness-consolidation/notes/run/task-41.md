Status: done — nine v1 commands deleted and their dispatch-test rows removed

```toml run-note
files_touched = ["claude/commands/plan-new.md","claude/commands/plan-update.md","claude/commands/implement.md","claude/commands/review.md","claude/commands/review-apply.md","claude/commands/optimise.md","claude/commands/optimise-apply.md","claude/commands/review-plan.md","claude/commands/tdd.md","tomlctl/src/cli/dispatch/tests/carriers.rs","tomlctl/src/cli/dispatch/tests/finding_classes.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 41"
result = "pass"
```

## What changed
Removed the nine v1 command files, their nine rows in carrier_invokes_required_skills (carriers.rs), and the review-plan.md entry in PROSE (finding_classes.rs). Task check passed 4/4.
