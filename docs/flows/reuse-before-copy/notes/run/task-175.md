Status: done — the gate retry, rerun placeholder, worker write and probe key rules are each stated once

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/gate.md",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
]

[[provides]]
symbol = "gate run-list: list.toml keys"
path = "claude/skills/tomlctl/references/gate.md"
use = "every key of a run's list file, the retry rule linked to the gates-config page"
changed = "adds transient_defaults, the transient, retry and runners rows and the setup tier; a transient match alone no longer reads as rerunning a command"

[[reuse]]
need = "when a failed gate command is retried"
found = "claude/skills/tomlctl/references/gates-config.md Transients and retries"
did = "called"

[[reuse]]
need = "the placeholders of a rerun template"
found = "claude/skills/tomlctl/references/gate.md gate rerun"
did = "called"

[[reuse]]
need = "which store writes a plan worker may make"
found = "claude/agents/plan-worker-deep.md What you never do"
did = "called"

[[reuse]]
need = "when a supplied probe key is accepted"
found = "claude/skills/tomlctl/references/tasks-store.md Store shape"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 175"
result = "pass"
```

## What changed

- `gate.md`: the retry step links to the gates-config page; the list file text and table gain the keys named above, checked against `read_list` in `tomlctl/src/gate/run_dir.rs`.
- `plan-milestone.md` and `tasks-store.md`: the placeholder lists are replaced by a link to `gate rerun`.
- `flow-contract-task-store/SKILL.md`: the row write stays and the other worker writes link to the worker body's rule; both probe sentences link to, or defer to, the store page.

The third rerun placeholder site, in `write-and-prove.md`, belongs to another task and was not touched.
