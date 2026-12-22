Status: done — owners.md now says the repeated-concern refusal names the concern alone

```toml run-note
files_touched = ["claude/skills/tomlctl/references/owners.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 62"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/owners.md`, under `owners add`: the refusal sentence now adds that for two rows of one concern the message names the concern alone. This matches the duplicate check at the top of `write_rows` in `tomlctl/src/concern_owners.rs`.
