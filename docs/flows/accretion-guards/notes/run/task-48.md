Status: done — the four lists of stores the lane check exempts name the flow registry

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan-engine.md",
  "tomlctl/src/plan/lane.rs",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/drain.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 48"
result = "pass"
```

## What changed

- `plan-engine.md`: the `out_of_lane` row names the flow registry `.claude/active-flow.toml` after the owner record.
- `run-milestone.md`: the paragraph on what the verb counts in names it after the owner record.
- `drain.md`: the `Out-of-lane edits` paragraph names it after the owner record.
- `lane.rs`: the doc comment of `tree_lane` names the flow registry after the owner record.

All four files already held uncommitted edits when this task started; those were left as found.
