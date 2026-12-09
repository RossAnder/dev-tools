Status: done — ESCALATION_CHARS raised to 2000 in all six scripts, tests and agent text updated

```toml run-note
files_touched = ["claude/workflows/review-v2.js", "claude/workflows/plan-v2-investigate.js", "claude/workflows/plan-v2-prove.js", "claude/workflows/plan-v2-review.js", "claude/workflows/implement-v2-visual.js", "claude/workflows/implement-v2-milestone.js", "claude/workflows/tests/harness.test.mjs", "claude/workflows/tests/visual.test.mjs", "claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md", "claude/agents/ui-inspector.md", "claude/agents/plan-review-lead.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 42"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/"
result = "pass"
```

## What changed

- Six Workflow scripts: `ESCALATION_CHARS = 2000`.
- harness.test.mjs: five escalation tests use longer inputs and the 2000 cap.
- visual.test.mjs: the escalation-cap test asserts 2000. The twelve-states size test now uses a 300-character escalate, because three 2000-character escalations would exceed its 7000-character limit.
- The two worker bodies and ui-inspector now read "Keep it short; the Workflow cuts past 2000 characters." plan-review-lead's "cut to 300 characters" is now 2000.
