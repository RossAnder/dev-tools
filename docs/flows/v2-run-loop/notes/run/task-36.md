Status: done — the visual index caps each defect's location and detail with a marker and carries capped escalations last

```toml run-note
files_touched = ["claude/workflows/implement-v2-visual.js", "claude/workflows/tests/visual.test.mjs"]

[[deviations]]
what = "Escalation entries are {note, text}, keyed by the inspector note path, where review-v2.js uses {cell, text}"
why = "the visual Workflow has no cells; the note path is what the engine opens for the full text, so it names the source and the pointer at once. Alternative weighed: {group, text}, shorter but needing the engine to rebuild the note path"
means = "precedent: claude/workflows/review-v2.js escalations shape"

[[deviations]]
what = "Cut text ends in the marker ' [cut; see note]' inside the cap, where review-v2.js slices escalation text with no marker"
why = "the detail asks for a long defect to be cut with a marker pointing at the inspector note; the same marker is used for escalations for one rule"
means = "precedent: claude/workflows/review-v2.js ESCALATION_CHARS slice"

[[deviations]]
what = "SCRIPT_VERSION bumped from '1' to '2'"
why = "the index gained a key and defect text is now cut; no engine text compares the visual script_version, so the bump only identifies the shape"
means = ""

[[tangential]]
kind = "debt"
area = "claude/agents/ui-inspector.md"
summary = "The inspector return schema now accepts an optional escalate string, but the ui-inspector agent body and the prompt's 'return only {states}' never tell an inspector it may escalate, and references/visual.md still prints the index without escalations"
why = "until the agent and the engine's visual reference name the key, escalations stays empty in practice and the engine does not read it"

[[checks]]
command = "grep -q escalations claude/workflows/implement-v2-visual.js && grep -q escalations claude/workflows/tests/visual.test.mjs"
result = "pass"

[[checks]]
command = "node --check claude/workflows/tests/visual.test.mjs"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/visual.test.mjs"
result = "not-run"
```

## What changed

- `claude/workflows/implement-v2-visual.js`: new constants `LOCATION_CHARS = 80`, `DETAIL_CHARS = 160`, `ESCALATION_CHARS = 300` (as review-v2.js) and `CUT_MARK = ' [cut; see note]'`. Each defect's `location` and `detail` are cut to their cap with the marker inside the cap; `class` and every other key are untouched, and a malformed defect passes through as before. The return schema gains an optional `escalate` string; a non-empty one is logged and pushed as `{note, text}` with the text capped. The index is `{states, errors, script_version, escalations}`: every existing key kept, `escalations` added last, empty on a refusal. `script_version` is now `'2'`.
- `claude/workflows/tests/visual.test.mjs`: the first test expects version `'2'`, empty escalations, and `escalations` as the last key; new tests: a long defect is cut with the marker while a short one is kept whole; twelve states with 5,000-character defects and escalations from all three groups return under 7,000 characters; an escalation from group 2 comes back capped, last and naming its note; refusals carry empty escalations.

Sizing: twelve states, one maximal defect each, a twenty-character slug and three maximal escalations come to 6,540 characters of JSON (computed with a node one-liner that builds that index shape), against the 8,000 limit. The defect count per state is not capped; the task asked for text caps only, so a state with many defects can still grow the index.

The visual test file run is the gate's (`Run by: gate`), so it was not run here; the test file passes `node --check`.
