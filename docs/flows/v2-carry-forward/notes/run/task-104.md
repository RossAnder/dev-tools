Status: done — a verifier-routed row carrying same_as is always verified alone, and the reproduce wording and the builds-false test are corrected

```toml run-note
files_touched = [
  "claude/workflows/review-pipeline.js",
  "claude/workflows/tests/harness.test.mjs",
  "claude/skills/review-engine/references/agent-waves.md",
  "claude/skills/review-engine/SKILL.md",
  "claude/agents/review-verifier.md",
]

[[deviations]]
what = "raised SCRIPT_VERSION of review-pipeline.js from 7 to 8"
why = "the routing changed, and the version in a run's index tells the two behaviours apart; leaving it at 7 would have hidden that"
means = "the finding's fix, which does not mention the version"

[[deviations]]
what = "agent-waves.md states the rule once, in a routing row of its own above the batch rows, whose texts now say `other`"
why = "the alternative, repeating the exception in the minor and cleanup rows as the plan row had it, would have stated one rule three times"
means = "the finding's fix, which names the minor and cleanup rows"

[[provides]]
symbol = "routeCell"
path = "claude/workflows/review-pipeline.js"
use = "send each finding a cell returned to its verifier, batch, panel or checker"
changed = "a verifier-routed minor defect or cleanup with same_as gets its own verifier instead of joining the cell's batch"

[[reuse]]
need = "keep a same_as row out of a batch"
found = "claude/workflows/review-pipeline.js routeCell, the batchDefects branch"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 104"
result = "pass"

[[checks]]
command = "node --test --test-name-pattern='review-pipeline|builds' claude/workflows/tests/harness.test.mjs"
result = "pass"
```

## What changed

- `claude/workflows/review-pipeline.js`: `routeCell` tests `same_as` first among verifier-routed rows, so the cleanup, minor and defect batches never hold such a row. The `Reproduce` phase detail says `each defect it fixed`.
- `claude/workflows/tests/harness.test.mjs`: a new case covers a minor defect and a cleanup with `same_as`. The separate builds-false test is gone; the default cap test now gives tasks 1 and 5 `builds: false`, so counting a false flag as a build would fail it.
- `claude/skills/review-engine/references/agent-waves.md`: a routing row for any verifier-routed row carrying `same_as`.
- `claude/skills/review-engine/SKILL.md`: the depth table's defect and cleanup rows and the plan family text state the same rule.
- `claude/agents/review-verifier.md`: the reproduce check covers the defects an apply task fixed, and says a fixed cleanup is not checked there.

The hand-run harness selection ran 16 tests, all passing. The accept check is the gate's.
