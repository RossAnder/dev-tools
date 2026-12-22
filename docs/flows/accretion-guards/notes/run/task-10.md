Status: done — the seven capability names are in FEATURES and every place pinned to it

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md", "claude/skills/tomlctl/references/capabilities.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 10"
result = "pass"
```

## What changed

- `tomlctl/src/cli/types/mod.rs`: `finding_owner`, `plan_spec_no_precedent`, `review_flow_at`, `review_flow_base`, `survey_test_lines`, `launch_conflicts` and `tasks_owner_notes` follow `owners` in `FEATURES`.
- `tomlctl/tests/capabilities.rs`: the same names in the feature pin list.
- `tomlctl/README.md`: the sample block's feature list and one feature table row per name.
- `claude/skills/tomlctl/references/capabilities.md`: one row per name.

The `after:` premise (the `owners` capability is registered) held before the edit. The capability test module is left to the gate, as its accept check says.
