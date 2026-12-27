Status: done — a question asked only to improve a helper no longer parks the task

```toml run-note
files_touched = ["claude/agents/plan-worker-lite.md", "claude/agents/plan-worker-deep.md"]

[[provides]]
symbol = "Looking first"
path = "claude/agents/plan-worker-lite.md"
use = "what a plan worker does when a question about improving a helper is unanswered or cannot be asked"
changed = "such a question no longer parks the task; the worker writes the copy and records it as `copied` (same in plan-worker-deep.md)"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 36"
result = "pass"

[[checks]]
command = "bash scripts/verify-shared-blocks.sh"
result = "pass"
```

## What changed

Both `claude/agents/plan-worker-lite.md` and `claude/agents/plan-worker-deep.md`, inside the `plan-worker-procedure` shared block, identically:

- Looking first, third paragraph: ends with the sentence the finding gives.
- Asking the user, step 4, and the `parked` bullet of Done, failed or parked: except a question asked only to improve a helper.
- Two further sentences in the same block said the same thing the finding removes, so each got the same exception: the introduction of Asking the user (a choice met after the one question parks the task) and the bullet on a finding a task fixes (an unanswered question parks the row). The finding's fix does not list them.
