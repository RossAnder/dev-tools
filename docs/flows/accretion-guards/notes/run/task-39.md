Status: done — rule 3 of the writes denials now lists `.claude/owners.toml`

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-request.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 39"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan-request.md`: added `.claude/owners.toml` after `.claude/inputs.toml` in the list of stores only tomlctl writes, and rewrapped the three lines of that item.
