Status: done — the capture contract names capture.json, the overlay mark, --size and --theme, shapes, the QML walker and the check

```toml run-note
files_touched = [
    "claude/skills/ui-capture/SKILL.md",
    "claude/skills/ui-capture/references/report.md",
    "claude/skills/review-lenses/checks/ui-capture.md",
    "claude/skills/ui-capture/references/defects.md",
]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 8"
result = "pass"
```

## What changed

- `ui-capture/SKILL.md`: the declaration gains `sizes`, `themes` and `[[shapes]]`; the flag table gains `--size` and `--theme` with their output names; `capture.json`, `tomlctl capture check`, the overlay mark, interaction states, `geometry-walker.js` and the grid size are described. The `geometry.json` example detail now reads like the probe's current message. The description and the Controls section are unchanged.
- `ui-capture/references/report.md`: new; the files, the `capture.json` keys and the overlay mark.
- `review-lenses/checks/ui-capture.md`: names `capture.json`, the new declaration keys and flags.
- `ui-capture/references/defects.md`: the web overflow example uses the spill measure.

The example `probe` value is `web-1`, the version the shipped probe declares.
