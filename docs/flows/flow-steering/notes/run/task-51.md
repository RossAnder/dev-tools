Status: done — six edits in plan-milestone.md applied for the five findings

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-milestone.md"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 51"
result = "pass"
```

## What changed
claude/skills/tomlctl/references/plan-milestone.md: drop `backlog` wording, drop refusal list, update nothing-to-change list, `--before` dropped-milestone refusal, `--serves` id rule on add and update rows. The "Checked against" evidence sentences in the findings were left out of the reference as they are review evidence, not reference text.
