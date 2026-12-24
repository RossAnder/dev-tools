Status: done — both critic Workflows send the critic off through one shared block, and share `short` through another

```toml run-note
files_touched = ["scripts/shared-blocks.toml", "claude/workflows/ui-judge.js", "claude/workflows/ui-directions.js"]

[[checks]]
command = "tomlctl plan task-check --slug ui-design-path --task 49"
result = "pass"
```

## What changed

- `scripts/shared-blocks.toml`: registers `workflow-critic` and `workflow-short`, each carried by both scripts.
- `claude/workflows/ui-judge.js`: `CRITIC_SCHEMA` and the new `CRITIC_ASK`, the text after the flags, sit in
  `workflow-critic`; `short` sits in `workflow-short`. The prompt it sends is unchanged.
- `claude/workflows/ui-directions.js`: carries the same two blocks. A first reading gets the same words as before.
  When a reading is asked for again, the sentence on the earlier note now follows the shared text instead of sitting
  inside it, and says "this reading" where it said "it", since "it" would now point at the note's path.

`REASON_CHARS` stays outside the block in each script, at 200 and 300. No args, result shape or status word changed.
The two test files compare no exact prompt text, so neither was edited. `implement-visual.js` was left alone.
