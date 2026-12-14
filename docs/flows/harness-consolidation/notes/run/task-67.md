Status: done — review and plan references rewritten for the D cuts; plan close documented

```toml run-note
files_touched = ["claude/skills/tomlctl/references/review.md", "claude/skills/tomlctl/references/review-dispositions.md", "claude/skills/tomlctl/references/plan.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 67"
result = "pass"
```

## What changed

- review-dispositions.md: removed the export-v1 section, the exported-link and reopen-retire text, and renamed the section to Dispositions.
- review.md: removed the sync-v1 section, link-fields paragraph, the exported status, markdown-mode plan fields, v1_category, the stats `--outcomes` flag and `outcomes` bullet, and the export-v1 mentions.
- plan.md: removed the plan open execution-record and v1-flow lines, and added a `plan close` section (flags, refusals, output, warnings) with a contents entry.

The task check's two accept checks passed. One narrow check was noise: a compile failure in tomlctl/src/backlog files held by other workers.
