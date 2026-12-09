Status: done — carriers now require the milestone B capabilities; CLAUDE.md records them

```toml run-note
files_touched = ["claude/commands/implement-v2.md", "claude/commands/apply-v2.md", "claude/commands/plan-v2.md", "claude/skills/review-v2-engine/SKILL.md", "CLAUDE.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 49"
result = "pass"
```

## What changed

- implement-v2.md and apply-v2.md: appended the B capabilities (plan_progress, plan_drain, gate_* additions, flow_tracking and the rest) to the `--require` list.
- plan-v2.md: added flow_tracking, milestone_before, audit_ref, transient_scope, dotnet_proofs, wrapper_runners.
- review-v2-engine SKILL.md: added review_flow_bounds.
- CLAUDE.md: added a Flow tracking bullet under Planning v2 and the new names to the Implement v2 Deploy list.
