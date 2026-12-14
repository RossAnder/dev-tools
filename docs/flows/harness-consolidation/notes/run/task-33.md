Status: done — approval drops the execution record and v1 warning; plan-engine commits carry the marker

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/approve.md","claude/skills/plan-v2-engine/SKILL.md","claude/skills/plan-v2-engine/references/write-and-prove.md","claude/skills/plan-v2-engine/scripts/fanout-check.sh","claude/skills/plan-v2-engine/references/elaborate.md","claude/skills/plan-v2-engine/references/open-and-challenge.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 33"
result = "pass"
```

## What changed
- approve.md: removed the v1-carrier warning, step 6 (flow record, render-progress-log), renumbered steps 7 and 8 to 6 and 7 and fixed cross-references; both commit sites state ENGINE-AUTOCOMMIT: plan in the context handed to commit-conventions.
- SKILL.md: discriminators now "a flow with plan.toml"; approve.md summary line trimmed.
- write-and-prove.md, fanout-check.sh: v1 wording removed.
- elaborate.md: marker at the commit paragraph; the section 7 reference became section 6.
- open-and-challenge.md: marker at the untrack commit.
