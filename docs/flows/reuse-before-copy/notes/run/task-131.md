Status: done — flow.md now states which batch refusals carry `arg` `ndjson` and no longer advises creating a ledger on `not_found`

```toml run-note
files_touched = ["claude/skills/tomlctl/references/flow.md"]

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 131"
result = "pass"
```

## What changed

`claude/skills/tomlctl/references/flow.md`, in the error format section:

- Added that a refusal met only when rows are applied to the store may name the record instead of the line and leave `arg` `null`, and that `backlog triage` gives `ids` for an unknown item.
- Replaced the "bootstrap the ledger if missing" example with a note that `not_found` alone does not say a file is missing, and to test for the file before creating a ledger.
