Status: done — argument rule and command binding now accept a `done` flow

```toml run-note
files_touched = ["claude/skills/implement-engine/SKILL.md", "claude/commands/implement.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 52"
result = "pass"
```

## What changed

- `claude/skills/implement-engine/SKILL.md`: the `<slug>` argument rule now refuses stages other than `approved`, `running` or `done`, and says what a `done` flow still settles.
- `claude/commands/implement.md`: the `<slug>` binding row lists `done` too.
