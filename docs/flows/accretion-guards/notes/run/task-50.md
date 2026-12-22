Status: done — the plan-executor lens has a class for both new probes and a way to read the sibling tasks

```toml run-note
files_touched = ["claude/skills/review-lenses/lenses/plan-executor.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 50"
result = "pass"
```

## What changed

`claude/skills/review-lenses/lenses/plan-executor.md`, body only:

- `executor-decisions` now covers where a capability lives that two tasks of a milestone need and no earlier task builds.
- `runnable-acceptance` now covers a replacing task with no entry that fails while the retired symbol or file remains.
- The shared-capability probe says how to list and read the milestone's other tasks, and how to file the finding.
- The "Whole-plan concerns" bullet and the out-of-slice bullet both keep that probe in scope.

The `tasks list` command in the new text was run once with milestone `B` and printed rows.
