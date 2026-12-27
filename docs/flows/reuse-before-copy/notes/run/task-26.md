Status: done — `/review --copies <folder>` searches a named folder for copies already there, for the user to pick from

```toml run-note
files_touched = [
  "claude/commands/review.md",
  "claude/skills/review-engine/SKILL.md",
  "claude/skills/review-engine/references/compose.md",
  "claude/skills/review-lenses/lenses/duplication.md",
]

[[deviations]]
what = "A `--lens` flag given with `--copies` has no effect, and the run says so in its opening lines"
why = "The task fixes which cells the map may hold and does not mention `--lens`; honouring it would bring other lenses back into a copies-only run"

[[deviations]]
what = "The map is written by hand with no `review plan --propose`, at about 60 files to a cell"
why = "The proposal puts duplication in one cell over the whole folder, beside other lenses. The task gives no number; 60 fits the folder of 55 files the investigation suggested trying first, and is a guess until a run is made"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 26"
result = "pass"
```

## What changed

- `claude/commands/review.md`: the flag in the argument hint and the bindings, one sentence on what it gives and that `/apply` makes the fixes, and the exemption from the `correctness` and `ripple` floor.
- `claude/skills/review-engine/SKILL.md`: `--copies` under Steering flags; stage 0 binds a flow only when `--flow` names one; stage 1 has a first case making the folder the scope with `base` at `HEAD` and no 200-file limit; stage 3 points at the composing page's section.
- `claude/skills/review-engine/references/compose.md`: a "Copies-only runs" section with the cells, the question each carries, how to size them, and the waivers. The `doc-consolidation` cells carry the question the constraint asks for, and are told to leave obsolete docs out.
- `claude/skills/review-lenses/lenses/duplication.md`: one probe, switched on by a cell question that opens `Copies-only run`, with the three tests and the choice of home; the "Does not flag" line about copies the change did not add is lifted on such a run.

An ordinary `/review` takes none of the new branches: each is conditional on the flag, or on the question only a copies-only cell carries.

No copies-only review was run, so the quality and cost of its findings are untested.
