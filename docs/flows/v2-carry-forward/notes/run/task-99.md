Status: done — the `plan/premise-untracked-path` row now says which words are not read as paths

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-check.md"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 99"
result = "pass"
```

## What changed
`claude/skills/tomlctl/references/plan-check.md`: added one sentence to the `plan/premise-untracked-path` row, saying that a word holding `..` or `\`, or opening with `:`, is not read as a path. Checked against `named_path` in `tomlctl/src/plan/check.rs` after the edit of task 101 there, and the finding still holds.
