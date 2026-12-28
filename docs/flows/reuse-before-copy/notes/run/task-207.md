Status: done — gates-config.md states when the config is read as committed, and the plan-engine.md row links to it

```toml run-note
files_touched = ["claude/skills/tomlctl/references/gates-config.md", "claude/skills/tomlctl/references/plan-engine.md"]

[[reuse]]
need = "the rule for when the gates config is read as committed"
found = "claude/skills/tomlctl/references/gates-config.md Working tree or HEAD"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 207"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/gates-config.md`, "Working tree or HEAD": the condition now names the task's `files` and a granted path or write on a request in `plan.toml`, as `milestone_config` in `tomlctl/src/plan/gate/list.rs` reads it.
- `claude/skills/tomlctl/references/plan-engine.md`, `gates_config` row: says what the key prints and when it is absent, and links to that section for the condition and the fallback.
