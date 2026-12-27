Status: done — the debrief draws on visible changes, duplicate figures and larger cleanups

```toml run-note
files_touched = ["claude/skills/implement-engine/references/report.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 24"
result = "pass"
```

## What changed

`claude/skills/implement-engine/references/report.md`:

- The attempt query now selects `provides` beside `deviations`.
- "What to draw on" gains the changed helpers and messages, the duplicate figures and the larger cleanups.
- The gate line forms gain `cleanup task <n> taken out`, listed among the lines that only inform (`needs_person = false`). The `; patch <path>` part is left out when the task had no edits to save, as area-cleanup.md section 6 allows.

"The command that stops it" differs by state, so the text gives both routes of area-cleanup.md section 5: the drain request while a run of the cleanup is live, and saying stop before it starts.
