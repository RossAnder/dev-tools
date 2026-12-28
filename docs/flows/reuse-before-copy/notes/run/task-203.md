Status: done — gate list keys, rerun placeholders and plan stage output each have one page

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/gate.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-progress.md",
  "claude/skills/tomlctl/references/gates-config.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/review-runs.md",
]

[[provides]]
symbol = "gate run-list: top-level keys of list.toml"
path = "claude/skills/tomlctl/references/gate.md"
use = "what each top-level key of a run directory's list.toml is for and whether run-list acts on it"
changed = "the header keys and keep_going are listed there, with the meaning of scope and round"

[[provides]]
symbol = "plan stage"
path = "claude/skills/tomlctl/references/plan-engine.md"
use = "the output of plan stage"
changed = "it now describes review_delta; plan.md and review-runs.md point to it"

[[reuse]]
need = "the meanings of the rerun placeholders"
found = "claude/skills/tomlctl/references/gate.md gate rerun"
did = "called"

[[reuse]]
need = "the keys of list.toml"
found = "claude/skills/tomlctl/references/gate.md gate run-list"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 203"
result = "pass"
```

## What changed

- `gate.md`: a table of the top-level keys of `list.toml` (`milestone`, `round`, `scope`, `keep_going`, `transient`, `transient_defaults`, `command`), saying which `gate run-list` acts on.
- `plan-engine.md`: `plan stage` shows and describes `review_delta`; the rerun placeholder passages and the `{ids}` example point to `gate rerun` or are reworded; the run-directory bullet links the top-level keys.
- `plan-progress.md`: the header paragraph links the keys; the meanings of `scope` and `round` moved to `gate.md`.
- `gates-config.md`: only `plan emit gate-list` is said to print `gates_config`.
- `plan.md`, `review-runs.md`: point to `plan-engine.md` for `review_delta`.
