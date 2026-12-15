Status: done — review engine bounds to unreviewed work and its close handles checkpoint calls

```toml run-note
files_touched = ["claude/skills/review-engine/SKILL.md", "claude/skills/review-engine/references/triage-and-close.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 25"
result = "pass"
```

## What changed
- SKILL.md: flow-bounds rule gains `--unreviewed` (opening line says so, whole flow on request); capability list gains `review_unreviewed` and `backlog_check_batch`.
- triage-and-close.md: backlog picks point to the capture skill's verdicts and fields; apply hand-off and close summary return to a checkpoint instead of naming /apply.
