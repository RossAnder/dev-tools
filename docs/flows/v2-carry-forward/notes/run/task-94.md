Status: done — the reproduce check sends every unit to a verifier, and the checker half is removed

```toml run-note
files_touched = [
  "claude/workflows/review-pipeline.js",
  "claude/workflows/tests/harness.test.mjs",
  "claude/agents/review-checker.md",
  "claude/agents/review-verifier.md",
  "claude/agents/review-finder.md",
  "claude/agents/review-finder-cf.md",
  "claude/agents/review-surveyor.md",
  "claude/agents/review-sweeper.md",
  "claude/agents/plan-executor.md",
  "claude/skills/implement-engine/references/apply-rows.md",
]

[[provides]]
symbol = "review-pipeline reproduce mode"
path = "claude/workflows/review-pipeline.js"
use = "check each apply task's fixed defects with one review-verifier per unit"
changed = "a unit's route key is ignored, no checker is launched, and the script version is 7"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 94"
result = "pass"
```

## What changed

- `review-pipeline.js`: the reproduce mode drops the checker verdicts, routes, schema, prompt and batch functions; every unit runs through `runUnit` in parallel and keeps its order. The verifier prompt names the cited failure only, the `Reproduce` phase text says what is left, and `SCRIPT_VERSION` is 7.
- `harness.test.mjs`: the checker-unit test now shows every unit going to a verifier, a `route: 'checker'` unit included; `reproduceResponder` takes no argument.
- `review-checker.md`: the Reproduce check section, the Steps line that pointed at it and the description's reproduce sentence are gone.
- The seven agent files carrying the `review-store-writer` block say `reproduce` is for a verifier on a reproduce check.
- `apply-rows.md`: the Routes paragraph and the `route` key are gone, only verifiers record what comes back, and the premise sentence says when a premise is run again.
