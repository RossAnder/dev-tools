Status: done — the path-item rule grants a helper's file for the sake of reuse

```toml run-note
files_touched = ["claude/skills/implement-engine/references/requests.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 20"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/requests.md`:

- Section 2, "A path item": a `why` naming a helper, rule or message and what will change in it, or an old copy and its kept replacement, is reason enough to grant. It is denied when a present user would be worse off, when it adds an unused option (by `shared-code.md`), or when a Non-goal or constraint rules the file out.
- There and under "What a worker sends": a denied or unanswered path asked for only for reuse does not fail the task, which finishes and notes what was left.

The row was marked `in-progress` after the edits rather than before them.
