Status: done — the `plan/spec-no-precedent` guidance now names `call` with `extend` and `follow`

```toml run-note
files_touched = ["claude/skills/plan-engine/references/prove.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 39"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/prove.md`, section 4a: "naming what the task extends or follows" now reads "naming what the task calls, extends or follows".
