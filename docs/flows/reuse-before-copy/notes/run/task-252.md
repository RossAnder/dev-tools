Status: done — both base-skip sentences now link to the one account of which log paths count

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-run.md", "claude/skills/implement-engine/references/gate-fix.md"]

[[reuse]]
need = "the rule on which paths of a failed command's log count"
found = "claude/skills/tomlctl/references/plan-task-check.md, section Outcomes and exit"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 252"
result = "pass"
```

## What changed

- `claude/skills/tomlctl/references/plan-run.md`: the `base = "skip"` entry's second case now speaks of repo paths that count, linked to `plan-task-check.md`, section `Outcomes and exit`.
- `claude/skills/implement-engine/references/gate-fix.md`: the sentence in step 2 of the rerun at base does the same.

`plan-task-check.md` was not edited by this task; it already carried an uncommitted change before this task started.
