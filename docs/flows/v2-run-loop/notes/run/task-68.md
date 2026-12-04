Status: done — step 4 names bare /apply-v2 only when step 5 finishes the run; accept row stages the proposal's fix

```toml run-note
files_touched = ["claude/skills/review-v2-engine/references/triage-and-close.md"]

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

triage-and-close.md: stage 8 step 4 now names the bare form only when every pick sits on this run and step 5 will finish it, and says to name explicit ids when step 5 is skipped for an overdue proposal or the finish is left refused. The `accept F6` mapping row now stages the proposal's fix (the preview text, or the user's note), never the picked label.
