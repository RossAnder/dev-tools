Status: done — the cold reader judges a `call` entry against a needed task's promise

```toml run-note
files_touched = ["claude/agents/plan-cold-reader.md"]

[[provides]]
symbol = "Unactionable, uncallable code"
path = "claude/agents/plan-cold-reader.md"
use = "how the cold reader judges a `call` precedent entry"
changed = "code a needed task builds or changes is judged by that task's files and outcome, not the present tree"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 35"
result = "pass"
```

## What changed

`claude/agents/plan-cold-reader.md`: the uncallable-code bullet gained a sentence for code that a task in `needs` is to build or change. The `extend` remedy is now introduced as applying to code no needed task builds.
