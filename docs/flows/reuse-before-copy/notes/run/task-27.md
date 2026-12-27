Status: done — the pre-flight rows require the new capabilities and CLAUDE.md says where the shared-code rules live

```toml run-note
files_touched = ["claude/skills/flow-preflight/SKILL.md", "CLAUDE.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 27"
result = "pass"
```

## What changed

- `claude/skills/flow-preflight/SKILL.md`: `precedent_use` added to the `plan` row; `plan_duplicates`, `run_note_reuse`, `plan_view_usable` and `plan_next_beside` to the `implement` row; `plan_duplicates` to the `review` row.
- `CLAUDE.md`: a new `Shared code` section after `Implement`, pointing to `shared-code.md`, the duplicate check, `tomlctl plan duplicates`, the larger cleanup of a folder and how to stop it, and `/review --copies <folder>`.
