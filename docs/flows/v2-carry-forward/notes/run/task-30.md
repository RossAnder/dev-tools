Status: done — `tomlctl capabilities` lists the five features of the second half, described in both feature tables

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
changed = "lists checkpoint_direction, recheck_milestone, brief_request, premises_standing and reproduce_defects_only"

[[reuse]]
need = "a test that named features are accepted by --require"
found = "tomlctl/tests/capabilities.rs require_of_present_names_prints_ok"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 30"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/mod.rs`: the five names at the end of `FEATURES`.
- `tomlctl/README.md`: the names in the sample output and one table row for each. The file already
  held uncommitted rows about the reproduce check, which are left as found.
- `claude/skills/tomlctl/references/capabilities.md`: one row for each.
- `tomlctl/tests/capabilities.rs`: the five names added to the `--require` list of
  `require_of_present_names_prints_ok`. The README parity test covers that each name is listed.
