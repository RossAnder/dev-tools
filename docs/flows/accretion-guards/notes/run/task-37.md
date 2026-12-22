Status: done — the owner record is in every named store list, and the README and query.md rows match the code

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan-engine.md",
  "tomlctl/src/plan/lane.rs",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/review-engine/SKILL.md",
  "tomlctl/README.md",
  "CLAUDE.md",
  "claude/skills/tomlctl/references/query.md",
]

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-engine.md"
summary = "The lists of stores the lane check exempts omit the flow registry .claude/active-flow.toml"
why = "FlowPaths::new in tomlctl/src/plan/claims.rs exempts the registry, but the out_of_lane row, the tree_lane doc comment, run-milestone.md and drain.md do not say so"
proposal = "Name the registry beside the owner record in those four lists"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 37"
result = "pass"
```

## What changed

- `plan-engine.md` (`out_of_lane` row), `lane.rs` (`tree_lane` doc comment), `run-milestone.md` (lane
  check paragraph), `drain.md` (Out-of-lane edits), `finish.md` (flow-commit list), `review-engine/SKILL.md`
  (the flow's own stores under `--flow-bounds`) and `CLAUDE.md` (Flow data layout): the owner record
  is added. Read against `FlowPaths::new`, `FLOW_DATA_FILES` and the store list in `review/bounds.rs`,
  which all include it.
- `tomlctl/README.md`: `owned_store_guard` names owners; five defaulting reads, with a `review stats`
  bullet; the `audit_read_paths` row describes barred reads as `capabilities.md` does.
- `query.md`, Strict reads: `owners list` added. Both lists now match the `ReadIntegrityArgs` help.

The accept check on the findings' reproduction is run by the gate, not here.
