Status: done — `plan checkpoint` prints `direction.left`, and the page on the work left reads it from there

```toml run-note
files_touched = [
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/tests/plan_checkpoint.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/plan-engine/references/rest-of-flow.md",
  "claude/skills/flow-preflight/SKILL.md",
]

[[provides]]
symbol = "direction.left"
path = "tomlctl/src/plan/checkpoint.rs"
use = "list the milestones of a flow that no work has begun on, from plan checkpoint"
changed = "plan checkpoint prints a left key in direction, whether or not a direction was agreed; feature checkpoint_work_left"

[[reuse]]
need = "which milestones of a flow are left to begin"
found = "tomlctl/src/plan/checkpoint.rs WorkLeft"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 97"
result = "pass"
```

## What changed

- `checkpoint.rs`: `direction` builds `WorkLeft` before the early return and puts its milestone ids in both objects as `left`.
- `plan_checkpoint.rs`: the whole-object asserts carry `left`, and `direction_lists_the_milestones_left` is new.
- `types/mod.rs`, `capabilities.rs`, `README.md`, `capabilities.md`, `flow-preflight/SKILL.md`: the feature `checkpoint_work_left`, required by the `plan` and `implement` rows.
- `plan-next.md`: `left` holds the definition of the milestones left, and `changed` covers those.
- `rest-of-flow.md`: the work left is what `direction.left` names.

The edit to `checkpoint.rs` was made with a short script rather than the Edit tool. The task check's formatter then rewrapped it, and the diff of that file holds only the intended change.
