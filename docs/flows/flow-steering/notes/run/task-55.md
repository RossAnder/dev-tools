Status: done — documented uncounted_runs and the nothing-left refusal, and added inputs.toml to the follow-up record lists

```toml run-note
files_touched = ["claude/skills/tomlctl/references/review-runs.md", "claude/skills/review-engine/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 55"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/review-runs.md`: added the `--unreviewed` sentence (`uncounted_runs`, refusal when finished runs cover every stamp) and `.claude/inputs.toml` in the follow-up record list.
- `claude/skills/review-engine/SKILL.md`: added `.claude/inputs.toml` to the same list under Bounds and scope.

Task 44 is done; the code's `shared_record` in `tomlctl/src/review/bounds.rs` still ignores both backlog.toml and inputs.toml, so the finding holds.
