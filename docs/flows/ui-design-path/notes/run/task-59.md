Status: done — the swap rows now say what a worker does when the first patch command fails

```toml run-note
files_touched = ["claude/skills/implement-engine/references/finished-look.md"]

[[reuse]]
need = "what follows a failed first patch command in a row that moves versions"
found = "claude/skills/implement-engine/references/finished-look.md, Putting a version in or out by its patch"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 59"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/finished-look.md`: one bullet added under `What else the means say:`, ahead of the bullet on the third command. The file already held uncommitted edits from earlier tasks, which are left as they were.
