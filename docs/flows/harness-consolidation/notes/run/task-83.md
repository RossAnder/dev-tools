Status: done — the tomlctl skill and references name the milestone flags, keys, classes and the plain store, run-dir, skill, command and Workflow names

```toml run-note
files_touched = [
  "claude/skills/tomlctl/SKILL.md",
  "claude/skills/tomlctl/references/agents.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/references/flow.md",
  "claude/skills/tomlctl/references/gate.md",
  "claude/skills/tomlctl/references/inputs.md",
  "claude/skills/tomlctl/references/output-options.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-milestone.md",
  "claude/skills/tomlctl/references/plan-probes.md",
  "claude/skills/tomlctl/references/plan-progress.md",
  "claude/skills/tomlctl/references/plan-request.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan-task-check.md",
  "claude/skills/tomlctl/references/plan.md",
  "claude/skills/tomlctl/references/query.md",
  "claude/skills/tomlctl/references/review-apply.md",
  "claude/skills/tomlctl/references/review-dispositions.md",
  "claude/skills/tomlctl/references/review-runs.md",
  "claude/skills/tomlctl/references/review.md",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/tasks-write.md",
  "claude/skills/tomlctl/references/tasks.md",
  "claude/skills/tomlctl/references/write.md",
  "tomlctl/src/cli/dispatch/tests/finding_classes.rs",
]

[[deviations]]
what = "Edited tomlctl/src/cli/dispatch/tests/finding_classes.rs, outside the task's files, granted by request Q15"
why = "a_class_shape_is_required_of_both_sides still asserted that the tasks source raises plan/orphan-row and policy/origin-value, which task 69 removed; it was the only failing check in this task's dispatch-tests run. The two source assertions were dropped and the synthetic-table half kept"
means = "Touch no file outside this task's files"

[[deviations]]
what = "Also removed stale v1 names the accept regex does not cover: the dedupe_by/dedup_id_auto capability row, array-append, tasks import-plan/render, execution-record.toml in the snapshot integrity row, rollback_events and policy.checkpoints in examples, plan_path in backlog class rows, acceptance in the tasks list grep defaults"
why = "The outcome requires that no flag, key, class, capability or name the skill gives is missing from the CLI; each was checked against tomlctl/src and the debug binary's help"
means = ""

[[tangential]]
kind = "debt"
area = "tomlctl/src/cli/types/tasks.rs"
summary = "The tasks group help still says it imports a plan's `## Tasks` section, a verb that no longer exists"
why = "Help text names a removed v1 verb"

[[tangential]]
kind = "debt"
area = "tomlctl/src/review/schedule.rs"
summary = "review schedule --flow help still says 'The v2 flow whose tasks.toml receives the fix tasks'"
why = "Help string names the old v2 vocabulary after the rename"

[[tangential]]
kind = "question"
area = "tomlctl/src/tasks/schema.rs"
summary = "from_toml does not refuse a store that still holds a checkpoints table or checkpoint row key, as task 69's detail asked; unknown keys are dropped instead"
why = "A half-migrated store would read with its rows' milestone membership silently lost"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 83"
result = "pass"
```

## What changed

- `tasks.md`: `--checkpoint` becomes `--milestone` on `tasks ready` and `tasks closure`, the closure output key is `milestone`, the summary field is `milestone`, `acceptance` leaves the body part, the snapshot envelope lists `milestone_groups`, the class table holds `milestone/orphan-task` and `milestone/invalid-cut`, and the `policy/*` and `plan/orphan-row` rows are gone, with `plan_path` dropped from the backlog class rows.
- `tasks-store.md`: no `[policy]` or `[[checkpoints]]`; one `[[milestones]]` row holding `id`, `rationale` and the milestone fields; `schema_version` is always 8, and every version ladder mention is gone; row keys lose `deps_note` and `acceptance` and gain `milestone`; the snapshot groups are `milestone_groups`.
- `tasks-write.md`: `--deps-note`, `--acceptance*` and the `deps_note`/`acceptance` row and `--set` keys removed; `--checkpoint` becomes `--milestone`; the `--set` list matches `SETTABLE` in update.rs.
- `review.md`, `review-runs.md`, `review-apply.md`, `review-dispositions.md`: plain store paths (`review.toml`, `.claude/review/`, `.review-runs/`), `--command review|optimise|review-plan`, the review store's one version 3, `review schedule --milestone` and `--settle-milestone`, and the plain skill and Workflow names.
- `plan*.md`, `gate.md`, `agents.md`, `inputs.md`, `flow.md`, `write.md`, `SKILL.md`, `capabilities.md`, `query.md`, `output-options.md`: `.implement-runs`, `/implement`, the `-engine` skill links, `plan milestone add` writing one `[[milestones]]` row, a `tasks_ready_milestone` row added to capabilities, the dedupe row removed, and v1/v2 wording removed.
- `finding_classes.rs` (granted by request Q15, item p1 `granted`): the two source assertions about the removed classes were dropped.

Q15 p1: granted by the orchestrator.

The task check's run directory is still `.implement-v2-runs/` because the installed tomlctl predates the rename. The cutover handover reinstalls it.
