Status: done — the implement engine's three pages now say the reproduce check covers defects

```toml run-note
files_touched = ["claude/skills/implement-engine/SKILL.md", "claude/skills/implement-engine/references/drain.md", "claude/skills/implement-engine/references/duplicate-check.md"]

[[reuse]]
need = "wording for which findings the reproduce check covers"
found = "claude/skills/implement-engine/SKILL.md, its two sentences on the reproduce check"
did = "extended"

[[tangential]]
kind = "defect"
area = "claude/skills/implement-engine/references/apply-rows.md"
summary = "The opening of the section Reproduce check (line 63) still says the check runs when a row's link carries `fixes`, is skipped where no row fixes a finding, and asks of each fixed finding whether the failure or cleanup can still occur"
why = "The check covers defects alone (Finding::is_reproduced), so the page that owns the step disagrees with SKILL.md, drain.md and plan-next.md"
proposal = "Say it runs when a row fixes a defect, is skipped where none does, and asks of each fixed defect whether its failure can still occur"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 74"
result = "pass"
```

## What changed

- `SKILL.md`: the Reproduce check row of the step table is skipped when no row "fixes a defect", and Vetting and harvest says the check asks "of each defect an apply row fixed".
- `references/drain.md`: item 1 runs the check when a row of the milestone "fixes a defect".
- `references/duplicate-check.md`: the end of "A row that fixes a finding" says the check runs before the gate "for those of these findings that are defects", and the end of section 4 says "when one fixes a defect".

The wording follows `Finding::is_reproduced`, which is true for defects alone, and the `reproduce` rows in `plan-next.md`. Section 3 of `duplicate-check.md` was left as it stands: a milestone that fixes only cleanups is covered there by "With nothing for the reproduce check to launch, dispatch it alone".

The leftover in `apply-rows.md` is outside this task's files and the finding does not name it. Task 66 held that file while this ran.
