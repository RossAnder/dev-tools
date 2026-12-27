Status: done — precedent use words are defined for planners and checked by the cold reader

```toml run-note
files_touched = [
  "claude/skills/plan-engine/references/write-and-prove.md",
  "claude/skills/plan-engine/references/elaborate.md",
  "claude/skills/plan-engine/references/prove.md",
  "claude/skills/flow-contract-task-store/SKILL.md",
  "claude/agents/plan-cold-reader.md",
]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 25"
result = "pass"
```

## What changed

- `write-and-prove.md`: the `precedent` bullet defines `call`, `extend`, `follow` and `none found: `, and points at `shared-code.md`. The shared-capability bullet has tasks needing the same answer name one function. Both sample rows use the use words.
- `elaborate.md`: the sample precedent is a `follow` entry.
- `prove.md`: the store check says how to settle `plan/precedent-no-use` and `plan/extend-outside-files`.
- `flow-contract-task-store/SKILL.md`: the sample uses `call`, and a spec bullet describes the use word and the old form.
- `plan-cold-reader.md`: a new finding kind for a `call` entry the task's files cannot reach.
