Status: done — measurement, compose and the lens skill no longer name v1, export, sync or lumina

```toml run-note
files_touched = [
  "claude/skills/review-v2-engine/references/measurement.md",
  "claude/skills/review-v2-engine/references/compose.md",
  "claude/skills/review-v2-lenses/SKILL.md",
]

[[deviations]]
what = "compose.md's plan-executor selection drops the 'checkpoint-marker tasks first' clause outright rather than rewording it to a milestone rule"
why = "v2 milestones carry no checkpoint markers, and inventing a 'last task of each milestone first' rule would add behaviour no decision settles; dropping it is easy to unwind"
means = "survey-1 section 2 offered 'each milestone's last task first' or drop"

[[deviations]]
what = "the lens skill's Does-not-flag seeding line also drops 'and the source agent's own Do not flag sentence'"
why = "the source agents are the v1 review agents the lenses were ported from; keeping the clause would keep a v1 reference"
means = "survey-1 section 2: rename 'v1 rejection clusters' to 'standing rejection clusters' and keep the list"

[[deviations]]
what = "the seeded recall and precision checks now also delete the seed's own review store from the scratch worktree"
why = "re-based on v2 findings, the seed's review-v2.toml sits in the worktree at the fix commit's parent, so a run or verifier could read the answer through PRIOR; the v1 seeds lived in separate ledgers"
means = "survey-1 section 2: re-base the seeded checks on resolved and dismissed v2 findings"

[[deviations]]
what = "the low-side refute band and its 'suspect' reading are cut with the other v1-keyed bands; the precision check's trigger and the planted-negatives watch item now read 'a lens's pooled refute rate is low' instead of 'reads suspect'"
why = "that band was defined as half the v1 lens's vet-drop, so it went with the baselines; the re-derivation line names it among the bands to re-derive"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/review-v2-engine/SKILL.md"
summary = "The references index still describes measurement.md as holding 'the v1 baselines', and the depth-envelope plan-executor row still says 'checkpoint-marker tasks first'"
why = "both now disagree with measurement.md and compose.md; that file is a sibling task's in this milestone"

[[tangential]]
kind = "debt"
area = "tomlctl/src/review"
summary = "review stats --calibration still documents (references/review.md) drawing exemplars from v1 wontfix reasons, and the catalogue validator still accepts v1_category"
why = "measurement.md and the lens skill no longer mention either; the code side needs its own cut in the tomlctl workstream"

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 27"
result = "pass"
```

## What changed

- `claude/skills/review-v2-engine/references/measurement.md`: the opening no longer frames v2 against v1. The `--outcomes` signal row, the `sync-v1` stage 0 sentence, `--outcomes` in the recipe and its paragraph, and "v1 wontfix reasons" in calibration are gone; the `--apply` row is now "Apply outcomes". The whole "v1 baselines" section (outcomes, vet drops, context tables and the recompute commands) is cut. Its orchestrator-context method of record now sits under the Signals table as the Cost signal's second half. Thresholds lose every v1-keyed row; one line says those bands are re-derived once five runs exist, and seeded recall plus the audit, escape, model, plan and cost bands stay. The seeded recall check picks resolved findings whose `/apply-v2` task carries a fix commit. The seeded precision check takes resolved findings as true seeds and dismissed findings whose `dismiss_reason` refutes the claim as false seeds. Both tables are re-keyed on seed finding, store and lens.
- `claude/skills/review-v2-engine/references/compose.md`: `review plan` binds hash, path and methods (no `v1_category`), and the plan-executor selection drops the checkpoint-marker clause.
- `claude/skills/review-v2-lenses/SKILL.md`: the `v1_category` field row and paragraph, `v1_category` in Content hashing, and the `## lumina mapping` section are cut, and the Does-not-flag seed now reads "standing rejection clusters".
