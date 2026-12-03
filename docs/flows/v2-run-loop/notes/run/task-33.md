Status: done — verifier has a converted_from branch; one-row verify routes converted rows to it

```toml run-note
files_touched = ["claude/agents/review-verifier.md", "claude/skills/review-v2-engine/references/agent-waves.md"]

[[checks]]
command = "grep -q 'converted_from' claude/agents/review-verifier.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- review-verifier.md: added a "Converted rows" paragraph. A row with `converted_from` is judged on whether the fix does what it says and nothing else, never on whether the documented intent is a defect.
- agent-waves.md: the One-row verify section now sends a converted row to the verifier, not a checker, with that branch.
