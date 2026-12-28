Status: done — the store stamp is given as the least, and the README states an older binary's reading of `owns`

```toml run-note
files_touched = [
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/plan-duplicates.md",
  "claude/skills/tomlctl/references/plan-request.md",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/src/plan/schema_duplicates.rs",
]

[[reuse]]
need = "wording for a store stamped at least a given version"
found = "tomlctl/src/plan/schema_request.rs module text"
did = "followed"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 34"
result = "pass"
```

## What changed

- `tomlctl/README.md`: the `run_note_owns` row says a binary without it leaves out a `[[provides]]` entry that carries `owns` and records the rest of the block.
- `plan.md` (once), `plan-run.md` (five statements), `plan-request.md` (twice), `plan-duplicates.md` (once): each stamp reads "at least".
- `tomlctl/src/plan/schema_duplicates.rs`: the module text gives both stamps as the least.
