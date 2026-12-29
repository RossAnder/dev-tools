Status: done — the key list for `plan next` in the re-entry reference now includes `surfaces`

```toml run-note
files_touched = ["claude/skills/implement-engine/references/reentry.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 79"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/reentry.md`: the Re-entry paragraph's key list gained `surfaces`, matching the keys `claude/skills/tomlctl/references/plan-next.md` gives. No other change.
