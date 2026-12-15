Status: done — apply-engine has a checkpoint path and marks its milestones with --support settle and --support apply

```toml run-note
files_touched = ["claude/skills/apply-engine/SKILL.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 24"
result = "pass"
```

## What changed

claude/skills/apply-engine/SKILL.md: added `--support apply` and `--support settle` to the step 5 milestone add commands; added a "Called from a checkpoint" section (skip the unfinished-work question, `--before` the next unfinished milestone, run each with `--milestone`, leave the close to the checkpoint); steps 2, 5, 9 and 10 point at it. Outside a checkpoint the question and its recommendation are unchanged.
