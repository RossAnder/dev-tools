Status: done — six -v2 Workflow scripts deleted, links pruned in both config dirs

```toml run-note
files_touched = ["claude/workflows/implement-v2-milestone.js", "claude/workflows/implement-v2-visual.js", "claude/workflows/review-v2.js", "claude/workflows/plan-v2-review.js", "claude/workflows/plan-v2-investigate.js", "claude/workflows/plan-v2-prove.js"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 88"
result = "pass"
```

## What changed

Deleted the six -v2 scripts under claude/workflows. Dry-ran the link script for ~/.claude-work and ~/.claude: each would prune exactly the six dangling links. Ran both for real: pruned 6 in each. The eggshell themes were refused (expected, links to another repo). Task check passed.
