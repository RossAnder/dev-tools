Status: done — the implement engine skill names only plain commands, skills, Workflows, stores, run dirs, flags and keys

```toml run-note
files_touched = [
  "claude/skills/implement-engine/SKILL.md",
  "claude/skills/implement-engine/references/apply-rows.md",
  "claude/skills/implement-engine/references/drain-leftovers.md",
  "claude/skills/implement-engine/references/drain.md",
  "claude/skills/implement-engine/references/finish-reentry.md",
  "claude/skills/implement-engine/references/finish.md",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/implement-engine/references/gate.md",
  "claude/skills/implement-engine/references/questions.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/references/replan.md",
  "claude/skills/implement-engine/references/report.md",
  "claude/skills/implement-engine/references/requests.md",
  "claude/skills/implement-engine/references/run-milestone.md",
  "claude/skills/implement-engine/references/visual.md",
]

[[deviations]]
what = "drain.md names only scripts/link-claude.sh as the link script; the PowerShell twin is dropped rather than renamed to link-claude.ps1"
why = "scripts/link-v2-review.ps1 is deleted in the working tree and no link-claude.ps1 exists (only scripts/link-claude.sh), so naming a .ps1 would point at a missing file"
means = "survey-1 section 0 map: scripts/link-v2-review.{ps1,sh} -> scripts/link-claude.{ps1,sh}"

[[deviations]]
what = "Wording choices where checkpoint meant the milestone: SKILL.md's --milestone refusal now reads 'one the store does not hold' (was 'one that names no checkpoint in the store'); replan.md reads '`milestone` names this milestone' (was '`checkpoint` is the milestone'); run-milestone.md reads '`--milestone` names a milestone the store carries' (was 'a checkpoint or milestone')"
why = "After D32 merges [[checkpoints]] into [[milestones]] there is one record, so the either/or wording has nothing left to distinguish"
means = ""

[[deviations]]
what = "The backlog --origin and inputs handle --by values become `implement` (were `implement-v2`)"
why = "Follows the command rename; tomlctl/src/backlog/add.rs tests already store origin \"implement\", and neither field is validated against a list"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 105"
result = "pass"
```

## What changed

Names and wording only, no procedure step changed, across all fifteen files of `claude/skills/implement-engine/`:

- Commands: `/implement-v2`, `/plan-v2`, `/apply-v2` became `/implement`, `/plan`, `/apply`.
- Skills: `implement-v2-engine`, `plan-v2-engine`, `review-v2-engine`, `apply-v2-engine` and `v2-dialogue` became `implement-engine`, `plan-engine`, `review-engine`, `apply-engine` and `dialogue`. This covers the self-edit rule's list in SKILL.md rule 9, the snapshot loop in run-milestone.md and its `cp` target. The two relative links into the plan engine now point at `../plan-engine/references/...`, and both resolve.
- Workflows: `implement-v2-milestone`, `implement-v2-visual` and `review-v2-pipeline` lost their `-v2`, in the `Workflow({name})` calls and in the `plan run start --workflow` values.
- Stores and run dirs: `review-v2.toml` became `review.toml`, `.claude/review-v2/` became `.claude/review/`, and `.implement-v2-runs/` became `.implement-runs/`.
- Checkpoint to milestone: `--where checkpoint=<id>` became `--where milestone=<id>`, the `checkpoint` select field became `milestone`, `tasks ready --checkpoint` became `--milestone`, `review schedule --checkpoint` became `--milestone`, and the replan record key `checkpoint = "<id>"` became `milestone = "<id>"`. These were checked against the current tomlctl sources: no `checkpoint` is left in `tomlctl/src`, and `tasks ready` and `review schedule` take `--milestone`.
- Prose: "v2 plan", "Implement v2 engine", "v2 review store", "plan-v2 elaboration" and "a v2 command" lost the `v2`.

The first task-check call failed only on files other tasks held: the tomlctl skill references, which in-flight task 83 was sweeping, and `flow-contract-task-store`. None of my files was named. After task 83 finished, the call exited 0.

The running engine reads the snapshot taken at this milestone's first launch, so these edits reach only the next session.
