Status: done — v1 lines removed from both carriers; verification required only with ui-inspector on a UI milestone

```toml run-note
files_touched = ["claude/commands/implement-v2.md", "claude/commands/apply-v2.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 31"
result = "pass"
```

## What changed
implement-v2.md: dropped the /implement v1 sentence and the envelope paragraph; step 6 requires only the two workers, and verification is checked with ui-inspector once a UI milestone is picked.
apply-v2.md: dropped the v1 /review-apply sentence; step 6 requires only the two workers and adds the UI-milestone check of ui-inspector and verification.
