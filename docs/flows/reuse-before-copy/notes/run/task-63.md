Status: done — the `--folder` row says which folders are refused and how they are stored

```toml run-note
files_touched = ["claude/skills/tomlctl/references/plan-duplicates.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 63"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/plan-duplicates.md`: the Meaning cell of the `--folder` row of the `plan run duplicates` flag table now adds that an absolute path and one with a `..` segment are refused, that two spellings of one folder are stored as one, and that the repository root is stored as `.`. This follows `folder_of`, `escapes` and `canonical_path`.
