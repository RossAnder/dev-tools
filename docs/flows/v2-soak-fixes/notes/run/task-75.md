Status: done — header comment reworded; twelve-state test pins the states size and capped escalations

```toml run-note
files_touched = ["claude/workflows/implement-v2-visual.js", "claude/workflows/tests/visual.test.mjs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 75"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/visual.test.mjs"
result = "pass"
```

## What changed
- implement-v2-visual.js: header comment now says the states stay under the 8,000-character limit and escalations, capped at ESCALATION_CHARS, come last.
- visual.test.mjs: added a CUT_MARK constant; the twelve-state test uses `escalate: long`, asserts the index without escalations is under 7000 chars, and that each escalation text ends in CUT_MARK. All 14 tests pass.
