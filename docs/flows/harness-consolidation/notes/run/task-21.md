Status: done — the review method's plan findings have one form, a record target with expect and new

```toml run-note
files_touched = [
  "claude/skills/review-v2-method/SKILL.md",
  "claude/skills/review-v2-method/references/finding-kinds.md",
  "claude/skills/review-v2-method/references/plan-records.md",
]

[[deviations]]
what = "Kept the 'Where each plan section lives' table, renamed 'Where each part of the plan lives', with its markdown-heading column replaced by plain names for the plan's parts, rather than cutting it"
why = "The work list allowed either cutting it or keeping it as a glossary; the action asks for plan-records.md to be the native plan vocabulary, and a native part-to-record map still helps a finder who checks the success criteria or the approach. Cutting it would lose that map. Easy to undo, and nothing a user sees changes"
means = "survey-1 section 2: cut the table once the lenses speak records natively, or keep it as a glossary"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 21"
result = "pass"
```

## What changed

- `claude/skills/review-v2-method/SKILL.md`: the Plan family section no longer has a Markdown mode and a Flow mode subsection, or the `plan_section`/`anchor_old`/`anchor_new` table. It is now one paragraph: a plan row names its record in `target`, carries `expect`/`new`/optional `proof`, and points to `references/plan-records.md`. Removed "This was v1's top drop class" from Never a finding.
- `references/finding-kinds.md`: removed the markdown plan-family example (`docs/plans/export.md`, `plan_section`, `anchor_old`). The intro paragraph that followed it now introduces the record-target example on its own. The invented hygiene example "The v1 export endpoint" stays, as the constraint requires.
- `references/plan-records.md`: retitled "Plan findings". The intro describes a plan as a flow's records, with no markdown or v2-flow framing. Removed the Precedence paragraph. The section-mapping table is now a native part-to-record map, and it adds `brief#Intent`. Removed "on a v2 flow" from the `line` rule and from the PRIOR heading.

Sibling lens and method files that still name `plan_section` belong to other tasks in this milestone. Once this edit lands, they lose the translation paragraph that used to redirect them.
