Status: done — replaced the oversized example in defects.md

```toml run-note
files_touched = ["claude/skills/ui-capture/references/defects.md"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 44"
result = "pass"
```

## What changed
`claude/skills/ui-capture/references/defects.md` line 119: "a panel twice the height of its content" became "a panel a row taller than its content".
