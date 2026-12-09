Status: done — option previews removed from the v2 dialogue rule and every engine instruction; problem-first rule added

```toml run-note
files_touched = ["claude/skills/v2-dialogue/SKILL.md", "claude/skills/plan-v2-engine/references/ui-layout.md", "claude/skills/review-v2-engine/references/triage-and-close.md", "claude/skills/review-v2-engine/references/compose.md", "claude/commands/review-plan-v2.md", "claude/skills/implement-v2-engine/references/visual.md", "claude/skills/implement-v2-engine/references/apply-rows.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 36"
result = "pass"
```

## What changed

- v2-dialogue: rule 3 is now "Problem first" (problem stated before options, differing content in descriptions or chat, handover action as numbered steps); rule numbers kept. Platform limits records that the client rejects option previews. Description line updated.
- ui-layout, triage-and-close, compose, review-plan-v2, visual, apply-rows: every `preview` instruction replaced with option description or chat text before the question. visual.md escalation cut now says 2000 characters.
- Apply-v2's selection preview and dry-run previews left alone.
