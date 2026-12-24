Status: done — CLAUDE.md has a UI work section and names the two fixed UI agents

```toml run-note
files_touched = ["CLAUDE.md"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 32"
result = "pass"
```

## What changed

`CLAUDE.md`:

- A one-paragraph "UI work" section after Implement: the design home, `/design` and the grade, surfaces, the critic and its test set, the two looks, Claude Code only, and the old visual pass for capture states. It points at the owning skills and references.
- The Flow agent tiers paragraph names `ui-critic` and `direction-builder` as fixed agents outside the buckets.
