Status: done — the path ruling now allows a change to a present user that the user approved

```toml run-note
files_touched = ["claude/skills/implement-engine/references/requests.md"]

[[provides]]
symbol = "A path item"
path = "claude/skills/implement-engine/references/requests.md"
use = "how the orchestrator rules a worker's request for a file"
changed = "a change that leaves a present user worse off is granted when a binding decision records the user allowed it, and the orchestrator reads those decisions before ruling"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 37"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/requests.md`: section 2 now has the orchestrator read the decisions binding the task, with the worker view, beside the row and the Non-goals. The path item's denial for leaving a present user worse off gained the exception for a recorded user decision.

The task check exited 0. It reported one `noise` result: a compile error in `tomlctl/src/review/bounds.rs`, which another task holds.
