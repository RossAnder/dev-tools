Status: done — both plan Workflow indexes now carry capped escalations, last

```toml run-note
files_touched = ["claude/workflows/plan-v2-investigate.js", "claude/workflows/plan-v2-prove.js"]

[[checks]]
command = "grep -q 'escalations' claude/workflows/plan-v2-investigate.js && grep -q 'escalations' claude/workflows/plan-v2-prove.js"
result = "pass"
```

## What changed

Both scripts gained an optional `escalate` string in the agent return schema, an `ESCALATION_CHARS = 300` cap, and an `escalations` array returned as the last index key. Each entry holds the lens or milestone id and the capped text. Existing keys and args are unchanged. Not run: Workflow scripts use a top-level return, so they were checked by reading.
