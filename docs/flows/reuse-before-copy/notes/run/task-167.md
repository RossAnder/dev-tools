Status: done — three lines corrected in the measurement page, the Agent-wave page and the vocabulary

```toml run-note
files_touched = [
  "claude/skills/review-engine/references/measurement.md",
  "claude/skills/review-engine/references/agent-waves.md",
  "claude/skills/review-lenses/vocabulary.toml",
]

[[provides]]
symbol = "concern tag meanings"
path = "claude/skills/review-lenses/vocabulary.toml"
use = "what each concern tag covers"
changed = "the feasibility, risky-task-checkpoints and scope-conservatism meanings now match their owning lenses"

[[reuse]]
need = "how a reworked lens ships"
found = "claude/skills/review-lenses/SKILL.md Lifecycle and promotion"
did = "called"

[[reuse]]
need = "how many mop-up tries a finding gets"
found = "claude/skills/review-engine/SKILL.md stage 5"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 167"
result = "pass"
```

## What changed

- `measurement.md`: the sentence on a worse result ends at the lens, facet or activation to rework, and points to the `review-lenses` skill's Lifecycle and promotion section for how a rework ships.
- `agent-waves.md`: an id stays `unverified` when it fails a second mop-up.
- `vocabulary.toml`: the three concern meanings match the Owns section of `feasibility.md`, `plan-risk.md` and `contrarian.md`.
