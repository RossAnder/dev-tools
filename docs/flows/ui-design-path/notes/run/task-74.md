Status: done — split the joined sentences and left the judging rules in defects.md alone

```toml run-note
files_touched = ["claude/skills/ui-capture/SKILL.md", "claude/skills/ui-capture/references/defects.md"]

[[provides]]
symbol = "Visual defect rubric"
path = "claude/skills/ui-capture/references/defects.md"
use = "the rules that bind every answer when judging a UI capture"
changed = "the measured-geometry rule now also says the judge may add what the image shows beyond an entry"

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 74"
result = "pass"
```

## What changed

- `claude/skills/ui-capture/SKILL.md`: a full stop now ends the sentence before `uiCaptureReport()`. Under "Judging a capture" the three bullets are gone, and the paragraph ends by saying that `references/defects.md` opens with the rules that bind every answer.
- `claude/skills/ui-capture/references/defects.md`: the "Measured geometry outranks the eye" rule gained one sentence. Every user of the rubric (the inspector agent and the review lenses) sees that the judge may add what the image shows beyond a `geometry.json` entry.
