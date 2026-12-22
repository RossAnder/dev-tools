Status: done — the `apply` pre-flight row runs the commit-hook check, and a test holds it to every check `implement` runs

```toml run-note
files_touched = ["claude/skills/flow-preflight/SKILL.md", "tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 68"
result = "pass"
```

## What changed

- `claude/skills/flow-preflight/SKILL.md`: the `apply` row's Checks cell now reads `1, 2, 3, 4, 5, 6, 7`.
- `tomlctl/src/cli/dispatch/tests/carrier_capabilities.rs`: the row reader also keeps the Checks cell, and `preflight_table_names_are_reported` asserts that every check in the `implement` row is in the `apply` row, naming the missing ones.

The test file already held uncommitted edits from an earlier task of this flow; this task added to them.
