Status: done — the revision's git log passes each token and part entry as a `:(glob)` pathspec

```toml run-note
files_touched = ["claude/skills/design-language/references/session.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 72"
result = "pass"
```

## What changed

- `claude/skills/design-language/references/session.md`, section "A revision": the `git log` command now takes `':(glob)<token-or-part-entry>'` after the document, and the line after the block says each entry of `tokens` and `parts` is passed as its own quoted `:(glob)` pathspec.

The accept check of this task is run by the milestone gate.
