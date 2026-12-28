Status: done — clean checks are counted in the coverage note and the two worked rows rate the unrunnable accept check critical

```toml run-note
files_touched = [
  "claude/skills/review-method/references/plan-records.md",
  "claude/skills/review-method/references/finding-kinds.md",
  "claude/skills/review-lenses/checks/two-control-probe.md",
  "claude/skills/review-lenses/methods/dry-run.md",
  "claude/skills/review-lenses/lenses/plan-executor.md",
  "claude/skills/review-lenses/lenses/plan-grounding.md",
  "claude/skills/review-lenses/lenses/test-pruning.md",
  "claude/skills/review-lenses/lenses/doc-drift.md",
  "claude/skills/review-lenses/lenses/plan-dependencies.md",
  "claude/skills/review-lenses/lenses/test-gaps.md",
  "claude/skills/review-lenses/lenses/ripple.md",
  "claude/skills/review-lenses/lenses/seams.md",
  "claude/skills/review-lenses/lenses/diagnostics-dx.md",
  "claude/skills/review-lenses/lenses/plan-risk.md",
  "claude/skills/review-lenses/lenses/plan-premortem.md",
  "claude/skills/review-lenses/lenses/feasibility.md",
]

[[reuse]]
need = "wording for how a clean check is recorded"
found = "claude/skills/review-method/SKILL.md coverage note"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 190"
result = "pass"
```

## What changed

- Each catalogue page under `claude/skills/review-lenses/` that called a clean check a coverage-note line now says it is counted in the coverage note. What each line says is not a finding or never a row is unchanged.
- `references/plan-records.md` and `references/finding-kinds.md` under `claude/skills/review-method/`: the worked row for the unrunnable accept check carries severity `critical`.
- `claude/skills/review-method/SKILL.md` and the severity lines of `lenses/plan-executor.md` are unedited.
