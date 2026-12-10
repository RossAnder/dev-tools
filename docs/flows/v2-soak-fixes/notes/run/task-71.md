Status: done — gate.md round rule, Monitor liveness and narrow-run wording fixed; plan run gate --narrow help updated

```toml run-note
files_touched = ["claude/skills/implement-v2-engine/references/gate.md", "tomlctl/src/cli/types/plan.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 71"
result = "pass"
```

## What changed
- gate.md: `<n>` rule now fix round `<h+1>` (0 when no run failed); the overrun Monitor ends on stale `updated_at` (60 s) and caps the wait for progress.json; Stop to fix and A stopped runner now stop the Monitor; the narrow-run sentence follows the closing-run rule.
- plan.rs: `--narrow` help reworded to match.
