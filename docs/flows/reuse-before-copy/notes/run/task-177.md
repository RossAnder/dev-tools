Status: done — one rule orders a file's holders, and the kept transcript is read from the run directory

```toml run-note
files_touched = ["claude/skills/implement-engine/references/replan.md", "claude/skills/implement-engine/references/requests.md"]

[[deviations]]
what = "A started holder in a later milestone parks the widened row even when a dependency path already runs between the two"
why = "The finding does not say which of the two wins. Its uncommitted edits in the file would be swept into this milestone's commit whatever the order of the rows, and the request page already parks without looking for a path"
means = "the fix wording of the holder finding"

[[provides]]
symbol = "Widening a row from `needs_files`, A holder"
path = "claude/skills/implement-engine/references/replan.md"
use = "order a row that gains a file and the other rows holding that file"
changed = "a pending holder in a later milestone gains the need and nobody is asked; a started one there parks the widened row"

[[reuse]]
need = "order the rows that hold one file"
found = "claude/skills/implement-engine/references/replan.md, Widening a row from `needs_files`"
did = "extended"

[[reuse]]
need = "where a run's transcript path is kept"
found = "claude/skills/implement-engine/references/run-milestone.md, Launch and record"
did = "called"

[[reuse]]
need = "how many building tasks run at once"
found = "claude/skills/implement-engine/references/run-milestone.md, Write the args file"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 177"
result = "pass"
```

## What changed

- `replan.md`: the holder bullet is now four cases, the first that fits deciding. A started holder in a later milestone parks the widened row; an existing dependency path is kept; a pending holder in a later milestone gains the widened row in its own `needs`; any other holder is needed by the widened row, as before. The claim about closing a cycle is gone, since the path test rules it out. The sentence on tasks marked `builds` links to the cap and names no number.
- `requests.md`: "Order the holders" keeps its search command and links to that rule. It keeps only its own stricter case, a started holder in any other milestone, for which nothing is granted. The audit and Re-entry sections read the transcript file from `<runs>`, link to the launch step, and take the no-transcript rule only when the file or the directory it names is missing. `<runs>` joins the names the page takes from the run-milestone page.
