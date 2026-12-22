Status: done — the Workflow scripts' repeated helpers are seven verified shared blocks, and the implement pool reads file conflicts from launch-args

```toml run-note
files_touched = [
  "claude/workflows/implement-milestone.js",
  "claude/workflows/implement-visual.js",
  "claude/workflows/plan-investigate.js",
  "claude/workflows/plan-prove.js",
  "claude/workflows/plan-review.js",
  "claude/workflows/review-pipeline.js",
  "claude/workflows/tests/load.mjs",
  "claude/workflows/tests/harness.test.mjs",
  "claude/workflows/tests/visual.test.mjs",
  "scripts/shared-blocks.toml",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 21"
result = "pass"

[[checks]]
command = "node --test claude/workflows/tests/harness.test.mjs"
result = "pass"

[[checks]]
command = "node --test pi/tests/workflow-host.test.mjs"
result = "pass"
```

## What changed

**Shared blocks** (`scripts/shared-blocks.toml`, markers inside `/* … */` in each script):

- `workflow-base`, all six scripts: `SLUG`, `ESCALATION_CHARS`, `errors`, `fail`, `escalations`, `matches`.
- `workflow-escalation`, `implement-milestone`, `plan-investigate`, `plan-prove`, `plan-review`: `collectEscalation`, one text for the trim, log and cap each wrote inline. Each caller passes its own entry key, so the returned entries are unchanged.
- `workflow-caught`: every script but `review-pipeline`, which has no such helper.
- `workflow-names-note`: the four scripts whose agents write notes.
- `workflow-milestone-id`: `implement-milestone`, `implement-visual`, `plan-prove`.
- `workflow-one-line`: `implement-milestone`, `implement-visual`.
- `workflow-review-args`, `plan-review` and `review-pipeline`: `FINDING`, `oneLine`.

Kept outside the blocks because their behaviour differs:

- `implement-visual` ends a cut escalation with its cut mark.
- `review-pipeline` accepts a list of escalations, objects included, and its `MILESTONE` allows an underscore.

`review-pipeline` declared `SLUG`, `FINDING`, `matches` and `oneLine` inside its reproduce branch; they now sit at the top level, which changes no behaviour.

**`implement-milestone.js`**: `ownerKey`, `owns` and `overlaps` are gone, and `fileKey` stays for `compiles`. A task starts only when no in-flight task names it in `conflicts`; tomlctl emits the lists symmetrically, so one direction is enough. The set is computed from the in-flight tasks rather than kept as a second list. A launch with no `conflicts` key is refused with one error naming `cargo xtask install tomlctl`; a value that is not a list, or that names an id outside the launch, is refused too. `SCRIPT_VERSION` goes from 9 to 10. The other scripts behave as before, so their versions stay.

**Tests**: `tests/load.mjs` holds the one loader, returning `{source, script}`. The three overlap tests, which exercised path spelling and folder ownership now decided in tomlctl, are replaced by five `conflicts: ` tests. Three other tests that relied on a shared file now carry `conflicts`.

The scripts are linked into the config dir, so the next `/implement` launch already runs this version and needs args from a tomlctl that emits `conflicts`.
