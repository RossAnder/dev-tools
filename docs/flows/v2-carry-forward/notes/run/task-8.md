Status: done — `tomlctl capabilities` lists the seven new features, described in both feature tables

```toml run-note
files_touched = [
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/capabilities.md",
  "tomlctl/tests/capabilities.rs",
]

[[provides]]
symbol = "FEATURES"
path = "tomlctl/src/cli/types/mod.rs"
use = "the features `capabilities --require` accepts, for an engine to refuse an older binary by name"
changed = "lists owner_symbol, run_note_owns, plan_view_planned, request_accept_check, minted_precedent, duplicates_own and milestone_size"

[[reuse]]
need = "a test that named features are advertised and accepted by --require"
found = "tomlctl/tests/capabilities.rs require_lists_every_new_feature"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 8"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/mod.rs`: the seven names at the end of `FEATURES`.
- `tomlctl/README.md`: the names in the sample output, one table row for each, and the rows of
  `plan_view_usable` and `plan_spec_no_precedent` brought up to date.
- `claude/skills/tomlctl/references/capabilities.md`: the same rows in its table.
- `tomlctl/tests/capabilities.rs`: the seven names added to the `--require` test, whose doc comment now
  says it covers any feature a caller requires by name.
