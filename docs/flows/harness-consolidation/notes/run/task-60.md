Status: done — inputs ledger vocabulary is now backlog and plan only

```toml run-note
files_touched = ["tomlctl/src/inputs.rs", "tomlctl/src/cli/types/inputs.rs", "tomlctl/tests/inputs.rs", "tomlctl/tests/library_facade.rs", "claude/skills/flow-contract-user-inputs/SKILL.md", "claude/skills/tomlctl/references/inputs.md"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 60"
result = "pass"
```

## What changed

- `inputs.rs`: `LEDGERS` is `["backlog", "plan"]`, so `add` and the list filter refuse the dropped names; in-file tests moved to the plan and backlog ledgers.
- `cli/types/inputs.rs`: `--ledger` help text.
- `tests/inputs.rs`: existing tests retargeted to the plan ledger; added `a_record_naming_a_dropped_ledger_is_refused`.
- `tests/library_facade.rs`: question record uses the plan ledger.
- User-inputs skill and `inputs.md`: dropped kinds, the three carrier sweep rows and the `items apply` request path removed; examples use backlog and plan.
