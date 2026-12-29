Status: done — the list for taking the other version now takes the declined version's checks off the rows that built the surface

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finished-look.md"]

[[reuse]]
need = "a rule that takes the checks of a declined version off the rows that built the surface"
found = "claude/skills/implement-engine/references/finished-look.md, Checks of what the user declined"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 80"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/finished-look.md`: one entry added to the list under `Take the other version: one row per surface`, linking `Checks of what the user declined`, where the steps stay.
