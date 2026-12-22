Status: done — the plan-executor lens carries the two new probes

```toml run-note
files_touched = ["claude/skills/review-lenses/lenses/plan-executor.md"]

[[tangential]]
kind = "question"
area = "claude/skills/review-lenses/lenses/plan-executor.md"
summary = "The shared-capability probe compares tasks of one milestone, while the lens is sliced per task, its Owns classes name no such defect and its Does not flag list leaves whole-plan concerns to other lenses."
why = "A per-task cell may see only one of the two tasks, or read the probe as out of its scope, so the duplicate goes unreported."
proposal = "Check on the next plan reviews that the probe fires; if not, give it an owned class or move it to a lens that reads the whole milestone."

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 15"
result = "pass"
```

## What changed

`claude/skills/review-lenses/lenses/plan-executor.md`: two bullets added at the end of the probes list, one for tasks of a milestone that each need the same capability with no earlier task building it, one for a replacing task with no accept entry that fails while the replaced symbol or file remains. The frontmatter is unchanged.
