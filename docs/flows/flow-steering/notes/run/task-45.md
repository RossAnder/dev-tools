Status: done — pre-flight `done` stage now defers to Re-entry when a milestone is unstamped or a run is open

```toml run-note
files_touched = ["claude/skills/implement-engine/references/run-milestone.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 45"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/run-milestone.md`, section 1: under `done`, the schedule is read first. A milestone reading `unstamped`, or `open_runs` naming an `implement:`, `reproduce:` or `visual:` run, skips the rest of the `done` procedure and goes to the working-tree check and Re-entry. Only a schedule with neither means there is nothing to run. The closing sentence now says an `unstamped` milestone is settled by Re-entry, not here.

The edit was applied with a small scripted replace rather than the Edit tool; the diff is two lines and no line endings changed.
