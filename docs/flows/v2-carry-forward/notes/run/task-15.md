Status: done — the spec rules and the test-gaps lens ask for a case in the existing test before a new test

```toml run-note
files_touched = ["claude/skills/plan-engine/references/write-and-prove.md", "claude/skills/review-lenses/lenses/test-gaps.md"]

[[provides]]
symbol = "The spec rules (existing test first)"
path = "claude/skills/plan-engine/references/write-and-prove.md"
use = "how a planner names the test or table that already covers a task's subject"
changed = "a task's behaviour goes in the covering test, named in precedent as extend <path>::<test>"

[[provides]]
symbol = "test-gaps Edit forms, add"
path = "claude/skills/review-lenses/lenses/test-gaps.md"
use = "how a missing-test finding names where its case goes"
changed = "an add names the existing test or table, or says why none fits"

[[reuse]]
need = "a rule preferring a case in an existing test"
found = "claude/skills/plan-engine/references/write-and-prove.md section 3; claude/skills/review-lenses/lenses/test-gaps.md Edit forms"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 15"
result = "pass"
```

## What changed

- `write-and-prove.md`: a new spec rule after the one on a test accept check.
- `test-gaps.md`: the `add` edit form names the existing test or table, or says why none fits. "Does not flag" is unchanged.
