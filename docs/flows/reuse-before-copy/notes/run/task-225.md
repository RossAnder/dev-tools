Status: done — the worked coverage note and the three lenses now ask for counts, as the review-method skill does

```toml run-note
files_touched = [
  "claude/skills/review-method/references/finding-kinds.md",
  "claude/skills/review-lenses/lenses/security.md",
  "claude/skills/review-lenses/lenses/interaction.md",
  "claude/skills/review-lenses/lenses/intent-fidelity.md",
]

[[reuse]]
need = "the rule on what a coverage note holds, and where a rule-out goes"
found = "claude/skills/review-method/SKILL.md, Coverage note and Rule-outs"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 225"
result = "pass"
```

## What changed

- `finding-kinds.md`: the worked coverage note gives counts only, in place of named files and per-lens lines.
- `security.md`: past five defects, the note gives the number left out.
- `interaction.md`: a sizing or clipping entry left to the ui-visual lens is counted in the note, not named.
- `intent-fidelity.md`: a criterion out of reach is counted as such in the note, and a divergence the user approved goes in the rule-out file with the approval as its reason.

The wording follows the finding's edit. `SKILL.md` already holds the rule and was not changed.
