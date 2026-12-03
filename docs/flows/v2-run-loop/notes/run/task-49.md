Status: done — escalate key documented in both plan-worker agents and ui-inspector

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md", "claude/agents/ui-inspector.md"]

[[checks]]
command = "grep -q escalate on the three agent files"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

Both plan-worker files got an "Escalating" section placed after the shared procedure block, so the shared block stays byte-identical. ui-inspector got a paragraph after its return object. All three name the optional `escalate` string and the 300-character cap, which matches ESCALATION_CHARS in implement-v2-milestone.js and implement-v2-visual.js. Other return keys are unchanged.
