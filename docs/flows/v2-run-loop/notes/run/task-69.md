Status: done — section 12 sentence about /plan-v2 replaced as specified

```toml run-note
files_touched = ["claude/skills/review-v2-engine/references/plan-flow.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

`claude/skills/review-v2-engine/references/plan-flow.md` section 12: the sentence saying /plan-v2 does not reach the section now says it reaches it only through an amend re-check opened under `plan approve --amend`. The dispatch tests passed (56). The reproduce-status check is the gate's.
