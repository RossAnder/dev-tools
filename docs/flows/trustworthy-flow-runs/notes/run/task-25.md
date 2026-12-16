Status: done — plant sizing and --ui-describe guidance in place

```toml run-note
files_touched = ["claude/skills/ui-capture/references/defects.md", "claude/skills/plan-engine/references/ui-layout.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 25"
result = "pass"
```

## What changed
- defects.md: control plants sized as the smallest plausible real defect (few px / one cell), no 60 px band.
- ui-layout.md: same for the example plant; section 5 command now declares `--ui-describe` for every state and control, with control text written like a clean sibling's.
