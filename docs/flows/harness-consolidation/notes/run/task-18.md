Status: done — plan-structure cut, goal coverage folded into plan-grounding in record vocabulary

```toml run-note
files_touched = [
  "claude/skills/review-v2-lenses/lenses/plan-structure.md",
  "claude/skills/review-v2-lenses/lenses/plan-grounding.md",
  "claude/skills/review-v2-lenses/vocabulary.toml",
]

[[deviations]]
what = "No version bump on plan-grounding; the lens was edited in place"
why = "The lens skill's Content hashing section says version is display only and never hashed, and its Lifecycle section allows editing a stable lens in place with the content hash carrying the change into stats"
means = "detail: bump plan-grounding's version if the skill requires it"

[[deviations]]
what = "Goal coverage maps each brief goal to accept checks, contract checks and milestone gates, not to Success Criteria; a person-only criterion counts as covered when a handover names it"
why = "In a flow plan the brief's Success criteria are themselves the goals, and the checks that verify them are accept entries, contract checks and milestone gates; the old success: key and attended/observe wording had no record equivalent"
means = "detail: goals are the brief's Intent and Success criteria"

[[tangential]]
kind = "debt"
area = "claude/skills/review-v2-lenses/lenses/plan-executor.md"
summary = "Its Does not flag still attributes approver sections, goal coverage, format and Execution Policy conformance to plan-structure"
why = "plan-structure no longer exists; goal coverage now belongs to plan-grounding. The file is a sibling's, so it was left for that row"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 18"
result = "pass"

[[checks]]
command = "tomlctl review catalogue --builtin claude/skills/review-v2-lenses --check"
result = "pass"
```

## What changed

- `claude/skills/review-v2-lenses/lenses/plan-structure.md`: deleted.
- `claude/skills/review-v2-lenses/lenses/plan-grounding.md`: `goal-coverage` added to `owns`, with an Owns paragraph, three goal-coverage probes, a severity line and an `add`/`change` edit form on `task:<ref>.spec.accept`. The Question now asks the goal-coverage question too. The lens is rewritten in record vocabulary: goals come from the brief's Intent and Success criteria, `files`, `action` and `detail` replace Files line / Action / Detail, "User Decisions" becomes a decision, and the edit forms name `target` records (`task:<ref>.spec.accept[+]`, `task:<ref>.files`, `brief#<Section>`, `design/<file>.md#<anchor>`) rather than `plan_section`/`anchor_old`. A new Does not flag line gives grounded failure stories to plan-premortem.
- `claude/skills/review-v2-lenses/vocabulary.toml`: the `# plan-structure` block is gone (approver-sections, format-conformance and execution-policy cut), `goal-coverage` is now under `# plan-grounding`, and rollback-adequacy reads "Rollback that the plan's milestone commits cannot deliver."

The built-in catalogue validates (`--check` ok). The test fixtures in `tomlctl/tests/` that name `plan-structure` build their own catalogues, so this change does not affect them. Contract C4 still matches `plan-structure` in `claude/commands/review-plan-v2.md`, `lenses/plan-executor.md` and `lenses/plan-dependencies.md`. Sibling rows hold those files.
