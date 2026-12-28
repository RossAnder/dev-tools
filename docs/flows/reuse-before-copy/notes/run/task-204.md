Status: done — no page of the four offers `acceptance` or `deps_note` as a task row field

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/plan-request.md",
  "claude/skills/tomlctl/references/backlog-reconcile.md",
  "claude/skills/review-method/references/plan-records.md",
  "claude/skills/review-method/references/finding-kinds.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 204"
result = "pass"
```

## What changed

- `plan-request.md`: the list of searched texts drops `acceptance`.
- `backlog-reconcile.md`: `--adopt` is described as searching the title, action and detail.
- `plan-records.md`: the prose row and the `task:<ref>.<field>` list drop `acceptance` and `deps_note`.
- `finding-kinds.md`: the worked defect row targets `task:add-the-export-verb.spec.accept[0]`, with whole-entry `expect` and `new`; the line still parses as JSON.

`tasks-store.md` and `tasks.md` are unchanged.
