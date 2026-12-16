Status: done — capabilities added to the three carriers' step-3 lists

```toml run-note
files_touched = ["claude/commands/implement.md","claude/commands/apply.md","claude/commands/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 29"
result = "pass"
```

## What changed
Appended gate_standing, relative_transcripts, audit_read_paths to implement.md and apply.md step 3; ui_describe, handover_review_edits to plan.md step 3.
