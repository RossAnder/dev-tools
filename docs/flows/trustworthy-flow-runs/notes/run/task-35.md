Status: done — plan-risk splits malformed from missing handover rows, plan-flow pre-flight requires handover_review_edits, and the `done` exception is stated in all three files

```toml run-note
files_touched = [
  "claude/skills/review-lenses/lenses/plan-risk.md",
  "claude/skills/review-engine/references/plan-flow.md",
  "claude/skills/review-method/references/plan-records.md",
]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 35"
result = "pass"
```

## What changed

- `claude/skills/review-lenses/lenses/plan-risk.md`: the handover sentence is split (F88). A malformed handover row (a step an agent could perform, bundled steps, a bad `reason`, a missing `when` or `done_when`) is a defect with a `new` on the field at fault, user tier. A missing row has no record to target, so it is a defect with no `new` on `task:<ref>.detail` naming the handover `plan handover set` should mint, or one with `blocked_on = "design"`. Also states the `done` exception (F90).
- `claude/skills/review-engine/references/plan-flow.md`: `handover_review_edits` appended to the pre-flight `capabilities --require` list, matching `claude/commands/plan.md` (F89). The question-tier paragraph now carries the `done` exception (F90).
- `claude/skills/review-method/references/plan-records.md`: the `handover:H<n>.<field>` row's Edits cell now says a `done` edit is never applied, since only `plan handover done` marks a step performed (F90). Confirmed against the `tomlctl/src/review/apply.rs` tests (around line 887 and 1150), where apply refuses a `handover:H1.done` edit and names `plan handover done`.
