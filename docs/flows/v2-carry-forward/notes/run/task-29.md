Status: done — the before and after figures of what the flow costs are in notes/growth.md

```toml run-note
files_touched = ["docs/flows/v2-carry-forward/notes/growth.md"]

[[reuse]]
need = "the earlier figures and how they were taken"
found = "docs/flows/v2-carry-forward/notes/what-to-remove.md"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 29"
result = "pass"
```

## What changed

`docs/flows/v2-carry-forward/notes/growth.md` is new: one table of text on disk, worker view sizes, the four things taken out, the two brought in, and agents and stops for planning, an elaboration, a milestone and a checkpoint, then what rose, what could be taken out for it, and the three figures to take after three feature milestones.

The note's own figures and their limits:

- Sizes: `git show 396e04bf:<path> | wc -c` and `git ls-tree -r -l 396e04bf` for before; the working tree for after.
- Views: `tomlctl plan view --for worker` over tasks 22 to 29, 94 and 95, measured with most of them done; the older figures are ranges across other flows' tasks.
- Agents and stops are read from the engine pages and their diff against 396e04bf, not from a run.
- The older note's "old visual path" item is not counted, since this flow did not remove it.
