Status: done — the plan reference now points at the open-run rule in SKILL.md instead of listing the runs itself

```toml run-note
files_touched = ["claude/skills/plan-engine/references/open-and-challenge.md"]

[[reuse]]
need = "the list of runs that belong to /implement"
found = "claude/skills/plan-engine/SKILL.md, the open-run rule"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 40"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/open-and-challenge.md`, section "Open runs on re-entry": the paragraph listing the runs never abandoned or relaunched, and the ones asked about first, is replaced by a link to the open-run rule in SKILL.md, which already states both.
