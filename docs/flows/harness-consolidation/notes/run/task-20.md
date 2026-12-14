Status: done — plan-dependencies, feasibility and the dry-run method now read and target a flow's records

```toml run-note
files_touched = [
  "claude/skills/review-v2-lenses/lenses/plan-dependencies.md",
  "claude/skills/review-v2-lenses/lenses/feasibility.md",
  "claude/skills/review-v2-lenses/methods/dry-run.md",
]

[[deviations]]
what = "plan-dependencies keeps its owned concern id `checkpoint-coherence` and redefines it as milestone coherence"
why = "owned ids are catalogue vocabulary other files and stores may key on; renaming one is outside a text rewrite of three files. The row field is still named `checkpoint`, so the id still matches the record"
means = ""

[[deviations]]
what = "a milestone-order fault whose fix is an `after` link is raised as advisory, not as an edit"
why = "plan-records.md lists no `milestone:<id>.after` target (its milestone fields are goal, gates, elaboration, defer_reason), so no record edit form exists for it"
means = ""

[[deviations]]
what = "the first feasibility.md edit was made with a short Python string-replace script instead of the Edit tool"
why = "a slip against the file-edits rule; the file is LF-only (checked before the edit), every replacement was asserted to match exactly once, and the task check passed afterwards"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 20"
result = "pass"
```

## What changed

- `claude/skills/review-v2-lenses/lenses/plan-dependencies.md`: a rewrite in record terms. The milestone is now the commit unit: broken-state hazards are judged at milestone commits, and transient breakage inside a milestone is allowed. The Execution Policy and per-dependency-level branches are gone. Edges are `needs`, `coupling` and `after:` premises, read with `tasks list --select id,ref,checkpoint,needs,coupling,files`. The STORE CHECK fence is read through its `plan check:` and `tasks check:` sections, including the milestone classes. A same-file pair is a missing edge only when the order of the two edits matters, since the pool never runs them at once. Edit forms target `task:<ref>.needs` and `task:<ref>.checkpoint` with `expect` and `new`. The mention of plan-structure and its Execution Policy fields is dropped, and the milestone split, `goal` and `gates` are not this lens's to flag.
- `claude/skills/review-v2-lenses/lenses/feasibility.md`: Approach, User Decisions, Success Criteria and Detail/Action become design files, contracts, decisions, the brief's success criteria and a task's detail, means and outcome. The `change` edit form uses `target`, `expect` and `new`, and notes that a fix to a decision, an outcome or the brief's success criteria goes to the user.
- `claude/skills/review-v2-lenses/methods/dry-run.md`: step 1 holds exactly what `plan view --for worker --task <id>` prints, which the step lists, and excludes other tasks, unbound records, uncited design and notes. The Files line becomes `files`, with a same-milestone sibling as the conflict case. Acceptance becomes accept checks, with forward, falsifier and run-by owner. The effort tag becomes `effort`. Step 5 targets records and says to copy `expect` from `tasks show --with spec`.

The C4 contract check (no `plan-structure` in the lens files) holds for these three files.
