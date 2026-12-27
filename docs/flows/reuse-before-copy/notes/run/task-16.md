Status: done — the five feature names, the two verbs and the new page are listed

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/README.md", "claude/skills/tomlctl/references/capabilities.md", "claude/skills/tomlctl/references/plan.md", "claude/skills/tomlctl/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 16"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/mod.rs`: `plan_duplicates`, `run_note_reuse`, `precedent_use`, `plan_view_usable` and `plan_next_beside` appended to `FEATURES`, each with a comment.
- `tomlctl/README.md`: the five names in the sample block and the feature table, and verb lines for `plan run duplicates` and `plan duplicates`.
- `claude/skills/tomlctl/references/capabilities.md`: one table row per name.
- `claude/skills/tomlctl/references/plan.md`: a pointer to `plan-duplicates.md` beside the other split-out pages.
- `claude/skills/tomlctl/SKILL.md`: both verbs in the verb index row, and `plan-duplicates.md` in the reference list.

The gate-run capability and catalogue tests were not run here.
