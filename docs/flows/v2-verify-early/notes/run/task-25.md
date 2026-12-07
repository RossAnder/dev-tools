Status: done — both review checks now say the fix for a vacuous test check is a narrower selection, never a pipe into grep

```toml run-note
files_touched = ["claude/skills/review-v2-lenses/checks/falsifiability.md", "claude/skills/review-v2-lenses/checks/two-control-probe.md"]

[[checks]]
command = "grep -q 'pipe into' falsifiability.md && grep -q 'pipe into' two-control-probe.md"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

Added one paragraph to each check, in the interpreting section of falsifiability.md and before the Success Criteria cross-check in two-control-probe.md. It states that the gate proves a named test from the suite's results, and that the fix is a narrower selection and never a pipe into grep or a second command for the same test. I did not run `tomlctl plan task-check`, because these are markdown files with nothing to format or lint.
