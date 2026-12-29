Status: done — a launch of ui-directions is recorded as a run of step `directions:<milestone>`, and after approval an open one holds up nothing

```toml run-note
files_touched = [
  "tomlctl/src/plan/stage.rs",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/tests/plan_stage.rs",
  "claude/skills/tomlctl/references/capabilities.md",
  "claude/skills/tomlctl/references/plan-engine.md",
  "claude/skills/tomlctl/references/plan-next.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/flow-preflight/SKILL.md",
  "claude/skills/plan-engine/SKILL.md",
  "claude/skills/plan-engine/references/ui-directions.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/implement-engine/references/reentry.md",
  "claude/skills/implement-engine/references/run-milestone.md",
]

[[provides]]
symbol = "stage::is_milestone_scoped"
path = "tomlctl/src/plan/stage.rs"
use = "whether a run's step holds up no milestone after approval"
changed = "a `directions:<milestone>` step now counts as one that holds up nothing"

[[provides]]
symbol = "directions_run"
path = "tomlctl/src/cli/types/mod.rs"
use = "the capability a carrier requires before it relies on a directions run not blocking"
changed = ""

[[reuse]]
need = "the list of steps that hold up nothing after approval"
found = "tomlctl/src/plan/stage.rs is_milestone_scoped"
did = "extended"

[[reuse]]
need = "how a Workflow's run is started, finished and given its outcome"
found = "claude/skills/plan-engine/references/cold-read.md, Launch and On the notification"
did = "followed"

[[reuse]]
need = "how a confirmed gate entry is checked and when it stays uncommitted"
found = "claude/skills/plan-engine/references/approve.md, step 4"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 88"
result = "pass"
```

## What changed

- `stage.rs`: the prefix `directions:` joins `is_milestone_scoped`, which `plan stage` and `plan next` both read. Nothing else changes in how a run blocks.
- `cli/types/mod.rs`, `capabilities.md`, `flow-preflight/SKILL.md`: the capability `directions_run`, required by the `plan` and `implement` rows.
- `plan_stage.rs`: the after-approval test covers the new step and that `plan next` lists nothing under `settle`. The before-approval test now runs over `cold-read:A` and `directions:A`, and is renamed `before_approval_an_open_milestone_planning_run_still_blocks`.
- `ui-directions.md`: section 9 records the start in the turn of the launch, and section 10 the finish on the notification, with the outcome table of cold-read.md. A launch drawn again is a new run of the same step. "Where you are" says that the row does not tell where a surface stands, and closes a dead one first.
- `plan-engine/SKILL.md`: rule 3, the step table's Design row, Re-entry and the open-run rule. Before approval a dead run is abandoned and a live one never; after approval the run belongs to the elaborating session.
- `elaborate.md`: the run rows, section 7, and `.claude/gates.toml` in section 6's commit list, linked to approve.md, step 4.
- `plan-engine.md`, `plan-next.md`, `plan-store.md` and `reentry.md`: the new step beside the others that hold up nothing.
- `run-milestone.md`: section 1 names the new step among the runs `/implement` leaves alone.

## Request

Q5 asked for `claude/skills/implement-engine/references/run-milestone.md`, whose section 1 lists the open runs `/implement` leaves alone. Ruling: granted.

## For the orchestrator

The `plan` and `implement` pre-flight rows now require `directions_run`, so an installed binary built before this change fails their check until `cargo xtask install tomlctl` is run.
