Status: done — the four repeated passages are cut and the task check passes

```toml run-note
files_touched = [
  "claude/skills/design-language/references/document.md",
  "claude/skills/design-language/references/session.md",
  "claude/skills/design-language/assets/specimens.html",
]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 46"
result = "pass"
```

## What changed

- `references/document.md`, "Choosing a part": the bullets on Part and `Internal:` are now one sentence linking to the table of parts in the `tomlctl` design reference. The closing sentence on forcing a part is gone.
- `references/session.md`, step 2: what to save for a reference now links to `document.md#references`, and the line on keeping the image out of the repository is gone.
- `assets/specimens.html`: the opening comment no longer describes shared, pair and specimen. Nothing outside the comment changed.

The link and length check for the skill files (`bash scripts/gate-stamp.sh run dispatch-tests`) is the milestone gate's and was not run here.
