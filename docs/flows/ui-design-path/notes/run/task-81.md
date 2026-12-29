Status: done — the example capture.json names no fixed probe version

```toml run-note
files_touched = ["claude/skills/ui-capture/references/report.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 81"
result = "pass"
```

## What changed

`claude/skills/ui-capture/references/report.md`: the example `capture.json` gives `probe` as `web-<n>`, the form of the `probe` row in the table under it. Nothing else was changed by this task. The file already held an uncommitted edit to the `covered` row when the task started, which was left as it was.
