Status: done — split skills.rs tests into blocks.rs and carriers.rs, registered in mod.rs

```toml run-note
files_touched = ["tomlctl/src/cli/dispatch/tests/skills.rs", "tomlctl/src/cli/dispatch/tests/blocks.rs", "tomlctl/src/cli/dispatch/tests/carriers.rs", "tomlctl/src/cli/dispatch/tests/mod.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 1"
result = "pass"
```

## What changed
Moved the shared-block tests and helpers verbatim to blocks.rs, and invokes_skill, its helpers, carrier_invokes_required_skills and invokes_skill_requires_an_invocation_phrase to carriers.rs. skills.rs keeps the date-key, contract, ceiling, description and link tests. Imports adjusted per file; mod.rs registers both modules. The formatter applied its fixes to mod.rs and skills.rs.
