Status: done — plan-risk, plan-executor and plan-premortem now read and target a flow's records

```toml run-note
files_touched = [
  "claude/skills/review-v2-lenses/lenses/plan-risk.md",
  "claude/skills/review-v2-lenses/lenses/plan-executor.md",
  "claude/skills/review-v2-lenses/lenses/plan-premortem.md",
]

[[deviations]]
what = "plan-risk's milestone edit form targets task:<ref>.checkpoint (moving a risky task into an existing milestone of its own); a milestone that does not exist yet is a blocked_on = design defect"
why = "The old form added a checkpoint marker to the Execution Policy list; on a v2 flow a task's milestone is its checkpoint field, and plan-records.md lists no target that creates a milestone"
means = ""

[[deviations]]
what = "plan-premortem gained an accept-check edit form (task:<ref>.spec.accept[+]) beside the brief#Success criteria form, and its Risks-entry form became a spec constraint on the task the story runs through"
why = "A v2 flow has no Risks section; Success criteria edits are user-tier, so an accept check is the applicable record that fails when the story comes true"
means = ""

[[deviations]]
what = "plan-executor's task-sizing drops 'the plan-format contract's per-task cap' for a one-session judgement"
why = "The cap belongs to the v1 plan-output-format contract; no v2 rule in tomlctl/references/plan.md or plan-v2-engine sets a per-task file cap"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 19"
result = "pass"
```

## What changed

- `plan-risk.md`: the question, both checkpoint concerns and the probes now treat a milestone's commit as the rollback unit, so "declared checkpoint policy" is gone, matching the milestone-commit wording task 18 gives `rollback-adequacy` in vocabulary.toml. After Merge bullets are now handover rows only, judged on `reason`, `when` and `done_when`, and the v1 `install:`/`success:` homes are dropped. Summary and Success Criteria became the brief's Intent and Success criteria. "User Decisions or Risks" became decisions, the brief's Non-goals or design files. Cadence wording became the milestone cut. The edit forms are now `target`/`expect`/`new` record targets, and `FORMAT CONTRACT` was dropped in favour of `STORE CHECK`.
- `plan-executor.md`: the Files line became the task's `files`, and Acceptance became accept checks with `forward`, `guard` and `falsifier` kinds, read from `tasks show --with spec`. The preamble became what `plan view --for worker` prints, with the decisions, contracts and design bound to the task. The context the implementer is withheld is now what that view withholds (other rows, the planner's notes, unbound records). The plan-structure, approver-section and Execution Policy wording is cut from Does not flag. The edit forms name `task:<ref>.files`, `.action`, `.detail` and `.spec.accept[...]`.
- `plan-premortem.md`: Summary and Success Criteria became the brief's Intent and Success criteria plus the tasks' accept checks, and "plan text" became the flow's records. The edit forms now target records.

Each lens keeps its owns tags, activation, mode and severity levels. Only the hashed sections' wording changed, and the catalogue skill says hashing alone carries the change, so no version bump was needed. The task check (the `cli::dispatch::tests` narrow check and the accept rg) passed.
