Status: done — review engine, method and lens skills name only the plain commands, skills, Workflows, stores and milestone vocabulary; the task check passes

```toml run-note
files_touched = [
  "claude/skills/review-engine/SKILL.md",
  "claude/skills/review-engine/references/agent-waves.md",
  "claude/skills/review-engine/references/compose.md",
  "claude/skills/review-engine/references/measurement.md",
  "claude/skills/review-engine/references/plan-flow.md",
  "claude/skills/review-engine/references/plan-flow-after.md",
  "claude/skills/review-engine/references/survey.md",
  "claude/skills/review-engine/references/triage-and-close.md",
  "claude/skills/review-method/SKILL.md",
  "claude/skills/review-method/references/plan-records.md",
  "claude/skills/review-lenses/SKILL.md",
  "claude/skills/review-lenses/vocabulary.toml",
  "claude/skills/review-lenses/checks/store-check.md",
  "claude/skills/review-lenses/checks/acceptance-contradiction.md",
  "claude/skills/review-lenses/checks/falsifiability.md",
  "claude/skills/review-lenses/checks/two-control-probe.md",
  "claude/skills/review-lenses/methods/dry-run.md",
  "claude/skills/review-lenses/methods/sweep.md",
  "claude/skills/review-lenses/lenses/feasibility.md",
  "claude/skills/review-lenses/lenses/plan-dependencies.md",
  "claude/skills/review-lenses/lenses/plan-risk.md",
  "claude/skills/review-lenses/lenses/test-gaps.md",
]

[[deviations]]
what = "Kept the concern ids `checkpoint-coherence` and `risky-task-checkpoints`, and reworded only their `meaning` strings and lens prose to say milestone"
why = "They are concern tags that stored findings and the lens `owns` lists use, not task-store vocabulary. Renaming them would change catalogue identity and orphan existing findings, and an earlier task in this flow kept `checkpoint-coherence` for the same reason. Neither id matches the accept check's patterns."
means = "D32 rename checkpoint to milestone everywhere"

[[deviations]]
what = "Folded store-check.md's `## v2 flow` section into its `## Runs` body, and pointed survey.md's 'each check file's own v2 flow section is authoritative' at the Runs section"
why = "store-check.md was the only check that still had a `## v2 flow` heading, so the pointer had to follow the paragraph to its new place"
means = "survey-1 section 0: every `## v2 flow` heading becomes the body"

[[tangential]]
kind = "bug"
area = "tomlctl/src/cli/dispatch/tests/finding_classes.rs"
summary = "On the earlier attempt a_class_shape_is_required_of_both_sides failed because no source file emitted plan/orphan-row any more, while the test still expected it"
why = "It would fail the cli::dispatch::tests gate whatever the skills sweeps do. It passed on this run's task check, so a sibling may already have reconciled it. Confirm at the gate."

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 106"
result = "pass"
```

## What changed

This is a restart. The earlier attempt made every edit below and returned `failed` only because the task check's `cli::dispatch::tests` step tripped on siblings' in-flight files. On this run I re-ran both accept patterns by hand: neither finds a match, and no `-v2` skill, command or Workflow name is left. The task check now exits 0, with 3 passing and none failing or noise. No new edit was needed.

All edits are names and wording only. No lens, check or step changed meaning.

- **review-engine/SKILL.md and references**
  - Commands: `/review`, `/optimise`, `/review-plan`, `/apply`, `/plan` and `/implement`.
  - Skills: `review-method`, `review-lenses`, `dialogue` and `plan-engine`.
  - Workflows: `review-pipeline` (`claude/workflows/review-pipeline.js`) and `plan-review`.
  - Stores: `.claude/flows/<slug>/review.toml` and `.claude/review/<scope>.toml`. The run dir is `.review-runs/`.
  - Command names: `--command review` and `--command review-plan`.
  - "v2" prose is gone. survey.md's authoritative-section pointer now names the Runs section.
- **review-method**
  - SKILL.md: the title and description are plain.
  - plan-records.md: the task row target field is now `task:<ref>.milestone`.
- **review-lenses**
  - SKILL.md: the title, description, layout root, `--builtin` default path and probe template are plain.
  - vocabulary.toml: the header comment, plus milestone wording in the two plan concern meanings.
  - store-check.md: the `## v2 flow` section is folded into Runs, and its class rows name `milestone/invalid-cut` and `milestone/orphan-task`. Both match `tomlctl/src/tasks/check.rs`.
  - Checks, methods and lenses: `review-method` references. The `milestone` row field in plan-dependencies.md and plan-risk.md. "milestone commit" in test-gaps.md.

Left as they were:

- `facets/sqlx.md`'s WAL checkpoint, which is a database checkpoint.
- The "v1 export endpoint" and "v1 reader" examples in `review-method/references/finding-kinds.md` and `verifying.md`, which are illustrative API versions, not harness names.
