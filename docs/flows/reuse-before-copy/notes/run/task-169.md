Status: done — the four checks the Workflow scripts share each have one helper in a shared block

```toml run-note
files_touched = [
  "claude/workflows/implement-milestone.js",
  "claude/workflows/implement-visual.js",
  "claude/workflows/plan-investigate.js",
  "claude/workflows/plan-prove.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/review-pipeline.js",
  "claude/workflows/ui-directions.js",
  "claude/workflows/ui-judge.js",
  "scripts/shared-blocks.toml",
  "claude/workflows/tests/harness.test.mjs",
  "claude/workflows/tests/visual.test.mjs",
  "claude/workflows/tests/ui-directions.test.mjs",
  "claude/workflows/tests/ui-judge.test.mjs",
]

[[provides]]
symbol = "collectEscalation"
path = "claude/workflows/implement-milestone.js"
use = "record what a Workflow agent escalates, one text or a list, under a key naming what it ran for (block workflow-escalation)"
changed = "a text over 2000 characters now ends in ` [cut]`, inside the limit; in implement-visual that replaces ` [cut; see note]`; review-pipeline trims texts, drops blank entries and leaves them out of a cell's `escalated` count"

[[provides]]
symbol = "oneLine"
path = "claude/workflows/implement-milestone.js"
use = "whether a value is one non-empty line (block workflow-base)"
changed = "implement-milestone and implement-visual now refuse a root, path, ref or description of spaces alone"

[[provides]]
symbol = "foldTo"
path = "claude/workflows/implement-milestone.js"
use = "fold a text to one line and cut it to a length, ending in an ellipsis (block workflow-base)"
changed = "a reason cut by ui-judge or ui-directions no longer splits a surrogate pair, and is counted in code points"

[[provides]]
symbol = "noteFault"
path = "claude/workflows/plan-investigate.js"
use = "whether an agent returned the note it was asked for: 'no-note', 'mismatch' or null (block workflow-names-note)"
changed = "a path with spaces around it is taken by all five scripts, and a blank one counts as no note"

[[reuse]]
need = "collect what an agent escalates"
found = "collectEscalation, block workflow-escalation"
did = "extended"

[[reuse]]
need = "whether an argument is one non-empty line"
found = "oneLine, block workflow-review-args"
did = "extended"

[[reuse]]
need = "fold a text to one cut line"
found = "agentLabel, block workflow-base, and short, block workflow-short"
did = "extended"

[[reuse]]
need = "whether an agent returned its note"
found = "namesNote, block workflow-names-note"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 169"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/"
result = "pass"
```

## What changed

- **Shared blocks.** `workflow-base` now holds `oneLine` and `foldTo`, and `agentLabel` calls `foldTo`. `workflow-escalation` is carried by all eight scripts. `workflow-one-line` and `workflow-short` are gone from the scripts and from `scripts/shared-blocks.toml`. `workflow-review-args` keeps only `FINDING`.
- **Cut mark.** ` [cut]`, since not every script's escalation has a note behind it. `cap` and its own mark in `implement-visual.js` still serve the defects.
- **review-pipeline.js.** A cell's `escalated` is the number of texts recorded for it, so it always agrees with `escalations`.
- **SCRIPT_VERSION.** Raised by one in all eight, because the escalation text in every index can now end in the mark: implement-milestone 12, implement-visual 3, plan-investigate 3, plan-prove 3, plan-review 5, review-pipeline 6, ui-directions 2, ui-judge 2.
- **Tests.** The three asked for, plus blank arguments for implement-visual and ui-directions, and a cut reason with wide characters for ui-judge. The older cut-text assertions now expect the mark.
