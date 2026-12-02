Status: done — plan-review carrier and plan-flow.md check the binary with one capabilities --require call

```toml run-note
files_touched = ["claude/commands/review-plan-v2.md", "claude/skills/review-v2-engine/references/plan-flow.md"]

[[checks]]
command = "grep -q 'capabilities --require' on both files"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"
```

## What changed

- review-plan-v2.md: flow-mode pre-flight uses `tomlctl capabilities --require review_apply,capabilities_require,tasks_show_ref`; exit 1 or 2 means stale binary.
- plan-flow.md: section 1 step 1 uses one `--require` call with the ten prior names plus `capabilities_require` and `tasks_show_ref`; section 12 gains a bullet that brief and design edits from review apply are committed before the turn ends.
