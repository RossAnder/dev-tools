Status: done — elaboration now links to prove.md section 4a for settling a missing-precedent warning

```toml run-note
files_touched = ["claude/skills/plan-engine/references/elaborate.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 77"
result = "pass"
```

## What changed

`claude/skills/plan-engine/references/elaborate.md`: the last sentence of the paragraph after the milestone's `plan check` in section 4a still says each `plan/spec-no-precedent` warning on this milestone's rows is settled before going on, and links to `prove.md`, section 4a, for how. `prove.md` is unchanged. The file already carried an uncommitted edit adding that sentence, which this task rewrote.
