Status: done — every line of the commit skill that says where a body wraps names `body_wrap_at`, with the default stated once

```toml run-note
files_touched = ["claude/skills/commit-conventions/SKILL.md"]

[[reuse]]
need = "the answer for the column a commit body wraps at"
found = "claude/skills/commit-conventions/SKILL.md Step 5: Execute the commit"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 243"
result = "pass"
```

## What changed

`claude/skills/commit-conventions/SKILL.md`, as a reader sees it:

- Step 3, Body: `wrap at 72` now reads wrap at the project's `body_wrap_at` (default 72). This is the one place the default is stated.
- Step 3, Per-dialect branches, Gitmoji and Plain: `50/72` named the body's column in shorthand, so both lines now say the subject's length limits and `body_wrap_at`. The task's detail did not list these two lines; its action covers every line that names the column. The subject's limits themselves are unchanged.
- Step 4 checklist: `wrapped at 72` now reads wrapped at `body_wrap_at`.
- Step 5: names `body_wrap_at` without repeating the default.

The subject's 72-character lines are untouched.
